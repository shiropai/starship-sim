//! Everything worth plotting at one instant of a flight, worked out the same
//! way for the booster stage (`booster`) and the Ship (`ship`).

use crate::check::InputError;
use crate::env::earth::{ecef_to_eci, enu_to_ecef, WGS84_OMEGA};
use crate::mission::ascent::Ascent;
use nalgebra::Vector3;

/// Slope of the normal force coefficient of a slender body, C_Nα = 2 per
/// radian (Munk's slender-body theory), only to report the size of the normal
/// force that is left out (ruling 28 section 4).
const SLENDER_BODY_C_N_ALPHA: f64 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t: f64,
    pub height: f64,
    pub ground_speed: f64,
    /// Flight-path angle of the Earth-relative velocity and commanded angle [rad].
    pub flight_path: f64,
    pub pitch: f64,
    /// Angle between the long axis and the airspeed [rad].
    pub alpha: f64,
    pub mach: f64,
    pub dynamic_pressure: f64,
    pub throttle: f64,
    pub engines: u32,
    pub thrust: f64,
    /// (F − A)/m [m/s²].
    pub acceleration: f64,
    /// Normal force left out, slender-body estimate, over the thrust.
    pub normal_over_thrust: f64,
    pub mass: f64,
}

/// Position, velocity (ECI) and mass at mission time `t`.
pub struct Moment<'a> {
    pub t: f64,
    pub r: &'a Vector3<f64>,
    pub v: &'a Vector3<f64>,
    pub m: f64,
}

/// What the engines and the air do at that moment. `axis` is the long axis
/// (ECI), `pitch` its angle above the horizontal, `axial` the air's force [N].
pub struct Push {
    pub axis: Vector3<f64>,
    pub pitch: f64,
    pub throttle: f64,
    pub engines: u32,
    pub thrust: f64,
    pub axial: f64,
}

/// The local vertical at `moment` (geodetic, ECI).
pub(crate) fn try_up(ascent: &Ascent, moment: &Moment) -> Result<Vector3<f64>, InputError> {
    let era = ascent.try_era(moment.t)?;
    let air = ascent.air.try_relative(moment.r, moment.v, era, &Vector3::zeros())?;
    ecef_to_eci(&(enu_to_ecef(&air.position) * Vector3::z()), era)
}

pub fn try_sample(ascent: &Ascent, moment: &Moment, push: &Push) -> Result<Sample, InputError> {
    let up = try_up(ascent, moment)?;
    let air = ascent.air.try_relative(moment.r, moment.v, ascent.try_era(moment.t)?, &Vector3::zeros())?;
    let ground_velocity = moment.v - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(moment.r);
    let climb = ground_velocity.dot(&up);
    let alpha = crate::math::atan2(push.axis.cross(&air.velocity_eci).norm(), push.axis.dot(&air.velocity_eci));
    let normal = air.dynamic_pressure() * ascent.stage.reference_area * SLENDER_BODY_C_N_ALPHA * alpha;
    Ok(Sample {
        t: moment.t,
        height: air.at.height,
        ground_speed: ground_velocity.norm(),
        flight_path: crate::math::atan2(climb, (ground_velocity - climb * up).norm()),
        pitch: push.pitch,
        alpha,
        mach: air.velocity_eci.norm() / air.at.speed_of_sound,
        dynamic_pressure: air.dynamic_pressure(),
        throttle: if push.engines == 0 { 0.0 } else { push.throttle },
        engines: push.engines,
        thrust: push.thrust,
        acceleration: (push.thrust - push.axial) / moment.m,
        normal_over_thrust: if push.thrust > 0.0 { normal / push.thrust } else { 0.0 },
        mass: moment.m,
    })
}
