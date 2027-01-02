//! Guidance, navigation and control (spec §5, workstream T8+).

pub mod ascent;
pub mod ascent_linear;
pub mod ascent_margins;
pub mod attitude;
mod c113_unchecked;
pub mod check;
pub mod closed;
pub mod command_limit;
pub mod ekf;
pub mod entry;
pub mod entry3d;
pub mod entry_any_angle;
pub mod entry_body;
pub mod entry_estimate;
pub mod entry_free;
pub mod entry_plan;
pub mod entry_range;
pub mod entry_room;
pub mod entry_turn;

pub use crate::check::InputError;
pub mod margins;
pub mod rate_limit;
