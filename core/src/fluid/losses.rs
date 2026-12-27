//! C134 part 2 (Duet D-115): local (fitting, valve) losses and the total
//! pressure drop of a feed-line run.
//!
//! NASA SP-125 (D. K. Huzel, D. H. Huang, "Design of Liquid Propellant Rocket
//! Engines", 1971, NTRS 19710019929) eq. (7-9), printed p. 285 (PDF p. 294):
//! the pressure drop chargeable to a flow-control component is
//!   Δp = K ρ v² / (288 g)      [psi, lb/ft³, ft/s],
//! i.e. Δp = K ρ v² / 2 in SI, with v the "characteristic flow velocity of the
//! component", v = ṁ / (ρ A*), A* the minimum flow area when fully open. K
//! "is essentially constant for any given component over a large range of
//! Reynolds numbers, providing the flow is turbulent". Typical K values are
//! SP-125 Table 7-4 (printed p. 286); they are inputs here, never constants.
//! A passage can instead be given an equivalent length L_e of straight duct
//! added to its own length (SP-125 printed p. 284). Straight-duct friction is
//! `fluid::pipe` (Darcy–Weisbach with Colebrook, C21), not repeated here.

use crate::check::{finite, non_negative, positive, InputError};
use crate::fluid::pipe::try_pressure_drop;

/// Pressure drop of one component, K ρ v|v| / 2 [Pa] (signed with the flow).
pub fn try_component_drop(k: f64, rho: f64, velocity: f64) -> Result<f64, InputError> {
    non_negative("loss coefficient", k)?;
    positive("rho", rho)?;
    finite("velocity", velocity)?;
    let dp = 0.5 * k * rho * velocity * velocity.abs();
    finite("component drop", dp).map_err(|_| InputError::NonFiniteResult("component drop"))?;
    Ok(dp)
}

/// Characteristic velocity of a component, ṁ / (ρ A*) [m/s] (SP-125 eq. 7-9).
pub fn try_characteristic_velocity(mdot: f64, rho: f64, area: f64) -> Result<f64, InputError> {
    finite("mass flow", mdot)?;
    positive("rho", rho)?;
    positive("characteristic area", area)?;
    Ok(mdot / (rho * area))
}

/// A run of duct with its fittings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRun {
    /// Inside diameter [m] (> 0).
    pub diameter: f64,
    /// Actual length [m] (≥ 0).
    pub length: f64,
    /// Added equivalent length for contour deviations [m] (≥ 0).
    pub equivalent_length: f64,
    /// Wall roughness [m] (≥ 0).
    pub roughness: f64,
    /// Sum of the loss coefficients of the fittings, all referred to the duct
    /// velocity (≥ 0).
    pub k_sum: f64,
}

/// Total pressure drop of a run at mean velocity `velocity` [Pa]: Darcy–
/// Weisbach over (L + L_e) from `fluid::pipe` plus Σ K ρ v|v| / 2.
pub fn try_line_drop(run: &LineRun, rho: f64, mu: f64, velocity: f64) -> Result<f64, InputError> {
    positive("diameter", run.diameter)?;
    for (n, v) in [("length", run.length), ("equivalent length", run.equivalent_length), ("roughness", run.roughness)] {
        non_negative(n, v)?;
    }
    let friction = try_pressure_drop(rho, mu, velocity, run.diameter, run.length + run.equivalent_length, run.roughness)?;
    let dp = friction + try_component_drop(run.k_sum, rho, velocity)?;
    finite("line drop", dp).map_err(|_| InputError::NonFiniteResult("line drop"))?;
    Ok(dp)
}
