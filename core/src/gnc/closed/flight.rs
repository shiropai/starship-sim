//! One guided entry of the closed loop (C136_closed_loop_method.md, sections 2 to
//! 4): the guidance sees noisy states and accelerations, learns κ and δ, and
//! flies to a point. The lateral logic is the second version of part 1.

use super::ahead::{beyond, nearer_first};
use super::nav::{Knot, Knots, Navigation, Navigator, Off};
use super::orders::{pieces, Lateral, Order, Turn as Place, MOST_RATIO};
use super::reserve::{Clocks, Log, Reserve};
use super::rules::{Draws, Drift, Learning, Planning, Rules, Sensors, MOST_ROUNDS};
use super::{trim, GUIDANCE_PERIOD};
use crate::check::InputError;
use crate::gnc::entry3d::{ellipsoid_height, track_length, FlipPoint, State3};
use crate::gnc::entry_any_angle::AnyAngle;
use crate::gnc::entry_estimate::{Correction, Filter, Learned, Reading};
use crate::gnc::entry_free::{Angles, AttitudeError, Motion};
use crate::gnc::entry_range::{try_search_bank, BankCommand, Corridor, EntryAir, Reversals};
use crate::gnc::entry_room::Moments;
use nalgebra::Vector3;

/// Longest flight [guidance periods].
const LONGEST: u32 = 5_000;

/// What the flight is steered to.
#[derive(Clone, Copy)]
pub enum Goal {
    /// Length of the track flown [m] (part 1).
    Track(f64),
    /// The second point of the corridor, at this distance along it [m].
    Point(f64),
}

/// What a flight does when its guidance finds no command (review 2027-01-02-g, section
/// 4). An error of the real Ship ends every flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnGuidanceError {
    /// The formal batches: the flight ends with the error and has not passed.
    Stop,
    /// The simulator 【本專案自訂】: this cycle flies the command of the one before it,
    /// and it is counted. Without one, in the first cycle, the flight ends.
    KeepLast,
}

/// One flight: what the guidance knows, what is real, and how it is flown.
pub struct Mission<'a, T: Motion, G: Fn(Learned) -> T> {
    /// The motion the guidance predicts with, for the correction it holds.
    pub onboard: G,
    /// Its coefficients without a correction, and its air: the model that the
    /// measured acceleration is held against.
    pub model: AnyAngle<'a>,
    pub model_air: &'a dyn EntryAir,
    pub truth: T,
    pub truth_body: AnyAngle<'a>,
    pub truth_air: &'a dyn EntryAir,
    pub h_flip: f64,
    pub start: State3,
    pub goal: Goal,
    pub corridor: Corridor,
    pub side: f64,
    pub lateral: Lateral,
    pub learning: Learning,
    pub filter: Filter,
    pub sensors: Sensors,
    pub seed: u64,
    pub steps: u32,
    /// Attitude error that stays as it is instead of the gyros' (check 9) [deg].
    pub fixed_drift: Option<Drift>,
    pub planning: Planning,
    pub rules: Rules,
    /// The filter of C137 in place of `sensors` (ruling 127, section 3).
    pub navigation: Option<Navigation>,
    pub reserve: Option<Reserve<'a, T>>,
    pub on_guidance_error: OnGuidanceError,
}

/// What is told after every step and, before it, of every cycle.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub t: f64,
    pub state: State3,
    pub angles: Angles,
    pub error: AttitudeError,
}

/// One reading of the accelerometers and what became of it.
#[derive(Clone, Copy, Debug)]
pub struct Measured {
    pub t: f64,
    pub real: [f64; 2],
    pub reading: [f64; 2],
    pub model: [f64; 2],
    pub full: bool,
    pub learned: bool,
    pub correction: Correction,
    pub sideslip: f64,
    pub alpha_error: f64,
    pub bank_error: f64,
    /// How far the state that the guidance sees lies from the real one [m].
    pub position_error: f64,
    /// About whatever axis [deg]: the bank says nothing when the flight is vertical.
    pub attitude_error: f64,
}

/// What the real Ship was given in one cycle: enough to fly the same orders again.
#[derive(Clone, Copy)]
pub struct Given<P> {
    pub order: Order,
    /// The attitude and the plan of the angle of attack that the guidance asks for.
    pub ordered: P,
    pub error: AttitudeError,
    /// Real speed at the beginning of the cycle [m/s].
    pub speed: f64,
}

/// The real Ship between two cycles: state, attitude, height [m], track flown [m]
/// and the times of its reversals [s].
#[derive(Clone)]
pub struct Ship<P> {
    pub s: State3,
    pub pose: P,
    pub h: f64,
    pub range: f64,
    pub reversals: Vec<f64>,
}

impl<P> Ship<P> {
    /// At most one in a cycle: `Mission::try_ship` has room for those of the longest flight.
    fn try_reversed(&mut self, t: f64) -> Result<(), InputError> {
        if self.reversals.len() == self.reversals.capacity() {
            return Err(InputError::OutOfDomain("room for another reversal"));
        }
        self.reversals.push(t);
        Ok(())
    }
}

/// What the guidance gets in one cycle and how wrong it is: loads [m/s²] by the
/// `load` of the sensors, of which `bias` is taken off again.
struct Sensed {
    seen: State3,
    off: Off,
    /// [deg]
    attitude_error: f64,
    load: [f64; 2],
    bias: [f64; 2],
}

/// The bank of the coming cycle, the pose that the Ship is to take, and the memory after it.
pub(super) type Command<P> = (Order, P, Memory);

fn knot(t: f64, state: State3, angles: &Angles) -> Knot {
    Knot { t, state, alpha: angles.alpha.angle, bank: angles.bank.angle }
}

pub trait Watch {
    /// How far the true coefficients carry from the real state at the start of a
    /// cycle at bank 0 and 90 deg without a reversal, nearer first [m past the
    /// target]. Worked out only when `asks_range` says so.
    fn range_left(&mut self, _t: f64, _past: [f64; 2]) {}
    fn asks_range(&self) -> bool {
        false
    }
    fn seen(&mut self, _: &Seen) {}
    fn measured(&mut self, _: &Measured) {}
    /// Every order of bank [rad] given to the real Ship at the time t [s].
    fn ordered(&mut self, _t: f64, _sigma: f64) {}
}
impl Watch for () {}

#[derive(Clone, Debug)]
pub struct Arrival {
    pub state: State3,
    pub t: f64,
    /// Flown track [m].
    pub range: f64,
    /// Bank the Ship has at the start [rad].
    pub first_sigma: f64,
    pub allowed: f64,
    /// How far the first prediction carries at bank 0 and 90 deg, nearer first
    /// [m]: guidance and truth.
    pub reach: [f64; 2],
    pub reach_truth: [f64; 2],
    /// The same without the reversals (method, section 3): guidance and truth.
    pub reach_without_reversals: [[f64; 2]; 2],
    /// Rounds of the first plan, and whether it settled.
    pub first_rounds: (u32, bool),
    /// Cycles, the plan before the first one included, in which the guidance looked
    /// at an end more than half way around the Earth (ruling 155, section 5 item 4).
    pub beyond: u32,
    /// Cycles whose plan did not settle within the most rounds.
    pub unsettled: u32,
    /// Cycles that kept the bank of the one before instead of a new one.
    pub stayed: u32,
    /// Most seconds in which a plan read the table under Mach 5 at its first
    /// angle, and the cycles with such a plan.
    pub clamped: (f64, u32),
    pub planned: u32,
    pub reversals: Vec<f64>,
    pub without_lift: u32,
    pub replanned: u32,
    pub held: u32,
    /// For Mach 5 and for a later change of the angle of attack.
    pub reserve: Log,
    pub reserve_for_the_change: Log,
    /// Before the coefficients above Mach 5 are measured.
    pub reserve_before_learning: Log,
    pub trim: trim::Log,
    pub draws: Draws,
}

#[derive(Clone)]
pub(super) struct Memory {
    /// Reversals still to come, and the time before which there is none [s].
    pub times: Moments,
    pub free: f64,
    pub unsettled: u32,
    pub stayed: u32,
    pub clamped: (f64, u32),
    pub side: f64,
    pub plan: Reversals,
    pub bank: Option<f64>,
    pub without_lift: u32,
    pub replanned: u32,
    pub held: u32,
    /// One for every `Point`, in their order.
    pub reserve: [Log; 3],
    pub clocks: Clocks,
    pub trim: trim::Log,
}

/// A flight between two cycles: everything that goes on from one to the next.
pub struct Flight<P> {
    pub ship: Ship<P>,
    memory: Memory,
    navigator: Option<Navigator>,
    learned: Learned,
    drift: Drift,
    believed: bool,
    cycle: u32,
    cycles_beyond: u32,
    knots: Knots,
    first: BankCommand,
    first_rounds: (u32, bool),
    reach_truth: [f64; 2],
    reach_without_reversals: [[f64; 2]; 2],
    allowed: f64,
    planned: u32,
    kept: u32,
}

impl<P> Flight<P> {
    /// Cycles flown with the command of the one before because the guidance had an
    /// error; always 0 with `OnGuidanceError::Stop`.
    pub fn kept(&self) -> u32 {
        self.kept
    }

    /// The times of the reversals go from the Ship into the arrival.
    fn arrival(&mut self, state: State3, t: f64, draws: &Draws) -> Arrival {
        let m = &self.memory;
        let [reserve, reserve_for_the_change, reserve_before_learning] = m.reserve.clone();
        Arrival {
            state, t, range: self.ship.range, first_sigma: self.first.sigma, allowed: self.allowed, reach: self.first.reach, reach_truth: self.reach_truth,
            reach_without_reversals: self.reach_without_reversals, first_rounds: self.first_rounds, beyond: self.cycles_beyond, unsettled: m.unsettled, stayed: m.stayed, clamped: m.clamped,
            planned: self.planned, reversals: std::mem::take(&mut self.ship.reversals), without_lift: m.without_lift, replanned: m.replanned, held: m.held,
            reserve, reserve_for_the_change, reserve_before_learning, trim: m.trim, draws: draws.clone(),
        }
    }
}

impl<T: Motion, G: Fn(Learned) -> T> Mission<'_, T, G> {
    /// Before the first cycle the Ship may take any bank: it had time to.
    pub fn try_first(&self, m: &T) -> Result<(BankCommand, FlipPoint), InputError> {
        let carries = |sigma: f64| m.try_predict(&self.start, m.try_start(&self.start, sigma)?, 0.0).and_then(|p| self.try_carried(&p));
        let command = try_search_bank(self.side, self.wanted(0.0), &carries)?;
        let flip = m.try_predict(&self.start, m.try_start(&self.start, command.sigma)?, 0.0)?;
        Ok((command, flip))
    }

    pub fn try_reach_of_truth(&self) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.truth.try_predict(&self.start, self.truth.try_start(&self.start, sigma)?, 0.0).and_then(|p| self.try_carried(&p));
        Ok(nearer_first([far(0.0)?, far(self.side * core::f64::consts::FRAC_PI_2)?]))
    }

    /// Normal and axial acceleration of `body` at `s` [m/s²].
    pub(super) fn try_load(body: &AnyAngle, air: &dyn EntryAir, s: &State3, above: bool, alpha: f64) -> Result<[f64; 2], InputError> {
        let (h, speed) = (ellipsoid_height(&s.r), s.v.norm());
        let at = air.try_air(h)?;
        let scale = 0.5 * at.density * speed * speed * body.area(above) / body.mass;
        Ok(body.try_coefficients(above, alpha, h, speed, &at, air)?.map(|c| c * scale))
    }

    /// The same for both ends of its table: normal low and high, axial low and high.
    fn try_ends(body: &AnyAngle, air: &dyn EntryAir, s: &State3, above: bool, alpha: f64) -> Result<[[f64; 2]; 2], InputError> {
        let (h, speed) = (ellipsoid_height(&s.r), s.v.norm());
        let at = air.try_air(h)?;
        let scale = 0.5 * at.density * speed * speed * body.area(above) / body.mass;
        Ok(body.try_ends(above, alpha, h, speed, &at, air)?.map(|x| x.map(|c| c * scale)))
    }

    fn try_measure(&self, seen: &State3, angles: &Angles, seen_above: bool, sensed: &Sensed, (real, read): ([f64; 2], Reading), old: Correction) -> Result<Measured, InputError> {
        let model = Self::try_load(&self.model, self.model_air, seen, seen_above, angles.alpha.angle)?;
        let reading = Reading { load: std::array::from_fn(|i| read.load[i] - sensed.bias[i]), ..read };
        let learned = if self.rules.learns_the_place() {
            let ends = Self::try_ends(&self.model, self.model_air, seen, seen_above, angles.alpha.angle)?;
            let own = if seen_above { self.model.place.above } else { self.model.place.below };
            self.filter.try_learn_place(old, own, GUIDANCE_PERIOD, &reading, ends)?
        } else {
            self.filter.try_learn(old, GUIDANCE_PERIOD, &reading, model)?
        };
        let Off { error, sideslip } = sensed.off;
        Ok(Measured { t: 0.0, real, reading: reading.load, model, full: reading.full, learned: learned.is_some(), correction: learned.unwrap_or(old), sideslip: sideslip.to_degrees(), position_error: 0.0, attitude_error: sensed.attitude_error, alpha_error: error.alpha, bank_error: error.bank })
    }

    pub fn try_fly(&self, watch: &mut dyn Watch) -> Result<Arrival, InputError> {
        let x = &self.sensors;
        let mut draws = Draws::new(self.seed, false);
        self.try_fly_with(watch, &mut draws, x)
    }

    pub fn try_fly_with(&self, watch: &mut dyn Watch, draws: &mut Draws, x: &Sensors) -> Result<Arrival, InputError> {
        self.try_fly_given(watch, draws, x, &mut Vec::new())
    }

    /// The same flight; `given` gets what the Ship was given in every cycle.
    pub fn try_fly_given(&self, watch: &mut dyn Watch, draws: &mut Draws, x: &Sensors, given: &mut Vec<Given<T::Pose>>) -> Result<Arrival, InputError> {
        let mut flight = self.try_load_flight()?;
        for _ in 0..LONGEST {
            let (one, end) = self.try_next(&mut flight, watch, draws, x)?;
            given.push(one);
            if let Some(end) = end {
                return Ok(end);
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }

    /// The first plan, and the Ship at the start. Only here is memory taken; the cycles
    /// after it take none (C93).
    pub fn try_load_flight(&self) -> Result<Flight<T::Pose>, InputError> {
        let first_motion = (self.onboard)(Learned::NONE);
        beyond();
        let (mut first, flip) = self.try_first(&first_motion)?;
        let mut looked_beyond = beyond();
        let mut reach_truth = self.try_reach_of_truth()?;
        let reach_without_reversals = [first.reach, reach_truth];
        let allowed = flip.state.v.norm() * GUIDANCE_PERIOD;
        let plan = Reversals::try_new(self.corridor.crossrange(&flip.state.r), allowed, MOST_RATIO)?;
        let plan = if self.lateral == Lateral::NeverReverse { Reversals { left: 0, ..plan } } else { plan };
        let mut memory = Memory { times: Moments::default(), free: 0.0, unsettled: 0, stayed: 0, clamped: (0.0, 0), side: self.side, plan, bank: None, without_lift: 0, replanned: 0, held: 0, reserve: Default::default(), clocks: Clocks::default(), trim: trim::Log::default() };
        let mut first_rounds = (0, true);
        if let Planning::Together(_) = self.planning {
            let to_bank = |sigma: f64| first_motion.try_start(&self.start, sigma);
            beyond();
            let (bank, _, found, rounds, settled) = self.try_together(&first_motion, &self.start, &to_bank, 0.0, 0.0, &memory, MOST_ROUNDS)?;
            looked_beyond |= beyond();
            first_rounds = (rounds, settled);
            memory.times = found.times;
            first = BankCommand { sigma: self.side * bank, reach: self.try_reach(&first_motion, allowed)? };
            reach_truth = self.try_reach(&self.truth, allowed)?;
        }
        let ship = self.try_ship(first.sigma)?;
        let begin = knot(0.0, self.start, &self.truth.angles(ship.pose, 0.0));
        let navigator = self.navigation.as_ref().map(|n| Navigator::try_new(n, &begin, self.seed)).transpose()?;
        // on which side of Mach 5 the guidance believes to be
        let believed = self.truth.angles(ship.pose, 0.0).above;
        Ok(Flight { ship, memory, navigator, learned: Learned::NONE, drift: self.fixed_drift.unwrap_or_default(), believed, cycle: 0, cycles_beyond: u32::from(looked_beyond), knots: Knots::default(), first, first_rounds, reach_truth, reach_without_reversals, allowed, planned: plan.left, kept: 0 })
    }

    /// One guidance period: what the sensors say, the plan, and the Ship flown with it.
    /// What the Ship was given, and the arrival once it is there.
    pub fn try_next(&self, f: &mut Flight<T::Pose>, watch: &mut dyn Watch, draws: &mut Draws, x: &Sensors) -> Result<(Given<T::Pose>, Option<Arrival>), InputError> {
        let t0 = f64::from(f.cycle) * GUIDANCE_PERIOD;
        let n = draws.cycle();
        let (s, pose, range) = (f.ship.s, f.ship.pose, f.ship.range);
        if watch.asks_range() {
            watch.range_left(t0, self.try_range_left(&s, pose, t0, range, f.memory.side)?);
        }
        let angles = self.truth.angles(pose, t0);
        let here = knot(t0, s, &angles);
        let sensed = match &f.navigator {
            Some(nav) => {
                let (load, bias) = nav.load_errors();
                Sensed { seen: nav.seen(t0), off: nav.off(&here), attitude_error: nav.attitude_error(), load, bias }
            }
            None => {
                let [alpha, bank, sideslip] = f.drift.parts(angles.alpha.angle);
                Sensed {
                    seen: State3 { r: s.r + n.position * x.position, v: s.v + n.speed * x.speed },
                    off: Off { error: AttitudeError { alpha, bank: bank.to_radians() }, sideslip: sideslip.to_radians() },
                    attitude_error: Vector3::from(f.drift.0).norm(),
                    load: std::array::from_fn(|i| draws.load_bias[i] * x.load_bias + n.load[i] * x.load_noise), bias: [0.0; 2],
                }
            }
        };
        let error = sensed.off.error;
        let real = Self::try_load(&self.truth_body, self.truth_air, &s, angles.above, angles.alpha.angle + error.alpha)?;
        let read = self.sensors.reader.try_read(real, sensed.load)?;
        beyond();
        let guided = self.try_guide(f, watch, &angles, &sensed, (real, read), t0);
        let looked_beyond = beyond();
        let (order, ordered, next) = match (guided, self.on_guidance_error) {
            (Ok(command), _) => command,
            (Err(e), OnGuidanceError::Stop) => return Err(e),
            (Err(e), OnGuidanceError::KeepLast) => {
                let last = self.try_last_command(&f.memory, pose, t0)?.ok_or(e)?;
                f.kept += 1;
                last
            }
        };
        f.memory = next;
        let one = Given { order, ordered, error, speed: s.v.norm() };
        f.cycles_beyond += u32::from(looked_beyond);
        f.cycle += 1;
        f.knots.clear();
        f.knots.try_push(here)?;
        if let Some((state, t)) = self.try_cycle(&mut f.ship, t0, &one, self.steps, Some(&mut f.knots), watch)? {
            return Ok((one, Some(f.arrival(state, t, draws))));
        }
        if let Some(nav) = &mut f.navigator {
            nav.try_advance(&f.knots, &sensed.off)?;
        }
        if self.fixed_drift.is_none() {
            f.drift = Drift(std::array::from_fn(|i| f.drift.0[i] + draws.gyro_bias[i] * x.gyro_bias * GUIDANCE_PERIOD + n.walk[i] * x.gyro_walk * GUIDANCE_PERIOD.sqrt()));
        }
        Ok((one, None))
    }

    /// What the guidance makes of one cycle: where it believes to be, what it learns from
    /// the loads (`real` and as read) and the command. What it learned stays learned when
    /// it then finds no command.
    fn try_guide(&self, f: &mut Flight<T::Pose>, watch: &mut dyn Watch, angles: &Angles, sensed: &Sensed, loads: ([f64; 2], Reading), t0: f64) -> Result<Command<T::Pose>, InputError> {
        let (s, pose, seen) = (f.ship.s, f.ship.pose, sensed.seen);
        let onboard = |c: Learned| (self.onboard)(self.learning.used(c));
        let seen_pose = onboard(f.learned).try_seen(&seen, pose, f.believed)?;
        let above = onboard(f.learned).angles(seen_pose, t0).above;
        f.believed = above;
        let measured = self.try_measure(&seen, angles, above, sensed, loads, f.learned.of(above))?;
        f.learned = match self.rules {
            Rules::Batch1 => Learned { above: measured.correction, below: measured.correction },
            _ => f.learned.with(above, measured.correction),
        };
        watch.measured(&Measured { t: t0, position_error: (seen.r - s.r).norm(), ..measured });
        let motion = onboard(f.learned);
        if measured.learned && above {
            f.memory.clocks.above.get_or_insert(t0);
        }
        let (memory, range) = (f.memory.clone(), f.ship.range);
        match self.planning {
            Planning::Apart => self.try_command(&motion, &seen, seen_pose, t0, range, memory),
            Planning::Together(rounds) => self.try_command_together(&motion, &seen, seen_pose, t0, range, memory, rounds, self.learning.used(f.learned)),
        }
    }

    pub fn try_ship(&self, sigma: f64) -> Result<Ship<T::Pose>, InputError> {
        Ok(Ship { s: self.start, pose: self.truth.try_start(&self.start, sigma)?, h: ellipsoid_height(&self.start.r), range: 0.0, reversals: Vec::with_capacity(LONGEST as usize) })
    }

    fn try_range_left(&self, s: &State3, pose: T::Pose, t: f64, flown: f64, side: f64) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.truth.try_predict(s, self.truth.try_order(pose, t, sigma)?, t).and_then(|p| Ok(self.try_carried(&p)? - self.wanted(flown)));
        let (upright, sideways) = (far(0.0)?, far(side * core::f64::consts::FRAC_PI_2)?);
        Ok([upright.min(sideways), upright.max(sideways)])
    }

    /// One cycle of the real Ship from `t0`. At the height of the flip it stops: the
    /// state and the time there. The end of every step goes to `knots`, if asked for.
    pub fn try_cycle(&self, ship: &mut Ship<T::Pose>, t0: f64, given: &Given<T::Pose>, steps: u32, mut knots: Option<&mut Knots>, watch: &mut dyn Watch) -> Result<Option<(State3, f64)>, InputError> {
        let Given { order, ordered, error, .. } = *given;
        // the orders go to the real Ship; on which side of Mach 5 it is, is its own
        ship.pose = self.truth.take(ship.pose, ordered);
        watch.ordered(t0, order.before);
        let mut flying = order.before;
        for piece in pieces(steps, t0, order) {
            let (s, h, from) = (ship.s, ship.h, piece.end - piece.length);
            if piece.sigma != flying || (piece.turn == Place::AtStart && order.before == 0.0) {
                ship.pose = self.truth.try_order(ship.pose, from, piece.sigma)?;
                watch.ordered(from, piece.sigma);
                flying = piece.sigma;
            }
            if piece.turn == Place::AtStart {
                ship.try_reversed(t0 + order.turn.unwrap_or(0.0))?;
            }
            let (n, then) = self.truth.try_step(&s, ship.pose, from, piece.length, error)?;
            let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
            if h_next <= self.h_flip {
                let f = ((h - self.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                let t = piece.end - (1.0 - f) * piece.length;
                watch.seen(&Seen { t, state, angles: self.truth.angles(ship.pose, t), error });
                ship.range += f * part;
                return Ok(Some((state, t)));
            }
            let angles = self.truth.angles(then, piece.end);
            if let Some(knots) = &mut knots {
                knots.try_push(knot(piece.end, n, &angles))?;
            }
            watch.seen(&Seen { t: piece.end, state: n, angles, error });
            (ship.s, ship.pose, ship.h) = (n, then, h_next);
            ship.range += part;
            if piece.turn == Place::AtEnd {
                ship.pose = self.truth.try_order(ship.pose, piece.end, -order.before)?;
                watch.ordered(piece.end, -order.before);
                ship.try_reversed(piece.end)?;
            }
        }
        Ok(None)
    }
}
