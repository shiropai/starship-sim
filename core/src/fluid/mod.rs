//! Fluid-dynamics engine: sloshing, settling, feed lines (spec §3.9 C, workstream T6).

pub mod pipe;
pub mod settling;
pub mod slosh;

pub use crate::check::InputError;
#[cfg(test)]
mod tests_c113;
pub mod npsh;
pub mod losses;
pub mod waterhammer;
