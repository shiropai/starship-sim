// One guided entry of the closed loop (C136_closed_loop_method.md, sections 2 to
// 4): the guidance sees noisy states and accelerations, learns κ and δ, and
// flies to a point. The lateral logic is the second version of part 1.
#![allow(dead_code)]

use super::entry_c50::GUIDANCE_PERIOD;
use super::entry_closed_ahead::{beyond, nearer_first, try_ahead, END};
use super::entry_closed_nav::{Knot, Navigation, Navigator, Off};
use super::entry_closed_past::{try_error, Past};
use super::entry_closed_reserve::{try_bank, Clocks, Left, Log, Parts, Point, Reserve, Start, CORNERS, WAIT};
use super::entry_closed_trim as trim;
use super::entry_given_flight::{pieces, Lateral, Order, Turn as Place, MOST_RATIO};
use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use starship_core::gnc::entry3d::{ellipsoid_height, track_length, FlipPoint, State3};
use starship_core::gnc::entry_any_angle::AnyAngle;
use starship_core::gnc::entry_estimate::{Correction, Filter, Learned, Reader, Reading};
use starship_core::gnc::entry_free::{Angles, AttitudeError, Motion, Prediction};
use starship_core::gnc::entry_plan::{cycle, turns, From, Planner, Times};
use starship_core::gnc::entry_range::{try_search_bank, BankCommand, Corridor, EntryAir, Reversals};
use starship_core::math::{cos, sin};

/// Longest flight [guidance periods].
const LONGEST: u32 = 5_000;

/// A plan is searched for until no time moves by more than `SETTLED` [s],
/// at most so many rounds.
pub const MOST_ROUNDS: u32 = 20;
const SETTLED: f64 = 0.05;

/// How range and crossrange are planned (method, section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planning {
    /// Range without the reversals to come (part 1).
    Apart,
    /// Both in one prediction with the reversals; most rounds in every cycle.
    Together(u32),
}

/// What the flight is steered to.
#[derive(Clone, Copy)]
pub enum Goal {
    /// Length of the track flown [m] (part 1).
    Track(f64),
    /// The second point of the corridor, at this distance along it [m].
    Point(f64),
}

/// 1 σ of every error (data/sensors.yaml, all analog); gyro in deg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sensors {
    pub position: f64,
    pub speed: f64,
    pub load_bias: f64,
    pub load_noise: f64,
    pub reader: Reader,
    /// [deg/s] and [deg/√s]
    pub gyro_bias: f64,
    pub gyro_walk: f64,
}

impl Sensors {
    pub const PERFECT: Self = Self { position: 0.0, speed: 0.0, load_bias: 0.0, load_noise: 0.0, reader: Reader { quantum: 0.0, full_scale: f64::INFINITY }, gyro_bias: 0.0, gyro_walk: 0.0 };
}

/// How the guidance uses what it measures; the last is broken on purpose (check 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Learning {
    On,
    Off,
    Backwards,
}

impl Learning {
    fn used(self, x: Learned) -> Learned {
        Learned { above: self.used_of(x.above), below: self.used_of(x.below) }
    }

    fn used_of(self, c: Correction) -> Correction {
        match self {
            Self::On => c,
            Self::Off => Correction::NONE,
            Self::Backwards => Correction { normal: 1.0 / c.normal, axial: -c.axial, place: c.place.map(|p| p.map(|x| 1.0 - x)) },
        }
    }
}

/// Numbers drawn before the flight and once per cycle, in a fixed order, so that
/// they do not depend on the step.
#[derive(Clone, Debug)]
pub struct Draws {
    source: SplitMix64,
    /// Axes: normal and axial; roll, pitch and yaw.
    load_bias: [f64; 2],
    gyro_bias: [f64; 3],
    /// Everything drawn so far, when it is asked for (check 10).
    pub kept: Option<Vec<f64>>,
}

struct Cycle {
    position: Vector3<f64>,
    speed: Vector3<f64>,
    load: [f64; 2],
    walk: [f64; 3],
}

impl Draws {
    pub fn new(seed: u64, keep: bool) -> Self {
        let mut d = Self { source: SplitMix64(seed), load_bias: [0.0; 2], gyro_bias: [0.0; 3], kept: keep.then(Vec::new) };
        d.load_bias = d.some();
        d.gyro_bias = d.some();
        d
    }

    fn some<const N: usize>(&mut self) -> [f64; N] {
        let out = std::array::from_fn(|_| self.source.gaussian());
        if let Some(k) = &mut self.kept {
            k.extend(out);
        }
        out
    }

    fn cycle(&mut self) -> Cycle {
        Cycle { position: Vector3::from(self.some::<3>()), speed: Vector3::from(self.some::<3>()), load: self.some(), walk: self.some() }
    }
}

/// Attitude error about the axes of the body [deg]: roll, pitch, yaw. The three
/// add up on their own; that the body turns meanwhile is left out, which keeps the
/// error of a constant bias at its largest 【本專案自訂】.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drift(pub [f64; 3]);

impl Drift {
    /// Parts: angle of attack, bank (about the velocity), sideslip [deg]. The
    /// velocity lies at (cos α, 0, sin α) in the body.
    pub fn parts(&self, alpha: f64) -> [f64; 3] {
        let [roll, pitch, yaw] = self.0;
        let (s, c) = (sin(alpha.to_radians()), cos(alpha.to_radians()));
        [pitch, roll * c + yaw * s, yaw * c - roll * s]
    }
}

/// The root is exact on every machine, `f64::hypot` is not.
fn hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// Which rules of the guidance fly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// Those of batch 1 (`5fcb2e00`): one correction for both tables, and of the
    /// last plan only the bank may stay (ruling 121). For comparing only.
    Batch1,
    /// Ruling 127, section 4: one correction for each table, and the whole last
    /// plan, bank and reversal times, stays unless the new one ends nearer.
    Ruling127,
    /// Those and, above Mach 5, a reserve for the coefficients under it (rulings 129
    /// and 130, section 4). As flown on 2026-12-30, for comparing only.
    Ruling130,
    /// The reserve counts the time that learning takes (ruling 134, section 2).
    Ruling134,
    /// Those and parts (2) and (3) of ruling 135, section 2; part (1), a reserve
    /// under Mach 5, was taken out after its check failed (ruling 136).
    Ruling135,
    /// Ruling 134 with only one of the two: for the checks.
    Partly(Parts),
    /// The same, but in every cycle above Mach 5 the plan that leaves the most, also when
    /// the own one leaves enough. For comparing only, not approved.
    ReserveMost,
    /// The reserve with its sign the wrong way round: broken on purpose.
    ReserveBackwards,
    /// Ruling 135 and, under Mach 5, a trim of the angle of attack (ruling 129).
    Trimmed,
    /// The trim the wrong way round: broken on purpose.
    TrimBackwards,
    /// The last round (rulings 138 and 146): as `Trimmed`, and the trim stays on its side.
    Last(Last),
}

/// What of the last round flies; both for what is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    /// The place between the ends of the table is learned, not κ and δ.
    pub place: bool,
    pub trim: bool,
    /// The reserve for the change counts the turn both ways (ruling 147).
    pub late: bool,
}

/// What is judged since ruling 146.
pub const LAST: Rules = Rules::Last(Last { place: true, trim: true, late: true });

impl Rules {
    pub fn reserves(self) -> bool {
        !matches!(self, Self::Batch1 | Self::Ruling127)
    }

    /// With the wait and the second reserve of ruling 134.
    pub fn waits(self) -> bool {
        matches!(self, Self::Ruling134 | Self::Ruling135 | Self::Partly(_) | Self::Trimmed | Self::TrimBackwards | Self::Last(_))
    }

    pub fn parts(self) -> Parts {
        match self {
            Self::Ruling135 | Self::Trimmed | Self::TrimBackwards | Self::Last(_) => Parts { reversals: true, learning: true },
            Self::Partly(parts) => parts,
            _ => Parts::default(),
        }
    }

    /// 1, or -1 the wrong way round; None without a trim.
    pub fn trims(self) -> Option<f64> {
        match self {
            Self::Trimmed | Self::Last(Last { trim: true, .. }) => Some(1.0),
            Self::TrimBackwards => Some(-1.0),
            _ => None,
        }
    }

    pub fn learns_the_place(self) -> bool {
        matches!(self, Self::Last(Last { place: true, .. }))
    }
}

/// Share of the allowed distance by which the other side of the trim has to end nearer
/// 【本專案自訂】: what the method counts as the same when it halves the step (ruling 146).
const SAME: f64 = 0.1;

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
}

/// Where the ends of `Mission::try_common_not_covered` are flown from: Mach 5, the last
/// moment before the turn to the belly, or as soon as it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begin {
    Mach5,
    Turn,
    Belly,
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
struct Ship<P> {
    s: State3,
    pose: P,
    h: f64,
    range: f64,
    reversals: Vec<f64>,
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
struct Memory {
    /// Reversals still to come, and the time before which there is none [s].
    times: Vec<f64>,
    free: f64,
    unsettled: u32,
    stayed: u32,
    clamped: (f64, u32),
    side: f64,
    plan: Reversals,
    bank: Option<f64>,
    without_lift: u32,
    replanned: u32,
    held: u32,
    /// One for every `Point`, in their order.
    reserve: [Log; 3],
    clocks: Clocks,
    trim: trim::Log,
}

/// The great circle from `s` the way it flies over the ground (ruling 130, section
/// 2): distances along it do not depend on where the target is.
pub fn try_onward(s: &State3) -> Result<Corridor, InputError> {
    Corridor::try_new(&s.r, &(s.r + s.v))
}

impl<T: Motion, G: Fn(Learned) -> T> Mission<'_, T, G> {
    fn try_carried(&self, p: &FlipPoint) -> Result<f64, InputError> {
        match self.goal {
            Goal::Track(_) => Ok(p.range),
            Goal::Point(_) => try_ahead(&self.corridor, &p.state.r, END),
        }
    }

    /// What `try_carried` has to become after `flown` [m] of track.
    fn wanted(&self, flown: f64) -> f64 {
        match self.goal {
            Goal::Track(target) => target - flown,
            Goal::Point(target) => target,
        }
    }

    fn try_end(&self, m: &T, s: &State3, pose: T::Pose, t: f64) -> Result<f64, InputError> {
        m.try_predict(s, pose, t).map(|p| self.corridor.crossrange(&p.state.r))
    }

    fn try_command(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: Memory) -> Result<(Order, T::Pose, Memory), InputError> {
        let carries = |sigma: f64| m.try_predict(s, m.try_order(pose, t, sigma)?, t).and_then(|p| self.try_carried(&p));
        let command = try_search_bank(memory.side, self.wanted(flown), &carries)?;
        let flat = command.reach[1] - command.reach[0] < memory.plan.allowed;
        let kept_bank = memory.bank.filter(|_| flat);
        let bank = kept_bank.unwrap_or(command.sigma.abs());
        let memory = Memory { bank: Some(bank), without_lift: memory.without_lift + u32::from(flat), held: memory.held + u32::from(kept_bank.is_some()), ..memory };
        let sigma = memory.side * bank;
        let pose = m.try_plan_angle(s, m.try_order(pose, t, sigma)?, t, GUIDANCE_PERIOD, &[])?;
        let (turn, memory) = self.try_lateral(m, s, pose, t, sigma, memory)?;
        Ok((Order { before: sigma, turn }, pose, memory))
    }

    /// Method of part 1, section 11.2; `pose` already goes to the bank `sigma`.
    fn try_lateral(&self, m: &T, s: &State3, pose: T::Pose, t: f64, sigma: f64, memory: Memory) -> Result<(Option<f64>, Memory), InputError> {
        if self.lateral == Lateral::NeverReverse {
            return Ok((None, memory));
        }
        let kept = self.try_end(m, s, pose, t)?;
        let Some(plan) = memory.plan.try_plan_for(kept, MOST_RATIO)? else { return Ok((None, memory)) };
        let memory = Memory { plan, replanned: memory.replanned + u32::from(memory.plan.left == 0), ..memory };
        let mirrored = |time: f64| {
            let (s, pose) = m.try_after(s, pose, t, time)?;
            self.try_end(m, &s, m.try_order(pose, t + time, -sigma)?, t + time)
        };
        let turn = if self.lateral == Lateral::WrongWay {
            plan.try_moment(mirrored(0.0)?, GUIDANCE_PERIOD, &|_| Ok(kept))?
        } else {
            plan.try_moment(kept, GUIDANCE_PERIOD, &mirrored)?
        };
        if turn.is_none() {
            return Ok((None, memory));
        }
        Ok((turn, Memory { side: -memory.side, plan: Reversals { left: plan.left - 1, ..plan }, ..memory }))
    }

    /// Bank and reversals of one cycle from one prediction. `to_bank` is the pose
    /// on the way to a bank; ends early when the times stay where they are.
    #[allow(clippy::type_complexity)]
    fn try_together(&self, m: &T, s: &State3, to_bank: &dyn Fn(f64) -> Result<T::Pose, InputError>, t: f64, flown: f64, memory: &Memory, rounds: u32) -> Result<(f64, bool, Times<T::Pose>, u32, bool), InputError> {
        let mut times = memory.times.clone();
        let mut done = 0;
        loop {
            let carries = |sigma: f64| m.try_predict_turns(s, to_bank(sigma)?, t, &turns(&times, sigma)).and_then(|p| self.try_carried(&p.flip));
            let command = try_search_bank(memory.side, self.wanted(flown), &carries)?;
            let flat = command.reach[1] - command.reach[0] < memory.plan.allowed;
            let plan = |bank: f64| self.try_reversals(m, s, to_bank(memory.side * bank)?, t, memory.side * bank, memory, &times);
            let outside = !(command.reach[0]..=command.reach[1]).contains(&self.wanted(flown));
            let (bank, found) = match memory.bank.filter(|_| flat) {
                Some(last) => (last, plan(last)?),
                None if outside => self.try_nearest(memory.bank, flown, &plan)?,
                None => (command.sigma.abs(), plan(command.sigma.abs())?),
            };
            let settled = found.times.len() == times.len() && found.times.iter().zip(&times).all(|(a, b)| (a - b).abs() < SETTLED);
            done += 1;
            if settled || done >= rounds {
                // the lateral rules that are broken on purpose keep what breaks them
                let whole = self.rules != Rules::Batch1 && self.lateral == Lateral::Smith;
                let (bank, found) = self.try_stay(memory, flown, (bank, found), whole, &|last| {
                    let (sigma, pose) = (memory.side * last, to_bank(memory.side * last)?);
                    if !whole {
                        return self.try_reversals(m, s, pose, t, sigma, memory, &memory.times);
                    }
                    let flown = m.try_predict_turns(s, pose, t, &turns(&memory.times, sigma))?;
                    Ok(Times { times: memory.times.clone(), plan: None, flown })
                })?;
                return Ok((bank, flat, found, done, settled));
            }
            times = found.times;
        }
    }

    /// How far a plan ends from the target [m].
    fn try_away(&self, end: &FlipPoint, flown: f64) -> Result<f64, InputError> {
        Ok(hypot(self.try_carried(end)? - self.wanted(flown), self.corridor.crossrange(&end.state.r)))
    }

    /// Ruling 121: the bank for a range is not the only one, and the search may jump
    /// from one to another. The last bank, with its own reversals, stays unless its
    /// flight ends farther from the target than that of the `new` one. `whole`
    /// (ruling 127): the last bank with the last reversal times, not planned anew.
    fn try_stay(&self, memory: &Memory, flown: f64, new: (f64, Times<T::Pose>), whole: bool, plan: &dyn Fn(f64) -> Result<Times<T::Pose>, InputError>) -> Result<(f64, Times<T::Pose>), InputError> {
        let Some(last) = memory.bank.filter(|b| whole || *b != new.0) else { return Ok(new) };
        let old = plan(last)?;
        Ok(if self.try_away(&old.flown.flip, flown)? <= self.try_away(&new.1.flown.flip, flown)? { (last, old) } else { new })
    }

    /// Ruling 120: neither end carries to the target. Of the last bank, 0 and 90 deg
    /// the one whose flight, with its own reversals, ends nearest to it.
    #[allow(clippy::type_complexity)]
    fn try_nearest(&self, last: Option<f64>, flown: f64, plan: &dyn Fn(f64) -> Result<Times<T::Pose>, InputError>) -> Result<(f64, Times<T::Pose>), InputError> {
        let mut best: Option<(f64, f64, Times<T::Pose>)> = None;
        for bank in last.into_iter().chain([0.0, core::f64::consts::FRAC_PI_2]) {
            let found = plan(bank)?;
            let away = self.try_away(&found.flown.flip, flown)?;
            if best.as_ref().is_none_or(|b| away < b.0) {
                best = Some((away, bank, found));
            }
        }
        best.map(|(_, bank, found)| (bank, found)).ok_or(InputError::OutOfDomain("bank"))
    }

    fn try_reversals(&self, m: &T, s: &State3, pose: T::Pose, t: f64, sigma: f64, memory: &Memory, old: &[f64]) -> Result<Times<T::Pose>, InputError> {
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        if self.lateral == Lateral::Smith {
            return planner.try_times(From { state: s, pose, t, sigma, free: memory.free }, memory.plan, old);
        }
        let end = |flown: &Prediction<T::Pose>| self.corridor.crossrange(&flown.flip.state.r);
        let flown = m.try_predict_turns(s, pose, t, &[])?;
        let nothing = Times { times: Vec::new(), plan: None, flown };
        if self.lateral == Lateral::NeverReverse {
            return Ok(nothing);
        }
        // wrong way: the two crossranges change places, the plan does not see it coming
        let kept = end(&nothing.flown);
        let Some(plan) = memory.plan.try_plan_for(kept, MOST_RATIO)? else { return Ok(nothing) };
        let mirrored = end(&m.try_predict_turns(s, m.try_order(pose, t, -sigma)?, t, &[])?);
        let now = t >= memory.free && plan.ratio(kept).is_some_and(|k| mirrored.abs() >= k * kept.abs());
        Ok(if now { Times { times: vec![t], plan: Some(plan), ..nothing } } else { nothing })
    }

    /// What a reserve is kept for in this cycle; None when nothing is left to learn.
    fn point(&self, r: &Reserve<T>, m: &T, pose: T::Pose, t: f64, clocks: Clocks) -> Option<Point> {
        let next = r.next(m, pose, t);
        if next == Some(Point::Mach5) && r.parts.learning && !r.above_known && !Clocks::measured(clocks.above, t) {
            return Some(Point::Learning);
        }
        next
    }

    /// Every way the coefficients not measured yet may be (ruling 135, section 2).
    fn corners(r: &Reserve<T>, point: Point, learned: Learned) -> Vec<T> {
        if point != Point::Learning {
            let above_only = Learned { below: Correction::NONE, ..learned };
            let late = r.late.iter().filter(|_| point == Point::Change).flat_map(|late| CORNERS.iter().map(move |c| late(learned, *c)));
            return CORNERS.iter().map(|c| (r.bodies)(above_only, None, *c)).chain(late).collect();
        }
        CORNERS.iter().flat_map(|above| CORNERS.iter().map(move |below| (*above, *below))).map(|(above, below)| (r.bodies)(Learned::NONE, Some(above), below)).collect()
    }

    /// What a plan leaves: its bank [rad] with the reversals `times`, as predicted from `now` on.
    fn try_left(&self, r: &Reserve<T>, point: Point, corners: &[T], (m, now): (&T, f64), memory: &Memory, (bank, flown, times): (f64, &Prediction<T::Pose>, &[f64])) -> Result<Left, InputError> {
        let there = |(t, s, pose): &&(f64, State3, T::Pose)| -> Result<bool, InputError> {
            let a = m.angles(*pose, *t);
            Ok(match point {
                Point::Learning => memory.clocks.above.is_some() || !a.above || {
                    let [n, x] = Self::try_load(&self.model, self.model_air, s, true, a.alpha.angle)?;
                    hypot(n, x) > self.filter.threshold
                },
                _ => r.passed(point, m, *pose, *t),
            })
        };
        let mut at = None;
        for x in &flown.track {
            if there(&x)? {
                at = Some(x);
                break;
            }
        }
        let (t, s, pose) = at.ok_or(InputError::OutOfDomain("never at the point of the reserve"))?;
        let wait = match (point, memory.clocks.above) {
            (Point::Learning, Some(since)) => since + WAIT - now,
            _ => r.wait,
        };
        if !r.parts.reversals {
            return r.try_left_with(corners, &Start { t: *t, s, pose: *pose, sigma: memory.side, times: &[], wait });
        }
        let past = times.partition_point(|x| x < t);
        let side = if past % 2 == 0 { memory.side } else { -memory.side };
        r.try_left_with(corners, &Start { t: *t, s, pose: *pose, sigma: side * bank, times: &times[past..], wait })
    }

    /// Method of the reserve, section 2.2, before a `Point` only. `own` is the plan without
    /// it, its bank the size in `from`: it flies when it leaves enough for every corner;
    /// else the whole last plan when that does; else the nearest bank that does, or the
    /// one that leaves the most, with its own reversals.
    #[allow(clippy::type_complexity)]
    fn try_keep_reserve(&self, (r, point, corners): (&Reserve<T>, Point, &[T]), m: &T, from: From<T::Pose>, memory: &Memory, own: Times<T::Pose>) -> Result<(f64, Times<T::Pose>, Log), InputError> {
        let From { state: s, pose, t, sigma: bank, .. } = from;
        let log = memory.reserve[point as usize].clone();
        let of = |bank: f64, flown: &Prediction<T::Pose>, times: &[f64]| self.try_left(r, point, corners, (m, t), memory, (bank, flown, times));
        let fly = |bank: f64, times: &[f64]| {
            let sigma = memory.side * bank;
            m.try_predict_turns(s, m.try_order(pose, t, sigma)?, t, &turns(times, sigma))
        };
        let left = of(bank, &own.flown, &own.times)?;
        if left.margin >= 0.0 && !r.most {
            return Ok((bank, own, log.with(left, false, false)));
        }
        let (own_times, short) = (own.times.clone(), left.margin < 0.0);
        let mut best = (bank, left, own);
        if let Some(last) = memory.bank {
            let flown = fly(last, &memory.times)?;
            let left = of(last, &flown, &memory.times)?;
            if left.margin >= 0.0 && !r.most {
                return Ok((last, Times { times: memory.times.clone(), plan: None, flown }, log.with(left, true, last != bank)));
            }
            if left.margin >= best.1.margin {
                best = (last, left, Times { times: memory.times.clone(), plan: None, flown });
            }
        }
        // looked for with the reversals of the own plan, planned anew for what is found
        let chosen = try_bank(bank, r.grid, r.most, &|b| of(b, &fly(b, &own_times)?, &own_times).map(|x| x.margin))?;
        let sigma = memory.side * chosen;
        let new = self.try_reversals(m, s, m.try_order(pose, t, sigma)?, t, sigma, memory, &own_times)?;
        let left = of(chosen, &new.flown, &new.times)?;
        if left.margin > best.1.margin {
            best = (chosen, left, new);
        }
        Ok((best.0, best.2, log.with(best.1, short, best.0 != bank)))
    }

    /// The pose with the trim of this cycle (method, section 3.2): of the ends at 0 and
    /// 90 deg of bank with the reversals of the last plan.
    fn try_trimmed(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: &Memory) -> Result<(T::Pose, trim::Log), InputError> {
        let nothing = (pose, memory.trim);
        let Some(way) = self.rules.trims() else { return Ok(nothing) };
        if m.try_trim(pose, t, 0.0)?.is_none() {
            return Ok(nothing);
        }
        let to = |by: f64| m.try_trim(pose, t, by).map(|p| p.unwrap_or(pose));
        let past = |by: f64, bank: f64| {
            let sigma = memory.side * bank;
            m.try_predict_turns(s, m.try_order(to(by)?, t, sigma)?, t, &turns(&memory.times, sigma)).and_then(|p| Ok(self.try_carried(&p.flip)? - self.wanted(flown)))
        };
        let by = match self.rules {
            Rules::Last(_) => trim::try_staying(memory.trim.last, trim::Stay { side: memory.trim.side, unless: SAME * memory.plan.allowed }, &past)?,
            _ => way * trim::try_by(way * memory.trim.last, &past)?,
        };
        Ok((to(by)?, memory.trim.with(by)))
    }

    /// With the true coefficients and one `bank` [rad] down to the last second before
    /// the change of the angle of attack: what all four corners reach together from there without a wait [m].
    pub fn try_common_from_the_change(&self, bank: f64) -> Result<f64, InputError> {
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let (m, corners) = (&self.truth, CORNERS.map(|c| (r.bodies)(Learned::NONE, None, c)));
        let flown = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
        let (t, s, pose) = flown.track.iter().take_while(|(t, _, pose)| !r.passed(Point::Change, m, *pose, *t)).last().ok_or(InputError::OutOfDomain("never before the change"))?;
        let spans = Reserve { wait: 0.0, ..r.clone() }.try_left(&corners, self.side, (*t, s, *pose))?.spans;
        Ok(spans.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min) - spans.iter().map(|x| x[0]).fold(f64::NEG_INFINITY, f64::max))
    }

    /// What the search of the reserve finds from the start with the grid `grid`, the own
    /// plan at the bank `own` [rad] without reversals: that bank and its margin [m].
    pub fn try_first_search(&self, own: f64, grid: f64) -> Result<(f64, f64), InputError> {
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let (m, corners) = ((self.onboard)(Learned::NONE), CORNERS.map(|c| (r.bodies)(Learned::NONE, None, c)));
        let left = |bank: f64| {
            let flown = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
            let (t, s, pose) = flown.track.iter().find(|(t, _, pose)| !m.angles(*pose, *t).above).ok_or(InputError::OutOfDomain("never below Mach 5"))?;
            r.try_left(&corners, self.side, (*t, s, *pose)).map(|x| x.margin)
        };
        let found = try_bank(own, grid, r.most, &left)?;
        Ok((found, left(found)?))
    }

    fn try_command_together(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: Memory, rounds: u32, learned: Learned) -> Result<(Order, T::Pose, Memory), InputError> {
        let (pose, trim) = self.try_trimmed(m, s, pose, t, flown, &memory)?;
        let to_bank = |sigma: f64| m.try_order(pose, t, sigma);
        let (bank, flat, found, _, settled) = self.try_together(m, s, &to_bank, t, flown, &memory, rounds)?;
        let mut reserve = memory.reserve.clone();
        let point = self.reserve.as_ref().and_then(|r| self.point(r, m, pose, t, memory.clocks).map(|point| (r, point)));
        let (bank, found) = match point {
            Some((r, point)) => {
                let corners = Self::corners(r, point, learned);
                let (bank, found, log) = self.try_keep_reserve((r, point, &corners), m, From { state: s, pose, t, sigma: bank, free: memory.free }, &memory, found)?;
                reserve[point as usize] = log;
                (bank, found)
            }
            None => (bank, found),
        };
        let sigma = memory.side * bank;
        let pose = m.try_plan_angle(s, to_bank(sigma)?, t, GUIDANCE_PERIOD, &turns(&found.times, sigma))?;
        let clamped = found.flown.clamped;
        let mut next = Memory {
            bank: Some(bank), without_lift: memory.without_lift + u32::from(flat), held: memory.held + u32::from(flat && memory.bank.is_some()),
            unsettled: memory.unsettled + u32::from(!settled), stayed: memory.stayed + u32::from(!flat && memory.bank == Some(bank)), clamped: (memory.clamped.0.max(clamped), memory.clamped.1 + u32::from(clamped > 0.0)), times: found.times, reserve, trim, ..memory
        };
        if let Some(plan) = found.plan {
            next = Memory { plan, replanned: next.replanned + u32::from(memory.plan.left == 0), ..next };
        }
        let (turn, later) = cycle(&next.times, t + GUIDANCE_PERIOD);
        if let Some(at) = turn {
            next = Memory {
                side: -next.side, free: at + m.try_turn_time(2.0 * bank)?, times: later,
                plan: Reversals { left: next.plan.left.saturating_sub(1), ..next.plan }, ..next
            };
        }
        Ok((Order { before: sigma, turn: turn.map(|x| x - t) }, pose, next))
    }

    /// How far a bank of 0 and of 90 deg carries from the start with the reversals
    /// each of them needs, nearer first [m].
    fn try_reach(&self, m: &T, allowed: f64) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.try_steady(m, sigma, allowed).and_then(|p| self.try_carried(&p));
        Ok(nearer_first([far(0.0)?, far(self.side * core::f64::consts::FRAC_PI_2)?]))
    }

    /// The flight at one size of the bank with its reversals.
    fn try_steady(&self, m: &T, sigma: f64, allowed: f64) -> Result<FlipPoint, InputError> {
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        let from = From { state: &self.start, pose: m.try_start(&self.start, sigma)?, t: 0.0, sigma, free: 0.0 };
        planner.try_times(from, Reversals { allowed, left: 0 }, &[]).map(|x| x.flown.flip)
    }

    /// Ends of flights with the true coefficients at every 5 deg of bank from 0 to
    /// 90, reversals included: proof that a point cannot be reached.
    pub fn try_steady_ends(&self, allowed: f64) -> Result<Vec<(f64, State3)>, InputError> {
        (0..=18).map(|i| 5.0 * f64::from(i)).map(|deg| self.try_steady(&self.truth, self.side * deg.to_radians(), allowed).map(|p| (deg, p.state))).collect()
    }

    /// Before the first cycle the Ship may take any bank: it had time to.
    /// The real coefficients at one `bank` [rad], flown with the attitude errors of
    /// a flight that is over (`past`, see `try_error`); reversals after the rule of the guidance, planned with everything known (ruling 127, section 2).
    /// `by`: trim [deg] as soon as the Ship is at the angle under Mach 5.
    pub fn try_steady_flown(&self, bank: f64, by: f64, past: &[Past], allowed: f64) -> Result<State3, InputError> {
        let m = &self.truth;
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        let mut ship = self.try_ship(self.side * bank)?;
        let (mut side, mut free, mut times, mut plan) = (self.side, 0.0, Vec::new(), Reversals { allowed, left: 0 });
        for cycle_number in 0..LONGEST {
            let t = f64::from(cycle_number) * GUIDANCE_PERIOD;
            let sigma = side * bank;
            let trimmed = if by == 0.0 { None } else { m.try_trim(ship.pose, t, by)? };
            let pose = m.try_order(trimmed.unwrap_or(ship.pose), t, sigma)?;
            let found = planner.try_times(From { state: &ship.s, pose, t, sigma, free }, plan, &times)?;
            plan = found.plan.unwrap_or(plan);
            let ordered = m.try_plan_angle(&ship.s, pose, t, GUIDANCE_PERIOD, &turns(&found.times, sigma))?;
            let (turn, later) = cycle(&found.times, t + GUIDANCE_PERIOD);
            times = later;
            if let Some(at) = turn {
                (side, free) = (-side, at + m.try_turn_time(2.0 * bank)?);
                plan = Reversals { left: plan.left.saturating_sub(1), ..plan };
            }
            let speed = ship.s.v.norm();
            let given = Given { order: Order { before: sigma, turn: turn.map(|x| x - t) }, ordered, error: try_error(past, cycle_number as usize, speed)?, speed };
            if let Some((state, _)) = self.try_cycle(&mut ship, t, &given, self.steps, &mut Vec::new(), &mut ())? {
                return Ok(state);
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }

    /// Nearest and farthest along the corridor [m] of `try_steady_flown`.
    pub fn try_reach_flown(&self, by: f64, past: &[Past], allowed: f64) -> Result<[f64; 2], InputError> {
        let far = |bank: f64| self.try_steady_flown(bank, by, past, allowed).and_then(|s| try_ahead(&self.corridor, &s.r, END));
        Ok(nearer_first([far(0.0)?, far(core::f64::consts::FRAC_PI_2)?]))
    }

    fn try_first(&self, m: &T) -> Result<(BankCommand, FlipPoint), InputError> {
        let carries = |sigma: f64| m.try_predict(&self.start, m.try_start(&self.start, sigma)?, 0.0).and_then(|p| self.try_carried(&p));
        let command = try_search_bank(self.side, self.wanted(0.0), &carries)?;
        let flip = m.try_predict(&self.start, m.try_start(&self.start, command.sigma)?, 0.0)?;
        Ok((command, flip))
    }

    pub fn try_reach_of_truth(&self) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.truth.try_predict(&self.start, self.truth.try_start(&self.start, sigma)?, 0.0).and_then(|p| self.try_carried(&p));
        Ok(nearer_first([far(0.0)?, far(self.side * core::f64::consts::FRAC_PI_2)?]))
    }

    /// With the true coefficients and one `bank` [rad] down to Mach 5: the state there,
    /// and where the flights with each of `banks` end from there (Earth-fixed, [m]).
    pub fn try_ends_from_the_change(&self, bank: f64, banks: &[f64]) -> Result<(State3, Vec<Vector3<f64>>), InputError> {
        let m = &self.truth;
        let above = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
        let (t, s, pose) = above.track.iter().find(|(t, _, pose)| !m.angles(*pose, *t).above).ok_or(InputError::OutOfDomain("never below Mach 5"))?;
        let ends = banks.iter().map(|b| m.try_predict(s, m.try_order(*pose, *t, self.side * b)?, *t).map(|p| p.state.r)).collect::<Result<_, _>>()?;
        Ok((*s, ends))
    }

    /// The flight without sensor errors at one bank angle [rad], up to `begin`, and the
    /// landings at 0 and 90 deg of bank from there with the corners of the reserve.
    /// `wait` [s] as in the reserve.
    #[allow(clippy::type_complexity)]
    fn try_corners_from(&self, bank: f64, begin: Begin, wait: f64) -> Result<(Vec<[f64; 2]>, (f64, State3, T::Pose)), InputError> {
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let m = &self.truth;
        let flown = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
        let turning = |(t, _, pose): &&(f64, State3, T::Pose)| r.passed(Point::Change, m, *pose, *t);
        let found = match begin {
            Begin::Mach5 => flown.track.iter().find(|(t, _, pose)| r.passed(Point::Mach5, m, *pose, *t)),
            Begin::Turn => flown.track.iter().take_while(|x| !turning(x)).last(),
            Begin::Belly => flown.track.iter().skip_while(|x| !turning(x)).find(|(t, _, pose)| m.angles(*pose, *t).alpha.acceleration == 0.0),
        };
        let (t, s, pose) = found.ok_or(InputError::OutOfDomain("never at the point of the reserve"))?;
        // what the guidance has learned there: the real place
        let (h, speed) = (ellipsoid_height(&s.r), s.v.norm());
        let real = self.truth_body.shape.place(self.truth_body.place.below, speed / self.truth_air.try_air(h)?.speed_of_sound, m.angles(*pose, *t).alpha.angle);
        let learned = Learned::NONE.with(false, Correction { place: Some(real), ..Correction::NONE });
        let point = if begin == Begin::Mach5 { Point::Mach5 } else { Point::Change };
        let spans = Reserve { wait, ..r.clone() }.try_left(&Self::corners(r, point, learned), self.side, (*t, s, *pose))?.spans;
        Ok((spans, (*t, s.clone(), *pose)))
    }

    /// The landings of the corners right before the turn to the belly, without the wait.
    pub fn try_spans_before_the_turn(&self, bank: f64) -> Result<Vec<[f64; 2]>, InputError> {
        Ok(self.try_corners_from(bank, Begin::Turn, 0.0)?.0)
    }

    /// Ruling 146, section 3 item 1: with the true coefficients at one `bank` [rad] down to
    /// `begin`, and from there at 0 and 90 deg of bank: how far the true ends stay within
    /// the range that the corners have in common [m]; above 0 M does not hold for them. First for the change
    /// of the coefficients as early as it can be, as late, and both (ruling 147; the same
    /// where there is none), then the allowed distance. `wait` [s] as in the reserve.
    pub fn try_common_not_covered(&self, bank: f64, begin: Begin, wait: f64) -> Result<[f64; 4], InputError> {
        let (spans, (t, s, pose)) = self.try_corners_from(bank, begin, wait)?;
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let own = Reserve { wait, ..r.clone() }.try_left(std::slice::from_ref(&self.truth), self.side, (t, &s, pose))?.spans[0];
        let lack = |spans: &[[f64; 2]]| {
            let (near, far) = (spans.iter().map(|x| x[0]).fold(f64::NEG_INFINITY, f64::max), spans.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min));
            (far - own[1]).max(own[0] - near)
        };
        let (_, flip) = self.try_first(&(self.onboard)(Learned::NONE))?;
        Ok([lack(&spans[..4]), lack(&spans[spans.len() - 4..]), lack(&spans), flip.state.v.norm() * GUIDANCE_PERIOD])
    }

    /// Normal and axial acceleration of `body` at `s` [m/s²].
    fn try_load(body: &AnyAngle, air: &dyn EntryAir, s: &State3, above: bool, alpha: f64) -> Result<[f64; 2], InputError> {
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

    fn try_measure(&self, s: &State3, seen: &State3, angles: &Angles, seen_above: bool, error: AttitudeError, load: [f64; 2], bias: [f64; 2], old: Correction) -> Result<Measured, InputError> {
        let real = Self::try_load(&self.truth_body, self.truth_air, s, angles.above, angles.alpha.angle + error.alpha)?;
        let model = Self::try_load(&self.model, self.model_air, seen, seen_above, angles.alpha.angle)?;
        let read = self.sensors.reader.try_read(real, load)?;
        let reading = Reading { load: std::array::from_fn(|i| read.load[i] - bias[i]), ..read };
        let learned = if self.rules.learns_the_place() {
            let ends = Self::try_ends(&self.model, self.model_air, seen, seen_above, angles.alpha.angle)?;
            let own = if seen_above { self.model.place.above } else { self.model.place.below };
            self.filter.try_learn_place(old, own, GUIDANCE_PERIOD, &reading, ends)?
        } else {
            self.filter.try_learn(old, GUIDANCE_PERIOD, &reading, model)?
        };
        Ok(Measured { t: 0.0, real, reading: reading.load, model, full: reading.full, learned: learned.is_some(), correction: learned.unwrap_or(old), sideslip: 0.0, position_error: 0.0, attitude_error: 0.0, alpha_error: error.alpha, bank_error: error.bank })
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
        let first_motion = (self.onboard)(Learned::NONE);
        beyond();
        let (mut first, flip) = self.try_first(&first_motion)?;
        let mut looked_beyond = beyond();
        let mut reach_truth = self.try_reach_of_truth()?;
        let reach_without_reversals = [first.reach, reach_truth];
        let allowed = flip.state.v.norm() * GUIDANCE_PERIOD;
        let plan = Reversals::try_new(self.corridor.crossrange(&flip.state.r), allowed, MOST_RATIO)?;
        let plan = if self.lateral == Lateral::NeverReverse { Reversals { left: 0, ..plan } } else { plan };
        let mut memory = Memory { times: Vec::new(), free: 0.0, unsettled: 0, stayed: 0, clamped: (0.0, 0), side: self.side, plan, bank: None, without_lift: 0, replanned: 0, held: 0, reserve: Default::default(), clocks: Clocks::default(), trim: trim::Log::default() };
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
        let mut ship = self.try_ship(first.sigma)?;
        let begin = knot(0.0, self.start, &self.truth.angles(ship.pose, 0.0));
        let mut navigator = self.navigation.as_ref().map(|n| Navigator::try_new(n, &begin, self.seed)).transpose()?;
        let (mut learned, mut cycles_beyond) = (Learned::NONE, u32::from(looked_beyond));
        let mut drift = self.fixed_drift.unwrap_or_default();
        // on which side of Mach 5 the guidance believes to be
        let mut believed = self.truth.angles(ship.pose, 0.0).above;
        for cycle in 0..LONGEST {
            let t0 = f64::from(cycle) * GUIDANCE_PERIOD;
            let n = draws.cycle();
            let (s, pose, range) = (ship.s, ship.pose, ship.range);
            if watch.asks_range() {
                watch.range_left(t0, self.try_range_left(&s, pose, t0, range, memory.side)?);
            }
            let angles = self.truth.angles(pose, t0);
            let here = knot(t0, s, &angles);
            let sensed = match &navigator {
                Some(nav) => {
                    let (load, bias) = nav.load_errors();
                    Sensed { seen: nav.seen(t0), off: nav.off(&here), attitude_error: nav.attitude_error(), load, bias }
                }
                None => {
                    let [alpha, bank, sideslip] = drift.parts(angles.alpha.angle);
                    Sensed {
                        seen: State3 { r: s.r + n.position * x.position, v: s.v + n.speed * x.speed },
                        off: Off { error: AttitudeError { alpha, bank: bank.to_radians() }, sideslip: sideslip.to_radians() },
                        attitude_error: Vector3::from(drift.0).norm(),
                        load: std::array::from_fn(|i| draws.load_bias[i] * x.load_bias + n.load[i] * x.load_noise), bias: [0.0; 2],
                    }
                }
            };
            let (seen, error) = (sensed.seen, sensed.off.error);
            let onboard = |c: Learned| (self.onboard)(self.learning.used(c));
            let seen_pose = onboard(learned).try_seen(&seen, pose, believed)?;
            let above = onboard(learned).angles(seen_pose, t0).above;
            believed = above;
            let measured = self.try_measure(&s, &seen, &angles, above, error, sensed.load, sensed.bias, learned.of(above))?;
            learned = match self.rules {
                Rules::Batch1 => Learned { above: measured.correction, below: measured.correction },
                _ => learned.with(above, measured.correction),
            };
            watch.measured(&Measured { t: t0, sideslip: sensed.off.sideslip.to_degrees(), position_error: (seen.r - s.r).norm(), attitude_error: sensed.attitude_error, ..measured });
            beyond();
            let motion = onboard(learned);
            if measured.learned && above {
                memory.clocks.above.get_or_insert(t0);
            }
            let (order, ordered, next) = match self.planning {
                Planning::Apart => self.try_command(&motion, &seen, seen_pose, t0, range, memory)?,
                Planning::Together(rounds) => self.try_command_together(&motion, &seen, seen_pose, t0, range, memory, rounds, self.learning.used(learned))?,
            };
            memory = next;
            let one = Given { order, ordered, error, speed: s.v.norm() };
            cycles_beyond += u32::from(beyond());
            given.push(one);
            let mut knots = vec![here];
            if let Some((state, t)) = self.try_cycle(&mut ship, t0, &one, self.steps, &mut knots, watch)? {
                return Ok(Arrival { state, t, range: ship.range, first_sigma: first.sigma, allowed, reach: first.reach, reach_truth, reach_without_reversals, first_rounds, beyond: cycles_beyond, unsettled: memory.unsettled, stayed: memory.stayed, clamped: memory.clamped, planned: plan.left, reversals: ship.reversals, without_lift: memory.without_lift, replanned: memory.replanned, held: memory.held, reserve: memory.reserve[0].clone(), reserve_for_the_change: memory.reserve[1].clone(), reserve_before_learning: memory.reserve[2].clone(), trim: memory.trim, draws: draws.clone() });
            }
            if let Some(nav) = &mut navigator {
                nav.try_advance(&knots, &sensed.off)?;
            }
            if self.fixed_drift.is_none() {
                drift = Drift(std::array::from_fn(|i| drift.0[i] + draws.gyro_bias[i] * x.gyro_bias * GUIDANCE_PERIOD + n.walk[i] * x.gyro_walk * GUIDANCE_PERIOD.sqrt()));
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }

    fn try_ship(&self, sigma: f64) -> Result<Ship<T::Pose>, InputError> {
        Ok(Ship { s: self.start, pose: self.truth.try_start(&self.start, sigma)?, h: ellipsoid_height(&self.start.r), range: 0.0, reversals: Vec::new() })
    }

    fn try_range_left(&self, s: &State3, pose: T::Pose, t: f64, flown: f64, side: f64) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.truth.try_predict(s, self.truth.try_order(pose, t, sigma)?, t).and_then(|p| Ok(self.try_carried(&p)? - self.wanted(flown)));
        let (upright, sideways) = (far(0.0)?, far(side * core::f64::consts::FRAC_PI_2)?);
        Ok([upright.min(sideways), upright.max(sideways)])
    }

    /// One cycle of the real Ship from `t0`. At the height of the flip it stops:
    /// the state and the time there.
    /// The end of every step goes to `knots`.
    fn try_cycle(&self, ship: &mut Ship<T::Pose>, t0: f64, given: &Given<T::Pose>, steps: u32, knots: &mut Vec<Knot>, watch: &mut dyn Watch) -> Result<Option<(State3, f64)>, InputError> {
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
                ship.reversals.push(t0 + order.turn.unwrap_or(0.0));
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
            knots.push(knot(piece.end, n, &angles));
            watch.seen(&Seen { t: piece.end, state: n, angles, error });
            (ship.s, ship.pose, ship.h) = (n, then, h_next);
            ship.range += part;
            if piece.turn == Place::AtEnd {
                ship.pose = self.truth.try_order(ship.pose, piece.end, -order.before)?;
                watch.ordered(piece.end, -order.before);
                ship.reversals.push(piece.end);
            }
        }
        Ok(None)
    }

    /// The orders of another flight once more, with `steps` steps per cycle and no
    /// guidance: what is different comes from the step alone (ruling 127, section 5
    /// item 2). Flying past the last cycle repeats its orders.
    pub fn try_again(&self, given: &[Given<T::Pose>], first_sigma: f64, steps: u32) -> Result<(State3, f64), InputError> {
        let last = given.last().ok_or(InputError::OutOfDomain("no orders"))?;
        let mut ship = self.try_ship(first_sigma)?;
        for cycle in 0..LONGEST {
            let one = given.get(cycle as usize).unwrap_or(last);
            if let Some(end) = self.try_cycle(&mut ship, f64::from(cycle) * GUIDANCE_PERIOD, one, steps, &mut Vec::new(), &mut ())? {
                return Ok(end);
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }
}
