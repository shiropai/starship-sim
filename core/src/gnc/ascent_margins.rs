//! C111 (method, section 5, conditions 1 and 2): rigid-body margins of the
//! attitude loop at one moment of the ascent, with the tool of D-116.
//!
//! The loop is opened at the engine command: L = (k_p + k_d s) θ/δ with θ/δ of
//! `gnc::ascent_linear` (actuator and delay included). The body is unstable in
//! the air, so the margins say something only when the closed loop is stable,
//! and that is judged by the Nyquist count. RIGID BODY ONLY: no bending, no
//! slosh. It picks no gain.
//!
//! A body that the air turns back drifts sideways with one slow real root while its
//! attitude is held, or just does not (AAS 22-111, NTRS 20220000587, PDF pages 3 and
//! 4: "drift root"). `try_look` tells that apart from a loop that does not hold the
//! attitude (supervisor rulings 128, section 2, 130, section 7, and 131).

use crate::check::{finite, finite_all, InputError};
use crate::gnc::ascent_linear::{AscentPlane, CommandToAttitude, RollAxis};
use crate::gnc::attitude::{Actuator, Gains};
use crate::gnc::margins::{GridOptions, LoopTf, Margin, Margins};
use crate::math;

/// Least gain margin [dB], on both sides, and phase margin [deg].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Requirement {
    pub gain_db: f64,
    pub phase_deg: f64,
}

/// NASA NESC Technical Bulletin 22-05, rigid body: undispersed and dispersed.
pub const UNDISPERSED: Requirement = Requirement { gain_db: 6.0, phase_deg: 30.0 };
pub const DISPERSED: Requirement = Requirement { gain_db: 3.0, phase_deg: 20.0 };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidMargins {
    /// How far the gain can fall (the air) and rise (actuator, delay) [dB], both
    /// positive; `NoCrossing`: no limit on that side.
    pub low_frequency_db: Margin,
    pub high_frequency_db: Margin,
    /// Phase that can be added or taken away, the smaller one [deg].
    pub phase_deg: Margin,
    /// Closed-loop poles in the right half plane: 0 or the margins mean nothing.
    pub unstable_poles: i64,
}

fn decibels(m: Margin) -> Margin {
    match m {
        Margin::Value(factor) => Margin::Value((20.0 * math::log10(factor)).abs()),
        Margin::NoCrossing => Margin::NoCrossing,
    }
}

fn at_least(m: Margin, limit: f64) -> bool {
    match m {
        Margin::Value(v) => v >= limit,
        Margin::NoCrossing => true,
    }
}

impl RigidMargins {
    pub fn meets(&self, r: &Requirement) -> bool {
        self.unstable_poles == 0 && at_least(self.low_frequency_db, r.gain_db) && at_least(self.high_frequency_db, r.gain_db) && at_least(self.phase_deg, r.phase_deg)
    }
}

/// The open loop of `model` with these gains.
fn try_open_loop(model: &CommandToAttitude, gains: &Gains) -> Result<LoopTf, InputError> {
    finite_all("gains", [&gains.proportional, &gains.derivative])?;
    if gains.derivative == 0.0 {
        return Err(InputError::OutOfDomain("derivative gain"));
    }
    finite("delay", model.delay)?;
    let plant = LoopTf::try_from_polynomials(&model.numerator, &model.denominator, model.delay)?;
    let zero = nalgebra::Complex::new(-gains.proportional / gains.derivative, 0.0);
    LoopTf::try_new(plant.gain * gains.derivative, plant.zeros.into_iter().chain([zero]).collect(), plant.poles, plant.delay)
}

pub fn try_rigid_margins(model: &CommandToAttitude, gains: &Gains) -> Result<RigidMargins, InputError> {
    let open = try_open_loop(model, gains)?;
    Ok(rigid(&open.try_margins(&GridOptions::default())?, open.try_nyquist()?.closed_loop_rhp_poles))
}

/// Margins of the roll rate fed back with the gain `derivative` [s] (ruling 156): the
/// angle turned is not corrected, so the loop is k_d p/δ.
pub fn try_roll_margins(roll: &RollAxis, actuator: &Actuator, period: f64, derivative: f64) -> Result<RigidMargins, InputError> {
    crate::check::positive("roll gain", derivative)?;
    let model = roll.try_command_to_rate(actuator, period)?;
    let plant = LoopTf::try_from_polynomials(&model.numerator, &model.denominator, model.delay)?;
    let open = LoopTf::try_new(plant.gain * derivative, plant.zeros, plant.poles, plant.delay)?;
    Ok(rigid(&open.try_margins(&GridOptions::default())?, open.try_nyquist()?.closed_loop_rhp_poles))
}

/// Phase that can be added or taken away, the smaller one [deg].
fn phase(m: &Margins) -> Margin {
    match (m.phase_lag_margin(), m.phase_lead_margin()) {
        (Margin::Value(lag), Margin::Value(lead)) => Margin::Value(lag.min(lead)),
        (one, Margin::NoCrossing) | (Margin::NoCrossing, one) => one,
    }
}

fn rigid(m: &Margins, unstable_poles: i64) -> RigidMargins {
    RigidMargins {
        low_frequency_db: decibels(m.lower_gain_margin()),
        high_frequency_db: decibels(m.upper_gain_margin()),
        phase_deg: phase(m),
        unstable_poles,
    }
}

/// Fastest slow drift that is let pass [1/s]: ln 2 / 55 s, the time to double of
/// the slowest path motion of aircraft, MIL-F-8785C Level 3, as its background
/// report DTIC ADA119421 gives it (page 47) 【類比】. Fixed by ruling 128 before any
/// margin of Starship was known; it must not be raised after that.
pub const FASTEST_DRIFT: f64 = 0.0126;
const HALVINGS: usize = 60;

/// Gain crossovers below this [rad/s] belong to the drift where the air turns the body
/// back, and are listed apart. From `FASTEST_DRIFT` 【推導】: with L = −l (1 + s/z) /
/// (1 − s/p) and a drift that stays below it with the gain 3 dB lower, no crossover
/// with less than 20 deg lies above 0.0181 rad/s (6 dB and 30 deg: 0.0171). Ruling
/// 131, section 3, before any margin of Starship was known; not to be changed.
pub const SLOW_CROSSOVER: f64 = 0.0182;

/// The gain crossovers below `SLOW_CROSSOVER`: how many, the smallest phase there and
/// the highest of their frequencies [rad/s], 0 without any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlowCrossovers {
    pub count: usize,
    pub phase_deg: Margin,
    pub highest: f64,
}

/// What the path of a body that the air turns back does (M_α < 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Path {
    /// The slow drift [1/s]; None when the path is just held.
    pub root: Option<f64>,
    /// How far the gain can change until a drift begins or ends [dB]: the crossing
    /// at frequency 0, which belongs to the path alone.
    pub to_drift_db: Margin,
    /// The phase says there how near the drift root is to 0, not how much lag is left.
    pub slow: SlowCrossovers,
    /// Margins of the attitude with the path held.
    pub attitude: RigidMargins,
}

/// One plane with one pair of gains, judged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judged {
    /// Of the whole plane; where the air turns the body back without the crossing at
    /// frequency 0 and the gain crossovers below `SLOW_CROSSOVER`.
    pub whole: RigidMargins,
    /// Only where the air turns the body back and nothing but a slow drift grows.
    pub path: Option<Path>,
    /// Smallest margin over its requirement, 1 just passes; 0 when the attitude is
    /// not held, the drift is too fast or `no_crossover`.
    pub score: f64,
    /// The attitude with the path held has no gain crossover, so there is no delay to
    /// try (ruling 131, section 1): it does not pass, and this says why.
    pub no_crossover: bool,
}

fn share(m: &RigidMargins, r: &Requirement) -> f64 {
    let one = |m: Margin, need: f64| if let Margin::Value(v) = m { v / need } else { f64::INFINITY };
    one(m.low_frequency_db, r.gain_db).min(one(m.high_frequency_db, r.gain_db)).min(one(m.phase_deg, r.phase_deg))
}

/// A root in the right half plane that is no slow drift.
struct TooFast;

/// The roots in the right half plane: none, or one that is real and not above
/// `FASTEST_DRIFT`. f(s) = denominator + numerator (k_p + k_d s) e^(−s·delay)
/// changes its sign between 0 and there; with one such root that is the root. With
/// none it has to be above 0 there, as it is far out.
fn try_slow_root(model: &CommandToAttitude, gains: &Gains) -> Result<Result<Option<f64>, TooFast>, InputError> {
    let at = |p: &[f64], s: f64| p.iter().fold(0.0, |v, c| v * s + c);
    let f = |s: f64| at(&model.denominator, s) + at(&model.numerator, s) * (gains.proportional + gains.derivative * s) * math::exp(-s * model.delay);
    let (mut low, mut high) = (0.0, FASTEST_DRIFT);
    finite_all("drift", [&f(low), &f(high)])?;
    match try_open_loop(model, gains)?.try_nyquist()?.closed_loop_rhp_poles {
        0 if f(high) > 0.0 => return Ok(Ok(None)),
        1 if f(low) * f(high) < 0.0 => {}
        _ => return Ok(Err(TooFast)),
    }
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        if f(low) * f(middle) > 0.0 { low = middle } else { high = middle }
    }
    Ok(Ok(Some(high)))
}

/// Condition 1 or 2 (method, section 5) for one plane. Where the air turns the body
/// away (M_α ≥ 0): no unstable root, and the margins of `r` at every crossing. Where
/// it turns it back (M_α < 0): the items of ruling 128, section 2, as ruling 130,
/// section 7 extends them to no unstable root at all, with the slow gain crossovers
/// listed apart and a longer delay tried instead (ruling 131).
pub fn try_look(plane: &AscentPlane, actuator: &Actuator, period: f64, gains: &Gains, r: &Requirement) -> Result<Judged, InputError> {
    let model = plane.try_command_to_attitude(actuator, period)?;
    let open = try_open_loop(&model, gains)?;
    let (m, unstable) = (open.try_margins(&GridOptions::default())?, open.try_nyquist()?.closed_loop_rhp_poles);
    if !(plane.aero_moment < 0.0) {
        let whole = rigid(&m, unstable);
        return Ok(Judged { whole, path: None, score: if unstable == 0 { share(&whole, r) } else { 0.0 }, no_crossover: false });
    }
    let (at_zero, phase_crossovers): (Vec<_>, Vec<_>) = m.phase_crossovers.iter().cloned().partition(|p| p.omega == 0.0);
    let (slow, gain_crossovers): (Vec<_>, Vec<_>) = m.gain_crossovers.iter().cloned().partition(|c| c.omega < SLOW_CROSSOVER);
    let whole = rigid(&Margins { phase_crossovers, gain_crossovers, ..m.clone() }, unstable);
    let failed = Judged { whole, path: None, score: 0.0, no_crossover: false };

    let alone = try_open_loop(&plane.try_command_to_attitude_on_a_fixed_path(actuator, period)?, gains)?;
    let held = alone.try_margins(&GridOptions::default())?;
    let Some(highest) = held.gain_crossovers.iter().map(|c| c.omega).reduce(f64::max) else {
        return Ok(Judged { no_crossover: true, ..failed });
    };
    let Ok(root) = try_slow_root(&model, gains)? else { return Ok(failed) };
    let factor = math::pow(10.0, r.gain_db / 20.0);
    let times = |f: f64| Gains { proportional: gains.proportional * f, derivative: gains.derivative * f };
    let later = CommandToAttitude { delay: model.delay + r.phase_deg.to_radians() / highest, ..model.clone() };
    for (model, gains) in [(&model, times(factor)), (&model, times(1.0 / factor)), (&later, *gains)] {
        if try_slow_root(model, &gains)?.is_err() {
            return Ok(failed);
        }
    }
    let attitude = rigid(&held, alone.try_nyquist()?.closed_loop_rhp_poles);
    let to_drift_db = decibels(at_zero.first().map_or(Margin::NoCrossing, |p| Margin::Value(p.gain_factor)));
    let slow = SlowCrossovers { count: slow.len(), highest: slow.iter().map(|c| c.omega).fold(0.0, f64::max), phase_deg: phase(&Margins { gain_crossovers: slow, ..m }) };
    let score = if attitude.unstable_poles == 0 { share(&whole, r).min(share(&attitude, r)) } else { 0.0 };
    Ok(Judged { whole, path: Some(Path { root, to_drift_db, slow, attitude }), score, no_crossover: false })
}
