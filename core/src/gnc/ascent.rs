//! Vacuum ascent guidance (spec §5.1, C49): closed-loop linear-tangent
//! steering with iterative targeting, in the spirit of Powered Explicit
//! Guidance (Jaggers 1977): every guidance cycle the steering parameters and
//! time-to-go are re-solved from the current state by predicting the burn to
//! cutoff, so the solution converges as cutoff approaches.
//!
//! Steering (local frame at the current state): thrust direction
//!   u(τ) ∝ ĥ + (a + b τ) r̂ + c n̂
//! with ĥ the in-plane horizontal, r̂ radial, n̂ the target-plane normal and τ
//! the time since the current cycle. Targets at cutoff: radius r_c, speed and
//! flight-path angle of the target orbit at r_c, and zero velocity across the
//! target plane. Unknowns (a, b, c, t_go) are found by Newton iteration with a
//! finite-difference Jacobian on an RK4 prediction of the burn.

use crate::check::{self, InputError};
use crate::env::earth::{ecef_to_geodetic, EGM2008_GM};
use crate::math::{acos, atan2, cos, sin};
use nalgebra::{Matrix4, Vector3, Vector4};

/// Largest number of RK4 steps a burn prediction may take (C113, numerical
/// guard, not physics): 10⁶ steps is 10⁵ s at dt = 0.1 s, far beyond any
/// burn, and stops a huge t or a tiny dt from running without end.
pub const MAX_PREDICT_STEPS: usize = 1_000_000;

/// Change of the cutoff radius [m] at which [`try_solve_at_height`] stops:
/// far inside the 1 m of ruling 40 section 5, so that a radius corrected at one
/// guidance cycle and not at the next moves the end state by no more.
pub const CUTOFF_RADIUS_TOL: f64 = 1e-3;

/// Largest number of solutions of [`try_solve_at_height`] (numerical guard;
/// the ellipsoid's radius changes by 0.3 % at most, so 2 to 3 suffice).
pub const MAX_HEIGHT_SOLVES: usize = 10;

#[derive(Clone, Copy, Debug)]
pub struct Vehicle {
    pub thrust: f64,
    pub mdot: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
    pub m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub r_apogee: f64,
    pub r_perigee: f64,
    pub inclination: f64,
    pub r_cutoff: f64,
}

impl Target {
    /// Speed and flight-path angle of the target orbit at r_cutoff (ascending).
    pub(crate) fn cutoff_conditions(&self) -> (f64, f64) {
        let a = 0.5 * (self.r_apogee + self.r_perigee);
        let v = (EGM2008_GM * (2.0 / self.r_cutoff - 1.0 / a)).sqrt();
        let h = (2.0 * EGM2008_GM * self.r_apogee * self.r_perigee / (self.r_apogee + self.r_perigee)).sqrt();
        let cos_g = (h / (self.r_cutoff * v)).min(1.0);
        (v, acos(cos_g))
    }

    /// Cutoff conditions as a [`Cutoff`] (ascending branch).
    // Only the in-crate C113 bit-for-bit check calls this now (D-10).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn cutoff(&self) -> Cutoff {
        let (v, gamma) = self.cutoff_conditions();
        Cutoff { r: self.r_cutoff, v, gamma }
    }
}

/// Burn-out conditions: radius [m], speed [m/s] and flight-path angle [rad],
/// any sign (external audit #2 / C88: non-zero and negative targets).
#[derive(Clone, Copy, Debug)]
pub struct Cutoff {
    pub r: f64,
    pub v: f64,
    pub gamma: f64,
}

/// Unit normal of the plane through `r` with inclination `inc`, chosen closest to the current angular momentum.
pub(crate) fn target_plane_normal(r: &Vector3<f64>, v: &Vector3<f64>, inc: f64) -> Vector3<f64> {
    // n = cos i ẑ + sin i (cos Ω e1 + sin Ω e2) with n·r = 0; solve for Ω numerically by bisection over two roots.
    let h = r.cross(v).normalize();
    let mut best = h;
    let mut best_dot = -2.0;
    let steps = 3600;
    let mut prev: Option<(f64, f64)> = None;
    for k in 0..=steps {
        let om = 2.0 * core::f64::consts::PI * k as f64 / steps as f64;
        let n = Vector3::new(sin(inc) * sin(om), -sin(inc) * cos(om), cos(inc));
        let f = n.dot(r);
        if let Some((po, pf)) = prev {
            if pf * f <= 0.0 {
                let (mut lo, mut hi, mut flo) = (po, om, pf);
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    let nm = Vector3::new(sin(inc) * sin(mid), -sin(inc) * cos(mid), cos(inc));
                    let fm = nm.dot(r);
                    if (fm < 0.0) == (flo < 0.0) { lo = mid; flo = fm } else { hi = mid }
                }
                let mid = 0.5 * (lo + hi);
                let nm = Vector3::new(sin(inc) * sin(mid), -sin(inc) * cos(mid), cos(inc));
                if nm.dot(&h) > best_dot {
                    best_dot = nm.dot(&h);
                    best = nm;
                }
            }
        }
        prev = Some((om, f));
    }
    best
}

fn accel(s: &State, u: &Vector3<f64>, veh: &Vehicle) -> Vector3<f64> {
    let rn = s.r.norm();
    -EGM2008_GM / (rn * rn * rn) * s.r + veh.thrust / s.m * u
}

/// Speed in the local horizontal plane with the part along the horizontal
/// projection of the plane normal `n` removed (`vr` = v·r̂).
fn horizontal_in_plane(v: &Vector3<f64>, r_hat: &Vector3<f64>, n: &Vector3<f64>, vr: f64) -> f64 {
    let v_hor = v - vr * r_hat;
    let n_hor = n - n.dot(r_hat) * r_hat;
    let nn = n_hor.norm();
    if nn == 0.0 {
        return v_hor.norm();
    }
    let n_hor = n_hor / nn;
    (v_hor - v_hor.dot(&n_hor) * n_hor).norm()
}

/// Steering direction at time τ into the cycle.
pub(crate) fn steer(frame: &(Vector3<f64>, Vector3<f64>, Vector3<f64>), p: &Vector4<f64>, tau: f64) -> Vector3<f64> {
    let (h, r, n) = frame;
    (h + (p[0] + p[1] * tau) * r + p[2] * n).normalize()
}

/// RK4 burn of duration `t` with fixed steering parameters; returns the cutoff state.
pub(crate) fn predict(s0: &State, frame: &(Vector3<f64>, Vector3<f64>, Vector3<f64>), p: &Vector4<f64>, t: f64, veh: &Vehicle, dt: f64) -> State {
    let n = (t / dt).ceil().max(1.0) as usize;
    let h = t / n as f64;
    let mut s = *s0;
    for i in 0..n {
        let tau = i as f64 * h;
        let f = |st: &State, tt: f64| {
            let u = steer(frame, p, tt);
            (st.v, accel(st, &u, veh), -veh.mdot)
        };
        let add = |st: &State, k: &(Vector3<f64>, Vector3<f64>, f64), c: f64| State { r: st.r + c * k.0, v: st.v + c * k.1, m: st.m + c * k.2 };
        let k1 = f(&s, tau);
        let k2 = f(&add(&s, &k1, 0.5 * h), tau + 0.5 * h);
        let k3 = f(&add(&s, &k2, 0.5 * h), tau + 0.5 * h);
        let k4 = f(&add(&s, &k3, h), tau + h);
        s = State {
            r: s.r + h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0),
            v: s.v + h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1),
            m: s.m + h / 6.0 * (k1.2 + 2.0 * k2.2 + 2.0 * k3.2 + k4.2),
        };
    }
    s
}

/// Local guidance frame (in-plane horizontal, radial, plane normal) at `s`.
pub(crate) fn frame(s: &State, n: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>, Vector3<f64>) {
    let r = s.r.normalize();
    let h = n.cross(&r).normalize();
    (h, r, *n)
}

fn residual_cutoff(c: &State, n: &Vector3<f64>, cut: &Cutoff) -> Vector4<f64> {
    let (v_t, g_t) = (cut.v, cut.gamma);
    let rn = c.r.norm();
    let vr = c.v.dot(&c.r) / rn;
    let vn = c.v.dot(n);
    // Horizontal in-plane speed: remove the radial component first, then the
    // component along the horizontal projection of n (external audit #2;
    // re-audit #18: n is not exactly horizontal when r·n ≠ 0).
    let vh = horizontal_in_plane(&c.v, &(c.r / rn), n, vr);
    let gamma = atan2(vr, vh);
    Vector4::new((rn - cut.r) / 1e3, (c.v.norm() - v_t) / 10.0, (gamma - g_t) * 100.0, vn / 10.0)
}

/// Physically derived starting point for [`solve`] (review 12 R12-1),
/// instead of fixed numbers: time-to-go from the rocket equation for the
/// speed still to gain, including the gravity loss of holding the radial
/// rate against (g − v_h²/r); radial tilt so that the mean radial thrust
/// acceleration supplies that loss plus the required change of radial
/// speed; out-of-plane tilt that removes the out-of-plane speed over the
/// burn (both as ratios to the horizontal speed change, the frame's
/// parametrisation); linear term zero. Iterated because the gravity loss
/// depends on the burn time.
// Only the in-crate C113 bit-for-bit check calls this now (D-10).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn initial_guess(s: &State, n: &Vector3<f64>, tgt: &Target, veh: &Vehicle) -> Vector4<f64> {
    initial_guess_cutoff(s, n, &tgt.cutoff(), veh)
}

/// As [`initial_guess`], for explicit burn-out conditions.
pub(crate) fn initial_guess_cutoff(s: &State, n: &Vector3<f64>, cut: &Cutoff, veh: &Vehicle) -> Vector4<f64> {
    let (v_t, g_t) = (cut.v, cut.gamma);
    let rn = s.r.norm();
    let vr = s.v.dot(&s.r) / rn;
    let vn = s.v.dot(n);
    let vh = horizontal_in_plane(&s.v, &(s.r / rn), n, vr);
    let (vh_t, vr_t) = (v_t * cos(g_t), v_t * sin(g_t));
    let ve = veh.thrust / veh.mdot;
    let r_mean = 0.5 * (rn + cut.r);
    let mut t = 0.5 * s.m / veh.mdot;
    let (mut tilt, mut side) = (0.0, 0.0);
    for _ in 0..20 {
        let g_net = EGM2008_GM / (r_mean * r_mean) - 0.25 * (vh + vh_t) * (vh + vh_t) / r_mean;
        let dvr = (vr_t - vr) + g_net * t;
        let dvh = vh_t - vh;
        let dvn = -vn;
        let dv = (dvr * dvr + dvh * dvh + dvn * dvn).sqrt();
        t = s.m / veh.mdot * (1.0 - crate::math::exp(-dv / ve));
        tilt = dvr / dvh.max(1.0);
        side = dvn / dvh.max(1.0);
    }
    Vector4::new(tilt, 0.0, side, t)
}

/// Solve steering parameters and time-to-go from state `s` (Newton, FD Jacobian).
// Only the in-crate C113 bit-for-bit check calls this now (D-10).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn solve(s: &State, n: &Vector3<f64>, tgt: &Target, veh: &Vehicle, guess: Vector4<f64>, dt: f64) -> Option<Vector4<f64>> {
    solve_cutoff(s, n, &tgt.cutoff(), veh, guess, dt)
}

/// As [`solve`], for explicit burn-out conditions (any flight-path angle).
pub(crate) fn solve_cutoff(s: &State, n: &Vector3<f64>, cut: &Cutoff, veh: &Vehicle, guess: Vector4<f64>, dt: f64) -> Option<Vector4<f64>> {
    let fr = frame(s, n);
    let mut p = guess;
    for _ in 0..50 {
        let f0 = residual_cutoff(&predict(s, &fr, &p, p[3], veh, dt), n, cut);
        if f0.norm() < 1e-9 {
            return Some(p);
        }
        let mut j = Matrix4::zeros();
        for k in 0..4 {
            let mut q = p;
            let h = if k == 3 { 1e-3 } else { 1e-6 };
            q[k] += h;
            let fk = residual_cutoff(&predict(s, &fr, &q, q[3], veh, dt), n, cut);
            j.set_column(k, &((fk - f0) / h));
        }
        let step = j.lu().solve(&(-f0))?;
        p += step;
        // C113: a Newton step to t_go ≤ 0 (or NaN) or to more than
        // MAX_PREDICT_STEPS prediction steps is a failed solve, not a hang.
        if !(p[3] > 0.0) || !((p[3] / dt).ceil() <= MAX_PREDICT_STEPS as f64) {
            return None;
        }
    }
    let f = residual_cutoff(&predict(s, &fr, &p, p[3], veh, dt), n, cut);
    if f.norm() < 1e-6 { Some(p) } else { None }
}

/// Apogee and perigee radii and inclination of the osculating orbit.
pub(crate) fn orbit(s: &State) -> (f64, f64, f64) {
    let h = s.r.cross(&s.v);
    let e_vec = s.v.cross(&h) / EGM2008_GM - s.r.normalize();
    let e = e_vec.norm();
    let p = h.norm_squared() / EGM2008_GM;
    (p / (1.0 - e), p / (1.0 + e), acos(h.z / h.norm()))
}

// ---------------------------------------------------------------------------
// C113: checked entry points. Each validates its arguments, calls the
// unchecked function above unchanged (so legal inputs give bit-identical
// results) and refuses a non-finite result instead of returning it.

fn check_state(s: &State) -> Result<(), InputError> {
    check::nonzero("state.r", &s.r)?;
    check::finite_all("state.v", s.v.iter())?;
    check::positive("state.m", s.m)
}

fn check_vehicle(veh: &Vehicle) -> Result<(), InputError> {
    check::non_negative("vehicle.thrust", veh.thrust)?;
    check::non_negative("vehicle.mdot", veh.mdot)
}

fn check_frame(fr: &(Vector3<f64>, Vector3<f64>, Vector3<f64>)) -> Result<(), InputError> {
    check::nonzero("frame.h", &fr.0)?;
    check::nonzero("frame.r", &fr.1)?;
    check::finite_all("frame.n", fr.2.iter())
}

fn check_cutoff(cut: &Cutoff) -> Result<(), InputError> {
    check::positive("cutoff.r", cut.r)?;
    check::non_negative("cutoff.v", cut.v)?;
    check::finite("cutoff.gamma", cut.gamma)
}

impl Target {
    fn check(&self) -> Result<(), InputError> {
        check::positive("target.r_perigee", self.r_perigee)?;
        check::positive("target.r_apogee", self.r_apogee)?;
        check::positive("target.r_cutoff", self.r_cutoff)?;
        check::finite("target.inclination", self.inclination)?;
        if self.r_apogee < self.r_perigee {
            return Err(InputError::OutOfDomain("target.r_apogee"));
        }
        Ok(())
    }

    /// Checked [`Target::cutoff_conditions`]: radii finite and > 0, apogee ≥
    /// perigee, and r_cutoff inside the ellipse's reach (otherwise v² < 0).
    pub fn try_cutoff_conditions(&self) -> Result<(f64, f64), InputError> {
        self.check()?;
        let (v, g) = self.cutoff_conditions();
        check::finite_result("cutoff_conditions", [v, g].iter())?;
        Ok((v, g))
    }

    /// Checked [`Target::cutoff`].
    pub fn try_cutoff(&self) -> Result<Cutoff, InputError> {
        let (v, gamma) = self.try_cutoff_conditions()?;
        Ok(Cutoff { r: self.r_cutoff, v, gamma })
    }
}

/// Checked [`target_plane_normal`]: r and r × v must be non-zero (the plane of motion must exist).
pub fn try_target_plane_normal(r: &Vector3<f64>, v: &Vector3<f64>, inc: f64) -> Result<Vector3<f64>, InputError> {
    check::nonzero("r", r)?;
    check::finite_all("v", v.iter())?;
    check::finite("inc", inc)?;
    check::nonzero("r x v", &r.cross(v))?;
    let n = target_plane_normal(r, v, inc);
    check::finite_result("target_plane_normal", n.iter())?;
    Ok(n)
}

/// Checked [`steer`]: the steering vector must have a direction.
pub fn try_steer(frame: &(Vector3<f64>, Vector3<f64>, Vector3<f64>), p: &Vector4<f64>, tau: f64) -> Result<Vector3<f64>, InputError> {
    check_frame(frame)?;
    check::finite_all("p", p.iter())?;
    check::finite("tau", tau)?;
    let u = steer(frame, p, tau);
    check::finite_result("steer", u.iter())?;
    Ok(u)
}

/// Checked [`predict`]: mass > 0, burn time ≥ 0, step dt > 0, and the burn
/// must not use up the whole mass (m − ṁ t > 0).
pub fn try_predict(s0: &State, frame: &(Vector3<f64>, Vector3<f64>, Vector3<f64>), p: &Vector4<f64>, t: f64, veh: &Vehicle, dt: f64) -> Result<State, InputError> {
    check_state(s0)?;
    check_frame(frame)?;
    check::finite_all("p", p.iter())?;
    check::non_negative("t", t)?;
    check_vehicle(veh)?;
    check::positive("dt", dt)?;
    if !((t / dt).ceil() <= MAX_PREDICT_STEPS as f64) {
        return Err(InputError::OutOfDomain("t / dt (more than MAX_PREDICT_STEPS)"));
    }
    if !(s0.m - veh.mdot * t > 0.0) {
        return Err(InputError::OutOfDomain("t (burn uses up the mass)"));
    }
    let s = predict(s0, frame, p, t, veh, dt);
    check::finite_result("predict", s.r.iter().chain(s.v.iter()).chain([s.m].iter()))?;
    Ok(s)
}

/// Checked [`frame`]: r and n must be non-zero and not parallel.
pub fn try_frame(s: &State, n: &Vector3<f64>) -> Result<(Vector3<f64>, Vector3<f64>, Vector3<f64>), InputError> {
    check_state(s)?;
    check::nonzero("n", n)?;
    let f = frame(s, n);
    check::finite_result("frame", f.0.iter().chain(f.1.iter()))?;
    Ok(f)
}

/// Checked [`initial_guess`].
pub fn try_initial_guess(s: &State, n: &Vector3<f64>, tgt: &Target, veh: &Vehicle) -> Result<Vector4<f64>, InputError> {
    try_initial_guess_cutoff(s, n, &tgt.try_cutoff()?, veh)
}

/// Checked [`initial_guess_cutoff`]: thrust and ṁ must be > 0 (exhaust speed thrust/ṁ).
pub fn try_initial_guess_cutoff(s: &State, n: &Vector3<f64>, cut: &Cutoff, veh: &Vehicle) -> Result<Vector4<f64>, InputError> {
    check_state(s)?;
    check::nonzero("n", n)?;
    check_cutoff(cut)?;
    check::positive("vehicle.thrust", veh.thrust)?;
    check::positive("vehicle.mdot", veh.mdot)?;
    let g = initial_guess_cutoff(s, n, cut, veh);
    check::finite_result("initial_guess", g.iter())?;
    Ok(g)
}

/// Checked [`solve`]: `Err` for illegal arguments, `Ok(None)` when Newton does not converge.
pub fn try_solve(s: &State, n: &Vector3<f64>, tgt: &Target, veh: &Vehicle, guess: Vector4<f64>, dt: f64) -> Result<Option<Vector4<f64>>, InputError> {
    try_solve_cutoff(s, n, &tgt.try_cutoff()?, veh, guess, dt)
}

/// As [`try_solve`], with the cutoff `height` [m] above the WGS84 ellipsoid
/// instead of at a fixed radius (ruling 40 section 5): the height is taken at
/// the predicted cutoff, `tgt.r_cutoff` (only a starting value) is corrected by
/// what is missing and the burn solved again, until the radius changes by less
/// than [`CUTOFF_RADIUS_TOL`]. Returns the solution and the target with the
/// radius it was solved for. The target orbit itself keeps its radii. The
/// height does not depend on the longitude, so the inertial position serves.
pub fn try_solve_at_height(s: &State, n: &Vector3<f64>, tgt: &Target, height: f64, veh: &Vehicle, guess: Vector4<f64>, dt: f64) -> Result<Option<(Vector4<f64>, Target)>, InputError> {
    check::finite("height", height)?;
    let (mut tgt, mut p) = (*tgt, guess);
    for _ in 0..MAX_HEIGHT_SOLVES {
        let Some(next) = try_solve(s, n, &tgt, veh, p, dt)? else { return Ok(None) };
        p = next;
        if !(s.m - veh.mdot * p[3] > 0.0) {
            return Ok(None);
        }
        let end = try_predict(s, &try_frame(s, n)?, &p, p[3], veh, dt)?;
        let change = height - ecef_to_geodetic(&end.r)?.h;
        if change.abs() < CUTOFF_RADIUS_TOL {
            return Ok(Some((p, tgt)));
        }
        tgt.r_cutoff += change;
    }
    Ok(None)
}

/// Checked [`solve_cutoff`].
pub fn try_solve_cutoff(s: &State, n: &Vector3<f64>, cut: &Cutoff, veh: &Vehicle, guess: Vector4<f64>, dt: f64) -> Result<Option<Vector4<f64>>, InputError> {
    check_state(s)?;
    check::nonzero("n", n)?;
    check_cutoff(cut)?;
    check::positive("vehicle.thrust", veh.thrust)?;
    check::positive("vehicle.mdot", veh.mdot)?;
    check::finite_all("guess", guess.iter())?;
    check::positive("dt", dt)?;
    check::nonzero("n x r", &n.cross(&s.r))?;
    if !(guess[3] > 0.0) {
        return Err(InputError::OutOfDomain("guess.t_go"));
    }
    if !((guess[3] / dt).ceil() <= MAX_PREDICT_STEPS as f64) {
        return Err(InputError::OutOfDomain("guess.t_go / dt (more than MAX_PREDICT_STEPS)"));
    }
    Ok(solve_cutoff(s, n, cut, veh, guess, dt).filter(|p| p.iter().all(|x| x.is_finite())))
}

/// Checked [`orbit`]: needs r ≠ 0 and a non-zero angular momentum; a
/// parabolic orbit (infinite apogee) is reported as a non-finite result.
pub fn try_orbit(s: &State) -> Result<(f64, f64, f64), InputError> {
    // The whole state is checked, the mass included, though orbit() ignores m.
    check_state(s)?;
    check::nonzero("r x v", &s.r.cross(&s.v))?;
    let o = orbit(s);
    check::finite_result("orbit", [o.0, o.1, o.2].iter())?;
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// External audit #2: the flight-path angle in the residual must be the
    /// true angle between the velocity and the local horizontal, also when it
    /// is large and the velocity has an out-of-plane part.
    #[test]
    fn residual_uses_the_true_flight_path_angle() {
        let tgt = Target { r_apogee: 6.6e6, r_perigee: 6.5e6, inclination: 0.0, r_cutoff: 6.55e6 };
        let (_, g_t) = tgt.cutoff_conditions();
        let n = Vector3::new(0.0, 0.0, 1.0);
        for gamma_deg in [0.5f64, 10.0, 35.0, 60.0] {
            let g = gamma_deg.to_radians();
            let s = State { r: Vector3::new(6.55e6, 0.0, 0.0), v: Vector3::new(2000.0 * crate::math::sin(g), 2000.0 * crate::math::cos(g), 150.0), m: 1.0 };
            let res = residual_cutoff(&s, &n, &tgt.cutoff());
            assert!((res[2] / 100.0 + g_t - g).abs() < 1e-12, "gamma {gamma_deg}");
        }
    }
}
