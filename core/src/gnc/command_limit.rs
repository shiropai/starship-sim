//! C111 (ruling 148, section 3): the direction the flight computer is told to point
//! in turns no faster, and its turning changes no faster, than two limits. The turning
//! is one rotation vector across the axis, so both limits are on its whole size; roll
//! has no angle that is commanded.

use crate::check::{finite_all, positive, InputError};
use nalgebra::{Unit, Vector3};

/// Largest turning rate [rad/s] and largest change of it [rad/s²].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandLimits {
    pub rate: f64,
    pub acceleration: f64,
}

/// The direction that is told (unit), how it turns [rad/s], across it, and the direction
/// that was wanted in the last step with the length of that step [s].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub axis: Vector3<f64>,
    pub rate: Vector3<f64>,
    wanted: Vector3<f64>,
    step: f64,
}

impl Told {
    /// At rest in the direction `axis` (unit).
    pub fn try_at_rest(axis: &Vector3<f64>, step: f64) -> Result<Self, InputError> {
        try_unit(axis)?;
        positive("step", step)?;
        Ok(Self { axis: *axis, rate: Vector3::zeros(), wanted: *axis, step })
    }
}

/// The unit vector `axis` turned for `dt` [s] at `rate` [rad/s], which lies across it.
pub(crate) fn turned(axis: &Vector3<f64>, rate: &Vector3<f64>, dt: f64) -> Vector3<f64> {
    let angle = rate.norm() * dt;
    Unit::try_new(*rate, 0.0).map_or(*axis, |u| (axis * crate::math::cos(angle) + u.cross(axis) * crate::math::sin(angle)).normalize())
}

fn try_unit(v: &Vector3<f64>) -> Result<(), InputError> {
    finite_all("direction", v.iter())?;
    if (v.norm() - 1.0).abs() <= f64::EPSILON.sqrt() { Ok(()) } else { Err(InputError::OutOfDomain("direction: not a unit vector")) }
}

/// Rotation vector [rad] that takes the unit vector `a` to `b` the short way round;
/// when `b` is straight behind, about any axis across `a`.
fn turn(a: &Vector3<f64>, b: &Vector3<f64>) -> Vector3<f64> {
    let across = a.cross(b);
    let angle = crate::math::atan2(across.norm(), a.dot(b));
    let about = Unit::try_new(across, 0.0).or_else(|| (a.dot(b) < 0.0).then(|| Unit::new_normalize(a.cross(&Vector3::ith(a.iamin(), 1.0)))));
    about.map_or(Vector3::zeros(), |u| u.into_inner() * angle)
}

impl CommandLimits {
    pub(crate) fn check(&self) -> Result<(), InputError> {
        positive("command rate limit", self.rate)?;
        positive("command acceleration limit", self.acceleration)
    }

    /// What is told `dt` [s] later when `wanted` (unit) is wanted: it turns as the wanted
    /// direction does, and towards it as fast as it can still stop there. A wanted
    /// direction that moved by more than the rate limit allows has jumped: its own
    /// turning is then taken as zero.
    pub fn try_next(&self, told: &Told, wanted: &Vector3<f64>, dt: f64) -> Result<Told, InputError> {
        self.check()?;
        positive("dt", dt)?;
        try_unit(wanted)?;
        let moved = turn(&told.wanted, wanted) / told.step;
        let own = if moved.norm() <= self.rate { moved } else { Vector3::zeros() };
        // what is left besides what the wanted direction itself moves in this step
        let left = turn(&told.axis, wanted) - own * dt;
        let towards = Unit::try_new(left, 0.0).map_or(Vector3::zeros(), |u| u.into_inner() * self.closing(left.norm(), dt));
        let goal = own + towards;
        let goal = (goal - told.axis * told.axis.dot(&goal)).cap_magnitude(self.rate);
        let rate = told.rate + (goal - told.rate).cap_magnitude(self.acceleration * dt);
        let axis = turned(&told.axis, &rate, dt);
        // across the new axis again: rounding only
        Ok(Told { axis, rate: rate - axis * axis.dot(&rate), wanted: *wanted, step: dt })
    }

    /// Fastest rate [rad/s] from which steps of `dt` with the largest change stop
    /// within `angle` [rad]: v²/(2a) + v dt/2 = angle; no more than gets there in a step.
    fn closing(&self, angle: f64, dt: f64) -> f64 {
        let half = 0.5 * self.acceleration * dt;
        ((half * half + 2.0 * self.acceleration * angle).sqrt() - half).min(angle / dt)
    }
}
