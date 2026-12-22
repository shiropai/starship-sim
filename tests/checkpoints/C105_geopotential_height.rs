//! C105 (D-112) — heights of ERA5, radiosonde and IGRA levels with the normal
//! gravity of the site (supervisor review 2026-12-22-b section 16).
//!
//! Pass conditions:
//!  1. Normal gravity: the pole within 1e-9 m/s² of TR8350.2 Table 3.4
//!     (9.8321849378; the formula takes only γ_e and k), the mean over the
//!     ellipsoid within 1e-9 of its 9.7976432222, and at 45° within 1e-9 of
//!     Somigliana's other form (a γ_e cos² + b γ_p sin²)/√(a² cos² + b² sin²).
//!  2. Geopotential height within 0.1 m up to 50 km and 1.5 m at 120 km of the
//!     integral of a different gravity model (EGM2008 zonals plus centrifugal,
//!     along the ellipsoid normal), at 0°, 26°, 45° and 90°.
//!  3. At Starbase the US1976 conversion reads 20 m too high at 12 km and 77 m
//!     at 46 km, each within 1 m.
//!  4. The inverse returns the height within 1e-6 m.
//!  5. Counterexample: with the US1976 conversion the profile no longer returns
//!     the level pressure at the level's height.

#[path = "../support/flight_env.rs"]
mod flight_env;
use flight_env::parts;
use nalgebra::Vector3;
use starship_core::env::constants::G0;
use starship_core::env::earth::*;
use starship_core::env::sounding::moist_profile_at;
use starship_core::env::us1976;

/// TR8350.2 Table 3.4, p. 3-7.
const GAMMA_POLE: f64 = 9.8321849378;
const GAMMA_MEAN: f64 = 9.7976432222;

fn starbase() -> f64 {
    parts(13).atmosphere.latitude()
}

#[test]
fn c105_normal_gravity_matches_the_published_values() {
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

/// ∫ g·(−n) dh / g₀ along the ellipsoid normal with EGM2008 zonals and the
/// centrifugal acceleration (Simpson).
fn integrated(z: f64, lat: f64) -> f64 {
    let up = Vector3::new(lat.cos(), 0.0, lat.sin());
    let g = |h: f64| {
        let r = geodetic_to_ecef(&Geodetic { lat, lon: 0.0, h }).unwrap();
        let a = point_mass(&r).unwrap() + zonal_perturbation(&r, 4).unwrap() + WGS84_OMEGA * WGS84_OMEGA * Vector3::new(r.x, r.y, 0.0);
        -a.dot(&up)
    };
    let n = 200;
    let d = z / f64::from(n);
    let sum: f64 = (0..=n).map(|i| (if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }) * g(f64::from(i) * d)).sum();
    sum * d / 3.0 / G0
}

#[test]
fn c105_geopotential_height_is_the_integral_of_gravity() {
    let mut worst = [0.0f64; 2];
    for lat in [0.0, starbase(), 45f64.to_radians(), 90f64.to_radians()] {
        for z in [-20.0, 1_000.0, 12_000.0, 30_000.0, 50_000.0, 120_000.0] {
            let e = (geopotential_height(z, lat) - integrated(z, lat)).abs();
            let k = usize::from(z > 50_000.0);
            worst[k] = worst[k].max(e);
            let back = geometric_height(geopotential_height(z, lat), lat);
            assert!((back - z).abs() < 1e-6, "{z} -> {back}");
        }
    }
    println!("C105 geopotential height against the integral: {:.3} m to 50 km, {:.3} m at 120 km", worst[0], worst[1]);
    assert!(worst[0] < 0.1 && worst[1] < 1.5);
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
