//! C110 (D-34): propellant slosh coupled back into the variable-mass 6DOF
//! rigid body (spec §16.9).
//!
//! Model. Each slosh mode of each tank is a spherical pendulum: a point mass
//! m on a massless rod of length L from a hinge fixed in the body, free in
//! both lateral directions, so the slosh is two-dimensional (planar and
//! rotary sloshing). NASA SP-106 (H. N. Abramson, ed., 1966, NTRS
//! 19670006555) ch. 6 (F. T. Dodge): Fig. 6.4, printed p. 204, and pp. 209-211,
//! the pendulum analogy for a cylindrical tank (parameters from
//! `fluid::slosh::try_cylinder_pendulum_model`, which says why Table 6.1 is
//! not used); Fig. 6.9 and eq. (6.17),
//! p. 207, the conical (spherical) pendulum for rotary sloshing. SP-106
//! p. 200: damping "can be treated by adding linear dashpots"; here a dashpot
//! of coefficient c [kg/s] acts on the bob's velocity relative to the tank.
//! The rigid part (structure plus the fixed liquid masses m₀ with their I₀)
//! is the `BodyState`, with the variable-mass rotation of C106 (D-27):
//! `VaryingInertia` (I and ᴮdI/dt about the rigid part's mass centre) and the
//! jet damping of a `JetExit` (Eke, NASA/CR-1998-208246 eq. 4.1, p. 41).
//!
//! Equations. Kane's equations with generalized speeds v (ECI velocity of
//! the rigid mass centre), ω (body rates) and, for pendulum i, the rates of
//! its two coordinates (x, y): the rod direction in body axes is
//! u = x e₁ + y e₂ + z n, z = √(1 − x² − y²), with n the rest direction
//! (hinge to bob when the slosh is at rest) and e₁, e₂ ⟂ n. With
//! s = h + L u (bob position from the rigid mass centre, body axes),
//! J = ∂u/∂(x, y) and a = a_v − s × ω̇ + L J q̈ + c,
//! c = ω × (ω × s) + 2 ω × (L J q̇) + L J̇ q̇ (body axes):
//!   (M + Σm) a_v + Σ m(−[s]× ω̇ + L J q̈) = F + (M + Σm) g − Σ m c
//!   I ω̇ + Σ m s × (a_v − [s]× ω̇ + L J q̈) = τ − ω × Iω − İω − Dω + Σ m s × (g − c)
//!   m L Jᵀ(a_v − [s]× ω̇ + L J q̈) = m L Jᵀ(g − c) − c_d L² JᵀJ q̇
//! (one row block per pendulum), a symmetric positive-definite system solved
//! by Cholesky. F and τ act on the rigid part (F through its mass centre);
//! `Loads::accel_eci` (gravity) acts on every mass. These follow from the
//! momentum balances, which C110 checks against the integrated motion:
//!   dP/dt = F + (M + Σm) g + Ṁ v,  P = M v + Σ m v_i
//!   dH_O/dt = r × F + Rτ − R D ω + r × M g + Σ p_i × m g + Ṁ r × v,
//!   H_O = r × M v + R I ω + Σ m p_i × v_i
//!   dE/dt = F·v + τ·ω − Σ c_d |v_rel|²  (constant I, Ṁ = 0),
//!   E = ½M|v|² + ½ωᵀIω + Σ ½m|v_i|² − g·(M r + Σ m p_i).
//! With no pendulums the derivative is `try_derivative_variable` itself.
//!
//! Not modelled here: the pendulum parameters changing as the tank drains
//! within one step (the caller sets them between steps, as for
//! `SloshPendulum::set_depth`), higher slosh modes beyond those the caller
//! lists, and wiring into `Sim::step` (C138).

use nalgebra::{DMatrix, DVector, Matrix3, Matrix3x2, Quaternion, Vector2, Vector3};

use super::rigid_body::{all_finite, state_values, try_derivative_variable, BodyDeriv, BodyState, InputError, JetExit, Loads, VaryingInertia};

/// One slosh pendulum fixed to the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SloshMass {
    /// Hinge position relative to the rigid part's mass centre, body axes [m].
    pub hinge: Vector3<f64>,
    /// Rest direction (hinge to bob with no slosh), body axes; normalised here.
    pub rest: Vector3<f64>,
    /// Rod length [m] (> 0).
    pub length: f64,
    /// Bob mass [kg] (> 0).
    pub mass: f64,
    /// Dashpot coefficient on the bob's velocity relative to the tank [kg/s] (≥ 0).
    pub damping: f64,
}

/// Pendulum coordinates: the rod direction is x e₁ + y e₂ + z n (see the module notes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SloshState {
    pub x: f64,
    pub y: f64,
    pub x_dot: f64,
    pub y_dot: f64,
}

/// Rigid part plus its slosh pendulums.
#[derive(Clone, Debug, PartialEq)]
pub struct CoupledState {
    pub body: BodyState,
    pub slosh: Vec<SloshState>,
}

/// Time derivative of a [`CoupledState`].
#[derive(Clone, Debug)]
pub struct CoupledDeriv {
    pub body: BodyDeriv,
    /// (ẋ, ẏ, ẍ, ÿ) per pendulum.
    pub slosh: Vec<[f64; 4]>,
}

fn finite_all<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if all_finite(xs) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

fn finite_result<'a, I: IntoIterator<Item = &'a f64>>(name: &'static str, xs: I) -> Result<(), InputError> {
    if all_finite(xs) { Ok(()) } else { Err(InputError::NonFiniteResult(name)) }
}

/// Damping coefficient c = 2ζ m √(g/L) [kg/s] that gives damping ratio ζ for a
/// pendulum of mass m and length L under acceleration g on a fixed hinge.
pub fn try_dashpot_for_ratio(zeta: f64, mass: f64, length: f64, g: f64) -> Result<f64, InputError> {
    finite_all("dashpot inputs", [zeta, mass, length, g].iter())?;
    if !(zeta >= 0.0 && mass > 0.0 && length > 0.0 && g > 0.0) {
        return Err(InputError::OutOfDomain("dashpot: zeta >= 0, mass, length, g > 0"));
    }
    Ok(2.0 * zeta * mass * (g / length).sqrt())
}

impl SloshMass {
    /// Checked pendulum: finite, length and mass > 0, damping ≥ 0, non-zero rest direction.
    pub fn check(&self) -> Result<(), InputError> {
        let (h, r) = (&self.hinge, &self.rest);
        finite_all("slosh mass", &[h.x, h.y, h.z, r.x, r.y, r.z, self.length, self.mass, self.damping])?;
        if !(self.length > 0.0) {
            return Err(InputError::OutOfDomain("slosh.length"));
        }
        if !(self.mass > 0.0) {
            return Err(InputError::OutOfDomain("slosh.mass"));
        }
        if !(self.damping >= 0.0) {
            return Err(InputError::OutOfDomain("slosh.damping"));
        }
        if !(r.norm_squared() > 0.0) {
            return Err(InputError::OutOfDomain("slosh.rest"));
        }
        Ok(())
    }

    /// (n, e₁, e₂): rest direction and two lateral unit vectors, right-handed
    /// (e₁ × e₂ = n). e₁ is built from the body axis least aligned with n.
    pub fn frame(&self) -> (Vector3<f64>, Vector3<f64>, Vector3<f64>) {
        let n = self.rest / self.rest.norm();
        let a = if n.x.abs() <= n.y.abs() && n.x.abs() <= n.z.abs() {
            Vector3::x()
        } else if n.y.abs() <= n.z.abs() {
            Vector3::y()
        } else {
            Vector3::z()
        };
        let e1 = (a - n * a.dot(&n)).normalize();
        let e2 = n.cross(&e1);
        (n, e1, e2)
    }
}

/// Kinematics of one pendulum in body axes.
struct Kin {
    /// Bob position from the rigid mass centre.
    s: Vector3<f64>,
    /// L J (3 × 2).
    lj: Matrix3x2<f64>,
    /// Bob velocity relative to the tank, L J q̇.
    v_rel: Vector3<f64>,
    /// L J̇ q̇.
    lj_dot_qd: Vector3<f64>,
}

fn kinematics(p: &SloshMass, q: &SloshState) -> Result<Kin, InputError> {
    let (n, e1, e2) = p.frame();
    let z2 = 1.0 - q.x * q.x - q.y * q.y;
    if !(z2 > 0.0) {
        return Err(InputError::OutOfDomain("slosh angle: x^2 + y^2 >= 1 (rod at 90 deg)"));
    }
    let z = z2.sqrt();
    let u = e1 * q.x + e2 * q.y + n * z;
    let jx = e1 - n * (q.x / z);
    let jy = e2 - n * (q.y / z);
    let lj = Matrix3x2::from_columns(&[jx * p.length, jy * p.length]);
    let qd = Vector2::new(q.x_dot, q.y_dot);
    let s1 = q.x_dot * q.x_dot + q.y_dot * q.y_dot;
    let s2 = q.x * q.x_dot + q.y * q.y_dot;
    let lj_dot_qd = -n * (p.length * (s1 / z + s2 * s2 / (z2 * z)));
    Ok(Kin { s: p.hinge + u * p.length, lj, v_rel: lj * qd, lj_dot_qd })
}

fn skew(v: &Vector3<f64>) -> Matrix3<f64> {
    Matrix3::new(0.0, -v.z, v.y, v.z, 0.0, -v.x, -v.y, v.x, 0.0)
}

fn check_state(s: &CoupledState, masses: &[SloshMass]) -> Result<(), InputError> {
    s.body.check()?;
    if s.slosh.len() != masses.len() {
        return Err(InputError::OutOfDomain("slosh: one state per mass"));
    }
    for (p, q) in masses.iter().zip(s.slosh.iter()) {
        p.check()?;
        finite_all("slosh state", &[q.x, q.y, q.x_dot, q.y_dot])?;
    }
    Ok(())
}

fn check_inputs(s: &CoupledState, vi: &VaryingInertia, loads: &Loads, masses: &[SloshMass]) -> Result<(), InputError> {
    check_state(s, masses)?;
    finite_all("inertia", vi.inertia.as_slice())?;
    finite_all("inertia_inv", vi.inertia_inv.as_slice())?;
    finite_all("inertia_dot", vi.inertia_dot.as_slice())?;
    let (f, a, t) = (&loads.force_eci, &loads.accel_eci, &loads.torque_body);
    finite_all("loads", &[f.x, f.y, f.z, a.x, a.y, a.z, t.x, t.y, t.z, loads.mdot])
}

/// Checked coupled derivative (C110). See the module notes for the equations.
pub fn try_coupled_derivative(s: &CoupledState, vi: &VaryingInertia, loads: &Loads, exit: Option<&JetExit>, masses: &[SloshMass]) -> Result<CoupledDeriv, InputError> {
    check_inputs(s, vi, loads, masses)?;
    if masses.is_empty() {
        return Ok(CoupledDeriv { body: try_derivative_variable(&s.body, vi, loads, exit)?, slosh: Vec::new() });
    }
    let damping = match exit {
        Some(x) => x.try_damping_matrix(-loads.mdot)?,
        None => Matrix3::zeros(),
    };
    let att = s.body.try_attitude()?;
    let w = s.body.w;
    let g = att.inverse_transform_vector(&loads.accel_eci);
    let f = att.inverse_transform_vector(&loads.force_eci);
    let m = s.body.m;
    let n = masses.len();
    let dim = 6 + 2 * n;
    let mut a = DMatrix::<f64>::zeros(dim, dim);
    let mut b = DVector::<f64>::zeros(dim);
    let m_tot = m + masses.iter().map(|p| p.mass).sum::<f64>();
    let iw = vi.inertia * w;
    let mut r1 = f + g * m_tot;
    let mut r2 = vi.inertia_dot * w * -1.0 - w.cross(&iw) - damping * w + loads.torque_body;
    let mut m_tr = Matrix3::<f64>::zeros();
    let mut m_rr = vi.inertia;
    for (i, (p, q)) in masses.iter().zip(s.slosh.iter()).enumerate() {
        let k = kinematics(p, q)?;
        let sx = skew(&k.s);
        let c = w.cross(&w.cross(&k.s)) + w.cross(&k.v_rel) * 2.0 + k.lj_dot_qd;
        let mi = p.mass;
        m_tr -= sx * mi;
        m_rr -= sx * sx * mi;
        r1 -= c * mi;
        r2 += k.s.cross(&(g - c)) * mi;
        let col = 6 + 2 * i;
        let m_tq = k.lj * mi;
        let m_rq = sx * k.lj * mi;
        let m_qq = k.lj.transpose() * k.lj * mi;
        let r3 = k.lj.transpose() * (g - c) * mi - k.lj.transpose() * k.v_rel * p.damping;
        for r in 0..3 {
            for cc in 0..2 {
                a[(r, col + cc)] = m_tq[(r, cc)];
                a[(col + cc, r)] = m_tq[(r, cc)];
                a[(3 + r, col + cc)] = m_rq[(r, cc)];
                a[(col + cc, 3 + r)] = m_rq[(r, cc)];
            }
        }
        for r in 0..2 {
            for cc in 0..2 {
                a[(col + r, col + cc)] = m_qq[(r, cc)];
            }
            b[col + r] = r3[r];
        }
    }
    for r in 0..3 {
        for cc in 0..3 {
            a[(r, cc)] = if r == cc { m_tot } else { 0.0 };
            a[(r, 3 + cc)] = m_tr[(r, cc)];
            a[(3 + r, cc)] = m_tr[(cc, r)];
            a[(3 + r, 3 + cc)] = m_rr[(r, cc)];
        }
        b[r] = r1[r];
        b[3 + r] = r2[r];
    }
    let chol = a.cholesky().ok_or(InputError::OutOfDomain("coupled mass matrix not positive definite"))?;
    let z = chol.solve(&b);
    let a_v = Vector3::new(z[0], z[1], z[2]);
    let dw = Vector3::new(z[3], z[4], z[5]);
    let omega = Quaternion::new(0.0, w.x, w.y, w.z);
    let body = BodyDeriv { dr: s.body.v, dv: att.transform_vector(&a_v), dq: s.body.q * omega * 0.5, dw, dm: loads.mdot };
    let slosh: Vec<[f64; 4]> = s.slosh.iter().enumerate().map(|(i, q)| [q.x_dot, q.y_dot, z[6 + 2 * i], z[7 + 2 * i]]).collect();
    finite_result("coupled derivative", z.iter())?;
    Ok(CoupledDeriv { body, slosh })
}

impl CoupledState {
    /// `self + h d`.
    fn add_scaled(&self, d: &CoupledDeriv, h: f64) -> Self {
        let body = self.body.add_scaled(&d.body, h);
        let slosh = self
            .slosh
            .iter()
            .zip(d.slosh.iter())
            .map(|(q, e)| SloshState { x: q.x + h * e[0], y: q.y + h * e[1], x_dot: q.x_dot + h * e[2], y_dot: q.y_dot + h * e[3] })
            .collect();
        Self { body, slosh }
    }

    /// Bob position in ECI [m] for each pendulum.
    pub fn try_bob_positions(&self, masses: &[SloshMass]) -> Result<Vec<Vector3<f64>>, InputError> {
        check_state(self, masses)?;
        let att = self.body.try_attitude()?;
        masses.iter().zip(self.slosh.iter()).map(|(p, q)| Ok(self.body.r + att.transform_vector(&kinematics(p, q)?.s))).collect()
    }

    /// Bob velocity in ECI [m/s] for each pendulum.
    pub fn try_bob_velocities(&self, masses: &[SloshMass]) -> Result<Vec<Vector3<f64>>, InputError> {
        check_state(self, masses)?;
        let att = self.body.try_attitude()?;
        let w = self.body.w;
        masses
            .iter()
            .zip(self.slosh.iter())
            .map(|(p, q)| {
                let k = kinematics(p, q)?;
                Ok(self.body.v + att.transform_vector(&(w.cross(&k.s) + k.v_rel)))
            })
            .collect()
    }

    /// Linear momentum M v + Σ m v_i, ECI [kg·m/s].
    pub fn try_linear_momentum(&self, masses: &[SloshMass]) -> Result<Vector3<f64>, InputError> {
        let v = self.try_bob_velocities(masses)?;
        Ok(masses.iter().zip(v.iter()).fold(self.body.v * self.body.m, |acc, (p, vi)| acc + vi * p.mass))
    }

    /// Angular momentum about the ECI origin, r × M v + R I ω + Σ m p_i × v_i [kg·m²/s].
    pub fn try_angular_momentum(&self, inertia: &Matrix3<f64>, masses: &[SloshMass]) -> Result<Vector3<f64>, InputError> {
        finite_all("inertia", inertia.as_slice())?;
        let att = self.body.try_attitude()?;
        let p = self.try_bob_positions(masses)?;
        let v = self.try_bob_velocities(masses)?;
        let rigid = self.body.r.cross(&(self.body.v * self.body.m)) + att.transform_vector(&(inertia * self.body.w));
        Ok(masses.iter().zip(p.iter().zip(v.iter())).fold(rigid, |acc, (m, (pi, vi))| acc + pi.cross(vi) * m.mass))
    }

    /// Kinetic energy ½M|v|² + ½ωᵀIω + Σ ½m|v_i|² [J].
    pub fn try_kinetic_energy(&self, inertia: &Matrix3<f64>, masses: &[SloshMass]) -> Result<f64, InputError> {
        finite_all("inertia", inertia.as_slice())?;
        let v = self.try_bob_velocities(masses)?;
        let rigid = 0.5 * self.body.m * self.body.v.norm_squared() + 0.5 * self.body.w.dot(&(inertia * self.body.w));
        Ok(masses.iter().zip(v.iter()).fold(rigid, |acc, (p, vi)| acc + 0.5 * p.mass * vi.norm_squared()))
    }

    /// Power dissipated by the dashpots, Σ c |v_rel|² [W].
    pub fn try_dissipation(&self, masses: &[SloshMass]) -> Result<f64, InputError> {
        check_state(self, masses)?;
        masses.iter().zip(self.slosh.iter()).try_fold(0.0, |acc, (p, q)| Ok(acc + p.damping * kinematics(p, q)?.v_rel.norm_squared()))
    }

    fn values(&self) -> Vec<f64> {
        let mut v: Vec<f64> = state_values(&self.body).to_vec();
        for q in self.slosh.iter() {
            v.extend_from_slice(&[q.x, q.y, q.x_dot, q.y_dot]);
        }
        v
    }
}

/// One classical RK4 step of the coupled state (C110); `f(t, state)` gives
/// the derivative. The attitude quaternion is re-normalised afterwards, as
/// for `BodyState`; the pendulum coordinates need no projection.
pub fn try_coupled_rk4_step<F>(t: f64, s: &CoupledState, h: f64, mut f: F) -> Result<CoupledState, InputError>
where
    F: FnMut(f64, &CoupledState) -> Result<CoupledDeriv, InputError>,
{
    finite_all("t, h", [t, h].iter())?;
    let k1 = f(t, s)?;
    let k2 = f(t + 0.5 * h, &s.add_scaled(&k1, 0.5 * h))?;
    let k3 = f(t + 0.5 * h, &s.add_scaled(&k2, 0.5 * h))?;
    let k4 = f(t + h, &s.add_scaled(&k3, h))?;
    let mut out = s.add_scaled(&k1, h / 6.0);
    out = out.add_scaled(&k2, h / 3.0);
    out = out.add_scaled(&k3, h / 3.0);
    out = out.add_scaled(&k4, h / 6.0);
    out.body.normalize();
    finite_result("coupled rk4 step", out.values().iter())?;
    if !(out.body.m > 0.0) {
        return Err(InputError::OutOfDomain("coupled rk4 step: mass <= 0"));
    }
    Ok(out)
}
