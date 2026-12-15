//! C133 part 0 (D-52): flow in over-expanded rocket nozzles.
//!
//! Stand-alone module (Duet.md R-模組): not wired into `Sim::step` and it
//! does not touch `crate::raptor` (C99). Callers give the nozzle parameters.

pub mod separation;
