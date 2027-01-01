//! Three-degree-of-freedom entry over a rotating Earth (spec §16.3 C76).
//!
//! Point-mass motion written in the Earth-fixed (ECEF) frame, which rotates
//! about +Z at Ω (env::earth::WGS84_OMEGA):
//!   r' = v
//!   v' = a_aero + g(r) − 2 Ω×v − Ω×(Ω×r)
//! (Newton's second law in a rotating frame: Coriolis and centrifugal terms).
//! `v` is the Earth-relative velocity, which is also the airspeed when the
//! atmosphere co-rotates and there is no wind. Gravity is point mass + J2
//! (env::gravity::accel). Drag acts against v; lift acts perpendicular to v,
//! in the plane of v and the local vertical when the bank angle σ = 0, and is
//! rotated about v by σ (positive σ banks the lift toward v̂ × up, i.e. to the
//! right of the flight direction seen from above).
//!
//! The spherical-coordinate form of the same equations (Lu & Rao, AIAA
//! 2004-0702 eqs. 1–6) is cross-checked numerically in the C76 test.

use crate::check::{self, InputError};
use crate::env::earth::WGS84_OMEGA;
use crate::env::gravity;
use nalgebra::Vector3;

/// ECEF state: position [m] and Earth-relative velocity [m/s].
#[derive(Clone, Copy, Debug, Default)]
pub struct State3 {
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
}

/// Aerodynamic model of a lifting entry vehicle at fixed angle of attack.
#[derive(Clone, Copy, Debug)]
pub struct Aero3 {
    pub mass: f64,
    pub sref: f64,
    pub cl: f64,
    pub cd: f64,
}

/// Environment switches: `spin` scales the Earth rotation rate (1 = real
/// Earth, 0 = non-rotating) and `j2` scales the J2 term (1 = on, 0 = point
/// mass). The C76 test uses 0 to compare with the planar model and to check
/// the energy integral.
#[derive(Clone, Copy, Debug)]
pub struct Env3 {
    pub spin: f64,
    pub j2: f64,
}

/// Earth rotation vector [rad/s] (ECEF +Z), scaled by `spin`.
pub(crate) fn omega(spin: f64) -> Vector3<f64> {
    Vector3::new(0.0, 0.0, WGS84_OMEGA * spin)
}

/// Aerodynamic acceleration for density `rho` [kg/m³] and bank `sigma` [rad].
pub(crate) fn aero_accel(s: &State3, a: &Aero3, rho: f64, sigma: f64) -> Vector3<f64> {
    let vn = s.v.norm();
    if vn == 0.0 || rho == 0.0 {
        return Vector3::zeros();
    }
    let vh = s.v / vn;
    let up = s.r.normalize();
    let n = up - vh * up.dot(&vh);
    let nn = n.norm();
    let lift_dir = if nn > 0.0 {
        let n = n / nn;
        let side = vh.cross(&n);
        n * crate::math::cos(sigma) + side * crate::math::sin(sigma)
    } else {
        Vector3::zeros()
    };
    let q = 0.5 * rho * vn * vn;
    (lift_dir * a.cl - vh * a.cd) * (q * a.sref / a.mass)
}

/// State derivative. `rho_at(r)` returns the density at ECEF position r.
pub fn deriv<F: Fn(&Vector3<f64>) -> f64>(s: &State3, a: &Aero3, sigma: f64, env: Env3, rho_at: &F) -> State3 {
    let w = omega(env.spin);
    let g = gravity::point_mass(&s.r) + gravity::j2_perturbation(&s.r) * env.j2;
    let acc = aero_accel(s, a, rho_at(&s.r), sigma) + g - w.cross(&s.v) * 2.0 - w.cross(&w.cross(&s.r));
    State3 { r: s.v, v: acc }
}

/// One RK4 step of size `dt` [s].
pub(crate) fn step<F: Fn(&Vector3<f64>) -> f64>(s: &State3, a: &Aero3, sigma: f64, env: Env3, rho_at: &F, dt: f64) -> State3 {
    runge_kutta(s, dt, |s| deriv(s, a, sigma, env, rho_at))
}

/// One RK4 step with any derivative.
pub(crate) fn runge_kutta(s: &State3, dt: f64, rate: impl Fn(&State3) -> State3) -> State3 {
    runge_kutta_in_time(s, dt, |s, _| rate(s))
}

/// The same when the derivative also depends on the time since the step began.
pub(crate) fn runge_kutta_in_time(s: &State3, dt: f64, rate: impl Fn(&State3, f64) -> State3) -> State3 {
    let add = |s: &State3, k: &State3, h: f64| State3 { r: s.r + k.r * h, v: s.v + k.v * h };
    let k1 = rate(s, 0.0);
    let k2 = rate(&add(s, &k1, 0.5 * dt), 0.5 * dt);
    let k3 = rate(&add(s, &k2, 0.5 * dt), 0.5 * dt);
    let k4 = rate(&add(s, &k3, dt), dt);
    State3 {
        r: s.r + (k1.r + (k2.r + k3.r) * 2.0 + k4.r) * (dt / 6.0),
        v: s.v + (k1.v + (k2.v + k3.v) * 2.0 + k4.v) * (dt / 6.0),
    }
}

/// Jacobi-type energy in the rotating frame with point-mass gravity:
/// v²/2 − μ/r − |Ω×r|²/2, constant when there are no aerodynamic forces and
/// no J2 (the C76 test runs with Env3 { j2: 0 }).
pub(crate) fn jacobi_point_mass(s: &State3, spin: f64) -> f64 {
    let w = omega(spin);
    0.5 * s.v.norm_squared() - crate::env::earth::EGM2008_GM / s.r.norm() - 0.5 * w.cross(&s.r).norm_squared()
}

/// Position and Earth-relative velocity from geocentric latitude `lat`,
/// longitude `lon` [rad], radius `r` [m], speed `v` [m/s], flight-path angle
/// `gamma` and heading `psi` (from north, clockwise) [rad].
pub(crate) fn from_spherical(lat: f64, lon: f64, r: f64, v: f64, gamma: f64, psi: f64) -> State3 {
    use crate::math::{cos, sin};
    let up = Vector3::new(cos(lat) * cos(lon), cos(lat) * sin(lon), sin(lat));
    let east = Vector3::new(-sin(lon), cos(lon), 0.0);
    let north = up.cross(&east);
    let dir = up * sin(gamma) + (north * cos(psi) + east * sin(psi)) * cos(gamma);
    State3 { r: up * r, v: dir * v }
}

// ---------------------------------------------------------------------------
// C113: checked entry points (unchecked functions above unchanged).

pub(crate) fn check_state(s: &State3) -> Result<(), InputError> {
    check::nonzero("state.r", &s.r)?;
    check::finite_all("state.v", s.v.iter())
}

pub(crate) fn check_aero(a: &Aero3) -> Result<(), InputError> {
    check::positive("aero.mass", a.mass)?;
    check::non_negative("aero.sref", a.sref)?;
    check::finite("aero.cl", a.cl)?;
    check::non_negative("aero.cd", a.cd)
}

pub(crate) fn check_env(env: Env3) -> Result<(), InputError> {
    check::finite("env.spin", env.spin)?;
    check::finite("env.j2", env.j2)
}

pub(crate) fn finite_state(name: &'static str, s: &State3) -> Result<(), InputError> {
    check::finite_result(name, s.r.iter().chain(s.v.iter()))
}

/// Checked [`omega`].
pub fn try_omega(spin: f64) -> Result<Vector3<f64>, InputError> {
    check::finite("spin", spin)?;
    Ok(omega(spin))
}

/// Checked [`aero_accel`]: density ≥ 0, mass > 0.
pub fn try_aero_accel(s: &State3, a: &Aero3, rho: f64, sigma: f64) -> Result<Vector3<f64>, InputError> {
    check_state(s)?;
    check_aero(a)?;
    check::non_negative("rho", rho)?;
    check::finite("sigma", sigma)?;
    let acc = aero_accel(s, a, rho, sigma);
    check::finite_result("aero_accel", acc.iter())?;
    Ok(acc)
}

/// Checked [`step`]: dt > 0; the density callback must return finite values ≥ 0.
pub fn try_step<F: Fn(&Vector3<f64>) -> f64>(s: &State3, a: &Aero3, sigma: f64, env: Env3, rho_at: &F, dt: f64) -> Result<State3, InputError> {
    check_state(s)?;
    check_aero(a)?;
    check::finite("sigma", sigma)?;
    check_env(env)?;
    check::positive("dt", dt)?;
    let bad = core::cell::Cell::new(false);
    let rho = |r: &Vector3<f64>| {
        let x = rho_at(r);
        if !(x.is_finite() && x >= 0.0) {
            bad.set(true);
        }
        x
    };
    let n = step(s, a, sigma, env, &rho, dt);
    if bad.get() {
        return Err(InputError::OutOfDomain("rho_at"));
    }
    finite_state("step", &n)?;
    Ok(n)
}

/// Checked [`jacobi_point_mass`].
pub fn try_jacobi_point_mass(s: &State3, spin: f64) -> Result<f64, InputError> {
    check_state(s)?;
    check::finite("spin", spin)?;
    let e = jacobi_point_mass(s, spin);
    check::finite_result("jacobi_point_mass", [e].iter())?;
    Ok(e)
}

/// Checked [`from_spherical`]: radius > 0, speed ≥ 0.
pub fn try_from_spherical(lat: f64, lon: f64, r: f64, v: f64, gamma: f64, psi: f64) -> Result<State3, InputError> {
    check::finite("lat", lat)?;
    check::finite("lon", lon)?;
    check::positive("r", r)?;
    check::non_negative("v", v)?;
    check::finite("gamma", gamma)?;
    check::finite("psi", psi)?;
    let s = from_spherical(lat, lon, r, v, gamma, psi);
    finite_state("from_spherical", &s)?;
    Ok(s)
}

// ---------------------------------------------------------------------------
// Entry guidance over the rotating Earth (C50, supervisor rulings 36 and 37).
// The planar model of `gnc::entry` misses the ground range by 100 km and more
// from entry interface to the flip once J2 and the rotation act (C50_rotation_
// model.rs), so the predictor–corrector of that file is repeated here on the
// vector model. Heights are above the WGS84 ellipsoid; range is the length of
// the ground track on a sphere of radius WGS84 a, the measure the target range
// is derived with.

use super::entry::DensityModel;
use crate::env::earth::{wgs84_b, WGS84_A};

/// Predictor time step [s], as in the planar guidance.
pub(crate) const PREDICTOR_STEP: f64 = 1.0;
/// Bisection steps of cos σ, as in the planar guidance.
pub(crate) const BISECTIONS: usize = 40;
/// Longest predicted flight [s]; more means the vehicle does not come down.
pub(crate) const MAX_FLIGHT_TIME: f64 = 20_000.0;

/// Height above the WGS84 ellipsoid [m], measured along the geocentric radius.
/// It differs from the geodetic height by less than 1 m below 130 km (C50).
pub fn ellipsoid_height(r: &Vector3<f64>) -> f64 {
    let n = r.norm();
    let (s, b) = (r.z / n, wgs84_b());
    // Ellipse radius at geocentric latitude: 1/ρ² = cos²/a² + sin²/b².
    n - 1.0 / ((1.0 - s * s) / (WGS84_A * WGS84_A) + s * s / (b * b)).sqrt()
}

/// Length on a sphere of radius WGS84 a of the ground track between two
/// nearby positions [m].
pub fn track_length(from: &Vector3<f64>, to: &Vector3<f64>) -> f64 {
    WGS84_A * from.cross(to).norm() / (from.norm() * to.norm())
}

/// End of an entry flight.
#[derive(Clone, Copy, Debug)]
pub struct FlipPoint {
    /// Ground-track length flown from the start state [m].
    pub range: f64,
    /// State at the flip altitude.
    pub state: State3,
    /// Flight time [s].
    pub time: f64,
}

/// Fly with constant bank `sigma` to the height `h_flip` [m]; density from
/// `atm` at the height above the ellipsoid.
pub fn try_predict(s0: &State3, a: &Aero3, sigma: f64, env: Env3, h_flip: f64, dt: f64, atm: &dyn DensityModel) -> Result<FlipPoint, InputError> {
    check_state(s0)?;
    check_aero(a)?;
    check_env(env)?;
    check::finite("sigma", sigma)?;
    check::finite("h_flip", h_flip)?;
    check::positive("dt", dt)?;
    let error = core::cell::Cell::new(None);
    let rho = |r: &Vector3<f64>| {
        atm.try_density(ellipsoid_height(r)).unwrap_or_else(|e| {
            error.set(Some(e));
            0.0
        })
    };
    let (mut s, mut h) = (*s0, ellipsoid_height(&s0.r));
    let (mut range, mut time) = (0.0, 0.0);
    while time < MAX_FLIGHT_TIME {
        let n = step(&s, a, sigma, env, &rho, dt);
        if let Some(e) = error.take() {
            return Err(e);
        }
        finite_state("predict", &n)?;
        let (h_next, leg) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
        if h_next <= h_flip {
            // Linear in height inside the last step; h > h_flip ≥ h_next.
            let f = ((h - h_flip) / (h - h_next)).clamp(0.0, 1.0);
            let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
            return Ok(FlipPoint { range: range + f * leg, state, time: time + f * dt });
        }
        (s, h) = (n, h_next);
        range += leg;
        time += dt;
    }
    Err(InputError::NonFiniteResult("predict: flip altitude not reached"))
}

/// Bank angle [rad] that makes the predicted ground range to `h_flip` equal
/// `target` [m from here]: bisection of cos σ in [0, 1], lift to the side
/// given by `side` (+1 or −1; no bank reversals). Out of reach on the long
/// side it returns full lift up, on the short side ±90°.
pub fn try_guidance(s: &State3, a: &Aero3, side: f64, env: Env3, target: f64, h_flip: f64, atm: &dyn DensityModel) -> Result<f64, InputError> {
    check::finite("target", target)?;
    if side != 1.0 && side != -1.0 {
        return Err(InputError::OutOfDomain("side"));
    }
    let bank = |c: f64| side * crate::math::acos(c);
    let range_at = |c: f64| try_predict(s, a, bank(c), env, h_flip, PREDICTOR_STEP, atm).map(|p| p.range);
    if range_at(1.0)? < target {
        return Ok(0.0);
    }
    if range_at(0.0)? > target {
        return Ok(bank(0.0));
    }
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..BISECTIONS {
        let mid = 0.5 * (lo + hi);
        if range_at(mid)? < target { lo = mid } else { hi = mid }
    }
    Ok(bank(0.5 * (lo + hi)))
}
