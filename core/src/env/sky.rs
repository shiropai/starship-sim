//! Rayleigh optical depth for sky rendering (C126 part 2, D-37).
//! Appearance only, not a physics input (spec C126 note (e)).
//!
//! Source: P. Kiedron and S. Stierle, "Rayleigh optical depths used by
//! Brewer", NOAA-EPA Brewer Network (NEUBrew), NOAA Global Monitoring
//! Laboratory, file RayleighInBrewer.pdf, created 5/29/09, page 1. It prints
//! two formulas for the sea-level Rayleigh optical depth at 1013.25 mb with λ
//! in µm, and compares them in its Table 1:
//!   Hansen and Travis (1974):
//!     τ = 0.008569 λ⁻⁴ (1 + 0.0113 λ⁻² + 0.00013 λ⁻⁴)
//!   Bodhaine et al. (1999), the document's figure legend says "at 45° lat sea
//!   level":
//!     τ = 0.002152 (1.0455996 − 341.29061 λ⁻² − 0.90230850 λ²)
//!         / (1 + 0.0027059889 λ⁻² − 85.968563 λ²)
//! The constants below are copied from that page.
//!
//! 【找不到】: the original papers (Hansen & Travis 1974, Space Sci. Rev.;
//! Bodhaine et al. 1999, J. Atmos. Oceanic Technol.; Bucholtz 1995, Appl. Opt.)
//! were not readable from this environment, so the wavelength range over which
//! each formula was fitted is not stated here, and no scattering cross-section
//! or Mie aerosol parameter is provided.
//! 【推導】: the functions refuse λ where the formula itself breaks down: the
//! Bodhaine denominator vanishes near λ = 0.118 µm, so λ at or below the pole,
//! and any λ giving τ ≤ 0, is refused.

use crate::check::{positive, InputError};

/// Sea-level Rayleigh optical depth at 1013.25 mb, Hansen and Travis (1974)
/// formula as printed in the NEUBrew document; `lambda_um` in µm.
pub fn try_rayleigh_tau_hansen_travis(lambda_um: f64) -> Result<f64, InputError> {
    positive("lambda_um", lambda_um)?;
    let l2 = 1.0 / (lambda_um * lambda_um);
    let tau = 0.008569 * l2 * l2 * (1.0 + 0.0113 * l2 + 0.00013 * l2 * l2);
    if tau.is_finite() && tau > 0.0 { Ok(tau) } else { Err(InputError::NonFiniteResult("rayleigh_tau_hansen_travis")) }
}

/// Sea-level Rayleigh optical depth at 1013.25 mb, Bodhaine et al. (1999)
/// formula as printed in the NEUBrew document; `lambda_um` in µm.
pub fn try_rayleigh_tau_bodhaine(lambda_um: f64) -> Result<f64, InputError> {
    positive("lambda_um", lambda_um)?;
    let l2 = lambda_um * lambda_um;
    let den = 1.0 + 0.0027059889 / l2 - 85.968563 * l2;
    let num = 1.0455996 - 341.29061 / l2 - 0.90230850 * l2;
    // Above the denominator's pole (λ ≈ 0.118 µm) numerator and denominator
    // are both negative; below it the denominator turns positive and τ < 0.
    if !(den < 0.0) { return Err(InputError::OutOfDomain("lambda_um")); }
    let tau = 0.002152 * num / den;
    if !tau.is_finite() { return Err(InputError::NonFiniteResult("rayleigh_tau_bodhaine")); }
    if tau > 0.0 { Ok(tau) } else { Err(InputError::OutOfDomain("lambda_um")) }
}
