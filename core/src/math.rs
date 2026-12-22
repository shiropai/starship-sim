//! Transcendental functions for the simulation core.
//!
//! Spec §11.4 (rev 188): every math function must come from the pure-Rust
//! `libm` crate compiled into the WASM, never the host's libm or JS `Math`, so
//! the same seed gives bit-identical telemetry on every browser and in native
//! tests. `sqrt` and the basic arithmetic are IEEE-754 correctly rounded and
//! need no wrapper. A lint test (tests/lint) rejects std transcendental calls
//! in core/src.

#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
#[inline]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
#[inline]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
#[inline]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
#[inline]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
#[inline]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}
#[inline]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}
#[inline]
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}
#[inline]
pub fn sinh(x: f64) -> f64 {
    libm::sinh(x)
}
#[inline]
pub fn cosh(x: f64) -> f64 {
    libm::cosh(x)
}
#[inline]
pub fn erf(x: f64) -> f64 {
    libm::erf(x)
}

// ---------------------------------------------------------------------------
// C113 (Duet D-11): checked versions. The functions above stay as they are
// (libm returns NaN or ±∞ outside the domain); the `try_*` versions return an
// error for a NaN or ±∞ argument, an argument outside the function's real
// domain, or a result that overflows, and otherwise the same bits.

use crate::check::InputError;

fn arg(name: &'static str, x: f64) -> Result<f64, InputError> {
    if x.is_finite() { Ok(x) } else { Err(InputError::NotFinite(name)) }
}

fn result(name: &'static str, y: f64) -> Result<f64, InputError> {
    if y.is_finite() { Ok(y) } else { Err(InputError::NonFiniteResult(name)) }
}

/// eˣ for finite x; overflow (x above about 709.78) is an error.
pub fn try_exp(x: f64) -> Result<f64, InputError> {
    result("exp", exp(arg("x", x)?))
}
/// ln x for finite x > 0.
pub fn try_ln(x: f64) -> Result<f64, InputError> {
    if !(arg("x", x)? > 0.0) {
        return Err(InputError::OutOfDomain("x"));
    }
    result("ln", ln(x))
}
/// xʸ for finite x, y with a real result: x < 0 needs an integer y, and
/// x = 0 needs y ≥ 0 (0 to a negative power is a pole); overflow is an error.
pub fn try_pow(x: f64, y: f64) -> Result<f64, InputError> {
    arg("x", x)?;
    arg("y", y)?;
    if (x < 0.0 && libm::trunc(y) != y) || (x == 0.0 && y < 0.0) {
        return Err(InputError::OutOfDomain("x"));
    }
    result("pow", pow(x, y))
}
/// sin x for finite x.
pub fn try_sin(x: f64) -> Result<f64, InputError> {
    result("sin", sin(arg("x", x)?))
}
/// cos x for finite x.
pub fn try_cos(x: f64) -> Result<f64, InputError> {
    result("cos", cos(arg("x", x)?))
}
/// tan x for finite x.
pub fn try_tan(x: f64) -> Result<f64, InputError> {
    result("tan", tan(arg("x", x)?))
}
/// atan2(y, x) for finite y, x, not both zero (the direction of the zero
/// vector is undefined; libm returns ±0 or ±π by sign convention).
pub fn try_atan2(y: f64, x: f64) -> Result<f64, InputError> {
    arg("y", y)?;
    arg("x", x)?;
    if y == 0.0 && x == 0.0 {
        return Err(InputError::OutOfDomain("y, x"));
    }
    result("atan2", atan2(y, x))
}
/// asin x for −1 ≤ x ≤ 1.
pub fn try_asin(x: f64) -> Result<f64, InputError> {
    if !(-1.0..=1.0).contains(&arg("x", x)?) {
        return Err(InputError::OutOfDomain("x"));
    }
    result("asin", asin(x))
}
/// acos x for −1 ≤ x ≤ 1.
pub fn try_acos(x: f64) -> Result<f64, InputError> {
    if !(-1.0..=1.0).contains(&arg("x", x)?) {
        return Err(InputError::OutOfDomain("x"));
    }
    result("acos", acos(x))
}
/// log₁₀ x for finite x > 0.
pub fn try_log10(x: f64) -> Result<f64, InputError> {
    if !(arg("x", x)? > 0.0) {
        return Err(InputError::OutOfDomain("x"));
    }
    result("log10", log10(x))
}
/// tanh x for finite x.
pub fn try_tanh(x: f64) -> Result<f64, InputError> {
    result("tanh", tanh(arg("x", x)?))
}
/// sinh x for finite x; overflow is an error.
pub fn try_sinh(x: f64) -> Result<f64, InputError> {
    result("sinh", sinh(arg("x", x)?))
}
/// cosh x for finite x; overflow is an error.
pub fn try_cosh(x: f64) -> Result<f64, InputError> {
    result("cosh", cosh(arg("x", x)?))
}
/// erf x for finite x.
pub fn try_erf(x: f64) -> Result<f64, InputError> {
    result("erf", erf(arg("x", x)?))
}
