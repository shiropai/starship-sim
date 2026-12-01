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
//! Bridge in Knudsen number (sine-squared form, design choice):
//!   F(Kn) = 0 for Kn ≤ 1e−3, 1 for Kn ≥ 10,
//!   sin²(π/8 · (3 + log10 Kn)) in between; C = C_cont + F·(C_fm − C_cont).
//! F and dF/dlogKn are continuous at both ends, so coefficients are smooth.

use super::newtonian::{cp_max, force_over_q as continuum_force, panel_cp, Panel};
use crate::math::{erf, exp, log10, sin};
use nalgebra::Vector3;

const SQRT_PI: f64 = 1.772_453_850_905_516;

/// (Cp, Cτ) of a panel in free-molecular flow.
pub fn fm_panel(sin_t: f64, cos_t: f64, s: f64, tau: f64) -> (f64, f64) {
    let x = s * sin_t;
    let e = exp(-x * x);
    let er = 1.0 + erf(x);
    let cp = ((x / SQRT_PI + 0.5 * tau.sqrt()) * e + (x * x + 0.5 + 0.5 * (core::f64::consts::PI * tau).sqrt() * x) * er) / (s * s);
    let ct = cos_t / (s * SQRT_PI) * (e + SQRT_PI * x * er);
    (cp, ct)
}

/// Bridging weight F(Kn) (0 = continuum, 1 = free molecular).
pub fn bridge(kn: f64) -> f64 {
    if kn <= 1e-3 {
        0.0
    } else if kn >= 10.0 {
        1.0
    } else {
        let a = sin(core::f64::consts::PI / 8.0 * (3.0 + log10(kn)));
        a * a
    }
}

/// Force / dynamic pressure [m²] on `panels` for flow direction `v_hat`,
/// Mach `mach` (continuum γ), speed ratio `s`, wall-temperature ratio `tau`,
/// Knudsen number `kn`.
pub fn force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64, s: f64, tau: f64, kn: f64) -> Vector3<f64> {
    let w = bridge(kn);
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
