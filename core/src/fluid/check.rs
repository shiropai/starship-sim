//! C113: argument checks for the checked (`try_*`) fluid entry points.
//! Same contract as `crate::gnc::check`, kept separate so the fluid module
//! does not depend on guidance code.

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

/// Every component of a result must be finite.
pub(crate) fn finite_result<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if xs.into_iter().all(|x| x.is_finite()) { Ok(()) } else { Err(InputError::NonFiniteResult(name)) }
}
