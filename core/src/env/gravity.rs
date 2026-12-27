//! Gravity: point mass + J2 (spec §3.3). Earth's spin axis is ECI +Z; J2 is
//! axisymmetric so Earth rotation does not enter the acceleration.

use super::earth::{egm2008_j2, EGM2008_A, EGM2008_GM};
use crate::check::{finite_result, nonzero, InputError};
use nalgebra::Vector3;

/// Point-mass gravitational acceleration [m/s²].
pub(crate) fn point_mass(r: &Vector3<f64>) -> Vector3<f64> {
    let rn = r.norm();
    -EGM2008_GM / (rn * rn * rn) * r
}

/// J2 perturbing acceleration [m/s²].
pub(crate) fn j2_perturbation(r: &Vector3<f64>) -> Vector3<f64> {
    let rn2 = r.norm_squared();
    let rn = rn2.sqrt();
    let z2_r2 = r.z * r.z / rn2;
    let k = -1.5 * egm2008_j2() * EGM2008_GM * EGM2008_A * EGM2008_A / (rn2 * rn2 * rn);
    Vector3::new(
        k * r.x * (1.0 - 5.0 * z2_r2),
        k * r.y * (1.0 - 5.0 * z2_r2),
        k * r.z * (3.0 - 5.0 * z2_r2),
    )
}

/// Total gravity used by the simulator in v1: point mass + J2.
pub(crate) fn accel(r: &Vector3<f64>) -> Vector3<f64> {
    point_mass(r) + j2_perturbation(r)
}

/// Point-mass acceleration [m/s²], checked (C113): `r` finite and not the Earth's centre.
pub fn try_point_mass(r: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
    nonzero("r", r)?;
    let a = point_mass(r);
    finite_result("acceleration", a.iter())?;
    Ok(a)
}

/// J2 acceleration [m/s²], checked (C113): `r` finite and not the Earth's centre.
pub fn try_j2_perturbation(r: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
    nonzero("r", r)?;
    let a = j2_perturbation(r);
    finite_result("acceleration", a.iter())?;
    Ok(a)
}

/// Point mass + J2 [m/s²], checked (C113): `r` finite and not the Earth's centre.
pub fn try_accel(r: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
    nonzero("r", r)?;
    let a = accel(r);
    finite_result("acceleration", a.iter())?;
    Ok(a)
}
