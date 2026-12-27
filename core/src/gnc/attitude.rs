//! Attitude law of the ascent, engine actuator and sharing of the deflection
//! among the engines (C111; docs/findings/C111_ascent_control_method.md,
//! section 3, frozen by supervisor ruling 99).
//!
//! One axis: I θ'' = M_α θ + M_δ δ, with θ the attitude error (it equals the
//! angle of attack near a gravity turn), M_α the aerodynamic moment per
//! radian (positive: it turns the vehicle further away) and M_δ > 0 the moment
//! per radian of engine deflection δ. A positive δ raises θ.
//! Law: δ = −(k_p θ + k_d θ'). No integral term: a steady disturbance leaves a
//! steady error, which is reported and not hidden.
//!
//! Left out: engine inertia (`mission::engine_swing`), bending, slosh, hinge moment of the engines
//! under load, any other delay than the one the caller adds.

use crate::check::{finite, finite_all, finite_result, positive, InputError};
use nalgebra::Vector2;

/// One axis at one moment of the flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// Moment of inertia about the centre of mass [kg m²].
    pub inertia: f64,
    /// M_α = N_α X_cp [N m/rad]; positive when the air turns it away.
    pub aero_moment: f64,
    /// M_δ: thrust of the gimballed engines times their arm [N m/rad].
    pub control_moment: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gains {
    /// k_p [rad/rad].
    pub proportional: f64,
    /// k_d [rad/(rad/s)].
    pub derivative: f64,
}

/// Gains that give the closed loop the frequency `omega` [rad/s] and the
/// damping `zeta` (NTRS 20220000587, eqs. 7 and 8).
pub fn try_gains(p: &Plant, omega: f64, zeta: f64) -> Result<Gains, InputError> {
    positive("inertia", p.inertia)?;
    finite("aerodynamic moment", p.aero_moment)?;
    positive("control moment", p.control_moment)?;
    positive("control frequency", omega)?;
    positive("control damping", zeta)?;
    let gains = Gains {
        proportional: (p.inertia * omega * omega + p.aero_moment) / p.control_moment,
        derivative: 2.0 * zeta * omega * p.inertia / p.control_moment,
    };
    finite_result("gains", [&gains.proportional, &gains.derivative])?;
    Ok(gains)
}

impl Gains {
    /// Engine deflection [rad] for the attitude error [rad] and rate [rad/s].
    pub fn command(&self, error: f64, rate: f64) -> f64 {
        -(self.proportional * error + self.derivative * rate)
    }

    /// Low-frequency (aerodynamic) gain margin as a factor (eq. 9, not in
    /// decibels); none where the air does not turn the vehicle away.
    pub fn low_frequency_margin(&self, p: &Plant) -> Option<f64> {
        (p.aero_moment > 0.0).then(|| p.control_moment * self.proportional / p.aero_moment)
    }
}

/// Second-order actuator with a limit on its rate and on its angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Actuator {
    /// Undamped frequency [rad/s].
    pub frequency: f64,
    pub damping: f64,
    /// [rad/s]
    pub rate_limit: f64,
    /// [rad]
    pub angle_limit: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActuatorState {
    /// [rad]
    pub angle: f64,
    /// [rad/s]
    pub rate: f64,
}

impl Actuator {
    fn check(&self) -> Result<(), InputError> {
        positive("actuator frequency", self.frequency)?;
        positive("actuator damping", self.damping)?;
        positive("actuator rate limit", self.rate_limit)?;
        positive("actuator angle limit", self.angle_limit)
    }

    /// State after `dt` [s] towards `command` [rad], one Runge–Kutta step. The
    /// limits hold at the end of the step: the rate is cut, the angle moves by
    /// no more than the rate limit allows, and at the stop the rate is zero.
    pub fn try_step(&self, s: &ActuatorState, command: f64, dt: f64) -> Result<ActuatorState, InputError> {
        self.check()?;
        finite("actuator command", command)?;
        positive("dt", dt)?;
        finite_all("actuator state", [&s.angle, &s.rate])?;
        if s.angle.abs() > self.angle_limit {
            return Err(InputError::OutOfDomain("actuator angle"));
        }
        let target = command.clamp(-self.angle_limit, self.angle_limit);
        let next = self.unlimited(s, target, dt);
        finite_result("actuator state", [&next.angle, &next.rate])?;
        let farthest = self.rate_limit * dt;
        let angle = s.angle + (next.angle - s.angle).clamp(-farthest, farthest);
        if angle.abs() >= self.angle_limit {
            return Ok(ActuatorState { angle: angle.clamp(-self.angle_limit, self.angle_limit), rate: 0.0 });
        }
        Ok(ActuatorState { angle, rate: next.rate.clamp(-self.rate_limit, self.rate_limit) })
    }

    /// Angular acceleration [rad/s²] at the part `share` (0 to 1) of the step
    /// that took `dt` [s] from `from` to `to`: the equation of `try_step`, held
    /// where the rate would pass its limit within the step. A step that ends at
    /// the stop loses its rate evenly over it. Over a step this adds up to the
    /// change of the rate, so the engines keep their momentum.
    pub fn acceleration(&self, from: &ActuatorState, to: &ActuatorState, share: f64, command: f64, dt: f64) -> f64 {
        if to.angle.abs() >= self.angle_limit {
            return -from.rate / dt;
        }
        let target = command.clamp(-self.angle_limit, self.angle_limit);
        // the cubic through both ends with their rates
        let (moved, x) = (to.angle - from.angle, share);
        let bend = [3.0 * moved - (2.0 * from.rate + to.rate) * dt, (from.rate + to.rate) * dt - 2.0 * moved];
        let now = ActuatorState { angle: from.angle + x * (from.rate * dt + x * (bend[0] + x * bend[1])), rate: from.rate + x * (2.0 * bend[0] + 3.0 * x * bend[1]) / dt };
        self.pull(&now, target).clamp((-self.rate_limit - from.rate) / dt, (self.rate_limit - from.rate) / dt)
    }

    fn pull(&self, a: &ActuatorState, target: f64) -> f64 {
        self.frequency * (self.frequency * (target - a.angle) - 2.0 * self.damping * a.rate)
    }

    fn unlimited(&self, s: &ActuatorState, target: f64, dt: f64) -> ActuatorState {
        let change = |a: ActuatorState| ActuatorState {
            angle: a.rate,
            rate: self.pull(&a, target),
        };
        let moved = |k: ActuatorState, h: f64| ActuatorState { angle: s.angle + h * k.angle, rate: s.rate + h * k.rate };
        let k1 = change(*s);
        let k2 = change(moved(k1, 0.5 * dt));
        let k3 = change(moved(k2, 0.5 * dt));
        let k4 = change(moved(k3, dt));
        let mean = |f: fn(&ActuatorState) -> f64| (f(&k1) + 2.0 * (f(&k2) + f(&k3)) + f(&k4)) / 6.0;
        moved(ActuatorState { angle: mean(|k| k.angle), rate: mean(|k| k.rate) }, dt)
    }
}

/// What the gimballed engines are asked to do together: the same deflection
/// in pitch and yaw, and one along the circle they stand on for roll [rad].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deflection {
    pub pitch: f64,
    pub yaw: f64,
    pub roll: f64,
}

impl Deflection {
    /// (pitch, yaw) deflection of the engine that stands at `azimuth` [rad].
    pub fn of_engine(&self, azimuth: f64) -> Vector2<f64> {
        let along = Vector2::new(-crate::math::sin(azimuth), crate::math::cos(azimuth));
        Vector2::new(self.pitch, self.yaw) + along * self.roll
    }
}

/// Deflections that no engine can exceed `limit` [rad] with, wherever it
/// stands: pitch and yaw are served first, shortened together if they are too
/// large, and roll gets what is left.
pub fn try_allocate(pitch: f64, yaw: f64, roll: f64, limit: f64) -> Result<Deflection, InputError> {
    finite_all("deflection", [&pitch, &yaw, &roll])?;
    positive("deflection limit", limit)?;
    let asked = (pitch * pitch + yaw * yaw).sqrt();
    finite_result("deflection", [&asked])?;
    let share = if asked > limit { limit / asked } else { 1.0 };
    let left = (limit - asked).max(0.0);
    Ok(Deflection { pitch: pitch * share, yaw: yaw * share, roll: roll.clamp(-left, left) })
}
