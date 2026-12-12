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

use super::check::{self, InputError};
use crate::math::{cos, sin, tanh};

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
