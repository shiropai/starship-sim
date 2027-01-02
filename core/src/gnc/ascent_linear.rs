//! C111 (supervisor ruling 110, section 5 item 3): the stack at one moment of
//! the ascent as a linear system, from the engine command to the attitude, for
//! one plane. Only the polynomials: no gain, no margin (D-116).
//!
//! 【推導】 θ: attitude, δ: deflection of the engines, v: speed across the
//! undisturbed path, all small; V: airspeed; α = θ − v / V. With the signs of
//! `mission::attitude_flight`:
//!   I θ'' = M_α α + C θ' + M_δ δ + J δ''
//!   m v'  = X θ + N_α α + K θ' − T δ − P δ''
//! The terms with δ'' are those of `mission::engine_swing`, C and K those of the
//! damping of the air and of `mission::mass_flow`. Eliminating v, with
//! a = m V s + N_α:
//!   θ/δ = [(J s² + M_δ) a + M_α (P s² + T)]
//!         / [(I s² − C s − M_α) a + M_α (X + N_α + K s)].
//! The actuator without its limits multiplies this by ω²/(s² + 2ζω s + ω²).
//!
//! Delay: a command computed at one cycle acts from the next one on and is then
//! held for one period; holding delays by half a period more (its loss of size,
//! sin(x)/x with x = Ω T/2, is left out: 0.8 % at 3.5 Hz and 50 Hz).
//!
//! Left out: everything the flight leaves out, the change of the coefficients
//! with time, gravity turning with the position, coupling of the planes.

use crate::check::{finite_all, non_negative, positive, InputError};
use crate::gnc::attitude::Actuator;

/// One plane at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AscentPlane {
    /// m [kg], I [kg m²], V [m/s].
    pub mass: f64,
    pub inertia: f64,
    pub airspeed: f64,
    /// X: thrust less axial force of the air [N].
    pub axial: f64,
    /// N_α [N/rad] and M_α about the centre of mass [N m/rad], positive when it
    /// turns the vehicle away.
    pub normal_force: f64,
    pub aero_moment: f64,
    /// C [N m s/rad], positive when it drives the motion, and K [N s/rad].
    pub rate_moment: f64,
    pub rate_force: f64,
    /// T [N/rad] and M_δ [N m/rad] of the engines that swing.
    pub control_force: f64,
    pub control_moment: f64,
    /// P [N s²/rad] and J [N m s²/rad] of all of them together.
    pub swing_force: f64,
    pub swing_moment: f64,
}

/// Turning about the long axis at one moment (ruling 156): I p' = C p + M_δ δ + J δ'',
/// p the roll rate. The air has no moment here: there are no data for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollAxis {
    /// I [kg m²].
    pub inertia: f64,
    /// C [N m s/rad], positive when it drives the motion.
    pub rate_moment: f64,
    /// M_δ [N m/rad] and J [N m s²/rad] of all engines that swing.
    pub control_moment: f64,
    pub swing_moment: f64,
}

impl RollAxis {
    /// From the command, one every `period` [s], to the roll RATE:
    /// p/δ = (J s² + M_δ) / (I s − C), with the actuator and the delay.
    pub fn try_command_to_rate(&self, actuator: &Actuator, period: f64) -> Result<CommandToAttitude, InputError> {
        positive("roll inertia", self.inertia)?;
        positive("roll control moment", self.control_moment)?;
        non_negative("roll swing moment", self.swing_moment)?;
        finite_all("roll rate moment", [&self.rate_moment])?;
        try_with_actuator(&[self.swing_moment, 0.0, self.control_moment], &[self.inertia, -self.rate_moment], actuator, period)
    }
}

/// numerator / denominator · e^(−s · delay); coefficients in falling powers of s,
/// the first one not zero.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandToAttitude {
    pub numerator: Vec<f64>,
    pub denominator: Vec<f64>,
    /// [s]
    pub delay: f64,
}

fn product(a: &[f64], b: &[f64]) -> Vec<f64> {
    (0..a.len() + b.len() - 1).map(|k| (0..a.len()).filter(|i| k >= *i && k - i < b.len()).map(|i| a[i] * b[k - i]).sum()).collect()
}

/// `short` has no more terms than `long`.
fn sum(long: &[f64], short: &[f64]) -> Vec<f64> {
    let missing = long.len() - short.len();
    long.iter().enumerate().map(|(i, x)| if i < missing { *x } else { x + short[i - missing] }).collect()
}

impl AscentPlane {
    fn check(&self) -> Result<(), InputError> {
        positive("mass", self.mass)?;
        positive("inertia", self.inertia)?;
        positive("airspeed", self.airspeed)?;
        positive("control moment", self.control_moment)?;
        non_negative("swing force", self.swing_force)?;
        non_negative("swing moment", self.swing_moment)?;
        finite_all("ascent plane", [&self.axial, &self.normal_force, &self.aero_moment, &self.rate_moment, &self.rate_force, &self.control_force])
    }

    /// From the command of the flight computer, one every `period` [s], to the
    /// attitude.
    pub fn try_command_to_attitude(&self, actuator: &Actuator, period: f64) -> Result<CommandToAttitude, InputError> {
        self.check()?;
        let path = [self.mass * self.airspeed, self.normal_force];
        let turned = product(&[self.swing_moment, 0.0, self.control_moment], &path);
        let pushed = [self.aero_moment * self.swing_force, 0.0, self.aero_moment * self.control_force];
        let body = product(&[self.inertia, -self.rate_moment, -self.aero_moment], &path);
        let drift = [self.aero_moment * self.rate_force, self.aero_moment * (self.axial + self.normal_force)];
        try_with_actuator(&sum(&turned, &pushed), &sum(&body, &drift), actuator, period)
    }

    /// The same with the speed across the path held (α = θ): the attitude alone,
    /// θ/δ = (J s² + M_δ) / (I s² − C s − M_α) (ruling 128, section 2 item 4).
    pub fn try_command_to_attitude_on_a_fixed_path(&self, actuator: &Actuator, period: f64) -> Result<CommandToAttitude, InputError> {
        self.check()?;
        try_with_actuator(&[self.swing_moment, 0.0, self.control_moment], &[self.inertia, -self.rate_moment, -self.aero_moment], actuator, period)
    }
}

/// The actuator and the delay behind the engines' answer `numerator` / `denominator`.
fn try_with_actuator(numerator: &[f64], denominator: &[f64], actuator: &Actuator, period: f64) -> Result<CommandToAttitude, InputError> {
    positive("control period", period)?;
    positive("actuator frequency", actuator.frequency)?;
    positive("actuator damping", actuator.damping)?;
    let square = actuator.frequency * actuator.frequency;
    let numerator: Vec<f64> = numerator.iter().map(|c| c * square).skip_while(|c| *c == 0.0).collect();
    let denominator = product(denominator, &[1.0, 2.0 * actuator.damping * actuator.frequency, square]);
    finite_all("transfer function", numerator.iter().chain(&denominator))?;
    Ok(CommandToAttitude { numerator, denominator, delay: 1.5 * period })
}
