// One guided entry of the closed loop (C136_closed_loop_method.md, sections 2 to
// 4): the guidance sees noisy states and accelerations, learns κ and δ, and
// flies to a point. The lateral logic is the second version of part 1.
#![allow(dead_code)]

use super::entry_c50::GUIDANCE_PERIOD;
use super::entry_given_flight::{pieces, Lateral, Order, Turn as Place, MOST_RATIO};
use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use starship_core::gnc::entry3d::{ellipsoid_height, track_length, FlipPoint, State3};
use starship_core::gnc::entry_any_angle::AnyAngle;
use starship_core::gnc::entry_estimate::{Correction, Filter, Reader};
use starship_core::gnc::entry_free::{Angles, AttitudeError, Motion};
use starship_core::gnc::entry_range::{try_search_bank, BankCommand, Corridor, EntryAir, Reversals};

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
    fn used(self, c: Correction) -> Correction {
        match self {
            Self::On => c,
            Self::Off => Correction::NONE,
            Self::Backwards => Correction { normal: 1.0 / c.normal, axial: -c.axial },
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
        let (s, c) = alpha.to_radians().sin_cos();
        [pitch, roll * c + yaw * s, yaw * c - roll * s]
    }
}

pub struct Mission<'a, T: Motion, G: Fn(Correction) -> T> {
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
}

pub trait Watch {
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
    pub allowed: f64,
    /// How far the first prediction carries at bank 0 and 90 deg, nearer first
    /// [m]: guidance and truth.
    pub reach: [f64; 2],
    pub reach_truth: [f64; 2],
    pub planned: u32,
    pub reversals: Vec<f64>,
    pub without_lift: u32,
    pub replanned: u32,
    pub held: u32,
    pub draws: Draws,
}

#[derive(Clone, Copy)]
struct Memory {
    side: f64,
    plan: Reversals,
    bank: Option<f64>,
    without_lift: u32,
    replanned: u32,
    held: u32,
}

impl<T: Motion, G: Fn(Correction) -> T> Mission<'_, T, G> {
    fn carried(&self, p: &FlipPoint) -> f64 {
        match self.goal {
            Goal::Track(_) => p.range,
            Goal::Point(_) => self.corridor.along(&p.state.r),
        }
    }

    /// What `carried` has to become after `flown` [m] of track.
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
        let carries = |sigma: f64| m.try_predict(s, m.try_order(pose, t, sigma)?, t).map(|p| self.carried(&p));
        let command = try_search_bank(memory.side, self.wanted(flown), &carries)?;
        let flat = command.reach[1] - command.reach[0] < memory.plan.allowed;
        let kept_bank = memory.bank.filter(|_| flat);
        let bank = kept_bank.unwrap_or(command.sigma.abs());
        let memory = Memory { bank: Some(bank), without_lift: memory.without_lift + u32::from(flat), held: memory.held + u32::from(kept_bank.is_some()), ..memory };
        let sigma = memory.side * bank;
        let pose = m.try_plan_angle(s, m.try_order(pose, t, sigma)?, t, GUIDANCE_PERIOD)?;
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

    /// Before the first cycle the Ship may take any bank: it had time to.
    fn try_first(&self, m: &T) -> Result<(BankCommand, FlipPoint), InputError> {
        let carries = |sigma: f64| m.try_predict(&self.start, m.try_start(&self.start, sigma)?, 0.0).map(|p| self.carried(&p));
        let command = try_search_bank(self.side, self.wanted(0.0), &carries)?;
        let flip = m.try_predict(&self.start, m.try_start(&self.start, command.sigma)?, 0.0)?;
        Ok((command, flip))
    }

    fn try_reach_of_truth(&self) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.truth.try_predict(&self.start, self.truth.try_start(&self.start, sigma)?, 0.0).map(|p| self.carried(&p));
        let (upright, sideways) = (far(0.0)?, far(self.side * core::f64::consts::FRAC_PI_2)?);
        Ok([upright.min(sideways), upright.max(sideways)])
    }

    /// Normal and axial acceleration of `body` at `s` [m/s²].
    fn try_load(body: &AnyAngle, air: &dyn EntryAir, s: &State3, above: bool, alpha: f64) -> Result<[f64; 2], InputError> {
        let (h, speed) = (ellipsoid_height(&s.r), s.v.norm());
        let at = air.try_air(h)?;
        let scale = 0.5 * at.density * speed * speed * body.area(above) / body.mass;
        Ok(body.try_coefficients(above, alpha, h, speed, &at, air)?.map(|c| c * scale))
    }

    fn try_measure(&self, s: &State3, seen: &State3, angles: &Angles, seen_above: bool, error: AttitudeError, load: [f64; 2], old: Correction) -> Result<Measured, InputError> {
        let real = Self::try_load(&self.truth_body, self.truth_air, s, angles.above, angles.alpha.angle + error.alpha)?;
        let model = Self::try_load(&self.model, self.model_air, seen, seen_above, angles.alpha.angle)?;
        let reading = self.sensors.reader.try_read(real, load)?;
        let learned = self.filter.try_learn(old, GUIDANCE_PERIOD, &reading, model)?;
        Ok(Measured { t: 0.0, real, reading: reading.load, model, full: reading.full, learned: learned.is_some(), correction: learned.unwrap_or(old), sideslip: 0.0, alpha_error: error.alpha, bank_error: error.bank })
    }

    pub fn try_fly(&self, watch: &mut dyn Watch) -> Result<Arrival, InputError> {
        let x = &self.sensors;
        let mut draws = Draws::new(self.seed, false);
        self.try_fly_with(watch, &mut draws, x)
    }

    pub fn try_fly_with(&self, watch: &mut dyn Watch, draws: &mut Draws, x: &Sensors) -> Result<Arrival, InputError> {
        let first_motion = (self.onboard)(Correction::NONE);
        let (first, flip) = self.try_first(&first_motion)?;
        let reach_truth = self.try_reach_of_truth()?;
        let allowed = flip.state.v.norm() * GUIDANCE_PERIOD;
        let plan = Reversals::try_new(self.corridor.crossrange(&flip.state.r), allowed, MOST_RATIO)?;
        let plan = if self.lateral == Lateral::NeverReverse { Reversals { left: 0, ..plan } } else { plan };
        let mut memory = Memory { side: self.side, plan, bank: None, without_lift: 0, replanned: 0, held: 0 };
        let (mut s, mut pose, mut h) = (self.start, self.truth.try_start(&self.start, first.sigma)?, ellipsoid_height(&self.start.r));
        let (mut range, mut reversals, mut correction) = (0.0, Vec::new(), Correction::NONE);
        let mut drift = self.fixed_drift.unwrap_or_default();
        for cycle in 0..LONGEST {
            let t0 = f64::from(cycle) * GUIDANCE_PERIOD;
            let n = draws.cycle();
            let seen = State3 { r: s.r + n.position * x.position, v: s.v + n.speed * x.speed };
            let angles = self.truth.angles(pose, t0);
            let onboard = |c: Correction| (self.onboard)(self.learning.used(c));
            let seen_pose = onboard(correction).try_seen(&seen, pose)?;
            let [alpha, bank, sideslip] = drift.parts(angles.alpha.angle);
            let error = AttitudeError { alpha, bank: bank.to_radians() };
            let load = std::array::from_fn(|i| draws.load_bias[i] * x.load_bias + n.load[i] * x.load_noise);
            let measured = self.try_measure(&s, &seen, &angles, onboard(correction).angles(seen_pose, t0).above, error, load, correction)?;
            correction = measured.correction;
            watch.measured(&Measured { t: t0, sideslip, ..measured });
            let motion = onboard(correction);
            let (order, ordered, next) = self.try_command(&motion, &seen, seen_pose, t0, range, memory)?;
            memory = next;
            // the orders go to the real Ship; on which side of Mach 5 it is, is its own
            pose = self.truth.take(pose, ordered);
            watch.ordered(t0, order.before);
            let mut flying = order.before;
            for piece in pieces(self.steps, t0, order) {
                let from = piece.end - piece.length;
                if piece.sigma != flying || (piece.turn == Place::AtStart && order.before == 0.0) {
                    pose = self.truth.try_order(pose, from, piece.sigma)?;
                    watch.ordered(from, piece.sigma);
                    flying = piece.sigma;
                }
                if piece.turn == Place::AtStart {
                    reversals.push(t0 + order.turn.unwrap_or(0.0));
                }
                let (n, then) = self.truth.try_step(&s, pose, from, piece.length, error)?;
                let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
                if h_next <= self.h_flip {
                    let f = ((h - self.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                    let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                    let t = piece.end - (1.0 - f) * piece.length;
                    watch.seen(&Seen { t, state, angles: self.truth.angles(pose, t), error });
                    return Ok(Arrival { state, t, range: range + f * part, allowed, reach: first.reach, reach_truth, planned: plan.left, reversals, without_lift: memory.without_lift, replanned: memory.replanned, held: memory.held, draws: draws.clone() });
                }
                watch.seen(&Seen { t: piece.end, state: n, angles: self.truth.angles(then, piece.end), error });
                (s, pose, h) = (n, then, h_next);
                range += part;
                if piece.turn == Place::AtEnd {
                    pose = self.truth.try_order(pose, piece.end, -order.before)?;
                    watch.ordered(piece.end, -order.before);
                    reversals.push(piece.end);
                }
            }
            if self.fixed_drift.is_none() {
                drift = Drift(std::array::from_fn(|i| drift.0[i] + draws.gyro_bias[i] * x.gyro_bias * GUIDANCE_PERIOD + n.walk[i] * x.gyro_walk * GUIDANCE_PERIOD.sqrt()));
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }
}
