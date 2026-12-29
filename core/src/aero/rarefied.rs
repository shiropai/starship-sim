//! Free-molecular panel coefficients and the transition-regime bridge
//! (spec §3.9 A, C15).
//!
//! Free molecular (Schaaf & Chambré, diffuse reflection σ = σ′ = 1): for a
//! panel whose outward side sees the flow at sin θ = −n̂·v̂ (negative on the
//! lee side), speed ratio s = V/√(2RT∞) and wall/freestream temperature ratio
//! τ = T_w/T∞,
//!   Cp = 1/s² [ (s sinθ/√π + ½√τ) e^{−s² sin²θ}
//!              + (s² sin²θ + ½ + ½√(πτ) s sinθ)(1 + erf(s sinθ)) ]
//!   Cτ = cosθ/(s√π) [ e^{−s² sin²θ} + √π s sinθ (1 + erf(s sinθ)) ]
//! Continuum: modified Newtonian (newtonian.rs), no shear.
//! Bridge (C81): erf-log relation of Wilmoth, Blanchard & Moss (21st RGD
//! Symposium 1998, NTRS 20040095951, eq. 1 and 4, after Ivanov et al. 1998),
//! C = P_b·C_fm + (1 − P_b)·C_cont with
//!   P_b = ½ (1 + erf{ √π/ΔKn · ln(Kn∞/Knm) }).
//! Constants from the paper (Table 2): ΔKn = ln 500 = 6.2146; Knm per vehicle.

use super::newtonian::{check_flow, check_panels, cp_max, force_over_q as continuum_force, panel_cp, Panel};
use crate::check::{finite, finite_result, positive, InputError};
use crate::math::{erf, exp, ln};
use nalgebra::Vector3;

const SQRT_PI: f64 = 1.772_453_850_905_516;

/// (Cp, Cτ) of a panel in free-molecular flow.
pub(crate) fn fm_panel(sin_t: f64, cos_t: f64, s: f64, tau: f64) -> (f64, f64) {
    let x = s * sin_t;
    let e = exp(-x * x);
    let er = 1.0 + erf(x);
    let cp = ((x / SQRT_PI + 0.5 * tau.sqrt()) * e + (x * x + 0.5 + 0.5 * (core::f64::consts::PI * tau).sqrt() * x) * er) / (s * s);
    let ct = cos_t / (s * SQRT_PI) * (e + SQRT_PI * x * er);
    (cp, ct)
}

/// erf-log bridging parameters (Wilmoth, Blanchard & Moss 1998, eq. 4;
/// C81): ΔKn is the logarithmic width of the transitional regime and Knm its
/// centre (P_b = 1/2). Values come from data/vehicle.yaml (aero.bridge_*).
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    pub delta_kn: f64,
    pub kn_m: f64,
}

/// Bridging weight P_b(Kn) (0 = continuum, 1 = free molecular):
/// P_b = ½ (1 + erf{ √π / ΔKn · ln(Kn / Knm) })  (Wilmoth et al. 1998, eq. 4;
/// "log" is natural: their universal ΔKn = log 500 = 6.2146).
pub(crate) fn bridge(kn: f64, b: &Bridge) -> f64 {
    0.5 * (1.0 + erf(SQRT_PI / b.delta_kn * ln(kn / b.kn_m)))
}

/// Shuttle flight-derived bridging function (Blanchard, Larman & Moats 1994,
/// JSR 31(4), eqs. 15-16; Gemini G-05): C̄ = exp[−a (b − log10 Kn)^c] for
/// log10 Kn < b, otherwise 1. Normal and axial force use separate (a, b, c)
/// (C107): C = C_cont + (C_fm − C_cont) C̄. Returns None for a non-finite or
/// non-positive Knudsen number.
pub fn blanchard_bridge(kn: f64, a: f64, b: f64, c: f64) -> Option<f64> {
    if !(kn > 0.0) || !(kn.is_finite() && a.is_finite() && b.is_finite() && c.is_finite()) {
        return None;
    }
    let x = crate::math::log10(kn);
    if x >= b {
        return Some(1.0);
    }
    Some(crate::math::exp(-a * crate::math::pow(b - x, c))).filter(|w| w.is_finite())
}

/// Force / dynamic pressure [m²] on `panels` for flow direction `v_hat`,
/// Mach `mach` (continuum γ), speed ratio `s`, wall-temperature ratio `tau`,
/// Knudsen number `kn`, bridging parameters `b`.
pub(crate) fn force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64, s: f64, tau: f64, kn: f64, b: &Bridge) -> Vector3<f64> {
    let w = bridge(kn, b);
    // Pure regimes use their own formulas exactly (no blend rounding).
    if w == 0.0 {
        return continuum_force(panels, v_hat, mach, gamma).0;
    }
    let cpm = cp_max(mach, gamma);
    let mut f = Vector3::zeros();
    for p in panels {
        let sin_t = -p.normal.dot(v_hat);
        let tang = v_hat + sin_t * p.normal; // component of v̂ along the panel
        let cos_t = tang.norm();
        let t_hat = if cos_t > 0.0 { tang / cos_t } else { Vector3::zeros() };
        let cp_c = panel_cp(p, v_hat, cpm);
        let (cp_f, ct_f) = fm_panel(sin_t, cos_t, s, tau);
        let cp = cp_c + w * (cp_f - cp_c);
        let ct = w * ct_f;
        f += p.area * (-cp * p.normal + ct * t_hat);
    }
    f
}

// ---- Checked entry points (C113) --------------------------------------------

/// Checked [`fm_panel`]: sine and cosine of one angle, `s` > 0, `tau` > 0.
pub fn try_fm_panel(sin_t: f64, cos_t: f64, s: f64, tau: f64) -> Result<(f64, f64), InputError> {
    finite("sin_t", sin_t)?;
    finite("cos_t", cos_t)?;
    if (sin_t * sin_t + cos_t * cos_t - 1.0).abs() > f64::EPSILON.sqrt() {
        return Err(InputError::OutOfDomain("sin_t, cos_t"));
    }
    positive("s", s)?;
    positive("tau", tau)?;
    let (cp, ct) = fm_panel(sin_t, cos_t, s, tau);
    finite_result("fm_panel", [&cp, &ct])?;
    Ok((cp, ct))
}

/// Checked [`bridge`]: Knudsen number, width and centre > 0.
pub fn try_bridge(kn: f64, b: &Bridge) -> Result<f64, InputError> {
    positive("kn", kn)?;
    positive("delta_kn", b.delta_kn)?;
    positive("kn_m", b.kn_m)?;
    let w = bridge(kn, b);
    finite_result("bridge", [&w])?;
    Ok(w)
}

/// Checked [`force_over_q`].
#[allow(clippy::too_many_arguments)]
pub fn try_force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64, s: f64, tau: f64, kn: f64, b: &Bridge) -> Result<Vector3<f64>, InputError> {
    check_flow(mach, gamma)?;
    check_panels(panels, v_hat)?;
    positive("s", s)?;
    positive("tau", tau)?;
    try_bridge(kn, b)?;
    let f = force_over_q(panels, v_hat, mach, gamma, s, tau, kn, b);
    finite_result("force", f.iter())?;
    Ok(f)
}
