//! Fluid-dynamics engine: sloshing, settling, feed lines (spec §3.9 C, workstream T6).

pub mod check;
pub mod pipe;
pub mod settling;
pub mod slosh;

pub use check::InputError;
#[cfg(test)]
mod tests_c113;
