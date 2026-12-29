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
pub(crate) fn stack_inertia(parts: &[Part]) -> Matrix3<f64> {
    let mut i = Matrix3::zeros();
    for p in parts {
        let d = p.com;
        i += p.inertia + p.mass * (Matrix3::identity() * d.dot(&d) - d * d.transpose());
    }
    i
}

/// Split `stack` (state of the assembled body) into one state per part.
pub(crate) fn separate(stack: &BodyState, parts: &[Part]) -> Vec<BodyState> {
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

// ---------------------------------------------------------------------------
// C113 (Duet D-11): checked entry points. The unchecked functions keep their
// signatures and results (and the assert in `hot_staging_running`); the
// `try_*` versions return an error instead of a panic or a NaN, and give the
// bits of the unchecked functions for legal inputs.

use crate::check;
use crate::check::InputError;
use crate::physics::rigid_body::InputError as BodyInputError;

/// A part: mass > 0; finite CoM offset; finite inertia whose diagonal is ≥ 0
/// (each diagonal entry is Σ m(y² + z²)-type, never negative).
fn check_part(p: &Part) -> Result<(), InputError> {
    check::positive("part.mass", p.mass)?;
    check::finite_all("part.com", p.com.iter())?;
    check::finite_all("part.inertia", p.inertia.iter())?;
    if (0..3).any(|i| p.inertia[(i, i)] < 0.0) {
        return Err(InputError::OutOfDomain("part.inertia"));
    }
    Ok(())
}

/// At least one part, each valid.
fn check_parts(parts: &[Part]) -> Result<(), InputError> {
    if parts.is_empty() {
        return Err(InputError::OutOfDomain("parts"));
    }
    parts.iter().try_for_each(check_part)
}

/// Checked [`stack_inertia`]: valid parts; the stack inertia must be finite.
pub fn try_stack_inertia(parts: &[Part]) -> Result<Matrix3<f64>, InputError> {
    check_parts(parts)?;
    let i = stack_inertia(parts);
    check::finite_result("stack_inertia", i.iter())?;
    Ok(i)
}

/// Checked [`separate`]: a valid stack state (the rigid-body check of D-06:
/// finite, mass > 0, non-zero quaternion) and valid parts; every part state
/// must be finite.
pub fn try_separate(stack: &BodyState, parts: &[Part]) -> Result<Vec<BodyState>, InputError> {
    stack.check().map_err(|e| match e {
        BodyInputError::NotFinite(n) => InputError::NotFinite(n),
        BodyInputError::OutOfDomain(n) => InputError::OutOfDomain(n),
        BodyInputError::NonFiniteResult(n) => InputError::NonFiniteResult(n),
    })?;
    check_parts(parts)?;
    let out = separate(stack, parts);
    for s in &out {
        check::finite_result("separate", s.r.iter().chain(s.v.iter()).chain(s.q.coords.iter()).chain(s.w.iter()))?;
    }
    Ok(out)
}

/// Checked [`hot_staging_running`]: n must not exceed the inner group.
pub fn try_hot_staging_running(inner: u32, n: u32) -> Result<Vec<u32>, InputError> {
    if n > inner {
        return Err(InputError::OutOfDomain("n"));
    }
    Ok(hot_staging_running(inner, n))
}
