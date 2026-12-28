//! Propellant slosh: first lateral mode as an equivalent pendulum (spec §3.9 C).
//!
//! Natural frequency of mode (m, n) in an upright circular cylinder of radius
//! a, liquid depth h, flat bottom (Abramson, NASA SP-106, 1966, eq. 2.19,
//! report p. 22):
//!     ω² = (g / a) ξ tanh(ξ h / a)
//! where for the first antisymmetric mode ξ = ξ₁₁ is the first positive root
//! of J₁′(ξ) = 0 (SP-106 lists ε₁ = 1.841). Here ξ₁₁ is computed from the
//! Bessel series rather than typed in.
//!
//! The pendulum length that reproduces this frequency is L = g / ω². Baffle
//! damping is a design parameter (spec §3.9 C), zero by default.
//!
//! Pendulum equation in the tank frame accelerating with axial g and lateral
//! a (C91, external audit #7): L θ̈ = −g sin θ − a cos θ − 2ζωL θ̇, so a
//! constant lateral acceleration gives the equilibrium tan θ = −a/g. The
//! length follows the liquid depth through [`SloshPendulum::set_depth`].

use crate::check::{self, InputError};
use crate::math::{cos, cosh, sin, sinh, tanh};

/// J₀ and J₁ by power series (accurate to double precision for |x| < 8).
fn bessel_j01(x: f64) -> (f64, f64) {
    let h = 0.5 * x;
    let h2 = h * h;
    let (mut j0, mut j1) = (0.0, 0.0);
    let mut t0 = 1.0; // (−1)^k (x/2)^{2k} / (k!)^2
    let mut t1 = h; // (−1)^k (x/2)^{2k+1} / (k! (k+1)!)
    for k in 0..40 {
        j0 += t0;
        j1 += t1;
        let kf = k as f64;
        t0 *= -h2 / ((kf + 1.0) * (kf + 1.0));
        t1 *= -h2 / ((kf + 1.0) * (kf + 2.0));
    }
    (j0, j1)
}

/// J₁′(x) = J₀(x) − J₁(x)/x.
fn bessel_j1_prime(x: f64) -> f64 {
    let (j0, j1) = bessel_j01(x);
    j0 - j1 / x
}

/// First positive root of J₁′ (computed once, then cached; external audit:
/// it used to be re-solved on every call).
pub fn xi11() -> f64 {
    static XI11: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *XI11.get_or_init(xi11_bisection)
}

/// Bisection for the first positive root of J₁′ on [1.5, 2.2].
fn xi11_bisection() -> f64 {
    let (mut lo, mut hi) = (1.5f64, 2.2f64);
    let flo = bessel_j1_prime(lo);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if (bessel_j1_prime(mid) > 0.0) == (flo > 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// First-mode natural circular frequency ω [rad/s] (SP-106 eq. 2.19).
pub(crate) fn first_mode_omega(g: f64, radius: f64, depth: f64) -> f64 {
    let xi = xi11();
    (g / radius * xi * tanh(xi * depth / radius)).sqrt()
}

/// Equivalent pendulum for the first slosh mode.
#[derive(Clone, Copy, Debug)]
pub struct SloshPendulum {
    /// Pendulum length [m].
    pub length: f64,
    /// Damping ratio (design parameter, baffles).
    pub zeta: f64,
    /// Deflection angle [rad] and its rate [rad/s].
    pub theta: f64,
    pub theta_dot: f64,
}

impl SloshPendulum {
    /// Pendulum tuned to the first mode of a cylinder under axial acceleration `g`.
    pub(crate) fn for_cylinder(g: f64, radius: f64, depth: f64, zeta: f64) -> Self {
        let w = first_mode_omega(g, radius, depth);
        Self { length: g / (w * w), zeta, theta: 0.0, theta_dot: 0.0 }
    }

    /// Re-tune the length to the current liquid depth (the depth falls as
    /// the tank drains; external audit: the length was frozen at construction).
    /// Returns an error (and keeps the old length) for a non-positive or
    /// non-finite g, radius or depth, where the length would be infinite or
    /// 0/0 (review 16 R16-3: an empty tank or zero acceleration has no
    /// pendulum mode).
    pub fn set_depth(&mut self, g: f64, radius: f64, depth: f64) -> Result<(), &'static str> {
        if !(g > 0.0 && radius > 0.0 && depth > 0.0) || !(g + radius + depth).is_finite() {
            return Err("slosh pendulum needs g, radius and depth > 0");
        }
        let w = first_mode_omega(g, radius, depth);
        let length = g / (w * w);
        if !length.is_finite() {
            return Err("slosh pendulum length not finite");
        }
        self.length = length;
        Ok(())
    }

    fn accel(&self, theta: f64, theta_dot: f64, g_axial: f64, a_lateral: f64) -> f64 {
        let w = (g_axial.max(0.0) / self.length).sqrt();
        -(g_axial / self.length) * sin(theta) - (a_lateral / self.length) * cos(theta) - 2.0 * self.zeta * w * theta_dot
    }

    /// RK4 step under axial acceleration `g_axial` and lateral tank acceleration `a_lateral`.
    pub(crate) fn step(&mut self, dt: f64, g_axial: f64, a_lateral: f64) {
        let (x0, v0) = (self.theta, self.theta_dot);
        let a1 = self.accel(x0, v0, g_axial, a_lateral);
        let (x1, v1) = (x0 + 0.5 * dt * v0, v0 + 0.5 * dt * a1);
        let a2 = self.accel(x1, v1, g_axial, a_lateral);
        let (x2, v2) = (x0 + 0.5 * dt * v1, v0 + 0.5 * dt * a2);
        let a3 = self.accel(x2, v2, g_axial, a_lateral);
        let (x3, v3) = (x0 + dt * v2, v0 + dt * a3);
        let a4 = self.accel(x3, v3, g_axial, a_lateral);
        self.theta = x0 + dt / 6.0 * (v0 + 2.0 * v1 + 2.0 * v2 + v3);
        self.theta_dot = v0 + dt / 6.0 * (a1 + 2.0 * a2 + 2.0 * a3 + a4);
    }
}

/// Checked [`first_mode_omega`] (C113): g, radius and depth finite and > 0.
pub fn try_first_mode_omega(g: f64, radius: f64, depth: f64) -> Result<f64, InputError> {
    check::positive("g", g)?;
    check::positive("radius", radius)?;
    check::positive("depth", depth)?;
    let w = first_mode_omega(g, radius, depth);
    check::finite_result("first_mode_omega", [w].iter())?;
    Ok(w)
}

impl SloshPendulum {
    /// Checked [`SloshPendulum::for_cylinder`]: as [`try_first_mode_omega`],
    /// damping ratio ≥ 0; the length must be finite and > 0.
    pub fn try_for_cylinder(g: f64, radius: f64, depth: f64, zeta: f64) -> Result<Self, InputError> {
        try_first_mode_omega(g, radius, depth)?;
        check::non_negative("zeta", zeta)?;
        let p = Self::for_cylinder(g, radius, depth, zeta);
        check::finite_result("for_cylinder", [p.length].iter())?;
        if !(p.length > 0.0) {
            return Err(InputError::NonFiniteResult("for_cylinder"));
        }
        Ok(p)
    }

    /// Checked [`SloshPendulum::step`]: pendulum length > 0, ζ ≥ 0, angles
    /// finite, dt > 0, accelerations finite; on error the pendulum is unchanged.
    pub fn try_step(&mut self, dt: f64, g_axial: f64, a_lateral: f64) -> Result<(), InputError> {
        check::positive("pendulum.length", self.length)?;
        check::non_negative("pendulum.zeta", self.zeta)?;
        check::finite("pendulum.theta", self.theta)?;
        check::finite("pendulum.theta_dot", self.theta_dot)?;
        check::positive("dt", dt)?;
        check::finite("g_axial", g_axial)?;
        check::finite("a_lateral", a_lateral)?;
        let mut n = *self;
        n.step(dt, g_axial, a_lateral);
        check::finite_result("slosh step", [n.theta, n.theta_dot].iter())?;
        *self = n;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// C110 (D-34): SP-106 Table 6.1, pendulum analogy for a flat-bottomed upright
// circular cylinder (first mode), for coupling into the 6DOF body
// (physics::slosh_coupling). New items only; nothing above changes.
//
// Source: F. T. Dodge, ch. 6 of NASA SP-106 (H. N. Abramson, ed., 1966,
// NTRS 19670006555), Table 6.1 "Model Parameters for Cylindrical Tank",
// printed p. 204 (PDF p. 208), with Fig. 6.4 (same page) for the datum: the
// depths l₁ (pendulum hinge) and l₀ (fixed mass) are measured downward from
// the undisturbed free surface. As printed (d = diameter, h = liquid depth,
// m_T = ¼πρd²h):
//   L₁ = (d/3.68) coth(3.68 h/d)
//   m₁ = m_T (d/(4.4 h)) tanh(3.68 h/d),  m₀ = m_T − m₁
//   l₁ = −(d/7.36) csch(7.36 h/d)
//   l₀ = (m_T/m₀)[h/2 − d²/(8h)] − (l₁ + L₁) m₁/m₀
//   I₀ + m₀l₀² + m₁(l₁ + N L₁)² = I_rigid + m_T(h/2)² − (m_T d²/8)[1.995 − (d/h)(1.07 cosh(3.68 h/d) − 1.07)/sinh(3.68 h/d)]
//   I_rigid = m_T d²[(1/12)(h/d)² + 1/16], N = 1 for the pendulum model.
// The square on (l₁ + N L₁) is not printed; it is put in because every
// other term is a moment of inertia 【推導】. The table's own caption says
// its m₀, l₀ and I₀ keep the liquid's centre of gravity only when all modal
// masses are present, so the one-pendulum model's centre of gravity is
// slightly displaced (p. 203). L₁ gives g/L₁ = (2g/d)(1.84) tanh(3.68 h/d),
// the first-mode frequency of eq. 2.58c with ε₁ = 1.841 rounded (C110 checks).

/// SP-106 Table 6.1 coefficient 3.68 (≈ 2ε₁, ε₁ = 1.841 the first root of J₁′).
const T61_K: f64 = 3.68;
/// SP-106 Table 6.1 coefficient 4.4 in m₁ (≈ ε₁(ε₁² − 1)).
const T61_M: f64 = 4.4;
/// SP-106 Table 6.1 coefficient 7.36 in l₁ (= 2 × 3.68).
const T61_L: f64 = 7.36;
/// SP-106 Table 6.1 coefficients in the I₀ relation.
const T61_I1: f64 = 1.995;
const T61_I2: f64 = 1.07;

/// One-pendulum equivalent of a flat-bottomed cylinder (SP-106 Table 6.1).
/// Depths are measured downward from the undisturbed free surface [m].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderPendulumModel {
    /// Liquid mass m_T [kg].
    pub m_total: f64,
    /// Pendulum (sloshing) mass m₁ [kg].
    pub m1: f64,
    /// Fixed mass m₀ [kg].
    pub m0: f64,
    /// Pendulum length L₁ [m].
    pub length: f64,
    /// Hinge depth l₁ [m] (negative: above the free surface).
    pub hinge_depth: f64,
    /// Depth of the fixed mass l₀ [m].
    pub m0_depth: f64,
    /// Centroidal moment of inertia of the fixed mass about a transverse axis, I₀ [kg·m²].
    pub i0: f64,
}

/// SP-106 Table 6.1 for liquid density `rho` [kg/m³], tank diameter
/// `diameter` [m] and liquid depth `depth` [m]. Refused (C113) when an input
/// is not finite and > 0, or when the table gives a fixed mass or I₀ ≤ 0
/// (it does for shallow liquid, h/d of about 0.2: the table is then outside
/// the range where it describes a physical body).
pub fn try_cylinder_pendulum_model(rho: f64, diameter: f64, depth: f64) -> Result<CylinderPendulumModel, InputError> {
    check::positive("rho", rho)?;
    check::positive("diameter", diameter)?;
    check::positive("depth", depth)?;
    let (d, h) = (diameter, depth);
    let x = T61_K * h / d;
    let m_total = std::f64::consts::FRAC_PI_4 * rho * d * d * h;
    let t = tanh(x);
    let length = d / T61_K / t;
    let m1 = m_total * d / (T61_M * h) * t;
    let m0 = m_total - m1;
    let hinge_depth = -(d / T61_L) / sinh(T61_L * h / d);
    let quarter_h = 0.5 * 0.5 * h * h;
    let eighth_d2_over_h = 0.5 * 0.5 * 0.5 * d * d / h;
    let m0_depth = m_total / m0 * (0.5 * h - eighth_d2_over_h) - (hinge_depth + length) * m1 / m0;
    let i_rigid = m_total * d * d * (h * h / (d * d) / T61_TWELVE + 1.0 / T61_SIXTEEN);
    let bracket = T61_I1 - d / h * (T61_I2 * cosh(x) - T61_I2) / sinh(x);
    let rhs = i_rigid + m_total * quarter_h - m_total * d * d * 0.5 * 0.5 * 0.5 * bracket;
    let bob = hinge_depth + length;
    let i0 = rhs - m0 * m0_depth * m0_depth - m1 * bob * bob;
    check::finite_result("cylinder_pendulum_model", [length, m1, m0, hinge_depth, m0_depth, i0].iter())?;
    if !(m0 > 0.0) {
        return Err(InputError::OutOfDomain("cylinder_pendulum_model: m0 <= 0"));
    }
    if !(i0 > 0.0) {
        return Err(InputError::OutOfDomain("cylinder_pendulum_model: I0 <= 0"));
    }
    Ok(CylinderPendulumModel { m_total, m1, m0, length, hinge_depth, m0_depth, i0 })
}

/// 12 and 16 of I_rigid = m_T d²[(1/12)(h/d)² + 1/16] (SP-106 Table 6.1 caption).
const T61_TWELVE: f64 = 12.0;
const T61_SIXTEEN: f64 = 16.0;
