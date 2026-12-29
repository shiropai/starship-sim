//! C128 (Duet D-26): contact against a moving finite plane or the rotating
//! ground (ECEF), with static friction, normal checks, energy-safe release,
//! and a geometric clearance check for the catch arms (C90b of ruling 22).
//!
//! New functions only: `plane_contact`, `contact_signature`, `contact_gaps`
//! in contact.rs keep their signatures and bit-for-bit results (Duet.md
//! D-26, 12/25 note), and their grazing detection (D-15) is reused here.
//!
//! Normal force: the same spring-damper with a push-only clamp as contact.rs,
//! F_n = max(0, k δ + c δ̇), δ the penetration and δ̇ its rate, now measured
//! against the plane's own motion (velocity v and angular velocity ω of the
//! plane, so a surface point at p moves at v + ω × (p − origin)).
//!
//! Friction: the vector Dahl bristle model as written in C. W. Russell,
//! J. S. Orr, J. Brouwer, S. G. Ryan, N. Stepp, "Gimbal Bearing Friction in
//! the SLS Core Stage Thrust Vector Control System", AAS 23-155 (NASA MSFC,
//! 2023), NTRS 20230000439, eqs. (4)-(5) on PDF p. 7 and eq. (8) on PDF p. 8:
//!   dz/dt = v − |v| σ₀ z / F_c,   F_f = σ₀ z + σ₁ dz/dt,
//! with α = 1, F_c = μ F_n, the Stribeck ratio γ = 1 and no viscous term
//! (σ₂ = 0): the friction data of C77 give one coefficient per end, not a
//! static and a kinetic one. At rest (v = 0) z does not change, so a body
//! held by a tangential load below μF_n stays put without creeping; the
//! largest bristle force is F_c, so it slides once the load exceeds μF_n
//! (critical slope tan θ = μ, checked in C128). z lives in the tangent plane
//! of each contact point; the caller carries it between calls and
//! [`try_rk4_stick_substeps`] integrates it together with the body.
//! The bristles are attached to the plane, so in ECI z also turns with it:
//! dz/dt = (the rate above) + ω × z, ω the plane's angular velocity (review
//! D-26-1 item 2: without it a stuck body on a turning arm slides at |ω||z|).
//!
//! Energy: the bristle stores σ₀|z|²/2. When a point leaves contact, or the
//! normal force drops so that σ₀|z| > μF_n, z is cut back at the step
//! boundary. That only removes stored energy. Separation does not give
//! energy back for points that entered from the front side (below); C128
//! checks the total energy never rises when bodies bounce and slide on a
//! finite plane, and that points coming from behind or from the side get no
//! force.
//!
//! Normal checks: the plane normal must be finite and non-zero (it is
//! normalised). A point pushes only when it is inside the rectangle, no
//! deeper than `max_depth`, and entered from the front side (review D-26-1
//! item 1): each point carries a flag `front`, set when the point is on the
//! front side (gap ≥ 0) and cleared when it is behind the plane level but
//! not in contact (outside the rectangle or deeper than `max_depth`). A
//! point that comes up from behind a thin arm, or slides in from the side
//! below its surface, therefore gets no force and is not pushed out with
//! energy it never put in. The integrator puts a step boundary at every
//! change of "behind the plane level" and of "in contact", so the flag is
//! updated where those happen.
//!
//! Stiffness, damping, bristle stiffness and damping are design parameters
//! passed by the caller. Not wired into `Sim::step` (C138).

use nalgebra::{Matrix3, UnitQuaternion, Vector3};

use super::rigid_body::{all_finite, BodyDeriv, BodyState, InputError};
use super::rk4::hermite_dip;
use crate::env::earth::{eci_to_ecef_matrix, geodetic_to_ecef, Geodetic, WGS84_OMEGA};
use crate::math;

/// In-plane rectangle of a finite plane: half-lengths along `axis_u` and
/// along n × axis_u, centred on the plane origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Unit vector in the plane (ECI); re-orthogonalised against n.
    pub axis_u: Vector3<f64>,
    pub half_u: f64,
    pub half_v: f64,
}

/// A plane that moves as a rigid body (ECI).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovingPlane {
    /// A point of the plane [m].
    pub origin: Vector3<f64>,
    /// Normal, pointing out of the solid side (normalised here).
    pub n: Vector3<f64>,
    /// Velocity of `origin` [m/s].
    pub v: Vector3<f64>,
    /// Angular velocity of the plane [rad/s].
    pub w: Vector3<f64>,
    /// Finite extent; `None` for an unbounded plane.
    pub rect: Option<Rect>,
    /// Penetration beyond which a point is taken as behind the plane [m] (> 0).
    pub max_depth: f64,
}

impl MovingPlane {
    /// Ground plane tangent to the WGS84 ellipsoid at `site`, turning with
    /// the Earth: at Earth rotation angle `era` [rad] its origin and normal in
    /// ECI are Rᵀ r_ECEF and Rᵀ n_ECEF (R = `eci_to_ecef_matrix`), angular
    /// velocity (0, 0, ω_E) and velocity ω × origin (C104: Earth constants
    /// from env/earth.rs only). n_ECEF is the geodetic up direction.
    pub fn try_ground_ecef(site: &Geodetic, era: f64, max_depth: f64) -> Result<Self, InputError> {
        let r_ecef = geodetic_to_ecef(site).map_err(to_rb)?;
        let (sl, cl) = (math::sin(site.lat), math::cos(site.lat));
        let (so, co) = (math::sin(site.lon), math::cos(site.lon));
        let n_ecef = Vector3::new(cl * co, cl * so, sl);
        let rt = eci_to_ecef_matrix(era).map_err(to_rb)?.transpose();
        let origin = rt * r_ecef;
        let w = Vector3::new(0.0, 0.0, WGS84_OMEGA);
        let p = Self { origin, n: rt * n_ecef, v: w.cross(&origin), w, rect: None, max_depth };
        p.check()?;
        Ok(p)
    }

    /// Finite values, non-zero normal, max_depth > 0, rectangle half-lengths
    /// ≥ 0 and its axis not along the normal.
    pub fn check(&self) -> Result<(), InputError> {
        let vals = [&self.origin, &self.n, &self.v, &self.w];
        if !all_finite(vals.iter().flat_map(|x| x.iter())) || !self.max_depth.is_finite() {
            return Err(InputError::NotFinite("moving plane"));
        }
        if !(self.n.norm_squared() > 0.0) {
            return Err(InputError::OutOfDomain("plane normal is zero"));
        }
        if !(self.max_depth > 0.0) {
            return Err(InputError::OutOfDomain("max_depth"));
        }
        if let Some(r) = &self.rect {
            if !all_finite(r.axis_u.iter().chain([r.half_u, r.half_v].iter())) {
                return Err(InputError::NotFinite("rect"));
            }
            if !(r.half_u >= 0.0 && r.half_v >= 0.0) {
                return Err(InputError::OutOfDomain("rect half-lengths"));
            }
            let n = self.n.normalize();
            if !((r.axis_u - n * n.dot(&r.axis_u)).norm_squared() > 0.0) {
                return Err(InputError::OutOfDomain("rect axis along the normal"));
            }
        }
        Ok(())
    }

    /// Velocity of the plane's material point at p [m/s].
    pub fn surface_velocity(&self, p: &Vector3<f64>) -> Vector3<f64> {
        self.v + self.w.cross(&(p - self.origin))
    }

    /// True when the projection of p lies inside the rectangle (or there is none).
    fn inside(&self, n: &Vector3<f64>, p: &Vector3<f64>) -> bool {
        match &self.rect {
            None => true,
            Some(r) => {
                let u = (r.axis_u - n * n.dot(&r.axis_u)).normalize();
                let v = n.cross(&u);
                let d = p - self.origin;
                d.dot(&u).abs() <= r.half_u && d.dot(&v).abs() <= r.half_v
            }
        }
    }
}

fn to_rb(e: crate::check::InputError) -> InputError {
    match e {
        crate::check::InputError::NotFinite(n) => InputError::NotFinite(n),
        crate::check::InputError::OutOfDomain(n) => InputError::OutOfDomain(n),
        crate::check::InputError::NonFiniteResult(n) => InputError::NonFiniteResult(n),
    }
}

/// Normal and friction parameters (design values from the caller).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickParams {
    /// Normal stiffness [N/m] (≥ 0).
    pub k: f64,
    /// Normal damping [N·s/m] (≥ 0).
    pub c: f64,
    /// Friction coefficient μ (≥ 0); C77: 0.5 and 0.97 (NASA TN D-5916), run both.
    pub mu: f64,
    /// Bristle stiffness σ₀ [N/m] (> 0).
    pub sigma0: f64,
    /// Bristle damping σ₁ [N·s/m] (≥ 0).
    pub sigma1: f64,
}

impl StickParams {
    fn check(&self) -> Result<(), InputError> {
        if !all_finite([self.k, self.c, self.mu, self.sigma0, self.sigma1].iter()) {
            return Err(InputError::NotFinite("stick params"));
        }
        if self.k < 0.0 || self.c < 0.0 || self.mu < 0.0 || !(self.sigma0 > 0.0) || self.sigma1 < 0.0 {
            return Err(InputError::OutOfDomain("stick params"));
        }
        Ok(())
    }
}

/// Loads of one contact call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StickLoads {
    pub force_eci: Vector3<f64>,
    pub torque_body: Vector3<f64>,
    /// Elastic energy in the normal springs and the bristles [J].
    pub stored_energy: f64,
    /// Bit i set when point i is pushing (F_n > 0).
    pub signature: u64,
    /// Rate of each bristle state dz/dt [m/s] (0 for points not pushing).
    pub zdot: Vec<Vector3<f64>>,
    /// Normal force of each point [N].
    pub normal_force: Vec<f64>,
    /// Tangential velocity of each point relative to the plane [m/s].
    pub slip_velocity: Vec<Vector3<f64>>,
}

/// One contact point seen against the plane.
struct PointView {
    /// Penetration δ (> 0 inside) [m].
    delta: f64,
    /// Relative velocity of the body point to the plane point [m/s].
    v_rel: Vector3<f64>,
    /// Lever arm in ECI [m].
    arm_eci: Vector3<f64>,
    /// In contact geometrically (front side, inside, depth ≤ max_depth).
    touching: bool,
}

fn view(s: &BodyState, rot: &UnitQuaternion<f64>, n: &Vector3<f64>, plane: &MovingPlane, b: &Vector3<f64>) -> PointView {
    let arm_eci = rot * b;
    let p = s.r + arm_eci;
    let delta = -n.dot(&(p - plane.origin));
    let v_point = s.v + rot * s.w.cross(b);
    let v_rel = v_point - plane.surface_velocity(&p);
    let touching = delta > 0.0 && delta <= plane.max_depth && plane.inside(n, &p);
    PointView { delta, v_rel, arm_eci, touching }
}

/// Contact with static friction (see the module comment). `z` holds one
/// bristle state per point (ECI); its normal component is ignored. `front`
/// holds one flag per point: true when the point entered from the front side
/// (see [`try_front_flags`]); a point without it gets no force.
pub fn try_stick_contact(s: &BodyState, points: &[Vector3<f64>], plane: &MovingPlane, p: &StickParams, z: &[Vector3<f64>], front: &[bool]) -> Result<StickLoads, InputError> {
    s.check()?;
    plane.check()?;
    p.check()?;
    if points.len() > 64 || z.len() != points.len() || front.len() != points.len() {
        return Err(InputError::OutOfDomain("points: at most 64, one bristle state and one front flag each"));
    }
    if !all_finite(points.iter().chain(z.iter()).flat_map(|v| v.iter())) {
        return Err(InputError::NotFinite("points or bristle states"));
    }
    let rot = s.attitude();
    let n = plane.n.normalize();
    let mut out = StickLoads { zdot: vec![Vector3::zeros(); points.len()], normal_force: vec![0.0; points.len()], slip_velocity: vec![Vector3::zeros(); points.len()], ..Default::default() };
    let mut force = Vector3::zeros();
    let mut torque_eci = Vector3::zeros();
    for (i, (b, zi)) in points.iter().zip(z).enumerate() {
        let pv = view(s, &rot, &n, plane, b);
        if !pv.touching || !front[i] {
            continue;
        }
        let vn = n.dot(&pv.v_rel);
        let fn_mag = (p.k * pv.delta - p.c * vn).max(0.0);
        out.stored_energy += 0.5 * p.k * pv.delta * pv.delta;
        let vt = pv.v_rel - n * vn;
        out.slip_velocity[i] = vt;
        if fn_mag == 0.0 {
            continue;
        }
        out.signature |= 1 << i;
        out.normal_force[i] = fn_mag;
        let fc = p.mu * fn_mag;
        // Bristle state in the tangent plane, limited to σ₀|z| ≤ F_c: the
        // normal force can fall inside a step (near a release), and a larger
        // z would make the friction exceed μF_n and the σ₁ term put energy
        // in. With σ₀|z| ≤ F_c the friction power is
        // −|v|σ₀²|z|²/F_c − σ₁|v|²(1 − σ₀ z·v̂/F_c) ≤ 0 (from eqs. 4, 8).
        let mut zt = zi - n * n.dot(zi);
        let zmax = fc / p.sigma0;
        let zn = zt.norm();
        if zn > zmax {
            zt *= zmax / zn;
        }
        out.stored_energy += 0.5 * p.sigma0 * zt.norm_squared();
        // Bristle rate relative to the plane (eqs. 4-5); the damping acts on
        // it. In ECI the bristle also turns with the plane: + ω × z.
        let zrel = if fc > 0.0 { vt - zt * (vt.norm() * p.sigma0 / fc) } else { Vector3::zeros() };
        let ff = -(zt * p.sigma0 + zrel * p.sigma1);
        out.zdot[i] = zrel + plane.w.cross(&zt);
        let f = n * fn_mag + ff;
        force += f;
        torque_eci += pv.arm_eci.cross(&f);
    }
    out.force_eci = force;
    out.torque_body = rot.inverse() * torque_eci;
    let finite = all_finite(force.iter().chain(out.torque_body.iter()).chain([out.stored_energy].iter()).chain(out.zdot.iter().flat_map(|v| v.iter())));
    if !finite {
        return Err(InputError::NonFiniteResult("stick contact"));
    }
    Ok(out)
}

/// Per point, the gap g = n·(p − origin) (> 0 apart) and its rate relative to
/// the moving plane, for the grazing check (D-15 `hermite_dip`). Points
/// outside a finite plane's rectangle report a positive gap.
fn moving_plane_gaps(s: &BodyState, points: &[Vector3<f64>], plane: &MovingPlane) -> Vec<(f64, f64)> {
    let rot = s.attitude();
    let n = plane.n.normalize();
    points
        .iter()
        .map(|b| {
            let pv = view(s, &rot, &n, plane, b);
            let p = s.r + pv.arm_eci;
            if plane.inside(&n, &p) { (-pv.delta, n.dot(&pv.v_rel)) } else { (pv.delta.abs().max(f64::MIN_POSITIVE), 0.0) }
        })
        .collect()
}

/// Initial front flags: true for a point on the front side (gap ≥ 0) and for
/// a point already in contact, which is taken as having entered from the
/// front (a caller that knows otherwise sets it to false).
pub fn try_front_flags(s: &BodyState, points: &[Vector3<f64>], plane: &MovingPlane) -> Result<Vec<bool>, InputError> {
    s.check()?;
    plane.check()?;
    if !all_finite(points.iter().flat_map(|b| b.iter())) {
        return Err(InputError::NotFinite("points"));
    }
    let rot = s.attitude();
    let n = plane.n.normalize();
    Ok(points.iter().map(|b| {
        let pv = view(s, &rot, &n, plane, b);
        pv.delta <= 0.0 || pv.touching
    }).collect())
}

/// Update the front flags at a step boundary: set on the front side, cleared
/// behind the plane level when not in contact, kept while in contact.
fn update_front(front: &mut [bool], s: &BodyState, points: &[Vector3<f64>], plane: &MovingPlane) {
    let rot = s.attitude();
    let n = plane.n.normalize();
    for (f, b) in front.iter_mut().zip(points) {
        let pv = view(s, &rot, &n, plane, b);
        if pv.delta <= 0.0 {
            *f = true;
        } else if !pv.touching {
            *f = false;
        }
    }
}

/// Bits per point: behind the plane level (gap < 0), in contact
/// geometrically. A change of either is a step boundary.
fn geometry_bits(s: &BodyState, points: &[Vector3<f64>], plane: &MovingPlane) -> (u64, u64) {
    let rot = s.attitude();
    let n = plane.n.normalize();
    let (mut behind, mut touching) = (0u64, 0u64);
    for (i, b) in points.iter().enumerate() {
        let pv = view(s, &rot, &n, plane, b);
        if pv.delta > 0.0 {
            behind |= 1 << i;
        }
        if pv.touching {
            touching |= 1 << i;
        }
    }
    (behind, touching)
}

/// Cut bristle states back at a step boundary: z = 0 for points not pushing,
/// and |σ₀ z| ≤ μ F_n for the rest (normal component removed). Only removes
/// stored energy.
fn settle(z: &mut [Vector3<f64>], loads: &StickLoads, n: &Vector3<f64>, p: &StickParams) {
    for (i, zi) in z.iter_mut().enumerate() {
        if loads.signature & (1 << i) == 0 {
            *zi = Vector3::zeros();
            continue;
        }
        *zi -= n * n.dot(zi);
        let lim = p.mu * loads.normal_force[i] / p.sigma0;
        let m = zi.norm();
        if m > lim {
            *zi *= lim / m;
        }
    }
}

/// Body state plus bristle states and front flags.
#[derive(Clone, Debug, PartialEq)]
pub struct StickState {
    pub body: BodyState,
    pub z: Vec<Vector3<f64>>,
    /// One flag per point (see [`try_front_flags`]).
    pub front: Vec<bool>,
}

impl StickState {
    /// Zero bristles and the initial front flags of [`try_front_flags`].
    pub fn try_new(body: BodyState, points: &[Vector3<f64>], plane: &MovingPlane) -> Result<Self, InputError> {
        let front = try_front_flags(&body, points, plane)?;
        Ok(Self { body, z: vec![Vector3::zeros(); points.len()], front })
    }
}

/// Derivative supplied by the caller: the body derivative for the given
/// contact loads (gravity, thrust and so on added by the caller).
pub type BodyRhs<'a> = dyn FnMut(f64, &BodyState, &StickLoads) -> Result<BodyDeriv, InputError> + 'a;

fn deriv(t: f64, x: &StickState, points: &[Vector3<f64>], plane: &dyn Fn(f64) -> MovingPlane, p: &StickParams, rhs: &mut BodyRhs) -> Result<(BodyDeriv, Vec<Vector3<f64>>, u64), InputError> {
    let l = try_stick_contact(&x.body, points, &plane(t), p, &x.z, &x.front)?;
    let d = rhs(t, &x.body, &l)?;
    Ok((d, l.zdot.clone(), l.signature))
}

fn add(x: &StickState, d: &(BodyDeriv, Vec<Vector3<f64>>, u64), h: f64) -> StickState {
    let body = BodyState {
        r: x.body.r + d.0.dr * h,
        v: x.body.v + d.0.dv * h,
        q: x.body.q + d.0.dq * h,
        w: x.body.w + d.0.dw * h,
        m: x.body.m + d.0.dm * h,
    };
    StickState { body, z: x.z.iter().zip(&d.1).map(|(z, zd)| z + zd * h).collect(), front: x.front.clone() }
}

/// One classical RK4 step of body and bristles together; the quaternion is
/// normalised at the end, as in `try_rk4_step`'s callers.
fn rk4(t: f64, x: &StickState, h: f64, points: &[Vector3<f64>], plane: &dyn Fn(f64) -> MovingPlane, p: &StickParams, rhs: &mut BodyRhs) -> Result<StickState, InputError> {
    let k1 = deriv(t, x, points, plane, p, rhs)?;
    let k2 = deriv(t + 0.5 * h, &add(x, &k1, 0.5 * h), points, plane, p, rhs)?;
    let k3 = deriv(t + 0.5 * h, &add(x, &k2, 0.5 * h), points, plane, p, rhs)?;
    let k4 = deriv(t + h, &add(x, &k3, h), points, plane, p, rhs)?;
    let w = h / 6.0;
    let body = BodyState {
        r: x.body.r + (k1.0.dr + (k2.0.dr + k3.0.dr) * 2.0 + k4.0.dr) * w,
        v: x.body.v + (k1.0.dv + (k2.0.dv + k3.0.dv) * 2.0 + k4.0.dv) * w,
        q: x.body.q + (k1.0.dq + (k2.0.dq + k3.0.dq) * 2.0 + k4.0.dq) * w,
        w: x.body.w + (k1.0.dw + (k2.0.dw + k3.0.dw) * 2.0 + k4.0.dw) * w,
        m: x.body.m + (k1.0.dm + (k2.0.dm + k3.0.dm) * 2.0 + k4.0.dm) * w,
    };
    let z = (0..x.z.len()).map(|i| x.z[i] + (k1.1[i] + (k2.1[i] + k3.1[i]) * 2.0 + k4.1[i]) * w).collect();
    let mut out = StickState { body, z, front: x.front.clone() };
    out.body.try_normalize()?;
    Ok(out)
}

fn signature_of(x: &StickState, points: &[Vector3<f64>], plane: &MovingPlane, p: &StickParams) -> Result<StickLoads, InputError> {
    try_stick_contact(&x.body, points, plane, p, &x.z, &x.front)
}

/// Pushing set, behind-the-level set and contact set: a change of any of
/// them is a step boundary.
fn mask_of(x: &StickState, points: &[Vector3<f64>], plane: &MovingPlane, p: &StickParams) -> Result<(u64, u64, u64), InputError> {
    let (behind, touching) = geometry_bits(&x.body, points, plane);
    Ok((signature_of(x, points, plane, p)?.signature, behind, touching))
}

/// `n` RK4 sub-steps of length h/n for body and bristles, with a step
/// boundary at every change of the pushing set, of the points behind the
/// plane level and of the points in contact (found by bisection, as in
/// `try_rk4_substeps_events`) and the D-15 grazing check (`hermite_dip` on
/// the gaps of [`moving_plane_gaps`]). After every step the bristles are
/// settled (see `settle`) and the front flags updated. `plane(t)` gives the plane at time t. Returns the
/// state and the number of events.
pub fn try_rk4_stick_substeps(t: f64, x0: &StickState, h: f64, n: u32, points: &[Vector3<f64>], plane: &dyn Fn(f64) -> MovingPlane, p: &StickParams, rhs: &mut BodyRhs) -> Result<(StickState, u32), InputError> {
    const BISECTIONS: u32 = 60;
    const MAX_EVENTS_PER_SUBSTEP: u32 = 64;
    if n == 0 || !(h > 0.0) || !t.is_finite() || !h.is_finite() {
        return Err(InputError::OutOfDomain("step"));
    }
    let hs = h / n as f64;
    let mut x = x0.clone();
    let mut events = 0;
    for i in 0..n {
        let mut tc = t + i as f64 * hs;
        let t_end = t + (i + 1) as f64 * hs;
        let mut guard = 0;
        while t_end - tc > 0.0 {
            let span = t_end - tc;
            let sig0 = mask_of(&x, points, &plane(tc), p)?;
            let ga = moving_plane_gaps(&x.body, points, &plane(tc));
            let mut step = span;
            let mut next = rk4(tc, &x, span, points, plane, p, rhs)?;
            let mut sig = mask_of(&next, points, &plane(tc + span), p)?;
            if sig == sig0 && guard < MAX_EVENTS_PER_SUBSTEP {
                let gb = moving_plane_gaps(&next.body, points, &plane(tc + span));
                let mut after = 0.0f64;
                loop {
                    let dip = ga.iter().zip(&gb).filter_map(|(a, b)| hermite_dip(a.0, a.1, b.0, b.1, span)).filter(|td| *td > after).reduce(f64::min);
                    let Some(td) = dip else { break };
                    let at = rk4(tc, &x, td, points, plane, p, rhs)?;
                    let s_at = mask_of(&at, points, &plane(tc + td), p)?;
                    if s_at != sig0 {
                        step = td;
                        next = at;
                        sig = s_at;
                        break;
                    }
                    after = td;
                }
            }
            if sig != sig0 && guard < MAX_EVENTS_PER_SUBSTEP {
                let (mut lo, mut hi) = (0.0f64, step);
                for _ in 0..BISECTIONS {
                    let mid = 0.5 * (lo + hi);
                    if mid <= lo || mid >= hi {
                        break;
                    }
                    let at = rk4(tc, &x, mid, points, plane, p, rhs)?;
                    if mask_of(&at, points, &plane(tc + mid), p)? == sig0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                step = hi;
                next = rk4(tc, &x, hi, points, plane, p, rhs)?;
                events += 1;
                guard += 1;
            }
            let pl = plane(tc + step);
            let loads = signature_of(&next, points, &pl, p)?;
            settle(&mut next.z, &loads, &pl.n.normalize(), p);
            update_front(&mut next.front, &next.body, points, &pl);
            x = next;
            tc += step;
            if step == span {
                break;
            }
        }
    }
    Ok((x, events))
}

/// Total mechanical energy helper for tests and callers: kinetic energy in
/// the frame of the plane's translation is not defined for a turning plane,
/// so this gives the plain ECI kinetic energy ½ m v² + ½ ωᵀ I ω.
pub fn kinetic_energy(s: &BodyState, inertia: &Matrix3<f64>) -> f64 {
    0.5 * s.m * s.v.norm_squared() + 0.5 * s.w.dot(&(inertia * s.w))
}

// ---------------------------------------------------------------------------
// Catch-arm clearance after an abort (review 16 R16-2, moved from C32).
//
// Geometry for an upright vehicle and vertical arm faces: the vehicle is a
// vertical cylinder (radius R, bottom and top heights), each arm's contact
// face a vertical plate whose horizontal footprint is a segment from its
// pivot along its yaw direction, between a bottom and a top height. Their
// distance is the 2-D distance from the vehicle axis to the segment minus R,
// when the height ranges overlap (otherwise the vertical gap). This is exact
// for that geometry; a tilted vehicle is not covered.
//
// Vehicle deviation after a wave-off (abort): starting at the abort time from
// a horizontal offset e₀ (any direction, |e₀| ≤ the given bound) the vehicle
// moves away from the tower with a constant horizontal acceleration a_div
// while it keeps descending as in C32 (constant deceleration, the C32
// arrival speed at the catch time). e₀, a_div and every arm dimension have no
// public value: they are arguments; C128 runs both ends.

/// Vertical cylinder: the vehicle hull near the catch point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleHull {
    pub radius: f64,
    /// Height of the hull bottom and top relative to the catch height at the
    /// nominal position [m].
    pub z_bottom: f64,
    pub z_top: f64,
}

/// One arm's contact face as a vertical plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmFace {
    /// Pivot (x, y) in the tower frame [m] (catch point at the origin).
    pub pivot: [f64; 2],
    /// Yaw of the arm when closed [rad], measured from +x.
    pub closed_yaw: f64,
    /// +1 or −1: direction in which opening turns the arm.
    pub open_sign: f64,
    /// Face length from the pivot [m].
    pub length: f64,
    /// Face bottom and top heights relative to the catch height [m].
    pub z_bottom: f64,
    pub z_top: f64,
}

/// Distance from the hull to one arm face at arm angle `open_deg` (degrees
/// open from closed), vehicle axis at (x, y) and height offset dz (> 0:
/// vehicle above nominal). Negative = overlap.
pub fn try_hull_arm_distance(hull: &VehicleHull, arm: &ArmFace, open_deg: f64, x: f64, y: f64, dz: f64) -> Result<f64, InputError> {
    let vals = [hull.radius, hull.z_bottom, hull.z_top, arm.pivot[0], arm.pivot[1], arm.closed_yaw, arm.open_sign, arm.length, arm.z_bottom, arm.z_top, open_deg, x, y, dz];
    if !all_finite(vals.iter()) {
        return Err(InputError::NotFinite("hull or arm"));
    }
    if !(hull.radius > 0.0 && hull.z_top > hull.z_bottom && arm.length > 0.0 && arm.z_top > arm.z_bottom && arm.open_sign.abs() == 1.0) {
        return Err(InputError::OutOfDomain("hull or arm dimensions"));
    }
    let yaw = arm.closed_yaw + arm.open_sign * open_deg.to_radians();
    let (ax, ay) = (arm.pivot[0], arm.pivot[1]);
    let (dx, dy) = (math::cos(yaw) * arm.length, math::sin(yaw) * arm.length);
    // Closest point of the segment to the axis.
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (cx, cy) = (ax + t * dx - x, ay + t * dy - y);
    let horizontal = (cx * cx + cy * cy).sqrt() - hull.radius;
    let (hb, ht) = (hull.z_bottom + dz, hull.z_top + dz);
    let vertical = (arm.z_bottom - ht).max(hb - arm.z_top);
    let d = if vertical > 0.0 { if horizontal > 0.0 { (horizontal * horizontal + vertical * vertical).sqrt() } else { vertical } } else { horizontal };
    Ok(d)
}

/// The vehicle's path after a wave-off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Divert {
    /// Horizontal offset at the abort time [m] (x, y).
    pub offset0: [f64; 2],
    /// Horizontal acceleration away from the tower [m/s²] (x, y).
    pub accel: [f64; 2],
    /// Descent speed at the abort time [m/s] (> 0 downwards).
    pub descent_speed: f64,
    /// Constant deceleration of the descent [m/s²] (C32: Flight 7 measured).
    pub descent_decel: f64,
    /// Height above the catch point at the abort time [m].
    pub height0: f64,
}

impl Divert {
    /// Vehicle axis (x, y) and height offset dz at τ seconds after the abort.
    /// The descent stops when its speed reaches 0 (no climb is modelled).
    pub fn at(&self, tau: f64) -> (f64, f64, f64) {
        let x = self.offset0[0] + 0.5 * self.accel[0] * tau * tau;
        let y = self.offset0[1] + 0.5 * self.accel[1] * tau * tau;
        let t_stop = if self.descent_decel > 0.0 { self.descent_speed / self.descent_decel } else { f64::INFINITY };
        let te = tau.min(t_stop);
        let dz = self.height0 - (self.descent_speed * te - 0.5 * self.descent_decel * te * te);
        (x, y, dz)
    }
}

/// Smallest hull–arm distance over [0, `duration`] after an abort, sampled
/// every `dt` [s]; `arm_angle(τ)` gives each arm's opening (deg) at τ (the
/// C32 actuator model, arms commanded open at the abort). Returns the
/// distance and the time it occurs.
pub fn try_min_clearance(hull: &VehicleHull, arms: &[ArmFace], divert: &Divert, arm_angle: &dyn Fn(usize, f64) -> f64, duration: f64, dt: f64) -> Result<(f64, f64), InputError> {
    if !(duration > 0.0 && dt > 0.0 && duration.is_finite() && dt.is_finite()) {
        return Err(InputError::OutOfDomain("duration, dt"));
    }
    let vals = [divert.offset0[0], divert.offset0[1], divert.accel[0], divert.accel[1], divert.descent_speed, divert.descent_decel, divert.height0];
    if !all_finite(vals.iter()) {
        return Err(InputError::NotFinite("divert"));
    }
    let steps = (duration / dt).ceil() as usize;
    let mut best = (f64::INFINITY, 0.0);
    for k in 0..=steps {
        let tau = (k as f64 * dt).min(duration);
        let (x, y, dz) = divert.at(tau);
        for (i, a) in arms.iter().enumerate() {
            let d = try_hull_arm_distance(hull, a, arm_angle(i, tau), x, y, dz)?;
            if d < best.0 {
                best = (d, tau);
            }
        }
    }
    Ok(best)
}
