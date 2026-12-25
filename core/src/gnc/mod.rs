//! Guidance, navigation and control (spec §5, workstream T8+).

pub mod ascent;
mod c113_unchecked;
pub mod check;
pub mod ekf;
pub mod entry;
pub mod entry3d;

pub use crate::check::InputError;
pub mod margins;
