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
pub(crate) fn sutton_graves(k: f64, p_s: f64, r_n: f64, h_s: f64, h_w: f64) -> f64 {
    k * (p_s / ATM / r_n).sqrt() * (h_s - h_w)
}

/// Tauber (NASA TP-2914, 1989) eq. (41) constant for the stagnation line of a
/// swept infinite cylinder [SI: W/m² with ρ in kg/m³, r in m, V in m/s].
/// Mirrored in data/vehicle.yaml aerothermo.tauber_swept_cylinder_c (C76).
pub const TAUBER_SWEPT_CYL_C: f64 = 1.29e-4;
/// Sweep factor coefficient in eq. (41) and in h_aw (the same 0.18).
pub const TAUBER_SWEEP_FACTOR: f64 = 0.18;

/// Viscosity–temperature exponent ω, μ ∝ T^ω: TP-2914 p. 6 (PDF p. 10),
/// "For wall temperatures of less than about 4000 K ... μ_w ∝ T_w^0.71".
pub const TP2914_VISCOSITY_EXPONENT: f64 = 0.71;
/// Exponent n of (ρ_e μ_e/ρ_w μ_w)_s in TP-2914 eq. (36a), p. 5 (PDF p. 9),
/// for (ρ_e μ_e/ρ_w μ_w)_s ≤ 1.
pub const TP2914_N_36A: f64 = 0.45;
/// Exponent n in TP-2914 eq. (36b), p. 5 (PDF p. 9), for
/// (ρ_e μ_e/ρ_w μ_w)_s ≥ 1 ("applicable for large yaw angles and highly
/// cooled walls").
pub const TP2914_N_36B: f64 = 0.67;

/// (ρ_e μ_e/ρ_w μ_w)_s on the stagnation line, the discriminant of TP-2914
/// eq. (36): across the boundary layer the pressure is constant, so for a
/// perfect gas with μ ∝ T^ω, ρμ ∝ p T^(ω−1) and the ratio is
/// (T_w/T_e)^(1−ω) = (h_w/h_e)^(1−ω) (cp cancels)【推導】. `h_e` is the
/// stagnation-line edge static enthalpy, `h_w` the wall enthalpy [J/kg].
pub(crate) fn tp2914_rho_mu_ratio(h_e: f64, h_w: f64) -> f64 {
    if h_w <= 0.0 {
        return 0.0;
    }
    crate::math::pow(h_w / h_e, 1.0 - TP2914_VISCOSITY_EXPONENT)
}

/// Checked [`tp2914_rho_mu_ratio`] (C113): `h_e` > 0, `h_w` finite.
pub fn try_tp2914_rho_mu_ratio(h_e: f64, h_w: f64) -> Result<f64, InputError> {
    ck::positive("h_e", h_e)?;
    ck::finite("h_w", h_w)?;
    let x = tp2914_rho_mu_ratio(h_e, h_w);
    ck::finite_result("rho mu ratio", [&x])?;
    Ok(x)
}

/// Stagnation-line edge static enthalpy [J/kg] of a swept infinite cylinder:
/// the normal (chordwise) component V cos Λ is brought to rest, the spanwise
/// component V sin Λ is not, h_e = h∞ + ½V²cos²Λ. In the M∞ → ∞ limit this is
/// NACA Report 1379 p. 14's t_N0/t_0 = cos²Λ (with h∞ ≪ ½V²)【推導】.
pub fn swept_edge_enthalpy(v: f64, sweep: f64, h_inf: f64) -> f64 {
    let c = crate::math::cos(sweep);
    h_inf + 0.5 * v * v * c * c
}

/// Convective heat flux [W/m²] on the stagnation line of a swept infinite
/// cylinder (Duet D-81, D-81 review 1 ruling (b), spec §16.1 rule 9 model
/// adjustment, flag MA 【推導】): TP-2914 eq. (41) at zero sweep (p. 7, PDF
/// p. 11),
///   q(0) = C (ρ∞/r)^0.5 V³ (1 − h_w/h_aw(0)),
/// times the sweep dependence derived from TP-2914 eq. (36) (p. 5, PDF p. 9),
/// which replaces the cos Λ of eq. (41):
///   q_w = 0.57 Pr^−0.6 √(ρ_w μ_w du_e/dx) (ρ_e μ_e/ρ_w μ_w)_s^n (h_aw − h_w).
/// Step by step, at a fixed wall state:
///  1. ρ_w μ_w ∝ p_s T_w^(ω−1) (constant pressure across the layer, perfect
///     gas, μ ∝ T^ω with ω = 0.71, TP-2914 p. 6, PDF p. 10).
///  2. p_s ∝ cos²Λ: the Newtonian stagnation pressure, TP-2914 eq. (39b)
///     (p. 6, PDF p. 10), applied to the chordwise component V cos Λ (NACA
///     Report 1379 p. 13: in its eq. (62) "u∞ is the chordwise component of
///     the free-stream velocity").
///  3. du_e/dx ∝ cos Λ: the Newtonian velocity gradient, TP-2914 eq. (39a)
///     (p. 6, PDF p. 10), (1/r)√(2(p_s − p∞)/ρ_s), with p_s − p∞ ∝ cos²Λ and
///     ρ_s = p_s/(R T_e) independent of Λ (T_e ∝ h_e ∝ cos²Λ; NACA 1379 eq.
///     (62), modified Newtonian for M∞ cos Λ > 1.5, p. 13–14).
///  4. h_e from `swept_edge_enthalpy`; (ρ_e μ_e/ρ_w μ_w)_s from
///     `tp2914_rho_mu_ratio`, evaluated at every Λ with the actual wall
///     enthalpy; n = 0.45 (eq. (36a)) below 1 and n = 0.67 (eq. (36b)) at 1
///     and above (the two agree at 1).
///  5. h_aw = h∞ + ½V²(1 − 0.18 sin²Λ): TP-2914's own definition under
///     eq. (41) (p. 7, PDF p. 11), the recovered spanwise kinetic energy
///     (a recovery factor of 0.82 on ½V²sin²Λ). The 0.18 enters only here,
///     as in eq. (41); it is not multiplied on again.
/// So, with eq. (41)'s zero-sweep value carrying eq. (36a) at Λ = 0,
///   q(Λ) = q(0) · cos^1.5 Λ · R(Λ)^n(Λ) / R(0)^0.45 · (h_aw(Λ) − h_w)/(h_aw(0) − h_w),
/// R = (ρ_e μ_e/ρ_w μ_w)_s. For n = 0.45 at both ends the wall factor cancels
/// and R(Λ)^0.45/R(0)^0.45 = (h_e(0)/h_e(Λ))^(0.45 (1−ω)), finite for a cold
/// wall (h_w = 0). At Λ = 0 in the 36a branch this is eq. (41) exactly; a
/// wall hot enough for eq. (36b) at Λ = 0 (h_w ≥ h_e(0)) gets the factor
/// R(0)^0.22 there too, so q is continuous in Λ. Error range, formula over
/// measurement: 0.60 to 1.45 (decision 0009; not a validation). For h∞ = 0 and the
/// 36a branch this is eq. (41) with cos Λ replaced by
/// cos^(1.5 + 2·0.45(ω−1)) Λ = cos^1.239 Λ.
pub(crate) fn tauber_swept_cylinder(rho: f64, v: f64, r: f64, sweep: f64, h_inf: f64, h_w: f64) -> f64 {
    let s = crate::math::sin(sweep);
    let c = crate::math::cos(sweep);
    let h_aw0 = h_inf + 0.5 * v * v;
    let h_aw = h_inf + 0.5 * v * v * (1.0 - TAUBER_SWEEP_FACTOR * s * s);
    // C91 (external audit #11): no recovery enthalpy (h∞ = 0 and V = 0)
    // means no convective heating, not 0/0.
    if h_aw0 <= 0.0 || h_aw <= 0.0 {
        return 0.0;
    }
    let q0 = TAUBER_SWEPT_CYL_C * (rho / r).sqrt() * v * v * v * (1.0 - h_w / h_aw0);
    let (he0, he) = (swept_edge_enthalpy(v, 0.0, h_inf), swept_edge_enthalpy(v, sweep, h_inf));
    // Λ = ±90° with h∞ = 0: no chordwise flow, no stagnation line.
    if he <= 0.0 {
        return 0.0;
    }
    let ratio = tp2914_rho_mu_ratio(he, h_w);
    let wall = if ratio < 1.0 {
        // eq. (36a) at Λ and at 0: (h_e(0)/h_e(Λ))^(0.45(1−ω)).
        crate::math::pow(he0 / he, TP2914_N_36A * (1.0 - TP2914_VISCOSITY_EXPONENT))
    } else {
        // eq. (36b) at Λ, eq. (36a) at 0 (h_w > 0 here).
        crate::math::pow(ratio, TP2914_N_36B) / crate::math::pow(tp2914_rho_mu_ratio(he0, h_w), TP2914_N_36A)
    };
    let drive = if (h_aw0 - h_w) != 0.0 { (h_aw - h_w) / (h_aw0 - h_w) } else { 0.0 };
    q0 * crate::math::pow(c, 1.5) * wall * drive
}

/// Radiative-equilibrium heat flux [W/m²] that holds a surface of total
/// emissivity `eps` at temperature `t` [K]: q = ε σ T⁴ (conduction into the
/// tile neglected, which makes the limit conservative).
pub(crate) fn radiative_equilibrium_flux(eps: f64, t: f64) -> f64 {
    eps * crate::env::constants::STEFAN_BOLTZMANN * t * t * t * t
}

// ---------------------------------------------------------------------------
// C113 part 4 (Duet D-31): checked entry points with the error type of D-06.
// The unchecked functions above are open to the crate only; they keep their signatures and results; each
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
    let h_aw0 = h_inf + 0.5 * v * v;
    if !h_aw0.is_finite() {
        return Err(InputError::NonFiniteResult("h_aw"));
    }
    finite_result("q", tauber_swept_cylinder(rho, v, r, sweep, h_inf, h_w))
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
