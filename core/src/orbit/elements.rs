//! Position and velocity ⇄ classical orbital elements (C115 part 0, Duet D-50).
//!
//! The algorithm is that of D. A. Vallado, *Fundamentals of Astrodynamics and
//! Applications*, Algorithms 9 (RV2COE) and 10 (COE2RV) (3rd ed., 2007,
//! pp. 121 and 126, Example 2-5, as the code's own reference lines give them;
//! the book itself was not read, 【找不到】 online), as written in the
//! author's companion code `rv2coe.m` and `coe2rv.m` (MATLAB, current 2019,
//! https://celestrak.org/software/vallado/matlab.zip, listed on
//! https://celestrak.org/software/vallado-sw.php for the fifth edition, 2022):
//! - h = r × v, n = k̂ × h, e = ((v² − μ/r) r − (r·v) v)/μ, p = h²/μ,
//!   a = −μ/(2ξ) with ξ = v²/2 − μ/r, cos i = h_z/h;
//! - Ω from n, ω from n and e, ν from e and r, each placed in [0, 2π) by the
//!   sign of n_y, e_z and r·v (here as atan2 of the signed sine and the
//!   cosine, the same angle without acos's √ε loss near 0 and π);
//! - the singular cases carry the angle that stays defined: circular inclined,
//!   the argument of latitude u (n to r); elliptical equatorial, the true
//!   longitude of periapsis ϖ (x̂ to e); circular equatorial, the true
//!   longitude λ (x̂ to r); for i > 90° the last two are measured the other way,
//!   as Vallado does.
//!
//! Transcendental functions go through `crate::math` (libm), as the
//! determinism lint requires (spec §11.4).
//!
//! Differences from the companion code, for this crate's rules: SI units (m,
//! m/s, m³/s²) and μ passed in; an undefined angle is `None` instead of the
//! code's 999999.1 marker, so no NaN or sentinel can leave; a parabolic orbit
//! has `a = None`; the singular-case tolerance is relative (see `TOL`) instead
//! of the code's absolute 1e-12 (on e, i and |n| in km units); invalid inputs (non-finite,
//! μ ≤ 0, r = 0, r ∥ v so that h = 0) are errors.

use crate::check::InputError;
use crate::math::{atan2, cos, sin};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use nalgebra::Vector3;

/// Tolerance for "e = 0", "i = 0 or π", "e = 1" and "n = 0": 4096 ulp of 1
/// (≈ 9.1e-13), the order of the rounding left in e, cos i and |n|/h after
/// the cross products and the sum in e (each a few tens of operations on
/// values of order 1 after scaling). Numerical, not physical.
const TOL: f64 = 4096.0 * f64::EPSILON;

/// Shape of the conic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conic {
    Elliptic,
    Parabolic,
    Hyperbolic,
}

/// Which angles are defined (Vallado's orbit types ei, ci, ee, ce).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geometry {
    /// Non-circular, inclined: Ω, ω, ν.
    Inclined,
    /// Circular (e = 0), inclined: Ω and the argument of latitude u.
    CircularInclined,
    /// Non-circular, equatorial (i = 0 or π): ϖ and ν.
    Equatorial,
    /// Circular and equatorial: the true longitude λ.
    CircularEquatorial,
}

/// Classical orbital elements. Angles in radians in [0, 2π) (i in [0, π]);
/// an angle the geometry leaves undefined is `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elements {
    /// Semi-latus rectum p = h²/μ [m].
    pub p: f64,
    /// Semi-major axis [m]; negative for a hyperbola, `None` for a parabola.
    pub a: Option<f64>,
    pub ecc: f64,
    pub incl: f64,
    pub raan: Option<f64>,
    pub argp: Option<f64>,
    pub nu: Option<f64>,
    /// Argument of latitude u = ω + ν (inclined orbits).
    pub arglat: Option<f64>,
    /// True longitude of periapsis ϖ (non-circular equatorial orbits).
    pub lonper: Option<f64>,
    /// True longitude λ (circular equatorial orbits).
    pub truelon: Option<f64>,
    pub conic: Conic,
    pub geometry: Geometry,
}

fn finite3(name: &'static str, x: &Vector3<f64>) -> Result<(), InputError> {
    if x.iter().all(|c| c.is_finite()) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

fn check_mu(mu: f64) -> Result<(), InputError> {
    if !mu.is_finite() {
        return Err(InputError::NotFinite("mu"));
    }
    if !(mu > 0.0) {
        return Err(InputError::OutOfDomain("mu"));
    }
    Ok(())
}

/// An angle in (−2π, 2π) placed in [0, 2π).
fn full_turn(x: f64) -> f64 {
    let y = if x < 0.0 { x + TAU } else { x };
    if y >= TAU { y - TAU } else { y }
}

/// Classical elements of the state (r [m], v [m/s]) about a body with
/// gravitational parameter μ [m³/s²].
pub fn try_rv_to_elements(r: &Vector3<f64>, v: &Vector3<f64>, mu: f64) -> Result<Elements, InputError> {
    finite3("r", r)?;
    finite3("v", v)?;
    check_mu(mu)?;
    let (rm, vm) = (r.norm(), v.norm());
    if !(rm > 0.0) {
        return Err(InputError::OutOfDomain("r = 0"));
    }
    let h = r.cross(v);
    let hm = h.norm();
    // h = 0: rectilinear motion, no orbital plane (also catches v = 0).
    if !(hm > TOL * rm * vm) || !(hm > 0.0) {
        return Err(InputError::OutOfDomain("r and v parallel (no orbital plane)"));
    }
    let n = Vector3::new(-h.y, h.x, 0.0);
    let nm = n.norm();
    let rdotv = r.dot(v);
    let e = ((vm * vm - mu / rm) * r - rdotv * v) / mu;
    let ecc = e.norm();
    let p = hm * hm / mu;
    let xi = vm * vm / 2.0 - mu / rm;
    let conic = if (ecc - 1.0).abs() <= TOL { Conic::Parabolic } else if ecc < 1.0 { Conic::Elliptic } else { Conic::Hyperbolic };
    let a = if conic == Conic::Parabolic { None } else { Some(-mu / (2.0 * xi)) };
    let incl = atan2((h.x * h.x + h.y * h.y).sqrt(), h.z);
    let circular = ecc <= TOL;
    let equatorial = incl <= TOL || (PI - incl) <= TOL || nm <= TOL * hm;
    let geometry = match (circular, equatorial) {
        (false, false) => Geometry::Inclined,
        (true, false) => Geometry::CircularInclined,
        (false, true) => Geometry::Equatorial,
        (true, true) => Geometry::CircularEquatorial,
    };
    let hh = h / hm;
    // Signed angle from a to b about ĥ, in [0, 2π): the same angle as
    // Vallado's acos plus sign test (n_y, e_z, r·v, r_z), whose signs agree
    // with (a × b)·ĥ in each case, but without acos's √ε loss near 0 and π.
    let turn = |a: &Vector3<f64>, b: &Vector3<f64>| full_turn(atan2(a.cross(b).dot(&hh), a.dot(b)));
    let raan = (!equatorial).then(|| full_turn(atan2(n.y, n.x)));
    let argp = (geometry == Geometry::Inclined).then(|| turn(&n, &e));
    let nu = (!circular).then(|| turn(&e, r));
    let arglat = (!equatorial).then(|| turn(&n, r));
    let retro = incl > FRAC_PI_2;
    let flip = |l: f64| if retro { full_turn(-l) } else { l };
    let lonper = (geometry == Geometry::Equatorial).then(|| flip(full_turn(atan2(e.y, e.x))));
    let truelon = (geometry == Geometry::CircularEquatorial).then(|| flip(full_turn(atan2(r.y, r.x))));
    let out = Elements { p, a, ecc, incl, raan, argp, nu, arglat, lonper, truelon, conic, geometry };
    let values = [Some(p), a, Some(ecc), Some(incl), raan, argp, nu, arglat, lonper, truelon];
    if values.iter().flatten().all(|x| x.is_finite()) { Ok(out) } else { Err(InputError::NonFiniteResult("rv_to_elements")) }
}

fn rot3(x: &Vector3<f64>, ang: f64) -> Vector3<f64> {
    let (s, c) = (sin(ang), cos(ang));
    Vector3::new(c * x.x + s * x.y, -s * x.x + c * x.y, x.z)
}

fn rot1(x: &Vector3<f64>, ang: f64) -> Vector3<f64> {
    let (s, c) = (sin(ang), cos(ang));
    Vector3::new(x.x, c * x.y + s * x.z, -s * x.y + c * x.z)
}

/// Position [m] and velocity [m/s] of the elements about μ [m³/s²]. The
/// angles each geometry needs must be present: Inclined Ω, ω, ν;
/// CircularInclined Ω, u; Equatorial ϖ, ν; CircularEquatorial λ.
pub fn try_elements_to_rv(el: &Elements, mu: f64) -> Result<(Vector3<f64>, Vector3<f64>), InputError> {
    check_mu(mu)?;
    if !(el.p.is_finite() && el.ecc.is_finite() && el.incl.is_finite()) {
        return Err(InputError::NotFinite("elements"));
    }
    if !(el.p > 0.0) || el.ecc < 0.0 || !(0.0..=PI).contains(&el.incl) {
        return Err(InputError::OutOfDomain("p, ecc or incl"));
    }
    let need = |x: Option<f64>, name: &'static str| -> Result<f64, InputError> {
        let x = x.ok_or(InputError::OutOfDomain(name))?;
        if x.is_finite() { Ok(x) } else { Err(InputError::NotFinite(name)) }
    };
    // For i = π the rotation by −i reverses the sense of the angles in the
    // plane, which is what rv_to_elements's 2π − ϖ and 2π − λ undo, so here,
    // as in coe2rv.m, ω = ϖ and ν = λ with no sign change.
    let (raan, argp, nu) = match el.geometry {
        Geometry::Inclined => (need(el.raan, "raan")?, need(el.argp, "argp")?, need(el.nu, "nu")?),
        Geometry::CircularInclined => (need(el.raan, "raan")?, 0.0, need(el.arglat, "arglat")?),
        Geometry::Equatorial => (0.0, need(el.lonper, "lonper")?, need(el.nu, "nu")?),
        Geometry::CircularEquatorial => (0.0, 0.0, need(el.truelon, "truelon")?),
    };
    let (s, c) = (sin(nu), cos(nu));
    let den = 1.0 + el.ecc * c;
    if !(den > 0.0) {
        return Err(InputError::OutOfDomain("nu beyond the hyperbola's asymptote"));
    }
    let rpqw = Vector3::new(el.p * c / den, el.p * s / den, 0.0);
    let k = (mu / el.p).sqrt();
    let vpqw = Vector3::new(-s * k, (el.ecc + c) * k, 0.0);
    let to_ijk = |x: &Vector3<f64>| rot3(&rot1(&rot3(x, -argp), -el.incl), -raan);
    let (r, v) = (to_ijk(&rpqw), to_ijk(&vpqw));
    if r.iter().chain(v.iter()).all(|x| x.is_finite()) { Ok((r, v)) } else { Err(InputError::NonFiniteResult("elements_to_rv")) }
}

/// Periapsis and apoapsis heights [m] above a sphere of radius `r_ref` [m]:
/// r_p − R = p/(1 + e) − R and r_a − R = p/(1 − e) − R; no apoapsis for
/// e ≥ 1.
pub fn try_apsis_heights(el: &Elements, r_ref: f64) -> Result<(f64, Option<f64>), InputError> {
    if !(el.p.is_finite() && el.ecc.is_finite() && r_ref.is_finite()) {
        return Err(InputError::NotFinite("p, ecc or r_ref"));
    }
    if !(el.p > 0.0) || el.ecc < 0.0 || !(r_ref > 0.0) {
        return Err(InputError::OutOfDomain("p, ecc or r_ref"));
    }
    let hp = el.p / (1.0 + el.ecc) - r_ref;
    let ha = (el.ecc < 1.0 && el.conic == Conic::Elliptic).then(|| el.p / (1.0 - el.ecc) - r_ref);
    Ok((hp, ha))
}
