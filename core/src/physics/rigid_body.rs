//! Variable-mass 6DOF rigid body (spec §3.2).
//!
//! Translation is integrated in ECI; rotation uses Euler's equations in the
//! body frame with a unit quaternion `q` that rotates body vectors into ECI.

use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};

/// Full state of one rigid body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState {
    /// Position of the centre of mass in ECI [m].
    pub r: Vector3<f64>,
    /// Velocity in ECI [m/s].
    pub v: Vector3<f64>,
    /// Attitude, body → ECI. Stored raw and re-normalised after each step.
    pub q: Quaternion<f64>,
    /// Angular velocity in body axes [rad/s].
    pub w: Vector3<f64>,
    /// Mass [kg].
    pub m: f64,
}

/// Time derivative of [`BodyState`].
#[derive(Clone, Copy, Debug)]
pub struct BodyDeriv {
    pub dr: Vector3<f64>,
    pub dv: Vector3<f64>,
    pub dq: Quaternion<f64>,
    pub dw: Vector3<f64>,
    pub dm: f64,
}

/// External loads acting on the body at a given instant.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loads {
    /// Total force in ECI [N] (gravity may instead be given as `accel_eci`).
    pub force_eci: Vector3<f64>,
    /// Mass-independent acceleration in ECI [m/s²], e.g. gravity.
    pub accel_eci: Vector3<f64>,
    /// Torque about the centre of mass in body axes [N·m].
    pub torque_body: Vector3<f64>,
    /// Mass flow rate [kg/s] (negative while burning propellant).
    pub mdot: f64,
}

impl BodyState {
    pub(crate) fn new(r: Vector3<f64>, v: Vector3<f64>, m: f64) -> Self {
        Self { r, v, q: Quaternion::identity(), w: Vector3::zeros(), m }
    }

    #[inline(always)]
    pub(crate) fn attitude(&self) -> UnitQuaternion<f64> {
        UnitQuaternion::from_quaternion(self.q)
    }

    /// `self + h * d`, used by the integrator stages.
    #[inline(always)]
    pub(crate) fn add_scaled(&self, d: &BodyDeriv, h: f64) -> Self {
        Self {
            r: self.r + d.dr * h,
            v: self.v + d.dv * h,
            q: self.q + d.dq * h,
            w: self.w + d.dw * h,
            m: self.m + d.dm * h,
        }
    }

    pub(crate) fn normalize(&mut self) {
        let n = self.q.norm();
        if n > 0.0 {
            self.q /= n;
        }
    }

    /// Rotational kinetic energy ½ ωᵀ I ω [J].
    pub(crate) fn rotational_energy(&self, inertia: &Matrix3<f64>) -> f64 {
        0.5 * self.w.dot(&(inertia * self.w))
    }

    /// Angular momentum about the centre of mass, in ECI [kg·m²/s].
    pub(crate) fn angular_momentum_eci(&self, inertia: &Matrix3<f64>) -> Vector3<f64> {
        self.attitude() * (inertia * self.w)
    }
}

/// Equations of motion: Newton for translation, Euler for rotation,
/// quaternion kinematics q̇ = ½ q ⊗ (0, ω).
#[inline(always)]
pub(crate) fn derivative(s: &BodyState, inertia: &Matrix3<f64>, inertia_inv: &Matrix3<f64>, loads: &Loads) -> BodyDeriv {
    let dv = loads.force_eci / s.m + loads.accel_eci;
    let iw = inertia * s.w;
    let dw = inertia_inv * (loads.torque_body - s.w.cross(&iw));
    let omega = Quaternion::new(0.0, s.w.x, s.w.y, s.w.z);
    let dq = s.q * omega * 0.5;
    BodyDeriv { dr: s.v, dv, dq, dw, dm: loads.mdot }
}

// ---------------------------------------------------------------------------
// C113: checked entry points. The unchecked functions above keep their
// signatures and results (the integrator and contact code call them); the
// `try_*` versions return an error instead of NaN or a silently accepted value.

/// Why a checked rigid-body entry point refused its arguments (C113).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// The named argument is NaN or ±∞.
    NotFinite(&'static str),
    /// The named argument is finite but outside the domain (mass ≤ 0, zero quaternion).
    OutOfDomain(&'static str),
    /// The arguments are valid but the result overflowed; nothing was changed.
    NonFiniteResult(&'static str),
}

/// True when every value is finite: one pass with no early exit, so the
/// compiler can check several values at once (C48: the checks run at every
/// RK4 stage, D-15).
#[inline(always)]
pub(crate) fn all_finite<'a, I: IntoIterator<Item = &'a f64>>(xs: I) -> bool {
    xs.into_iter().fold(true, |a, x| a & x.is_finite())
}

#[inline(always)]
fn finite_all<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if all_finite(xs) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

#[inline(always)]
fn finite_result<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if all_finite(xs) { Ok(()) } else { Err(InputError::NonFiniteResult(name)) }
}

#[inline(always)]
fn positive(name: &'static str, x: f64) -> Result<(), InputError> {
    finite_all(name, [x].iter())?;
    if x > 0.0 { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

/// The 14 numbers of a state, as one array for the finiteness checks (a
/// plain array is checked in one tight loop; a chain of iterators is not).
#[inline(always)]
pub(crate) fn state_values(s: &BodyState) -> [f64; 14] {
    let (r, v, q, w) = (&s.r, &s.v, &s.q.coords, &s.w);
    [r.x, r.y, r.z, v.x, v.y, v.z, q.x, q.y, q.z, q.w, w.x, w.y, w.z, s.m]
}

#[inline(always)]
fn deriv_values(d: &BodyDeriv) -> [f64; 14] {
    let (r, v, q, w) = (&d.dr, &d.dv, &d.dq.coords, &d.dw);
    [r.x, r.y, r.z, v.x, v.y, v.z, q.x, q.y, q.z, q.w, w.x, w.y, w.z, d.dm]
}

impl BodyState {
    /// Checked state: every component finite, mass > 0, attitude quaternion non-zero.
    #[inline(always)]
    pub fn check(&self) -> Result<(), InputError> {
        finite_all("state", &state_values(self))?;
        positive("state.m", self.m)?;
        // |q|² > 0 exactly when |q| > 0 (nalgebra's norm is the square root of it).
        if !(self.q.norm_squared() > 0.0) {
            return Err(InputError::OutOfDomain("state.q"));
        }
        Ok(())
    }

    /// Checked [`BodyState::new`].
    pub fn try_new(r: Vector3<f64>, v: Vector3<f64>, m: f64) -> Result<Self, InputError> {
        let s = Self::new(r, v, m);
        s.check()?;
        Ok(s)
    }

    /// Checked [`BodyState::attitude`]: a zero or non-finite quaternion has no attitude.
    pub fn try_attitude(&self) -> Result<UnitQuaternion<f64>, InputError> {
        finite_all("state.q", self.q.coords.iter())?;
        if !(self.q.norm() > 0.0) {
            return Err(InputError::OutOfDomain("state.q"));
        }
        let u = self.attitude();
        finite_result("attitude", u.coords.iter())?;
        Ok(u)
    }

    /// Checked [`BodyState::add_scaled`]: finite step; the result must keep mass > 0.
    pub fn try_add_scaled(&self, d: &BodyDeriv, h: f64) -> Result<Self, InputError> {
        self.check()?;
        finite_all("deriv", &deriv_values(d))?;
        finite_all("h", [h].iter())?;
        let n = self.add_scaled(d, h);
        finite_result("add_scaled", &state_values(&n))?;
        if !(n.m > 0.0) {
            return Err(InputError::OutOfDomain("add_scaled: mass ≤ 0"));
        }
        Ok(n)
    }

    /// Checked [`BodyState::normalize`]: a zero or non-finite quaternion
    /// cannot be normalised (the unchecked version leaves it as it is).
    pub fn try_normalize(&mut self) -> Result<(), InputError> {
        self.check()?;
        let mut n = *self;
        n.normalize();
        finite_result("normalize", n.q.coords.iter())?;
        *self = n;
        Ok(())
    }

    /// Checked [`BodyState::rotational_energy`].
    pub fn try_rotational_energy(&self, inertia: &Matrix3<f64>) -> Result<f64, InputError> {
        self.check()?;
        finite_all("inertia", inertia.as_slice())?;
        let e = self.rotational_energy(inertia);
        finite_result("rotational_energy", [e].iter())?;
        Ok(e)
    }

    /// Checked [`BodyState::angular_momentum_eci`].
    pub fn try_angular_momentum_eci(&self, inertia: &Matrix3<f64>) -> Result<Vector3<f64>, InputError> {
        self.check()?;
        finite_all("inertia", inertia.as_slice())?;
        let h = self.angular_momentum_eci(inertia);
        finite_result("angular_momentum_eci", h.iter())?;
        Ok(h)
    }
}

/// Checked [`derivative`]: state checked (mass > 0), inertia, inverse inertia and loads finite.
#[inline(always)]
pub fn try_derivative(s: &BodyState, inertia: &Matrix3<f64>, inertia_inv: &Matrix3<f64>, loads: &Loads) -> Result<BodyDeriv, InputError> {
    s.check()?;
    finite_all("inertia", inertia.as_slice())?;
    finite_all("inertia_inv", inertia_inv.as_slice())?;
    let (f, a, t) = (&loads.force_eci, &loads.accel_eci, &loads.torque_body);
    finite_all("loads", &[f.x, f.y, f.z, a.x, a.y, a.z, t.x, t.y, t.z, loads.mdot])?;
    let d = derivative(s, inertia, inertia_inv, loads);
    finite_result("derivative", &deriv_values(&d))?;
    Ok(d)
}

/// C92 (D-15): integrator and contact errors pass into the crate-wide checked
/// error (the same three kinds), so callers that use `crate::check::InputError`
/// can propagate them with `?`.
impl From<InputError> for crate::check::InputError {
    fn from(e: InputError) -> Self {
        match e {
            InputError::NotFinite(n) => crate::check::InputError::NotFinite(n),
            InputError::OutOfDomain(n) => crate::check::InputError::OutOfDomain(n),
            InputError::NonFiniteResult(n) => crate::check::InputError::NonFiniteResult(n),
        }
    }
}

// ---------------------------------------------------------------------------
// C106 (D-27): variable-mass rotation. New types and functions only: the
// fields of `BodyState` and `Loads`, and the signature and results of
// `derivative` and `try_derivative`, are unchanged (more than ten files use
// them; Duet.md D-27, 12/25 note).
//
// Source: F. O. Eke, "Dynamics of Variable Mass Systems", final technical
// report of NASA grant NAG-2-4003, University of California, Davis,
// NASA/CR-1998-208246, NTRS 19980210404, eq. (4.1), printed p. 41:
//
//   M = I·α + ω × I·ω + (ᴮdI/dt)·ω + ∫_B ρ [p × (ω × p)] (v_r·n) dS
//
// about the instantaneous mass centre, in the body frame B. Its assumptions
// (p. 40-41): the internal flow is axisymmetric and has no whirl, so the
// relative angular-momentum terms of eq. (3.12) vanish (eq. 3.17, p. 36).
// (ᴮdI/dt)·ω is the −İω term; the surface integral is the jet damping moment
// (p. 37, after eq. 3.18). For a circular exit of radius R with a uniform
// v_r·n, eq. (4.10) p. 43 gives it as −ṁ[(ℓ² + R²/4)(ω_x b₁ + ω_y b₂) +
// (R²/2) ω_z b₃] (ṁ < 0 while mass is lost, ℓ = distance from the mass
// centre to the exit plane on the axis). `JetExit::try_damping_matrix` is
// the same integral for an exit at any position and orientation:
//   ṁ_out [ (|c|² E − c cᵀ) + (R²/4)(E + n nᵀ) ],
// which reduces to eq. (4.10) for c = −ℓ b₃, n = b₃ (C106 checks this and
// checks the matrix against a direct quadrature of the integral).
// Translation is not changed: the thrust and any other force stay in
// `Loads::force_eci`, as for `try_derivative`.

/// Symmetric up to round-off of its own size (sums of parts round differently
/// in the two halves).
fn symmetric(m: &Matrix3<f64>) -> bool {
    (m - m.transpose()).abs().max() <= f64::EPSILON.sqrt() * m.abs().max()
}

/// Central inertia of a variable-mass body at one instant and its rate (C106).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaryingInertia {
    /// Inertia about the instantaneous mass centre, body axes [kg·m²].
    pub inertia: Matrix3<f64>,
    /// Inverse of `inertia` [1/(kg·m²)].
    pub inertia_inv: Matrix3<f64>,
    /// Rate of `inertia` seen in the body frame, ᴮdI/dt [kg·m²/s] (Eke eq. 4.1).
    pub inertia_dot: Matrix3<f64>,
}

impl VaryingInertia {
    /// Checked constructor: finite, symmetric (within round-off) and positive
    /// definite inertia, symmetric rate; the inverse is computed here.
    pub fn try_new(inertia: Matrix3<f64>, inertia_dot: Matrix3<f64>) -> Result<Self, InputError> {
        finite_all("inertia", inertia.as_slice())?;
        finite_all("inertia_dot", inertia_dot.as_slice())?;
        if !symmetric(&inertia) || inertia.cholesky().is_none() {
            return Err(InputError::OutOfDomain("inertia: not symmetric and positive definite"));
        }
        if !symmetric(&inertia_dot) {
            return Err(InputError::OutOfDomain("inertia_dot: not symmetric"));
        }
        let inertia_inv = inertia.try_inverse().ok_or(InputError::OutOfDomain("inertia: singular"))?;
        finite_result("inertia_inv", inertia_inv.as_slice())?;
        Ok(Self { inertia, inertia_inv, inertia_dot })
    }
}

/// A circular nozzle exit through which mass leaves the body (C106).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JetExit {
    /// Centre of the exit plane relative to the mass centre, body axes [m].
    pub centre: Vector3<f64>,
    /// Outward normal of the exit plane, body axes (normalised here; must be non-zero).
    pub normal: Vector3<f64>,
    /// Exit radius [m] (≥ 0).
    pub radius: f64,
}

impl JetExit {
    /// Checked exit: finite, radius ≥ 0, non-zero normal.
    pub fn check(&self) -> Result<(), InputError> {
        let (c, n) = (&self.centre, &self.normal);
        finite_all("exit", &[c.x, c.y, c.z, n.x, n.y, n.z, self.radius])?;
        if !(self.radius >= 0.0) {
            return Err(InputError::OutOfDomain("exit.radius"));
        }
        if !(n.norm_squared() > 0.0 && n.norm_squared().is_finite()) {
            return Err(InputError::OutOfDomain("exit.normal"));
        }
        Ok(())
    }

    /// Jet damping matrix D with jet damping moment = −D ω for a mass outflow
    /// rate `mdot_out` [kg/s] (> 0 while mass leaves; uniform v_r·n over the
    /// exit). See the section comment for the formula and its source. Mass
    /// coming in would turn the damping into driving: an error.
    pub fn try_damping_matrix(&self, mdot_out: f64) -> Result<Matrix3<f64>, InputError> {
        self.check()?;
        finite_all("mdot_out", [mdot_out].iter())?;
        if mdot_out < 0.0 {
            return Err(InputError::OutOfDomain("mdot_out < 0: mass coming in"));
        }
        let c = self.centre;
        let n = self.normal / self.normal.norm();
        let quarter_r2 = 0.5 * 0.5 * self.radius * self.radius;
        let e = Matrix3::identity();
        let d = (e * c.norm_squared() - c * c.transpose() + (e + n * n.transpose()) * quarter_r2) * mdot_out;
        finite_result("damping_matrix", d.as_slice())?;
        Ok(d)
    }
}

/// Checked variable-mass derivative (C106): translation and quaternion as in
/// [`try_derivative`]; rotation from Eke eq. (4.1):
///   I ω̇ = τ − ω × I ω − (ᴮdI/dt) ω − D ω,
/// with D from `exit` for a mass outflow of −`loads.mdot` (no exit: D = 0,
/// e.g. mass moving inside the body without leaving it). With
/// `inertia_dot = 0` and no exit the result equals `try_derivative` bit for bit.
pub fn try_derivative_variable(s: &BodyState, vi: &VaryingInertia, loads: &Loads, exit: Option<&JetExit>) -> Result<BodyDeriv, InputError> {
    s.check()?;
    finite_all("inertia", vi.inertia.as_slice())?;
    finite_all("inertia_inv", vi.inertia_inv.as_slice())?;
    finite_all("inertia_dot", vi.inertia_dot.as_slice())?;
    let (f, a, t) = (&loads.force_eci, &loads.accel_eci, &loads.torque_body);
    finite_all("loads", &[f.x, f.y, f.z, a.x, a.y, a.z, t.x, t.y, t.z, loads.mdot])?;
    let damping = match exit {
        Some(x) => x.try_damping_matrix(-loads.mdot)?,
        None => Matrix3::zeros(),
    };
    let dv = loads.force_eci / s.m + loads.accel_eci;
    let iw = vi.inertia * s.w;
    let extra = vi.inertia_dot * s.w + damping * s.w;
    let dw = vi.inertia_inv * (loads.torque_body - s.w.cross(&iw) - extra);
    let omega = Quaternion::new(0.0, s.w.x, s.w.y, s.w.z);
    let dq = s.q * omega * 0.5;
    let d = BodyDeriv { dr: s.v, dv, dq, dw, dm: loads.mdot };
    finite_result("derivative_variable", &deriv_values(&d))?;
    Ok(d)
}
