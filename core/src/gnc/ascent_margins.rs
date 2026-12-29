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
//! attitude is held (AAS 22-111, NTRS 20220000587, PDF pages 3 and 4: "drift
//! root"). `try_look` tells that apart from a loop that does not hold the attitude
//! (supervisor ruling 128, section 2).

use crate::check::{finite, finite_all, InputError};
use crate::gnc::ascent_linear::{AscentPlane, CommandToAttitude};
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

fn rigid(m: &Margins, unstable_poles: i64) -> RigidMargins {
    let phase_deg = match (m.phase_lag_margin(), m.phase_lead_margin()) {
        (Margin::Value(lag), Margin::Value(lead)) => Margin::Value(lag.min(lead)),
        (one, Margin::NoCrossing) | (Margin::NoCrossing, one) => one,
    };
    RigidMargins {
        low_frequency_db: decibels(m.lower_gain_margin()),
        high_frequency_db: decibels(m.upper_gain_margin()),
        phase_deg,
        unstable_poles,
    }
}

/// Fastest slow drift that is let pass [1/s]: ln 2 / 55 s, the time to double of
/// the slowest path motion of aircraft, MIL-F-8785C Level 3, as its background
/// report DTIC ADA119421 gives it (page 47) 【類比】. Fixed by ruling 128 before any
/// margin of Starship was known; it must not be raised after that.
pub const FASTEST_DRIFT: f64 = 0.0126;
const HALVINGS: usize = 60;

/// One plane with one pair of gains, judged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judged {
    /// Of the whole plane; for a slow drift without the crossing at frequency 0,
    /// which belongs to the drift alone.
    pub whole: RigidMargins,
    /// Only where the whole plane has a slow drift: the root [1/s] and the margins
    /// of the attitude with the path held.
    pub drift: Option<(f64, RigidMargins)>,
    /// Smallest margin over its requirement, 1 just passes; 0 when the attitude is
    /// not held or the drift is too fast.
    pub score: f64,
}

fn share(m: &RigidMargins, r: &Requirement) -> f64 {
    let one = |m: Margin, need: f64| if let Margin::Value(v) = m { v / need } else { f64::INFINITY };
    one(m.low_frequency_db, r.gain_db).min(one(m.high_frequency_db, r.gain_db)).min(one(m.phase_deg, r.phase_deg))
}

/// The one unstable root when it is real and not above `FASTEST_DRIFT`.
/// f(s) = denominator + numerator (k_p + k_d s) e^(−s·delay) changes its sign
/// between 0 and there; with one root in the right half plane that is the root.
fn try_slow_root(model: &CommandToAttitude, gains: &Gains) -> Result<Option<f64>, InputError> {
    if try_open_loop(model, gains)?.try_nyquist()?.closed_loop_rhp_poles != 1 {
        return Ok(None);
    }
    let at = |p: &[f64], s: f64| p.iter().fold(0.0, |v, c| v * s + c);
    let f = |s: f64| at(&model.denominator, s) + at(&model.numerator, s) * (gains.proportional + gains.derivative * s) * math::exp(-s * model.delay);
    let (mut low, mut high) = (0.0, FASTEST_DRIFT);
    finite_all("drift", [&f(low), &f(high)])?;
    if !(f(low) * f(high) < 0.0) {
        return Ok(None);
    }
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        if f(low) * f(middle) > 0.0 { low = middle } else { high = middle }
    }
    Ok(Some(high))
}

/// Condition 1 or 2 (method, section 5) for one plane: no unstable root and the
/// margins of `r`, or a slow drift by all the items of ruling 128, section 2.
pub fn try_look(plane: &AscentPlane, actuator: &Actuator, period: f64, gains: &Gains, r: &Requirement) -> Result<Judged, InputError> {
    let model = plane.try_command_to_attitude(actuator, period)?;
    let open = try_open_loop(&model, gains)?;
    let (m, unstable) = (open.try_margins(&GridOptions::default())?, open.try_nyquist()?.closed_loop_rhp_poles);
    let whole = rigid(&m, unstable);
    if unstable == 0 {
        return Ok(Judged { whole, drift: None, score: share(&whole, r) });
    }
    let failed = Judged { whole, drift: None, score: 0.0 };
    if !(plane.aero_moment < 0.0) {
        return Ok(failed);
    }
    let Some(root) = try_slow_root(&model, gains)? else { return Ok(failed) };
    let factor = math::pow(10.0, r.gain_db / 20.0);
    for f in [factor, 1.0 / factor] {
        if try_slow_root(&model, &Gains { proportional: gains.proportional * f, derivative: gains.derivative * f })?.is_none() {
            return Ok(failed);
        }
    }
    let held = try_rigid_margins(&plane.try_command_to_attitude_on_a_fixed_path(actuator, period)?, gains)?;
    let phase_crossovers = m.phase_crossovers.iter().filter(|p| p.omega > 0.0).cloned().collect();
    let whole = rigid(&Margins { phase_crossovers, ..m }, unstable);
    let score = if held.unstable_poles == 0 { share(&whole, r).min(share(&held, r)) } else { 0.0 };
    Ok(Judged { whole, drift: Some((root, held)), score })
}
