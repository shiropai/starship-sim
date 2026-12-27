//! The Earth, air and wind of a C112 flight as the world of the booster's
//! return (C135 part 1): the same modules as in `ascent`, no new physics.

use super::ascent::Ascent;
use super::booster_return::{Around, World};
use super::return_solve::Site;
use crate::check::InputError;
use crate::env::earth::{ecef_to_eci, eci_to_ecef, enu_to_ecef, geodetic_to_ecef, point_mass, zonal_perturbation, Geodetic, WGS84_OMEGA};
use crate::env::us1976::try_viscosity;
use nalgebra::{Matrix3, Vector2, Vector3};

/// Highest zonal degree of the gravity field, as in `ascent`.
const ZONAL_DEGREE: usize = 4;

/// Air, clock and engines of a flight, and the point to come back to.
pub struct Earth {
    pub ascent: Ascent,
    pub target: Geodetic,
}

impl World for Earth {
    fn try_around(&self, t: f64, r: &Vector3<f64>, v: &Vector3<f64>) -> Result<Around, InputError> {
        let a = self.ascent.air.try_relative(r, v, self.ascent.try_era(t)?, &Vector3::zeros())?;
        let spin = Vector3::new(0.0, 0.0, WGS84_OMEGA);
        Ok(Around {
            height: a.position.h,
            density: a.at.air.density,
            pressure: a.at.pressure,
            speed_of_sound: a.at.speed_of_sound,
            viscosity: try_viscosity(a.at.air.temperature)?,
            air_velocity: a.velocity_eci,
            ground_velocity: v - spin.cross(r),
            gravity: point_mass(r)? + zonal_perturbation(r, ZONAL_DEGREE)?,
            spin,
        })
    }
}

impl Site for Earth {
    fn try_axes(&self, t: f64, r: &Vector3<f64>) -> Result<Matrix3<f64>, InputError> {
        let era = self.ascent.try_era(t)?;
        let position = self.ascent.air.try_relative(r, &Vector3::zeros(), era, &Vector3::zeros())?.position;
        let axes = enu_to_ecef(&position);
        let column = |i: usize| ecef_to_eci(&axes.column(i).into_owned(), era);
        Ok(Matrix3::from_columns(&[column(0)?, column(1)?, column(2)?]))
    }

    fn try_miss(&self, t: f64, r: &Vector3<f64>) -> Result<Vector2<f64>, InputError> {
        let away = eci_to_ecef(r, self.ascent.try_era(t)?)? - geodetic_to_ecef(&self.target)?;
        Ok((enu_to_ecef(&self.target).transpose() * away).xy())
    }
}
