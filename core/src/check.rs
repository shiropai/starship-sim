//! C113: argument checks shared by every checked (`try_*`) entry point in the
//! crate (D-24: moved here from `gnc::check` so that env, tower, thermo,
//! sensors, vehicle and fluid no longer depend on guidance code, as asked in
//! docs/duet-review/D-08-review-1.md). The unchecked functions keep their
//! signatures and results; the `try_*` versions return an error instead of a
//! panic, a NaN or a silently accepted value.

/// Why a checked (`try_*`) entry point refused its arguments (C113).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// The named argument is NaN or ±∞.
    NotFinite(&'static str),
    /// The named argument is finite but outside the function's domain
    /// (for example a mass or time step ≤ 0, or a zero direction vector).
    OutOfDomain(&'static str),
    /// The arguments are each valid but the result overflowed or is
    /// undefined (for example v² of a huge speed); nothing was changed.
    NonFiniteResult(&'static str),
}

/// `x` must be finite.
pub(crate) fn finite(name: &'static str, x: f64) -> Result<(), InputError> {
    if x.is_finite() { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

/// `x` must be finite and > 0.
pub(crate) fn positive(name: &'static str, x: f64) -> Result<(), InputError> {
    finite(name, x)?;
    if x > 0.0 { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

/// `x` must be finite and ≥ 0.
pub(crate) fn non_negative(name: &'static str, x: f64) -> Result<(), InputError> {
    finite(name, x)?;
    if x >= 0.0 { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

/// Every component must be finite.
pub(crate) fn finite_all<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if xs.into_iter().all(|x| x.is_finite()) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

/// Every component of a result must be finite.
pub(crate) fn finite_result<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if xs.into_iter().all(|x| x.is_finite()) { Ok(()) } else { Err(InputError::NonFiniteResult(name)) }
}

/// A vector must have finite components and a non-zero length.
pub(crate) fn nonzero(name: &'static str, v: &nalgebra::Vector3<f64>) -> Result<(), InputError> {
    finite_all(name, v.iter())?;
    if v.norm() > 0.0 { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}
