//! C115 part 0 (Duet D-50) — position and velocity ⇄ classical orbital elements.
//! Pass:
//!  1. The 20 states of D. A. Vallado's companion script `ex2_5.m` ("this file
//!     demonstrates example 2-5. it also includes some stressing cases for the
//!     coe and rv conversions for all orbit types"; MATLAB code for
//!     *Fundamentals of Astrodynamics and Applications*,
//!     https://celestrak.org/software/vallado/matlab.zip, current 16 Feb 2019)
//!     go r, v → elements → r, v with |Δr| ≤ 1e-12 |r| and |Δv| ≤ 1e-12 |v|.
//!     Threshold 【推導】: each way is a few tens of operations rounding by at
//!     most one ulp (ε = 2.2e-16), so ~50 ε ≈ 1e-14; the angles are taken with
//!     atan2, so near-circular and near-equatorial states lose nothing to
//!     acos near 0 and π, and the split of u or ϖ into ω and ν, ill-
//!     conditioned there, cancels in the rotation back; the far hyperbolic
//!     state amplifies an error in ν by r/p ≈ 50 (|dr/dν| = r e sin ν/(1 + e
//!     cos ν)). 50 ε × 50 ≈ 6e-13, so 1e-12. The worst measured is printed.
//!     (The script's own test is |Δr| > 0.01 km.)
//!  2. The cases whose answer the script states in its comments (where the
//!     state's e ≈ 1e-9 exceeds the script's own small = 1e-12, the orbit type
//!     is the one rv2coe.m also gives, and the stated angle is checked as
//!     u = ω + ν or λ = ϖ + ν): circular inclined u = 45° and 315°, elliptical equatorial ϖ = 20° and 240°,
//!     circular equatorial λ = 65° (prograde and i = 180°), each to 1e-8 rad,
//!     with the orbit type the comment names. Threshold 【推導】: the states
//!     carry the rounding of the elements they were made from (the w = 20
//!     state has e = 0.199999999, 1e-9 from 0.2), and a change δe in the
//!     eccentricity vector turns ϖ by at most δe/e ≈ 5e-9 rad; the script does
//!     not say how precisely its states were made, and the largest offset
//!     measured is printed (7e-9 rad for w = 240).
//!  3. Physics checks independent of the algorithm: a = −μ/(2ξ), p = h²/μ,
//!     r_p = p/(1 + e) equals the state's |r| at ν = 0, and the elements of an
//!     analytic circular orbit are e = 0, a = R.
//!  4. Example 2-5 of the book itself (3rd ed., 2007; rv2coe.m and coe2rv.m
//!     cite it with Algorithm 9 on p. 121 and Algorithm 10 on p. 126):
//!     【找不到】 — the book is not online and its printed elements could not
//!     be read; the script holds only the example's input state, which case 1
//!     uses. **The condition "equal to the digits printed in the book" is NOT
//!     met**, and stays open until the book is found. For comparison only, not
//!     a threshold: values 【二手】 quoted from example 2.5 by the open-source
//!     test file poliastro `test_orbit.py`, beside the supervisor's own
//!     recomputation (docs/duet-review/D-50-review-1.md):
//!       p 11,067.79 km (11,067.798), e 0.832853 (0.832853), i 87.870°
//!       (87.8691°), Ω 227.89° (227.8983°), ω 53.38° (53.3849°), ν 92.335°
//!       (92.3352°).
//!     The inclination differs by 0.0009°, more than half a unit of the digits
//!     quoted; rounded intermediate values in the book would explain it, but
//!     the book was not read.
//!  5. Invalid inputs are errors and no element is NaN.
//! μ = 3.986004415e14 m³/s² (env::earth::EGM2008_GM, the same value as the
//! script's mu = 398600.4415 km³/s²); the script's states are in km and km/s.

use nalgebra::Vector3;
use starship_core::env::earth::{EGM2008_GM, WGS84_A};
use starship_core::orbit::{try_apsis_heights, try_elements_to_rv, try_rv_to_elements, Conic, Elements, Geometry};

const MU: f64 = EGM2008_GM;
// Canonical units of the script: r × 6378.137 km, v × 7.905366149846 km/s.
const RE_KM: f64 = 6378.137;
const VU: f64 = 7.905366149846;

fn km(x: [f64; 3]) -> Vector3<f64> {
    Vector3::new(x[0], x[1], x[2]) * 1000.0
}

/// The 20 states of ex2_5.m (r km, v km/s), in its order.
fn cases() -> Vec<(&'static str, Vector3<f64>, Vector3<f64>)> {
    let c = |r: [f64; 3], v: [f64; 3]| (km([r[0] * RE_KM, r[1] * RE_KM, r[2] * RE_KM]), km([v[0] * VU, v[1] * VU, v[2] * VU]));
    let ex = (km([6524.834, 6862.875, 6448.296]), km([4.901327, 5.533756, -1.976341]));
    let mut out = vec![("example 2-5", ex.0, ex.1), ("example 2-5", ex.0, ex.1)];
    let canon = [
        ("elliptical", [1.1372844, -1.0534274, -0.8550194], [0.6510489, 0.4521008, 0.0381088]),
        ("elliptical", [1.0561942, -0.8950922, -0.0823703], [-0.5981066, -0.6293575, 0.1468194]),
        ("near circular inclined", [-0.4222777, 1.0078857, 0.7041832], [-0.5002738, -0.5415267, 0.4750788]),
        ("near circular inclined", [-0.7309361, -0.6794646, -0.8331183], [-0.6724131, 0.0341802, 0.5620652]),
    ];
    for (n, r, v) in canon {
        let (r, v) = c(r, v);
        out.push((n, r, v));
    }
    let direct = [
        ("circular inclined u = 45", [-2693.34555010128, 6428.43425355863, 4491.37782050409], [-3.95484712246016, -4.28096585381370, 3.75567104538731]),
        ("circular inclined u = 315", [-7079.68834483379, 3167.87718823353, -2931.53867301568], [1.77608080328182, 6.23770933190509, 2.45134017949138]),
        ("elliptical near equatorial", [21648.6109280739, -14058.7723188698, -0.0003598029], [2.16378060719980, 3.32694348486311, 0.00000004164788]),
        ("elliptical near equatorial", [7546.9914487222, 24685.1032834356, -0.0003598029], [3.79607016047138, -1.15773520476223, 0.00000004164788]),
        ("elliptical equatorial w = 20", [-22739.1086596208, -22739.1086596208, 0.0], [2.48514004188565, -2.02004112073465, 0.0]),
        ("elliptical equatorial w = 240", [28242.3662822040, 2470.8868808397, 0.0], [0.66575215057746, -3.62533022188304, 0.0]),
        ("circular near equatorial", [-2547.3697454933, 14446.8517254604, 0.000], [-5.13345156333487, -0.90516601477599, 0.00000090977789]),
        ("circular near equatorial", [7334.858850000, -12704.3481945462, 0.000], [-4.51428154312046, -2.60632166411836, 0.00000090977789]),
        ("circular equatorial l = 65", [6199.6905946008, 13295.2793851394, 0.0], [-4.72425923942564, 2.20295826245369, 0.0]),
        ("circular equatorial l = 65 i = 180", [6199.6905946008, -13295.2793851394, 0.0], [-4.72425923942564, -2.20295826245369, 0.0]),
    ];
    for (n, r, v) in direct {
        out.push((n, km(r), km(v)));
    }
    let canon2 = [
        ("parabolic", [0.5916109, -1.2889359, -0.3738343], [1.1486347, -0.0808249, -0.1942733]),
        ("parabolic", [-1.0343646, -0.4814891, 0.1735524], [0.1322278, 0.7785322, 1.0532856]),
        ("hyperbolic", [0.9163903, 0.7005747, -1.3909623], [0.1712704, 1.1036199, -0.3810377]),
        ("hyperbolic", [12.3160223, -7.0604653, -3.7883759], [-0.5902725, 0.2165037, 0.1628339]),
    ];
    for (n, r, v) in canon2 {
        let (r, v) = c(r, v);
        out.push((n, r, v));
    }
    out
}

fn all_finite(e: &Elements) -> bool {
    [Some(e.p), e.a, Some(e.ecc), Some(e.incl), e.raan, e.argp, e.nu, e.arglat, e.lonper, e.truelon].iter().flatten().all(|x| x.is_finite())
}

#[test]
fn c115_round_trip_of_vallados_twenty_states() {
    let list = cases();
    assert_eq!(list.len(), 20);
    let (mut worst_r, mut worst_v) = (0.0f64, 0.0f64);
    for (name, r, v) in &list {
        let el = try_rv_to_elements(r, v, MU).unwrap();
        assert!(all_finite(&el), "{name}: non-finite element {el:?}");
        let (r2, v2) = try_elements_to_rv(&el, MU).unwrap();
        let (dr, dv) = ((r2 - r).norm() / r.norm(), (v2 - v).norm() / v.norm());
        println!("C115: {name:36} {:?}/{:?} e = {:.9} i = {:.7} deg: |dr|/r = {dr:.2e}, |dv|/v = {dv:.2e}", el.conic, el.geometry, el.ecc, el.incl.to_degrees());
        assert!(dr <= 1e-12 && dv <= 1e-12, "{name}: round trip {dr:e}, {dv:e}");
        worst_r = worst_r.max(dr);
        worst_v = worst_v.max(dv);
    }
    println!("C115: worst round trip |dr|/r = {worst_r:.2e}, |dv|/v = {worst_v:.2e} (threshold 1e-12)");
}

#[test]
fn c115_cases_with_stated_answers() {
    let list = cases();
    let get = |name: &str| list.iter().find(|c| c.0 == name).map(|c| try_rv_to_elements(&c.1, &c.2, MU).unwrap()).unwrap();
    let close = |x: Option<f64>, deg: f64, what: &str| {
        let x = x.unwrap_or_else(|| panic!("{what} undefined"));
        let d = (x - deg.to_radians()).abs();
        println!("C115: {what}: {:.12} deg (stated {deg})", x.to_degrees());
        assert!(d.min(core::f64::consts::TAU - d) < 1e-8, "{what}: {} deg", x.to_degrees());
    };
    // The two "circular inclined" states keep e ≈ 1e-9 from the script's
    // rounding, above the script's own small = 1e-12, so rv2coe.m too types
    // them ei; the stated angle is u = ω + ν, defined either way.
    let u45 = get("circular inclined u = 45");
    assert_eq!(u45.geometry, Geometry::Inclined);
    assert!(u45.ecc < 1e-8);
    close(u45.arglat, 45.0, "u (circular inclined u = 45)");
    let u315 = get("circular inclined u = 315");
    assert_eq!(u315.geometry, Geometry::Inclined);
    close(u315.arglat, 315.0, "u (circular inclined u = 315)");
    let w20 = get("elliptical equatorial w = 20");
    assert_eq!(w20.geometry, Geometry::Equatorial);
    close(w20.lonper, 20.0, "lonper (w = 20)");
    let w240 = get("elliptical equatorial w = 240");
    assert_eq!(w240.geometry, Geometry::Equatorial);
    close(w240.lonper, 240.0, "lonper (w = 240)");
    // The two "circular equatorial" states also keep e ≈ 1e-9 > 1e-12, so
    // rv2coe.m types them ee; the true longitude is then λ = ϖ + ν (for
    // i = 180° too, since ϖ is already measured the retrograde way).
    for name in ["circular equatorial l = 65", "circular equatorial l = 65 i = 180"] {
        let el = get(name);
        assert_eq!(el.geometry, Geometry::Equatorial, "{name}");
        close(Some((el.lonper.unwrap() + el.nu.unwrap()) % core::f64::consts::TAU), 65.0, name);
    }
    assert!((get("circular equatorial l = 65 i = 180").incl - core::f64::consts::PI).abs() < 1e-12);
    // Undefined angles are absent, not NaN or a marker.
    assert!(w20.raan.is_none() && w20.argp.is_none() && w20.nu.is_some() && w20.truelon.is_none());
    // Exactly circular equatorial orbits, prograde and retrograde: only λ.
    for (vy, want) in [(1.0, 30.0), (-1.0, 330.0)] {
        let rr = WGS84_A + 400.0e3;
        let (s30, c30) = 30f64.to_radians().sin_cos();
        let el = try_rv_to_elements(&Vector3::new(rr * c30, rr * s30, 0.0), &(Vector3::new(-s30, c30, 0.0) * (vy * (MU / rr).sqrt())), MU).unwrap();
        assert_eq!(el.geometry, Geometry::CircularEquatorial);
        assert!(el.raan.is_none() && el.argp.is_none() && el.nu.is_none() && el.arglat.is_none() && el.lonper.is_none());
        close(el.truelon, want, "true longitude (exact circular equatorial)");
        let (r2, _) = try_elements_to_rv(&el, MU).unwrap();
        assert!((r2 - Vector3::new(rr * c30, rr * s30, 0.0)).norm() < 1e-6, "circular equatorial round trip");
    }
    // An exact parabola (v = escape speed, perpendicular to r): e = 1, no a.
    let rr = WGS84_A + 300.0e3;
    let par = try_rv_to_elements(&Vector3::new(rr, 0.0, 0.0), &Vector3::new(0.0, 0.0, (2.0 * MU / rr).sqrt()), MU).unwrap();
    assert_eq!(par.conic, Conic::Parabolic);
    assert!(par.a.is_none() && (par.ecc - 1.0).abs() < 1e-12 && (par.p - 2.0 * rr).abs() < 1e-6);
    // An exactly circular inclined orbit: Ω and u, no ω or ν.
    let rr = WGS84_A + 500.0e3;
    let vc = (MU / rr).sqrt();
    let (ci, si) = 50f64.to_radians().sin_cos();
    let ci_state = try_rv_to_elements(&Vector3::new(rr, 0.0, 0.0), &Vector3::new(0.0, vc * si, vc * ci), MU).unwrap();
    assert_eq!(ci_state.geometry, Geometry::CircularInclined);
    assert!(ci_state.argp.is_none() && ci_state.nu.is_none() && ci_state.raan == Some(0.0) && ci_state.arglat == Some(0.0));
    close(Some(ci_state.incl), 50.0, "i (exact circular inclined)");
}

#[test]
fn c115_independent_physics_checks() {
    for (name, r, v) in cases() {
        let el = try_rv_to_elements(&r, &v, MU).unwrap();
        let xi = v.norm_squared() / 2.0 - MU / r.norm();
        let h = r.cross(&v).norm();
        assert!((el.p - h * h / MU).abs() <= 1e-12 * el.p, "{name}: p");
        if let Some(a) = el.a {
            assert!((a - (-MU / (2.0 * xi))).abs() <= 1e-12 * a.abs(), "{name}: a");
            // p = a (1 − e²) for every non-parabolic conic.
            assert!((el.p - a * (1.0 - el.ecc * el.ecc)).abs() <= 1e-8 * el.p, "{name}: p = a(1 - e^2)");
        }
        assert_eq!(el.conic == Conic::Hyperbolic, el.a.is_some_and(|a| a < 0.0), "{name}: sign of a");
    }
    // Periapsis: the state at ν = 0 has |r| = p/(1 + e), and its height uses WGS84_A.
    let (_, r, v) = &cases()[0];
    let mut el = try_rv_to_elements(r, v, MU).unwrap();
    el.nu = Some(0.0);
    let (rp, _) = try_elements_to_rv(&el, MU).unwrap();
    let (hp, ha) = try_apsis_heights(&el, WGS84_A).unwrap();
    println!("C115: example 2-5 state: a = {:.3} km, e = {:.9}, periapsis height {:.3} km, apoapsis height {:.3} km", el.a.unwrap() / 1e3, el.ecc, hp / 1e3, ha.unwrap() / 1e3);
    assert!((rp.norm() - WGS84_A - hp).abs() <= 1e-6, "periapsis radius");
    assert!((ha.unwrap() + WGS84_A - el.a.unwrap() * (1.0 + el.ecc)).abs() <= 1e-6 * el.a.unwrap(), "apoapsis = a(1 + e)");
    // An analytic circular equatorial orbit at R: e = 0, a = R, λ = 0.
    let rr = WGS84_A + 400.0e3;
    let el = try_rv_to_elements(&Vector3::new(rr, 0.0, 0.0), &Vector3::new(0.0, (MU / rr).sqrt(), 0.0), MU).unwrap();
    assert_eq!(el.geometry, Geometry::CircularEquatorial);
    assert!(el.ecc < 1e-12 && (el.a.unwrap() - rr).abs() < 1e-6 && el.truelon == Some(0.0));
    let (hp, ha) = try_apsis_heights(&el, WGS84_A).unwrap();
    assert!((hp - 400.0e3).abs() < 1e-6 && (ha.unwrap() - 400.0e3).abs() < 1e-6);
    // A hyperbola has no apoapsis.
    let hyp = cases().into_iter().find(|c| c.0 == "hyperbolic").unwrap();
    let el = try_rv_to_elements(&hyp.1, &hyp.2, MU).unwrap();
    assert_eq!(try_apsis_heights(&el, WGS84_A).unwrap().1, None);
}

#[test]
fn c115_invalid_inputs_are_errors() {
    let (r, v) = (Vector3::new(7.0e6, 0.0, 0.0), Vector3::new(0.0, 7.5e3, 1.0e3));
    assert!(try_rv_to_elements(&r, &v, MU).is_ok());
    assert!(try_rv_to_elements(&Vector3::zeros(), &v, MU).is_err(), "r = 0");
    assert!(try_rv_to_elements(&r, &Vector3::zeros(), MU).is_err(), "v = 0");
    assert!(try_rv_to_elements(&r, &(r * 1e-3), MU).is_err(), "r parallel to v");
    assert!(try_rv_to_elements(&Vector3::new(f64::NAN, 0.0, 0.0), &v, MU).is_err(), "NaN r");
    assert!(try_rv_to_elements(&r, &Vector3::new(0.0, f64::INFINITY, 0.0), MU).is_err(), "inf v");
    for mu in [0.0, -1.0, f64::NAN] {
        assert!(try_rv_to_elements(&r, &v, mu).is_err(), "mu = {mu}");
    }
    let el = try_rv_to_elements(&r, &v, MU).unwrap();
    let missing = Elements { raan: None, ..el };
    assert!(try_elements_to_rv(&missing, MU).is_err(), "missing raan");
    assert!(try_elements_to_rv(&Elements { p: -1.0, ..el }, MU).is_err(), "p < 0");
    assert!(try_elements_to_rv(&Elements { nu: Some(f64::NAN), ..el }, MU).is_err(), "NaN nu");
    // A hyperbola beyond its asymptote has no point.
    let hyp = cases().into_iter().find(|c| c.0 == "hyperbolic").unwrap();
    let h = try_rv_to_elements(&hyp.1, &hyp.2, MU).unwrap();
    let limit = (-1.0 / h.ecc).acos();
    assert!(try_elements_to_rv(&Elements { nu: Some(limit + 0.01), ..h }, MU).is_err(), "beyond the asymptote");
    assert!(try_apsis_heights(&el, -1.0).is_err());
}
