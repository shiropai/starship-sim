//! Spring–damper contact (spec §3.2, §6.3).
//!
//! Each contact point is fixed in the body frame. Against a plane with unit
//! normal `n` and offset `d0` (points with n·p < d0 are inside), the normal
//! force is
//!   F_n = max(0, k δ + c δ̇),   δ = d0 − n·p  (penetration, δ > 0 in contact)
//! The clamp means the contact can only push, never pull, so it can only remove
//! mechanical energy: with U = ½kδ² the rate is −cδ̇² when unclamped and kδδ̇ ≤ 0
//! when clamped (that only happens while separating, δ̇ < 0).
//!
//! The force has a jump (damper) and kinks (spring, clamp) at touchdown and
//! release. Inside an RK4 step that would cost accuracy and can inject energy,
//! so [`contact_signature`] reports which points are pushing and the
//! integrator ([`super::rk4::try_rk4_substeps_events`]) places a step boundary at
//! every change.
//! Tangential friction is regularised Coulomb, which is always dissipative.
//!
//! Stiffness, damping and friction are design parameters; the caller passes them.

use super::rigid_body::{BodyState, InputError};
use nalgebra::Vector3;

#[derive(Clone, Copy, Debug)]
pub struct ContactParams {
    /// Normal stiffness [N/m] (design parameter).
    pub k: f64,
    /// Normal damping [N·s/m] (design parameter).
    pub c: f64,
    /// Coulomb friction coefficient (design parameter).
    pub mu: f64,
    /// Slip speed below which friction is scaled down linearly [m/s].
    pub v_slip: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub n: Vector3<f64>,
    pub d0: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ContactLoads {
    pub force_eci: Vector3<f64>,
    pub torque_body: Vector3<f64>,
    /// Elastic energy currently stored in the contact springs [J].
    pub stored_energy: f64,
    pub in_contact: usize,
}

/// Inputs of a contact call: state valid, points finite, plane normal finite
/// and non-zero, offset finite, k, c, μ ≥ 0 and v_slip > 0 (C92, D-15).
fn check_contact(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> Result<(), InputError> {
    s.check()?;
    if !points.iter().all(|b| b.iter().all(|x| x.is_finite())) {
        return Err(InputError::NotFinite("points"));
    }
    if !(plane.n.iter().all(|x| x.is_finite()) && plane.d0.is_finite()) {
        return Err(InputError::NotFinite("plane"));
    }
    if !(plane.n.norm() > 0.0) {
        return Err(InputError::OutOfDomain("plane.n"));
    }
    if ![p.k, p.c, p.mu, p.v_slip].iter().all(|x| x.is_finite()) {
        return Err(InputError::NotFinite("contact params"));
    }
    if p.k < 0.0 || p.c < 0.0 || p.mu < 0.0 || !(p.v_slip > 0.0) {
        return Err(InputError::OutOfDomain("contact params"));
    }
    Ok(())
}

/// Contact force and torque from `points` (body frame, relative to CoM).
/// Invalid inputs or a non-finite result are errors (C92, D-15).
pub fn plane_contact(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> Result<ContactLoads, InputError> {
    check_contact(s, points, plane, p)?;
    let out = plane_contact_unchecked(s, points, plane, p);
    let finite = out.force_eci.iter().chain(out.torque_body.iter()).chain(core::iter::once(&out.stored_energy)).all(|x| x.is_finite());
    if !finite {
        return Err(InputError::NonFiniteResult("plane_contact"));
    }
    Ok(out)
}

fn plane_contact_unchecked(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> ContactLoads {
    let rot = s.attitude();
    let w_eci = rot * s.w;
    let mut out = ContactLoads::default();
    for b in points {
        let arm = rot * b;
        let pos = s.r + arm;
        let delta = plane.d0 - plane.n.dot(&pos);
        if delta <= 0.0 {
            continue;
        }
        let vel = s.v + w_eci.cross(&arm);
        let vn = plane.n.dot(&vel);
        let delta_dot = -vn;
        let fn_mag = (p.k * delta + p.c * delta_dot).max(0.0);
        out.stored_energy += 0.5 * p.k * delta * delta;
        if fn_mag == 0.0 {
            continue;
        }
        out.in_contact += 1;
        let vt = vel - plane.n * vn;
        let vt_norm = vt.norm();
        let ft = if vt_norm > 0.0 {
            let scale = (vt_norm / p.v_slip).min(1.0);
            -vt / vt_norm * (p.mu * fn_mag * scale)
        } else {
            Vector3::zeros()
        };
        let f = plane.n * fn_mag + ft;
        out.force_eci += f;
        out.torque_body += b.cross(&(rot.inverse() * f));
    }
    out
}

/// Bit i is set when contact point i is pushing (penetrating with F_n > 0).
/// Supports up to 64 points per call.
pub fn contact_signature(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> u64 {
    let rot = s.attitude();
    let w_eci = rot * s.w;
    let mut sig = 0u64;
    for (i, b) in points.iter().enumerate().take(64) {
        let arm = rot * b;
        let delta = plane.d0 - plane.n.dot(&(s.r + arm));
        if delta <= 0.0 {
            continue;
        }
        let delta_dot = -plane.n.dot(&(s.v + w_eci.cross(&arm)));
        if p.k * delta + p.c * delta_dot > 0.0 {
            sig |= 1 << i;
        }
    }
    sig
}

/// Per contact point, the separation from the plane g = n·p − d0 (> 0 apart)
/// and its rate ġ = n·(v + ω×arm), for the grazing check of
/// [`super::rk4::try_rk4_substeps_events`] (C92, D-15; detection only).
pub fn contact_gaps(s: &BodyState, points: &[Vector3<f64>], plane: &Plane) -> Vec<(f64, f64)> {
    let rot = s.attitude();
    let w_eci = rot * s.w;
    points
        .iter()
        .map(|b| {
            let arm = rot * b;
            (plane.n.dot(&(s.r + arm)) - plane.d0, plane.n.dot(&(s.v + w_eci.cross(&arm))))
        })
        .collect()
}
