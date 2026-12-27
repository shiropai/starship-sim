//! C105 (D-112) — heights of ERA5, radiosonde and IGRA levels with the normal
//! gravity of the site (supervisor review 2026-12-22-b section 16).
//!
//! Pass conditions:
//!  1. Normal gravity: the pole within 1e-9 m/s² of TR8350.2 Table 3.4
//!     (9.8321849378; the formula takes only γ_e and k), the mean over the
//!     ellipsoid within 1e-9 of its 9.7976432222, and at 45° within 1e-9 of
//!     Somigliana's other form (a γ_e cos² + b γ_p sin²)/√(a² cos² + b² sin²).
//!  2. Geopotential height within 0.1 m up to 50 km and 1.5 m at 120 km of the
//!     potential difference of the ellipsoid's own field (even zonals J2 to J8
//!     plus centrifugal), at 0°, 26°, 45° and 90°. That field is checked by its
//!     definition: its potential is the same everywhere on the ellipsoid.
//!     It is built from a, f, GM and ω alone, not from the tested function or
//!     its coefficients. Counterexamples: without the cubic term, and with g₀
//!     instead of the site's gravity, the 0.1 m limit is missed.
//!     History: the first version compared with EGM2008 (J2 to J4) and failed
//!     (0.294 m at the pole, limit 0.1 m). Normal gravity is by definition the
//!     field of the ellipsoid, and the real Earth's J3 and J4 differ from it, so
//!     that comparison tested the wrong thing; the supervisor agreed to the
//!     change (review 2026-12-22-c section 9). The limits were not changed. The
//!     difference from EGM2008 is reported as the model error of using normal
//!     instead of real gravity: at Starbase at most 0.21 m up to 50 km.
//!  3. At Starbase the US1976 conversion reads 20 m too high at 12 km and 77 m
//!     at 46 km, each within 1 m.
//!  4. The inverse returns the height within 1e-6 m.
//!  5. Counterexample: with the US1976 conversion the profile no longer returns
//!     the level pressure at the level's height.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{geometric_height, geopotential_height, normal_gravity};
#[path = "../support/flight_env.rs"]
mod flight_env;
use flight_env::parts;
use starship_core::env::constants::G0;
use starship_core::env::earth::*;
use starship_core::env::sounding::moist_profile_at;
use starship_core::env::us1976;

/// Limits of condition 2 [m], fixed before the first run.
const LIMIT_50_KM: f64 = 0.1;
const LIMIT_120_KM: f64 = 1.5;
/// TR8350.2 Table 3.4, p. 3-7.
const GAMMA_POLE: f64 = 9.8321849378;
const GAMMA_MEAN: f64 = 9.7976432222;

fn starbase() -> f64 {
    parts(13).atmosphere.latitude()
}

#[test]
fn c105_normal_gravity_matches_the_published_values() {
    let doc: serde_yaml::Value = serde_yaml::from_str(&flight_env::read("data/earth.yaml")).unwrap();
    for (key, used) in [("gamma_e", WGS84_GAMMA_E), ("gravity_k", WGS84_K), ("gravity_m", WGS84_M)] {
        assert_eq!(doc["wgs84"][key]["value"].as_f64(), Some(used), "{key}");
    }
    let (w, a) = (WGS84_OMEGA, WGS84_A);
    assert!((w * w * a * a * wgs84_b() / WGS84_GM / WGS84_M - 1.0).abs() < 1e-9);
    let quarter = std::f64::consts::FRAC_PI_2;
    assert_eq!(normal_gravity(0.0), WGS84_GAMMA_E);
    assert!((normal_gravity(quarter) - GAMMA_POLE).abs() < 1e-9);
    // Area mean: dA ∝ cos φ / (1 − e² sin² φ)², midpoint rule.
    let n = 200_000;
    let (mut sum, mut area) = (0.0, 0.0);
    for i in 0..n {
        let lat = (f64::from(i) + 0.5) / f64::from(n) * quarter;
        let w = lat.cos() / (1.0 - wgs84_e2() * lat.sin().powi(2)).powi(2);
        sum += w * normal_gravity(lat);
        area += w;
    }
    println!("C105 gravity: pole {:.10}, mean {:.10}, 45 deg {:.10}, Starbase {:.6} m/s2", normal_gravity(quarter), sum / area, normal_gravity(0.5 * quarter), normal_gravity(starbase()));
    assert!((sum / area - GAMMA_MEAN).abs() < 1e-9);
    let (a, b) = (WGS84_A, wgs84_b());
    let other = 0.5 * (a * WGS84_GAMMA_E + b * GAMMA_POLE) / (0.5 * (a * a + b * b)).sqrt();
    assert!((normal_gravity(0.5 * quarter) - other).abs() < 1e-9);
}

/// (GM, reference radius, [(n, J_n)]) of a gravity field.
type Zonals = (f64, f64, Vec<(i32, f64)>);

fn legendre(n: i32, x: f64) -> f64 {
    let (mut before, mut now) = (1.0, x);
    for k in 1..n {
        let k = f64::from(k);
        (before, now) = (now, ((2.0 * k + 1.0) * x * now - k * before) / (k + 1.0));
    }
    now
}

/// Gravity potential [m²/s²], centrifugal part included.
fn potential(field: &Zonals, lat: f64, h: f64) -> f64 {
    let r = geodetic_to_ecef(&Geodetic { lat, lon: 0.0, h }).unwrap();
    let (d, x) = (r.norm(), r.z / r.norm());
    let zonal: f64 = field.2.iter().map(|&(n, j)| j * (field.1 / d).powi(n) * legendre(n, x)).sum();
    field.0 / d * (1.0 - zonal) + 0.5 * WGS84_OMEGA * WGS84_OMEGA * (r.x * r.x + r.y * r.y)
}

/// Field of the rotating WGS84 ellipsoid: J2 from its shape, mass and rotation,
/// J4 to J8 from J2 (closed forms of the level ellipsoid).
fn ellipsoid_field() -> Zonals {
    let f = 1.0 / WGS84_INV_F;
    let e2 = f * (2.0 - f);
    let ep = (e2 / (1.0 - e2)).sqrt();
    let q0 = 0.5 * ((1.0 + 3.0 / (ep * ep)) * ep.atan() - 3.0 / ep);
    let m = WGS84_OMEGA * WGS84_OMEGA * WGS84_A * WGS84_A * (WGS84_A * (1.0 - 1.0 / WGS84_INV_F)) / WGS84_GM;
    let j2 = e2 / 3.0 * (1.0 - 2.0 / 15.0 * m * ep / q0);
    let even = |n: i32| {
        let k = f64::from(n);
        let sign = if n % 2 == 0 { -1.0 } else { 1.0 };
        (2 * n, sign * 3.0 * e2.powi(n) / ((2.0 * k + 1.0) * (2.0 * k + 3.0)) * (1.0 - k + 5.0 * k * j2 / e2))
    };
    (WGS84_GM, WGS84_A, (1..=4).map(even).collect())
}

fn egm2008_field() -> Zonals {
    let zonals = (2..).zip(EGM2008_ZONAL).map(|(n, c)| (n, -c * f64::from(2 * n + 1).sqrt())).collect();
    (EGM2008_GM, EGM2008_A, zonals)
}

/// Largest error of a height formula against a field up to 50 km and at 120 km.
fn worst_against(formula: impl Fn(f64, f64) -> f64, field: &Zonals, lats: &[f64]) -> [f64; 2] {
    let mut worst = [0.0f64; 2];
    for &lat in lats {
        for z in [-20.0, 1_000.0, 12_000.0, 30_000.0, 50_000.0, 120_000.0] {
            let exact = (potential(field, lat, 0.0) - potential(field, lat, z)) / G0;
            let k = usize::from(z > 50_000.0);
            worst[k] = worst[k].max((formula(z, lat) - exact).abs());
        }
    }
    worst
}

#[test]
fn c105_geopotential_height_is_the_potential_of_the_ellipsoid() {
    let field = ellipsoid_field();
    let lats = [0.0, starbase(), 45f64.to_radians(), 90f64.to_radians()];
    // Level surface, in metres of height.
    let level = |lat: f64| (potential(&field, lat, 0.0) - potential(&field, 0.0, 0.0)) / G0;
    let spread = (0..=90).map(|d| level(f64::from(d).to_radians()).abs()).fold(0.0, f64::max);
    let worst = worst_against(geopotential_height, &field, &lats);
    let real = worst_against(geopotential_height, &egm2008_field(), &[starbase()]);
    println!("C105 ellipsoid field: level within {spread:.1e} m; geopotential height within {:.3} m to 50 km, {:.3} m at 120 km", worst[0], worst[1]);
    println!("C105 report only, model error of normal gravity against EGM2008 J2 to J4 at Starbase: {:.3} m to 50 km, {:.3} m at 120 km", real[0], real[1]);
    assert!(spread < 1e-3, "not the ellipsoid's own field: {spread}");
    assert!(worst[0] < LIMIT_50_KM && worst[1] < LIMIT_120_KM);
    let no_cubic = |z: f64, lat: f64| geopotential_height(z, lat) - normal_gravity(lat) / G0 * z * (z / WGS84_A).powi(2);
    let standard_gravity = |z: f64, lat: f64| geopotential_height(z, lat) * G0 / normal_gravity(lat);
    for (name, broken) in [("no cubic term", worst_against(no_cubic, &field, &lats)), ("g0 for the site's gravity", worst_against(standard_gravity, &field, &[starbase()]))] {
        println!("C105 counterexample, {name}: {:.2} m to 50 km", broken[0]);
        assert!(broken[0] > LIMIT_50_KM, "{name} was not caught");
    }
    for lat in lats {
        for z in [-20.0, 1_000.0, 50_000.0, 120_000.0] {
            let back = geometric_height(geopotential_height(z, lat), lat);
            assert!((back - z).abs() < 1e-6, "{z} -> {back}");
        }
    }
}

#[test]
fn c105_us1976_conversion_is_too_high_at_starbase() {
    for (z, expected) in [(12_000.0, 20.0), (46_000.0, 77.0)] {
        let d = us1976::geopotential(z) - geopotential_height(z, starbase());
        println!("C105 geopotential height: US1976 minus Starbase at {z} m: {d:.2} m");
        assert!((d - expected).abs() < 1.0);
    }
}

#[test]
fn c105_levels_are_found_at_their_own_height() {
    let lat = starbase();
    let p = parts(13);
    let (mut worst, mut us_worst) = (0.0f64, 0.0f64);
    let levels = &p.profile.profile.levels;
    for (i, l) in levels.iter().enumerate().take(levels.len() - 1) {
        let want = starship_core::env::sounding::moist_density(l.p_pa, l.t_k, p.profile.mixing_ratio[i]);
        let error = |z: f64| (moist_profile_at(&p.profile, z, lat).unwrap().1 / want - 1.0).abs();
        worst = worst.max(error(geometric_height(l.zh_m, lat)));
        us_worst = us_worst.max(error(us1976::R0 * l.zh_m / (us1976::R0 - l.zh_m)));
    }
    println!("C105 levels: density within {worst:.1e} at their own height, {:.2} % off with the US1976 height", 100.0 * us_worst);
    assert!(worst < 1e-9 && us_worst > 5e-3);
}
