//! Hot staging: splitting the stacked rigid body into booster and ship
//! (spec §2.2, §4, C29).
//!
//! At the separation instant each part keeps the stack's rigid-body motion:
//! position r_i = r + R·c_i, velocity v_i = v + ω×(R·c_i), the same attitude
//! and angular velocity. Inertias about each part's own centre of mass come
//! from the caller (parallel-axis bookkeeping is done here only to check that
//! the parts add up to the stack). Linear and angular momentum are conserved
//! exactly; the separation impulse comes later from the ship's engines.

use crate::physics::BodyState;
use nalgebra::{Matrix3, Vector3};

#[derive(Clone, Debug)]
pub struct Part {
    pub mass: f64,
    /// Centre of mass in stack body axes, relative to the stack CoM [m].
    pub com: Vector3<f64>,
    /// Inertia about the part's own CoM, body axes [kg·m²].
    pub inertia: Matrix3<f64>,
    /// Engine ids carried by this part, and which of them are running.
    pub engines: Vec<u32>,
    pub running: Vec<u32>,
}

/// Inertia of the assembled stack about its CoM (parallel-axis theorem).
pub fn stack_inertia(parts: &[Part]) -> Matrix3<f64> {
    let mut i = Matrix3::zeros();
    for p in parts {
        let d = p.com;
        i += p.inertia + p.mass * (Matrix3::identity() * d.dot(&d) - d * d.transpose());
    }
    i
}

/// Split `stack` (state of the assembled body) into one state per part.
pub fn separate(stack: &BodyState, parts: &[Part]) -> Vec<BodyState> {
    let rot = stack.attitude();
    let w_eci = rot * stack.w;
    parts
        .iter()
        .map(|p| {
            let arm = rot * p.com;
            BodyState { r: stack.r + arm, v: stack.v + w_eci.cross(&arm), q: stack.q, w: stack.w, m: p.mass }
        })
        .collect()
}

/// Booster engines left running at hot staging: the `n` lowest-numbered
/// engines of the inner (gimballed) group. Engine numbering is a simulator
/// convention: ids 0..inner are the centre and middle rings.
pub fn hot_staging_running(inner: u32, n: u32) -> Vec<u32> {
    assert!(n <= inner);
    (0..n).collect()
}
