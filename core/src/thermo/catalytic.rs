//! Catalytic-wall relations (C108 part 1, Duet D-13). Not wired into the
//! entry simulation: that is C76.
//!
//! Source: D. A. Stewart, "Surface Catalytic Efficiency of Advanced Carbon
//! Carbon Candidate Thermal Protection Materials for SSTO Vehicles", NASA
//! TM-110383, Ames Research Center, February 1996 (NTRS 19960015940),
//! https://ntrs.nasa.gov/citations/19960015940, read 2026-12-12 (PDF SHA-256
//! 94c355c6d4706d9eb60a8c193a042228f218aedaa15b814fb438ac0110a55cc9), p. 3:
//!
//! * eq. (2), first-order surface reaction and unit energy accommodation:
//!   γᵢ = k_wᵢ / √(ℜ T_w / 2π Mᵢ), the atom recombination coefficient from
//!   the reaction rate constant k_w;
//! * eq. (1), Goulard's catalytic factor of species i,
//!   φᵢ = {1 + 0.47 Sc^(−2/3) [2 (du_e/ds) ρ₂ μ₂] / ρ_w k_wᵢ}, with φ = 0 the
//!   non-catalytic and φ = 1 the fully catalytic limit (p. 3, "q_min and
//!   q_max ... by setting φ = 0 and φ = 1.0").
//!
//! 【推導】 The printed eq. (1) shows neither a square root on the bracket nor
//! the exponent −1 on the brace. Both are restored here: the bracket has
//! units kg²/(m⁴ s²) and ρ_w k_w has kg/(m² s), so only the square root makes
//! the ratio dimensionless; and only the reciprocal keeps φ between the two
//! limits the page names (φ → 1 as k_w → ∞, φ → 0 as k_w → 0). Goulard's
//! original paper (ref. 6 of the TM) is not read here
//! (primary_cited_not_yet_read).
//!
//! ℜ is not given a value in the TM; the universal gas constant of the U.S.
//! Standard Atmosphere 1976 (`us1976::R_STAR`, Table 2 p. 2) is used, which
//! differs from CODATA 2018 by 2e-5 relative.

use crate::env::us1976::R_STAR;
use crate::gnc::check::{positive, non_negative};
use crate::gnc::InputError;

/// Goulard coefficient in eq. (1) (Stewart 1996, p. 3).
pub const GOULARD_COEFF: f64 = 0.47;

/// Mean thermal speed factor √(ℜ T_w / 2π M) [m/s] of eq. (2), for wall
/// temperature `t_w` [K] and molar mass `molar_mass` [kg/kmol].
fn flux_speed(t_w: f64, molar_mass: f64) -> Result<f64, InputError> {
    positive("t_w", t_w)?;
    positive("molar_mass", molar_mass)?;
    Ok((R_STAR * t_w / (2.0 * std::f64::consts::PI * molar_mass)).sqrt())
}

/// Atom recombination coefficient γ (dimensionless) from the reaction rate
/// constant `k_w` [m/s] (≥ 0), eq. (2). γ above 1 is returned as computed:
/// the TM states no cap, and a γ > 1 means the inputs are inconsistent with
/// a first-order reaction, which the caller can test.
pub fn try_recombination_coefficient(k_w: f64, t_w: f64, molar_mass: f64) -> Result<f64, InputError> {
    non_negative("k_w", k_w)?;
    Ok(k_w / flux_speed(t_w, molar_mass)?)
}

/// Reaction rate constant k_w [m/s] from γ (≥ 0), eq. (2) inverted.
pub fn try_rate_constant(gamma: f64, t_w: f64, molar_mass: f64) -> Result<f64, InputError> {
    non_negative("gamma", gamma)?;
    Ok(gamma * flux_speed(t_w, molar_mass)?)
}

/// Goulard catalytic factor φ (0 … 1), eq. (1) with the 【推導】 restorations
/// above: φ = 1 / (1 + 0.47 Sc^(−2/3) √(2 β ρ_e μ_e) / (ρ_w k_w)), for
/// Schmidt number `sc` (> 0), stagnation velocity gradient `beta` = du_e/ds
/// [1/s] (> 0), edge (behind-shock) density `rho_e` [kg/m³] and viscosity
/// `mu_e` [Pa s] (> 0), wall density `rho_w` [kg/m³] (> 0) and rate
/// constant `k_w` [m/s] (≥ 0; 0 gives the non-catalytic φ = 0).
pub fn try_goulard_factor(sc: f64, beta: f64, rho_e: f64, mu_e: f64, rho_w: f64, k_w: f64) -> Result<f64, InputError> {
    positive("sc", sc)?;
    positive("beta", beta)?;
    positive("rho_e", rho_e)?;
    positive("mu_e", mu_e)?;
    positive("rho_w", rho_w)?;
    non_negative("k_w", k_w)?;
    let diffusion = GOULARD_COEFF * crate::math::pow(sc, -2.0 / 3.0) * (2.0 * beta * rho_e * mu_e).sqrt();
    let wall = rho_w * k_w;
    if wall == 0.0 {
        return Ok(0.0);
    }
    let phi = 1.0 / (1.0 + diffusion / wall);
    if phi.is_finite() { Ok(phi) } else { Err(InputError::NonFiniteResult("goulard factor")) }
}
