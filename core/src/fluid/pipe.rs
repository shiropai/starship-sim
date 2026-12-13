//! One-dimensional feed-line pressure drop (spec §3.9 C).
//!
//! Darcy–Weisbach: Δp = f (L/D) ρ v² / 2, with the Darcy friction factor f from
//!   laminar (Re < 1200):  f = 64 / Re
//!   turbulent:            Colebrook (1939) 1/√f = −2 log10(ε/(3.7 D) + 2.51/(Re √f))
//! The runtime solver starts from the explicit Swamee–Jain (1976) estimate and
//! does a fixed number of Newton steps on x = 1/√f, so its cost is constant and
//! its result is deterministic. C21 checks it against a bisection solution of
//! the Colebrook equation to machine precision.
//!
//! The laminar/turbulent switch Re = 1200 is the rule of NASA SP-125 (Huzel &
//! Huang, 1971), §7 p.283 (PDF p.292): "assumed that the flow is laminar for Reynolds
//! numbers less than 1200" (analog). Context: the chapter on controls and
//! valves, as a simplification "for most calculations" of line and valve
//! pressure drop: a conservative design criterion for propellant ducts, not a
//! physical transition Reynolds number. The textbook value Re ~ 2300 (White, Fluid Mechanics;
//! Schlichting, Boundary-Layer Theory) could not be checked against a page in
//! this project, so the read SP-125 rule is used (review 5 minor b, C80,
//! supervisor note 2026-12-05). The transitional band is not modelled
//! separately; feed lines run at Re ~ 1e7, where the choice has no effect.

use super::check::{self, InputError};
use crate::math::{ln, log10, pow};

/// Reynolds number below which flow is treated as laminar (NASA SP-125, analog).
pub const RE_LAMINAR: f64 = 1200.0;
/// Newton iterations after the Swamee–Jain start (design parameter).
pub const NEWTON_STEPS: u32 = 4;

/// Darcy friction factor for Reynolds number `re` and relative roughness `rr = ε/D`.
pub(crate) fn friction_factor(re: f64, rr: f64) -> f64 {
    assert!(re > 0.0 && rr >= 0.0);
    if re < RE_LAMINAR {
        return 64.0 / re;
    }
    // Swamee–Jain explicit start
    let sj = 0.25 / pow(log10(rr / 3.7 + 5.74 / pow(re, 0.9)), 2.0);
    let mut x = 1.0 / sj.sqrt();
    let a = rr / 3.7;
    let b = 2.51 / re;
    let k = 2.0 / core::f64::consts::LN_10;
    for _ in 0..NEWTON_STEPS {
        // g(x) = x + 2 log10(a + b x) = 0
        let arg = a + b * x;
        let g = x + k * ln(arg);
        let dg = 1.0 + k * b / arg;
        x -= g / dg;
    }
    1.0 / (x * x)
}

/// Pressure drop [Pa] over a straight pipe.
pub(crate) fn pressure_drop(rho: f64, mu: f64, velocity: f64, diameter: f64, length: f64, roughness: f64) -> f64 {
    let re = rho * velocity.abs() * diameter / mu;
    if re == 0.0 {
        return 0.0;
    }
    let f = friction_factor(re, roughness / diameter);
    f * (length / diameter) * 0.5 * rho * velocity * velocity.abs()
}

/// Checked [`friction_factor`] (C113): Re > 0 and ε/D ≥ 0, finite; the
/// unchecked version panics on these.
pub fn try_friction_factor(re: f64, rr: f64) -> Result<f64, InputError> {
    check::positive("re", re)?;
    check::non_negative("rr", rr)?;
    let f = friction_factor(re, rr);
    check::finite_result("friction_factor", [f].iter())?;
    Ok(f)
}

/// Checked [`pressure_drop`] (C113): ρ, μ, D > 0; L, ε ≥ 0; all finite; the
/// Reynolds number and the drop must come out finite.
pub fn try_pressure_drop(rho: f64, mu: f64, velocity: f64, diameter: f64, length: f64, roughness: f64) -> Result<f64, InputError> {
    check::positive("rho", rho)?;
    check::positive("mu", mu)?;
    check::finite("velocity", velocity)?;
    check::positive("diameter", diameter)?;
    check::non_negative("length", length)?;
    check::non_negative("roughness", roughness)?;
    let re = rho * velocity.abs() * diameter / mu;
    check::finite_result("reynolds number", [re].iter())?;
    let dp = pressure_drop(rho, mu, velocity, diameter, length, roughness);
    check::finite_result("pressure_drop", [dp].iter())?;
    Ok(dp)
}
