//! Stagnation-point convective heating (spec §3.9 B, C17).
//!
//! Sutton & Graves, NASA TR R-376 (1971), eq. (33):
//!   K = q_w √(R/p_s) / (h_s − h_w)   ⇒   q_w = K √(p_s/R) (h_s − h_w)
//! with p_s in atm, R in m, h in J/kg, q in W/m². K for air (0.2320 O2 –
//! 0.7680 N2 by mass) = 0.1113 kg/(s·m^1.5·atm^0.5), Table II (computer
//! result). The value is mirrored in data/vehicle.yaml (C17 checks the sync).

/// Sutton–Graves heat-transfer coefficient of air [kg/(s·m^1.5·atm^0.5)].
pub const SUTTON_GRAVES_K_AIR: f64 = 0.1113;
/// One standard atmosphere [Pa] (definition used by the report's units).
pub const ATM: f64 = 101_325.0;

/// Stagnation-point heat flux [W/m²] for stagnation pressure `p_s` [Pa],
/// nose radius `r_n` [m], stagnation and wall enthalpies [J/kg].
pub fn sutton_graves(k: f64, p_s: f64, r_n: f64, h_s: f64, h_w: f64) -> f64 {
    k * (p_s / ATM / r_n).sqrt() * (h_s - h_w)
}

/// Tauber (NASA TP-2914, 1989) eq. (41) constant for the stagnation line of a
/// swept infinite cylinder [SI: W/m² with ρ in kg/m³, r in m, V in m/s].
/// Mirrored in data/vehicle.yaml aerothermo.tauber_swept_cylinder_c (C76).
pub const TAUBER_SWEPT_CYL_C: f64 = 1.29e-4;
/// Sweep factor coefficient in eq. (41) and in h_aw (the same 0.18).
pub const TAUBER_SWEEP_FACTOR: f64 = 0.18;

/// Convective heat flux [W/m²] on the stagnation line of a swept infinite
/// cylinder, Tauber TP-2914 eq. (41) (p. 7):
///   q = C (ρ∞/r)^0.5 (1 − 0.18 sin²Λ) V³ (1 − h_w/h_aw) cos Λ,
///   h_aw = h∞ + 0.5 V² (1 − 0.18 sin²Λ),
/// for free-stream density `rho` [kg/m³], speed `v` [m/s], cylinder radius
/// `r` [m], sweep angle `sweep` [rad] (0 = flow normal to the axis), and
/// free-stream and wall enthalpies [J/kg]. Error band: the report shows the
/// stagnation correlations inside the ±25 % shock-tube data spread up to
/// 14 km/s (Fig. 3); the decision record 0009 carries it to this model.
pub fn tauber_swept_cylinder(rho: f64, v: f64, r: f64, sweep: f64, h_inf: f64, h_w: f64) -> f64 {
    let s = crate::math::sin(sweep);
    let f = 1.0 - TAUBER_SWEEP_FACTOR * s * s;
    let h_aw = h_inf + 0.5 * v * v * f;
    // C91 (external audit #11): no recovery enthalpy (h∞ = 0 and V = 0)
    // means no convective heating, not 0/0.
    if h_aw <= 0.0 {
        return 0.0;
    }
    TAUBER_SWEPT_CYL_C * (rho / r).sqrt() * f * v * v * v * (1.0 - h_w / h_aw) * crate::math::cos(sweep)
}

/// Radiative-equilibrium heat flux [W/m²] that holds a surface of total
/// emissivity `eps` at temperature `t` [K]: q = ε σ T⁴ (conduction into the
/// tile neglected, which makes the limit conservative).
pub fn radiative_equilibrium_flux(eps: f64, t: f64) -> f64 {
    eps * crate::env::constants::STEFAN_BOLTZMANN * t * t * t * t
}

// ---------------------------------------------------------------------------
// C113 part 4 (Duet D-31): checked entry points with the error type of D-06.
// The unchecked functions above keep their signatures and results; each
// `try_*` returns `InputError` for an illegal argument or a non-finite result
// and, for legal inputs, exactly the bits of the unchecked function.
// Domains (stated here, not physical claims beyond the definitions):
//   - coefficients K, C, nose and cylinder radii: finite and > 0 (√(p/R) and
//     √(ρ/r) need R, r > 0);
//   - stagnation pressure, free-stream density, speed: finite and ≥ 0
//     (√ of a negative is not real; V is the speed, a magnitude);
//   - enthalpies: finite and ≥ 0 (Sutton & Graves and Tauber use absolute
//     static or total enthalpy, zero at 0 K); h_s < h_w is legal and gives a
//     negative (wall-to-gas) flux, as the unchecked function does;
//   - sweep: finite with |Λ| ≤ π/2 (Tauber's Λ is the angle between the flow
//     normal and the cylinder normal; beyond 90° cos Λ < 0 is not a sweep);
//   - emissivity: 0 ≤ ε ≤ 1 (total hemispherical emissivity); temperature:
//     finite and > 0 (absolute temperature, as in C113 part 3).

use crate::gnc::check as ck;
use crate::gnc::InputError;

fn finite_result(name: &'static str, q: f64) -> Result<f64, InputError> {
    if q.is_finite() { Ok(q) } else { Err(InputError::NonFiniteResult(name)) }
}

fn enthalpy(name: &'static str, h: f64) -> Result<(), InputError> {
    ck::non_negative(name, h)
}

/// Checked [`sutton_graves`].
pub fn try_sutton_graves(k: f64, p_s: f64, r_n: f64, h_s: f64, h_w: f64) -> Result<f64, InputError> {
    ck::positive("k", k)?;
    ck::non_negative("p_s", p_s)?;
    ck::positive("r_n", r_n)?;
    enthalpy("h_s", h_s)?;
    enthalpy("h_w", h_w)?;
    finite_result("q", sutton_graves(k, p_s, r_n, h_s, h_w))
}

/// Checked [`tauber_swept_cylinder`]; sin and cos go through the checked
/// math entry points.
pub fn try_tauber_swept_cylinder(rho: f64, v: f64, r: f64, sweep: f64, h_inf: f64, h_w: f64) -> Result<f64, InputError> {
    ck::non_negative("rho", rho)?;
    ck::non_negative("v", v)?;
    ck::positive("r", r)?;
    ck::finite("sweep", sweep)?;
    if sweep.abs() > core::f64::consts::FRAC_PI_2 {
        return Err(InputError::OutOfDomain("sweep"));
    }
    enthalpy("h_inf", h_inf)?;
    enthalpy("h_w", h_w)?;
    let s = crate::math::try_sin(sweep)?;
    let c = crate::math::try_cos(sweep)?;
    let f = 1.0 - TAUBER_SWEEP_FACTOR * s * s;
    let h_aw = h_inf + 0.5 * v * v * f;
    if !h_aw.is_finite() {
        return Err(InputError::NonFiniteResult("h_aw"));
    }
    if h_aw <= 0.0 {
        return Ok(0.0);
    }
    finite_result("q", TAUBER_SWEPT_CYL_C * (rho / r).sqrt() * f * v * v * v * (1.0 - h_w / h_aw) * c)
}

/// Checked [`radiative_equilibrium_flux`].
pub fn try_radiative_equilibrium_flux(eps: f64, t: f64) -> Result<f64, InputError> {
    ck::finite("eps", eps)?;
    if !(0.0..=1.0).contains(&eps) {
        return Err(InputError::OutOfDomain("eps"));
    }
    ck::positive("t", t)?;
    finite_result("q", radiative_equilibrium_flux(eps, t))
}
