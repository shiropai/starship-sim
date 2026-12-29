//! C111 (method, section 5, conditions 1 and 2): rigid-body margins of the
//! attitude loop at one moment of the ascent, with the tool of D-116.
//!
//! The loop is opened at the engine command: L = (k_p + k_d s) θ/δ with θ/δ of
//! `gnc::ascent_linear` (actuator and delay included). The body is unstable in
//! the air, so the margins say something only when the closed loop is stable,
//! and that is judged by the Nyquist count. RIGID BODY ONLY: no bending, no
//! slosh. It picks no gain.

use crate::check::{finite, finite_all, InputError};
use crate::gnc::ascent_linear::CommandToAttitude;
use crate::gnc::attitude::Gains;
use crate::gnc::margins::{GridOptions, LoopTf, Margin};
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
    let m = open.try_margins(&GridOptions::default())?;
    let phase_deg = match (m.phase_lag_margin(), m.phase_lead_margin()) {
        (Margin::Value(lag), Margin::Value(lead)) => Margin::Value(lag.min(lead)),
        (one, Margin::NoCrossing) | (Margin::NoCrossing, one) => one,
    };
    Ok(RigidMargins {
        low_frequency_db: decibels(m.lower_gain_margin()),
        high_frequency_db: decibels(m.upper_gain_margin()),
        phase_deg,
        unstable_poles: open.try_nyquist()?.closed_loop_rhp_poles,
    })
}
