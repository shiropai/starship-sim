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

use super::rigid_body::{all_finite, BodyState, InputError};
use nalgebra::{UnitQuaternion, Vector3};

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
#[inline(always)]
fn check_contact(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> Result<(), InputError> {
    s.check()?;
    if !all_finite(points.iter().flat_map(|b| b.iter())) {
        return Err(InputError::NotFinite("points"));
    }
    if !(all_finite(plane.n.iter()) && plane.d0.is_finite()) {
        return Err(InputError::NotFinite("plane"));
    }
    if !(plane.n.norm_squared() > 0.0) {
        return Err(InputError::OutOfDomain("plane.n"));
    }
    if !all_finite([p.k, p.c, p.mu, p.v_slip].iter()) {
        return Err(InputError::NotFinite("contact params"));
    }
    if p.k < 0.0 || p.c < 0.0 || p.mu < 0.0 || !(p.v_slip > 0.0) {
        return Err(InputError::OutOfDomain("contact params"));
    }
    Ok(())
}

/// Contact force and torque from `points` (body frame, relative to CoM).
/// Invalid inputs or a non-finite result are errors (C92, D-15).
#[inline(always)]
pub fn plane_contact(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> Result<ContactLoads, InputError> {
    check_contact(s, points, plane, p)?;
    let out = plane_contact_unchecked(s, points, plane, p);
    let (f, t) = (&out.force_eci, &out.torque_body);
    let finite = all_finite(&[f.x, f.y, f.z, t.x, t.y, t.z, out.stored_energy]);
    if !finite {
        return Err(InputError::NonFiniteResult("plane_contact"));
    }
    Ok(out)
}

/// The plane and the motion of the body seen in body axes. One contact call
/// then needs three rotations whatever the number of points, and the force,
/// the signature and the gaps all read the same gap and gap rate (C48).
struct BodyFramePlane {
    /// Attitude, body → ECI.
    rot: UnitQuaternion<f64>,
    /// Plane normal.
    n: Vector3<f64>,
    /// Height of the centre of mass above the plane, n·r − d0 [m].
    height: f64,
    /// Velocity of the centre of mass.
    v: Vector3<f64>,
    w: Vector3<f64>,
}

impl BodyFramePlane {
    #[inline(always)]
    fn new(s: &BodyState, plane: &Plane) -> Self {
        let rot = s.attitude();
        let to_body = rot.inverse();
        Self { rot, n: to_body * plane.n, height: plane.n.dot(&s.r) - plane.d0, v: to_body * s.v, w: s.w }
    }

    /// Gap g = n·p − d0 of the point `b` [m].
    #[inline(always)]
    fn gap(&self, b: &Vector3<f64>) -> f64 {
        self.height + self.n.dot(b)
    }

    /// Velocity v + ω×b of the point `b` in body axes [m/s].
    #[inline(always)]
    fn velocity(&self, b: &Vector3<f64>) -> Vector3<f64> {
        self.v + self.w.cross(b)
    }
}

#[inline(always)]
fn plane_contact_unchecked(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> ContactLoads {
    let view = BodyFramePlane::new(s, plane);
    let mut out = ContactLoads::default();
    let mut force_body = Vector3::zeros();
    for b in points {
        let delta = -view.gap(b);
        if delta <= 0.0 {
            continue;
        }
        let vel = view.velocity(b);
        let vn = view.n.dot(&vel);
        let delta_dot = -vn;
        let fn_mag = (p.k * delta + p.c * delta_dot).max(0.0);
        out.stored_energy += 0.5 * p.k * delta * delta;
        if fn_mag == 0.0 {
            continue;
        }
        out.in_contact += 1;
        let vt = vel - view.n * vn;
        let vt_norm = vt.norm();
        let mut f = view.n * fn_mag;
        if vt_norm > 0.0 {
            let scale = (vt_norm / p.v_slip).min(1.0);
            f -= vt * (p.mu * fn_mag * scale / vt_norm);
        }
        force_body += f;
        out.torque_body += b.cross(&f);
    }
    out.force_eci = view.rot * force_body;
    out
}

/// Most contact points of one call: one bit each in [`contact_signature`].
pub const MAX_POINTS: usize = u64::BITS as usize;

/// What [`contact_gaps`] returns: a slice of (gap, rate), one for each point.
#[derive(Clone, Copy, Debug)]
pub struct Gaps {
    values: [(f64, f64); MAX_POINTS],
    count: usize,
}

impl std::ops::Deref for Gaps {
    type Target = [(f64, f64)];
    fn deref(&self) -> &Self::Target {
        &self.values[..self.count]
    }
}

impl IntoIterator for Gaps {
    type Item = (f64, f64);
    type IntoIter = std::iter::Take<std::array::IntoIter<(f64, f64), MAX_POINTS>>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter().take(self.count)
    }
}

impl AsRef<[(f64, f64)]> for Gaps {
    fn as_ref(&self) -> &[(f64, f64)] {
        self
    }
}

/// Bit i is set when contact point i is pushing (penetrating with F_n > 0).
/// Supports up to [`MAX_POINTS`] points per call.
pub(crate) fn contact_signature(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> u64 {
    let view = BodyFramePlane::new(s, plane);
    let mut sig = 0u64;
    for (i, b) in points.iter().enumerate().take(MAX_POINTS) {
        let delta = -view.gap(b);
        if delta <= 0.0 {
            continue;
        }
        let delta_dot = -view.n.dot(&view.velocity(b));
        if p.k * delta + p.c * delta_dot > 0.0 {
            sig |= 1 << i;
        }
    }
    sig
}

/// Checked [`contact_signature`]: the same inputs as [`plane_contact`]. A state
/// that is not a number would look like no contact.
pub fn try_contact_signature(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> Result<u64, InputError> {
    check_contact(s, points, plane, p)?;
    Ok(contact_signature(s, points, plane, p))
}

/// Per contact point, the separation from the plane g = n·p − d0 (> 0 apart)
/// and its rate ġ = n·(v + ω×arm), for the grazing check of
/// [`super::rk4::try_rk4_substeps_events`] (C92, D-15; detection only).
/// Like [`contact_signature`], of the first [`MAX_POINTS`] points; it runs in every
/// contact sub-step, so the result is a value and takes no memory (C93).
pub fn contact_gaps(s: &BodyState, points: &[Vector3<f64>], plane: &Plane) -> Gaps {
    let view = BodyFramePlane::new(s, plane);
    let mut out = Gaps { values: [(0.0, 0.0); MAX_POINTS], count: points.len().min(MAX_POINTS) };
    for (g, b) in out.values.iter_mut().zip(points) {
        *g = (view.gap(b), view.n.dot(&view.velocity(b)));
    }
    out
}
