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
//!
//! Low-catalytic bracket by wall temperature (D-100, supervisor round 7
//! follow-up 11). The two ceramic brackets are piecewise Arrhenius fits
//! γ = a exp(b / T_w) from D. A. Stewart, NASA TM-112206 (1997), Appendix B:
//! RCG p. 14 (PDF p. 20; oxygen RO-2 978 – 1617 K and RO-1 above 1617 K,
//! nitrogen RN-2 905 – 1575 K and RN-1 above 1575 K) and SiC/SiC p. 15
//! (PDF p. 21; every species 1255 – 1644 K, the arc-jet test range of p. 3).
//! The fits are data (data/reference/c108_catalysis/brackets.yaml); the
//! caller passes them in. Neither material is the less catalytic one at every
//! temperature: D-90 found the oxygen fits cross near 1505 K, RCG lower below
//! and SiC/SiC lower above. [`try_low_catalytic_gamma`] therefore returns, at
//! each wall temperature, the smaller γ of the two fits and which one it is,
//! and [`try_crossover_temperatures`] computes where the order changes from the
//! fit coefficients (within a pair of pieces ln γ₁ − ln γ₂ = ln(a₁/a₂) +
//! (b₁ − b₂)/T_w, zero at T = (b₂ − b₁)/ln(a₁/a₂); a change of order at a
//! piece boundary is reported at that boundary). A wall temperature outside
//! the range of either fit is an error: no fit is extrapolated.

use crate::env::us1976::R_STAR;
use crate::check::{finite, positive, non_negative};
use crate::check::InputError;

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

/// One piece γ = a exp(b / T_w) of a piecewise Arrhenius fit, valid for
/// t_min < T_w ≤ t_max [K] (use −∞ or +∞ where the source gives one bound;
/// at a shared boundary the upper piece's lower bound and the lower piece's
/// upper bound coincide, and T_w equal to it takes the lower piece).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrheniusFit {
    pub a: f64,
    pub b: f64,
    pub t_min: f64,
    pub t_max: f64,
}

/// Which of two fits gives the smaller γ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lower {
    First,
    Second,
}

fn piece_at(fits: &[ArrheniusFit], t_w: f64) -> Option<&ArrheniusFit> {
    fits.iter().find(|p| t_w > p.t_min && t_w <= p.t_max).or_else(|| fits.iter().find(|p| t_w >= p.t_min && t_w <= p.t_max))
}

/// γ of a piecewise Arrhenius fit at `t_w` [K] (> 0); `OutOfDomain` when no
/// piece covers `t_w` (no extrapolation).
pub fn try_piecewise_gamma(fits: &[ArrheniusFit], t_w: f64) -> Result<f64, InputError> {
    positive("t_w", t_w)?;
    let p = piece_at(fits, t_w).ok_or(InputError::OutOfDomain("t_w outside the fit range"))?;
    positive("a", p.a)?;
    let g = p.a * crate::math::exp(p.b / t_w);
    if g.is_finite() { Ok(g) } else { Err(InputError::NonFiniteResult("gamma")) }
}

/// Low-catalytic bracket at wall temperature `t_w` [K]: the smaller γ of the
/// two fits (`first` on a tie) and which fit gave it. `OutOfDomain` when `t_w`
/// is outside the range of either fit (for RCG and SiC/SiC of TM-112206 the
/// common range is 1255 – 1644 K).
pub fn try_low_catalytic_gamma(first: &[ArrheniusFit], second: &[ArrheniusFit], t_w: f64) -> Result<(f64, Lower), InputError> {
    let g1 = try_piecewise_gamma(first, t_w)?;
    let g2 = try_piecewise_gamma(second, t_w)?;
    Ok(if g2 < g1 { (g2, Lower::Second) } else { (g1, Lower::First) })
}

/// Wall temperatures [K], ascending, where the order of the two fits'
/// γ changes inside their common range, computed from the coefficients:
/// within each pair of overlapping pieces the root of ln γ₁ = ln γ₂; at a
/// piece boundary where the order flips without a root, the boundary itself.
/// Empty when the order never changes or the fits do not overlap. Every piece
/// needs a > 0, a finite b and t_min < t_max.
pub fn try_crossover_temperatures(first: &[ArrheniusFit], second: &[ArrheniusFit]) -> Result<Vec<f64>, InputError> {
    for p in first.iter().chain(second) {
        positive("a", p.a)?;
        finite("b", p.b)?;
        if !(p.t_min < p.t_max) {
            return Err(InputError::OutOfDomain("fit range"));
        }
    }
    let mut out = Vec::new();
    // Sub-intervals on which both fits use one piece each.
    let mut edges: Vec<f64> = first.iter().chain(second.iter()).flat_map(|p| [p.t_min, p.t_max]).filter(|t| t.is_finite() && *t > 0.0).collect();
    edges.sort_by(|a, b| a.partial_cmp(b).unwrap());
    edges.dedup();
    let lower = |t: f64| try_low_catalytic_gamma(first, second, t).ok().map(|(_, l)| l);
    for w in edges.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let mid = 0.5 * (lo + hi);
        let (Some(p1), Some(p2)) = (piece_at(first, mid), piece_at(second, mid)) else { continue };
        // Order flip at the lower edge of this sub-interval (piece change).
        if let (Some(l0), Some(l1)) = (lower(lo), lower(f64::from_bits(lo.to_bits() + 1))) {
            if l0 != l1 && !out.contains(&lo) {
                out.push(lo);
            }
        }
        let ln_ratio = crate::math::ln(p1.a / p2.a);
        if ln_ratio != 0.0 {
            let t = (p2.b - p1.b) / ln_ratio;
            if t > lo && t < hi {
                out.push(t);
            }
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Ok(out)
}
