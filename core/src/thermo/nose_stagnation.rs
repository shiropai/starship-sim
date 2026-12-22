//! Stagnation point with two different principal curvatures (C76 part 8, C50).
//!
//! NASA TM-84580 (Hamilton, 1982), eqs. (4a), (4b), (5) and (7): the heat flux
//! is the axisymmetric one with the mean of the two principal velocity
//! gradients, and each Newtonian gradient is inversely proportional to its
//! radius of curvature. So the flux is that of a sphere whose curvature is the
//! mean of the two 【推導】.

use super::stagnation::{try_sutton_graves, SUTTON_GRAVES_K_AIR};
use crate::check::{self as ck, InputError};

/// Radius [m] of the sphere with the same stagnation heat flux as a point with
/// principal curvatures `a` and `b` [1/m]; one of them may be 0 (a cylinder).
pub fn try_equivalent_radius(a: f64, b: f64) -> Result<f64, InputError> {
    ck::non_negative("curvature", a)?;
    ck::non_negative("curvature", b)?;
    ck::positive("sum of curvatures", a + b)?;
    Ok(2.0 / (a + b))
}

/// Laminar stagnation heat flux [W/m²] in air (Sutton–Graves, C17) at stagnation
/// pressure `p_s` [Pa] and enthalpies `h_s`, `h_w` [J/kg].
pub fn try_stagnation_flux(p_s: f64, curvatures: (f64, f64), h_s: f64, h_w: f64) -> Result<f64, InputError> {
    try_sutton_graves(SUTTON_GRAVES_K_AIR, p_s, try_equivalent_radius(curvatures.0, curvatures.1)?, h_s, h_w)
}
