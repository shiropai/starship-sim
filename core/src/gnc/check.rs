//! Compatibility path (D-24). The checks moved to `crate::check`; this module
//! only re-exports them so code written against `crate::gnc::check` before
//! D-24 (open branches) still compiles. New code uses `crate::check`.

pub use crate::check::InputError;
#[allow(unused_imports)] // kept for open branches; nothing on main uses it after D-24
pub(crate) use crate::check::{finite, finite_all, finite_result, non_negative, nonzero, positive};
