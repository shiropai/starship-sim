//! Gravity: point mass + J2 (spec §3.3). Earth's spin axis is ECI +Z; J2 is
//! axisymmetric so Earth rotation does not enter the acceleration.

use super::earth::{egm2008_j2, EGM2008_A, EGM2008_GM};
use nalgebra::Vector3;

/// Point-mass gravitational acceleration [m/s²].
pub fn point_mass(r: &Vector3<f64>) -> Vector3<f64> {
    let rn = r.norm();
    -EGM2008_GM / (rn * rn * rn) * r
}

/// J2 perturbing acceleration [m/s²].
pub fn j2_perturbation(r: &Vector3<f64>) -> Vector3<f64> {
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
pub fn accel(r: &Vector3<f64>) -> Vector3<f64> {
    point_mass(r) + j2_perturbation(r)
}
