//! The guided entry of the Ship from the entry interface to the flip, as a closed loop
//! (C136; docs/findings/C136_closed_loop_method.md): the guidance sees what the navigation
//! believes, learns the coefficients on the way and steers to a point. The coefficients
//! are those of data/reference; that the Ship can be trimmed, and its flaps hold these
//! angles, is not shown.

pub mod ahead;
pub mod air;
pub mod flight;
pub mod guidance;
pub mod nav;
pub mod orders;
pub mod reserve;
pub mod rules;
pub mod trim;

use super::entry3d::Env3;

/// Guidance is re-solved this often [s].
pub const GUIDANCE_PERIOD: f64 = 2.0;
/// Steps of the real flight in one of them.
pub const STEPS: u32 = 20;
/// The Earth it flies over: turning, and with its flattening.
pub const ENV: Env3 = Env3 { spin: 1.0, j2: 1.0 };
