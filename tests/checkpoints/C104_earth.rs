//! C104 part 1 (Duet D-01): Earth model in core/src/env/earth.rs.
//!
//! Pass conditions. Each one and its tolerance was fixed before the comparison
//! was run (Duet.md D-01 pass conditions as amended by D-01-review-3; 11 is
//! part 2, PR #135):
//!  1. WGS84 derived constants b = a(1−f) and e² = f(2−f) equal the printed
//!     TR8350.2 Table 3.3 values to 1e-9 relative.
//!  2. Geodetic → ECEF → geodetic round trip ≤ 1 mm in position (checked as
//!     the ECEF distance of the two forward images) over a grid of latitude,
//!     longitude and height −10 km … 400 000 km; exact closed forms at the
//!     equator and the poles.
//!  3. ERA equals an independent 50-digit evaluation of TN36 eq. (5.14)
//!     (Python decimal, values pasted below) to 1e-12 rad at three UT1 dates;
//!     one sidereal-rate check over a day.
//!  4. J2–J4 zonal acceleration equals the negative gradient of an
//!     independently coded potential (explicit P2–P4 polynomials, central
//!     differences) to 1e-6 of the zonal magnitude, with the step-halving
//!     error ratio showing second-order convergence; J2-only equals the
//!     classic closed form with J2 = −√5 C̄20 to 1e-12.
//!  5. Sun and Moon against JPL Horizons airless apparent RA/Dec of date and
//!     range (data/reference/horizons/*_apparent.txt, raw curl responses):
//!     Sun separation ≤ 1′ (USNO stated accuracy); Moon |ΔRA| ≤ 0.3°,
//!     |ΔDec| ≤ 0.2°, |Δdistance| ≤ 0.2 Earth radii (AA D46 stated accuracy).
//!     All five 2026 epochs; none dropped. Sun distance: printed only.
//!  6. The omitted precession–nutation (module ECI = equator of date) is
//!     measured from the Horizons ICRF and of-date files: 0.35°–0.40° in 2026,
//!     as data/earth.yaml states.
//!  7. Third-body: frame-independent identities and the tidal limit
//!     2GM r / d³ for r ≪ d (relative difference below 3 r/d).
//!  8. SRP: (S/c)·C_r·A/m exactly at 1 au, inverse square, direction away
//!     from the Sun.
//!  9. Invalid inputs return errors.
//! 10. data/earth.yaml equals the code: constants by name; the Sun and Moon
//!     series by recomputing both positions from the yaml coefficients.
//! 11. Equinox → CIO (part 2): the angle removed equals GMST − ERA to 1e-12
//!     rad; ERA + (GMST − ERA) equals the USNO GMST formula (a different
//!     expression) within 0.1 s of time, the accuracy USNO states, over
//!     2000–2050; the subsolar longitude equals RA − GMST(USNO) within the
//!     same limit, and without the conversion it is off by more than 30 km.

use nalgebra::Vector3;
use starship_core::env::earth::*;
use starship_core::gnc::InputError;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

// ---- shared helpers -----------------------------------------------------

fn yaml() -> serde_yaml::Value {
    let p = format!("{}/../data/earth.yaml", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn yv(doc: &serde_yaml::Value, group: &str, key: &str) -> f64 {
    doc[group][key]["value"].as_f64().unwrap_or_else(|| panic!("earth.yaml {group}.{key}"))
}

fn horizons_body(name: &str) -> String {
    let p = format!("{}/../data/reference/horizons/{name}", env!("CARGO_MANIFEST_DIR"));
    let t = std::fs::read_to_string(p).unwrap();
    let at = t.find("# ---- response ----\n").unwrap() + "# ---- response ----\n".len();
    t[at..].to_owned()
}

/// Rows of an observer table: (RA deg, Dec deg, delta au).
fn apparent(name: &str) -> Vec<(f64, f64, f64)> {
    let b = horizons_body(name);
    let s = b.find("$$SOE").unwrap() + 5;
    let e = b.find("$$EOE").unwrap();
    b[s..e]
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<f64> = l.split_whitespace().skip(2).take(3).map(|x| x.parse().unwrap()).collect();
            (f[0], f[1], f[2])
        })
        .collect()
}

/// ICRF geometric position rows [km] of a vector table.
fn icrf(name: &str) -> Vec<Vector3<f64>> {
    let b = horizons_body(name);
    let s = b.find("$$SOE").unwrap() + 5;
    let e = b.find("$$EOE").unwrap();
    let lines: Vec<&str> = b[s..e].lines().filter(|l| !l.trim().is_empty()).collect();
    lines
        .chunks(2)
        .map(|c| {
            let v = c[1].replace('=', " = ");
            let n: Vec<f64> = v.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            Vector3::new(n[0], n[1], n[2])
        })
        .collect()
}

/// The five epochs of the 2026 files: JD(TT) 2461041.5 + 73 k.
fn epochs() -> Vec<f64> {
    (0..5).map(|k| 2461041.5 + 73.0 * k as f64).collect()
}

fn unit(ra_deg: f64, dec_deg: f64) -> Vector3<f64> {
    unit_from_ra_dec(ra_deg.to_radians(), dec_deg.to_radians()).unwrap()
}

fn angle_deg(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    (a.normalize().dot(&b.normalize())).clamp(-1.0, 1.0).acos().to_degrees()
}

// ---- 1. WGS84 ---------------------------------------------------------------

#[test]
fn c104_wgs84_derived_constants_match_tr8350_table_3_3() {
    let rel = |x: f64, y: f64| ((x - y) / y).abs();
    assert!(rel(wgs84_b(), 6356752.3142) <= 1e-9, "b = {}", wgs84_b());
    assert!(rel(wgs84_e2(), 6.69437999014e-3) <= 1e-9, "e2 = {}", wgs84_e2());
}

// ---- 2. Geodetic ↔ ECEF -----------------------------------------------------

#[test]
fn c104_geodetic_closed_forms_at_equator_and_poles() {
    let b = wgs84_b();
    for h in [-1.0e4, 0.0, 1.0e5, 3.6e7] {
        let eq = geodetic_to_ecef(&Geodetic { lat: 0.0, lon: 0.0, h }).unwrap();
        assert!((eq - Vector3::new(WGS84_A + h, 0.0, 0.0)).norm() < 1e-6, "equator h={h}");
        let np = geodetic_to_ecef(&Geodetic { lat: FRAC_PI_2, lon: 0.3, h }).unwrap();
        assert!((np.z - (b + h)).abs() < 1e-6 && np.xy().norm() < 1e-6, "north pole h={h}: {np:?}");
        let g = ecef_to_geodetic(&Vector3::new(0.0, 0.0, -(b + h))).unwrap();
        assert!((g.lat + FRAC_PI_2).abs() < 1e-14 && (g.h - h).abs() < 1e-6, "south pole inverse h={h}: {g:?}");
    }
}

#[test]
fn c104_geodetic_round_trip_within_1_mm() {
    let mut worst: f64 = 0.0;
    for i in 0..=36 {
        let lat = (-90.0 + 5.0 * i as f64).to_radians();
        for j in 0..12 {
            let lon = (-180.0 + 30.0 * j as f64 + 7.0).to_radians();
            for h in [-1.0e4, 0.0, 1.0e3, 1.0e5, 4.0e5, 3.6e7, 4.0e8] {
                let g = Geodetic { lat, lon, h };
                let r = geodetic_to_ecef(&g).unwrap();
                let back = ecef_to_geodetic(&r).unwrap();
                let r2 = geodetic_to_ecef(&back).unwrap();
                let d = (r2 - r).norm();
                worst = worst.max(d);
                assert!(d <= 1e-3, "round trip {d} m at lat {} lon {} h {h}", lat.to_degrees(), lon.to_degrees());
                assert!((back.h - h).abs() <= 1e-3, "height {} vs {h}", back.h);
            }
        }
    }
    println!("C104 geodetic round trip: worst {worst:.3e} m");
}

// ---- 3. ERA and ECI ↔ ECEF ----------------------------------------------------

/// TN36 eq. (5.14) evaluated in 50-digit decimal arithmetic (Python decimal):
/// ERA = 2π frac(0.7790572732640 + 1.00273781191135448 (JD − 2451545.0)).
const ERA_REFERENCE: [(f64, f64, f64); 3] = [
    (2451545.0, 0.0, 4.894961212823757),
    (2461041.0, 0.75, 3.326145780555497),
    (2470000.0, 0.123456789, 2.6965602163584004),
];

#[test]
fn c104_era_matches_independent_eq_5_14() {
    for (jd1, jd2, want) in ERA_REFERENCE {
        let got = era(jd1, jd2).unwrap();
        assert!((got - want).abs() <= 1e-12, "ERA({jd1}+{jd2}) = {got}, want {want}");
        // Merging the date into one f64 only adds its rounding: at most half
        // an ulp of the date, times 2π(1 + rate) rad per day (with a factor 4
        // for the arithmetic). This is why eq. (5.15) keeps the fraction apart.
        let other = era(jd1 + jd2, 0.0).unwrap();
        let bound = 4.0 * f64::EPSILON * (jd1 + jd2) * TAU * (1.0 + ERA_RATE_FRAC);
        assert!(((other - got + PI).rem_euclid(TAU) - PI).abs() <= bound, "split {other} vs {got} (bound {bound})");
    }
    // One UT1 day advances ERA by 2π × 0.00273781191135448 modulo 2π.
    let a = era(2461041.5, 0.0).unwrap();
    let b = era(2461042.5, 0.0).unwrap();
    let step = (b - a).rem_euclid(TAU);
    assert!((step - TAU * 0.00273781191135448).abs() <= 1e-12, "daily step {step}");
}

#[test]
fn c104_eci_ecef_rotation() {
    let theta = era(2461041.0, 0.75).unwrap();
    let m = eci_to_ecef_matrix(theta).unwrap();
    assert!((m * m.transpose() - nalgebra::Matrix3::identity()).norm() < 1e-15);
    assert!((m.determinant() - 1.0).abs() < 1e-15);
    // A point fixed on the equator at longitude λ is at ECI angle ERA + λ.
    let lon = 0.4_f64;
    let ecef = Vector3::new(lon.cos(), lon.sin(), 0.0) * WGS84_A;
    let eci = ecef_to_eci(&ecef, theta).unwrap();
    let ang = eci.y.atan2(eci.x).rem_euclid(TAU);
    assert!((ang - (theta + lon).rem_euclid(TAU)).abs() < 1e-12, "{ang} vs {}", theta + lon);
    let back = eci_to_ecef(&eci, theta).unwrap();
    assert!((back - ecef).norm() < 1e-8);
}

// ---- 4. Zonal gravity ---------------------------------------------------------

/// Independent zonal potential: explicit Legendre polynomials P2–P4 and the
/// EGM2008 coefficients read from data/earth.yaml.
fn potential(r: &Vector3<f64>, nmax: usize, c: &[f64; 3], gm: f64, a: f64) -> f64 {
    let rn = r.norm();
    let u = r.z / rn;
    let p = [(3.0 * u * u - 1.0) / 2.0, (5.0 * u * u * u - 3.0 * u) / 2.0, (35.0 * u.powi(4) - 30.0 * u * u + 3.0) / 8.0];
    let mut v = 0.0;
    for n in 2..=nmax {
        let cn = ((2 * n + 1) as f64).sqrt() * c[n - 2];
        v += (a / rn).powi(n as i32) * cn * p[n - 2];
    }
    gm / rn * v
}

fn grad(r: &Vector3<f64>, nmax: usize, c: &[f64; 3], gm: f64, a: f64, h: f64) -> Vector3<f64> {
    let mut g = Vector3::zeros();
    for k in 0..3 {
        let mut e = Vector3::zeros();
        e[k] = h;
        g[k] = (potential(&(r + e), nmax, c, gm, a) - potential(&(r - e), nmax, c, gm, a)) / (2.0 * h);
    }
    g
}

#[test]
fn c104_zonal_gravity_matches_independent_potential_gradient() {
    let doc = yaml();
    let c = [yv(&doc, "egm2008", "c20"), yv(&doc, "egm2008", "c30"), yv(&doc, "egm2008", "c40")];
    let (gm, a) = (yv(&doc, "egm2008", "gm"), yv(&doc, "egm2008", "radius"));
    for r in [Vector3::new(6.6e6, 0.0, 0.0), Vector3::new(4.0e6, 3.0e6, 4.5e6), Vector3::new(-1.0e6, 2.0e6, -6.4e6), Vector3::new(0.0, 0.0, 6.9e6)] {
        for nmax in 2..=4 {
            let got = zonal_perturbation(&r, nmax).unwrap();
            let h = 10.0;
            let g1 = grad(&r, nmax, &c, gm, a, h);
            let g2 = grad(&r, nmax, &c, gm, a, h / 2.0);
            let e1 = (got - g1).norm();
            let e2 = (got - g2).norm();
            let scale = got.norm();
            assert!(e2 <= 1e-6 * scale, "r {r:?} n {nmax}: |a - ∇V| = {e2} of {scale}");
            // Central differences converge as h²: halving h cuts the error ~4×
            // (allowed 2.5–6 where the error is above round-off).
            // Only above the round-off of the differences (ε |V| / h).
            let roundoff = f64::EPSILON * potential(&r, nmax, &c, gm, a).abs() / h;
            if e1 > 100.0 * roundoff {
                let ratio = e1 / e2;
                assert!((2.5..=6.0).contains(&ratio), "r {r:?} n {nmax}: step ratio {ratio}");
            }
        }
    }
}

#[test]
fn c104_j2_only_equals_closed_form() {
    let j2 = -(5.0_f64).sqrt() * EGM2008_C20;
    for r in [Vector3::<f64>::new(6.6e6, 1.0e5, 2.0e6), Vector3::new(-3.0e6, 5.0e6, -4.0e6)] {
        let rn2 = r.norm_squared();
        let rn = rn2.sqrt();
        let z2 = r.z * r.z / rn2;
        let k = -1.5 * j2 * EGM2008_GM * EGM2008_A * EGM2008_A / (rn2 * rn2 * rn);
        let want = Vector3::new(k * r.x * (1.0 - 5.0 * z2), k * r.y * (1.0 - 5.0 * z2), k * r.z * (3.0 - 5.0 * z2));
        let got = zonal_perturbation(&r, 2).unwrap();
        assert!((got - want).norm() <= 1e-12 * want.norm(), "{got:?} vs {want:?}");
    }
    let pm = point_mass(&Vector3::new(7.0e6, 0.0, 0.0)).unwrap();
    assert!((pm.x + EGM2008_GM / 4.9e13).abs() < 1e-12 && pm.y == 0.0);
}

// ---- 5. Sun and Moon against Horizons -----------------------------------------

#[test]
fn c104_sun_within_1_arcmin_of_horizons() {
    let rows = apparent("sun_2026_step73d_apparent.txt");
    assert_eq!(rows.len(), 5);
    for (jd, (ra, dec, delta)) in epochs().into_iter().zip(rows) {
        let s = sun_position(jd).unwrap();
        let sep = angle_deg(&unit_from_ra_dec(s.ra, s.dec).unwrap(), &unit(ra, dec)) * 60.0;
        println!("C104 Sun JD {jd}: separation {sep:.3}′, distance {:.6} vs {delta:.6} au", s.r_au);
        assert!(sep <= 1.0, "Sun JD {jd}: {sep}′ > 1′");
    }
}

#[test]
fn c104_moon_within_stated_accuracy_of_horizons() {
    let rows = apparent("moon_2026_step73d_apparent.txt");
    assert_eq!(rows.len(), 5);
    for (jd, (ra, dec, delta)) in epochs().into_iter().zip(rows) {
        let m = moon_position(jd).unwrap();
        let (dra, ddec, ddist) = moon_errors((m.ra, m.dec, m.r_earth_radii), (ra, dec, delta));
        println!("C104 Moon JD {jd}: ΔRA {dra:+.3}°, ΔDec {ddec:+.3}°, Δdist {ddist:+.3} Earth radii");
        assert!(dra.abs() <= 0.3, "Moon JD {jd}: ΔRA {dra}");
        assert!(ddec.abs() <= 0.2, "Moon JD {jd}: ΔDec {ddec}");
        assert!(ddist.abs() <= 0.2, "Moon JD {jd}: Δdist {ddist}");
    }
    // Vector form uses the same numbers.
    let m = moon_position(2461041.5).unwrap();
    assert!((moon_vector(2461041.5).unwrap().norm() - m.r_earth_radii * WGS84_A).abs() < 1e-3);
    let s = sun_position(2461041.5).unwrap();
    assert!((sun_vector(2461041.5).unwrap().norm() - s.r_au * AU).abs() < 1.0);
}

// ---- 6. Omitted precession–nutation, measured ---------------------------------

#[test]
fn c104_omitted_precession_nutation_is_as_stated() {
    for (vec_file, app_file) in [("sun_2026_step73d.txt", "sun_2026_step73d_apparent.txt"), ("moon_2026_step73d.txt", "moon_2026_step73d_apparent.txt")] {
        for (v, (ra, dec, _)) in icrf(vec_file).iter().zip(apparent(app_file)) {
            let a = angle_deg(v, &unit(ra, dec));
            println!("C104 {vec_file}: ICRF vs of-date {a:.4}°");
            assert!((0.35..=0.40).contains(&a), "{vec_file}: {a}° outside the 0.35–0.40° stated in data/earth.yaml");
        }
    }
}

// ---- 7. Third body ------------------------------------------------------------

#[test]
fn c104_third_body_identities_and_tidal_limit() {
    let s = moon_vector(2461114.5).unwrap();
    assert_eq!(third_body(&Vector3::zeros(), &s, GM_MOON).unwrap(), Vector3::zeros());
    let sh = s.normalize();
    let d = s.norm();
    for rr in [7.0e6, 4.2e7] {
        // Along the line to the body the tidal pull is outward, 2GM r / d³.
        let r = sh * rr;
        let a = third_body(&r, &s, GM_MOON).unwrap();
        let tidal = 2.0 * GM_MOON * rr / (d * d * d);
        assert!((a.dot(&sh) - tidal).abs() <= 3.0 * rr / d * tidal, "along: {} vs {tidal}", a.dot(&sh));
        // Perpendicular it is inward, GM r / d³.
        let perp = sh.cross(&Vector3::z()).normalize() * rr;
        let b = third_body(&perp, &s, GM_MOON).unwrap();
        let want = -GM_MOON * rr / (d * d * d);
        assert!((b.dot(&perp.normalize()) - want).abs() <= 3.0 * rr / d * want.abs(), "perp: {}", b.dot(&perp.normalize()));
    }
    // Rotating both vectors rotates the result (frame independence).
    let rot = nalgebra::Rotation3::from_axis_angle(&Vector3::y_axis(), 0.7);
    let r = Vector3::new(6.8e6, -1.0e6, 2.0e6);
    let sun = sun_vector(2461114.5).unwrap();
    let a1 = rot * third_body(&r, &sun, GM_SUN).unwrap();
    let a2 = third_body(&(rot * r), &(rot * sun), GM_SUN).unwrap();
    // The two terms GM/|s−r|² and GM/|s|² cancel to the small tidal part, so
    // the rounding is relative to GM/|s|², not to |a| (factor 16 for the steps).
    let bound = 16.0 * f64::EPSILON * GM_SUN / sun.norm_squared();
    assert!((a1 - a2).norm() <= bound, "{} > {bound}", (a1 - a2).norm());
}

// ---- 8. Solar radiation pressure ----------------------------------------------

#[test]
fn c104_srp_cannonball() {
    let sun = Vector3::new(AU, 0.0, 0.0);
    let (cr, am) = (1.3, 0.02);
    let a = solar_radiation_pressure(&Vector3::zeros(), &sun, cr, am).unwrap();
    let want = SOLAR_IRRADIANCE_1AU / C_LIGHT * cr * am;
    assert!((a + Vector3::new(want, 0.0, 0.0)).norm() <= 1e-15 * want, "{a:?} vs -{want}");
    let far = solar_radiation_pressure(&Vector3::new(-AU, 0.0, 0.0), &sun, cr, am).unwrap();
    assert!((far.norm() - want / 4.0).abs() <= 1e-15 * want, "inverse square");
    assert_eq!(solar_radiation_pressure(&Vector3::zeros(), &sun, 0.0, am).unwrap(), Vector3::zeros());
}

// ---- 9. Invalid inputs --------------------------------------------------------

#[test]
fn c104_invalid_inputs_are_errors() {
    let nan = f64::NAN;
    assert!(era(nan, 0.0).is_err() && era(0.0, f64::INFINITY).is_err());
    assert!(geodetic_to_ecef(&Geodetic { lat: 1.6, lon: 0.0, h: 0.0 }).is_err());
    assert!(geodetic_to_ecef(&Geodetic { lat: 0.0, lon: nan, h: 0.0 }).is_err());
    assert_eq!(ecef_to_geodetic(&Vector3::zeros()), Err(InputError::OutOfDomain("r_ecef at the centre")));
    assert!(ecef_to_geodetic(&Vector3::new(nan, 0.0, 0.0)).is_err());
    assert!(zonal_perturbation(&Vector3::zeros(), 2).is_err());
    assert!(zonal_perturbation(&Vector3::new(7e6, 0.0, 0.0), 5).is_err());
    assert!(zonal_perturbation(&Vector3::new(7e6, 0.0, 0.0), 1).is_err());
    assert!(point_mass(&Vector3::zeros()).is_err());
    assert!(sun_position(nan).is_err() && moon_position(f64::INFINITY).is_err());
    let s = Vector3::new(4e8, 0.0, 0.0);
    assert!(third_body(&s, &s, GM_MOON).is_err());
    assert!(third_body(&Vector3::zeros(), &s, -1.0).is_err());
    assert!(third_body(&Vector3::zeros(), &Vector3::zeros(), GM_MOON).is_err());
    assert!(solar_radiation_pressure(&s, &s, 1.0, 0.01).is_err());
    assert!(solar_radiation_pressure(&Vector3::zeros(), &s, -1.0, 0.01).is_err());
    assert!(eci_to_ecef(&Vector3::new(nan, 0.0, 0.0), 0.1).is_err());
    assert!(unnormalised_zonal(5).is_err());
}

// ---- 10. data/earth.yaml equals the code ----------------------------------------

#[test]
fn c104_yaml_constants_equal_code() {
    let doc = yaml();
    for (g, k, v) in [
        ("wgs84", "a", WGS84_A),
        ("wgs84", "inv_f", WGS84_INV_F),
        ("wgs84", "gm", WGS84_GM),
        ("wgs84", "omega", WGS84_OMEGA),
        ("egm2008", "gm", EGM2008_GM),
        ("egm2008", "radius", EGM2008_A),
        ("egm2008", "c20", EGM2008_C20),
        ("egm2008", "c30", EGM2008_C30),
        ("egm2008", "c40", EGM2008_C40),
        ("era", "theta0", ERA_THETA0),
        ("era", "rate_frac", ERA_RATE_FRAC),
        ("era", "jd_j2000", JD_J2000),
        ("solar", "irradiance_1au", SOLAR_IRRADIANCE_1AU),
        ("solar", "au", AU),
        ("solar", "c_light", C_LIGHT),
        ("solar", "gm_sun", GM_SUN),
        ("solar", "gm_moon", GM_MOON),
    ] {
        assert_eq!(yv(&doc, g, k), v, "earth.yaml {g}.{k}");
    }
    for (i, c) in GMST_MINUS_ERA_ARCSEC.into_iter().enumerate() {
        assert_eq!(yv(&doc, "gmst", &format!("c{i}")), c, "earth.yaml gmst.c{i}");
    }
    // J2 of env::gravity, and the rounded WGS84/EGM96 value of spec section 3.3.
    assert_eq!(egm2008_j2(), -unnormalised_zonal(2).unwrap());
    assert!((egm2008_j2() - 1.08263e-3).abs() < 5e-9);
    // Derived values in the yaml agree with the code to their printed digits.
    assert!((yv(&doc, "wgs84", "b") - wgs84_b()).abs() < 1e-4);
    assert!((yv(&doc, "wgs84", "e2") - wgs84_e2()).abs() < 1e-14);
}

#[test]
fn c104_yaml_series_reproduce_the_code() {
    let doc = yaml();
    let s = |k: &str| yv(&doc, "sun", k);
    let r = f64::to_radians;
    for jd in [2451545.0, 2461041.5, 2461300.25, 2470000.0] {
        // Sun from the yaml coefficients.
        let d = jd - 2451545.0;
        let g = r(s("g0") + s("g1") * d);
        let q = s("q0") + s("q1") * d;
        let l = r(q + s("l1") * g.sin() + s("l2") * (2.0 * g).sin());
        let rr = s("r0") - s("r1") * g.cos() - s("r2") * (2.0 * g).cos();
        let e = r(s("e0") - s("e1") * d);
        let ra = (e.cos() * l.sin()).atan2(l.cos()).rem_euclid(TAU);
        let dec = (e.sin() * l.sin()).asin();
        let code = sun_position(jd).unwrap();
        assert!((code.ra - ra).abs() < 1e-12 && (code.dec - dec).abs() < 1e-12 && (code.r_au - rr).abs() < 1e-14, "Sun JD {jd}");
        let code = moon_position(jd).unwrap();
        let (ra, dec, dist) = moon_from_yaml(&doc, jd, None);
        assert!((code.ra - ra).abs() < 1e-10, "Moon RA JD {jd}");
        assert!((code.dec - dec).abs() < 1e-10, "Moon Dec JD {jd}");
        assert!((code.r_earth_radii - dist).abs() < 1e-9, "Moon distance JD {jd}");
    }
}

/// Moon (RA [rad], Dec [rad], distance [Earth radii]) from the yaml
/// coefficients, written independently of `moon_position`. `swap` replaces the
/// rate of one term, to try a misprint.
fn moon_from_yaml(doc: &serde_yaml::Value, jd: f64, swap: Option<(&str, f64)>) -> (f64, f64, f64) {
    let m = |k: &str| yv(doc, "moon", k);
    let rate = |k: &str| swap.filter(|(name, _)| *name == k).map_or_else(|| m(k), |(_, v)| v);
    let r = f64::to_radians;
    let t = (jd - 2451545.0) / 36525.0;
    let sum = |pre: &str, n: usize, f: fn(f64) -> f64| -> f64 {
        (1..=n).map(|i| m(&format!("{pre}_a{i}")) * f(r(m(&format!("{pre}_p{i}")) + rate(&format!("{pre}_r{i}")) * t))).sum()
    };
    let lam = r(m("lam0") + m("lam1") * t + sum("lam", 6, f64::sin));
    let beta = r(sum("beta", 4, f64::sin));
    let pie = r(m("pie0") + sum("pie", 4, f64::cos));
    let (ce, se) = (m("cos_eps"), m("sin_eps"));
    let ll = beta.cos() * lam.cos();
    let mm = ce * beta.cos() * lam.sin() - se * beta.sin();
    let nn = se * beta.cos() * lam.sin() + ce * beta.sin();
    (mm.atan2(ll).rem_euclid(TAU), nn.asin(), 1.0 / pie.sin())
}

/// Moon errors against Horizons at one epoch: ΔRA [°], ΔDec [°], Δdistance
/// [Earth radii]; and whether they are within the source's stated accuracy.
fn moon_errors((ra, dec, dist): (f64, f64, f64), (h_ra, h_dec, h_au): (f64, f64, f64)) -> (f64, f64, f64) {
    let dra = (ra.to_degrees() - h_ra + 180.0).rem_euclid(360.0) - 180.0;
    (dra, dec.to_degrees() - h_dec, dist - h_au * (AU / 1000.0) / (WGS84_A / 1000.0))
}
fn moon_within_stated_accuracy((dra, ddec, ddist): (f64, f64, f64)) -> bool {
    dra.abs() <= 0.3 && ddec.abs() <= 0.2 && ddist.abs() <= 0.2
}

/// Counterexample (D-01 review 4): with the latitude rate misprinted in
/// Appendix B (60003.18 for 6003.18) the same comparison must fail.
#[test]
fn c104_moon_comparison_rejects_the_misprinted_latitude_rate() {
    let doc = yaml();
    let key = (1..=4).map(|i| format!("beta_r{i}")).find(|k| yv(&doc, "moon", k) == 6003.18).expect("6003.18 in the latitude series");
    let rows = apparent("moon_2026_step73d_apparent.txt");
    let failures = |swap: Option<(&str, f64)>| -> usize {
        epochs().into_iter().zip(&rows).filter(|(jd, row)| {
            let e = moon_errors(moon_from_yaml(&doc, *jd, swap), **row);
            println!("C104 Moon JD {jd} {swap:?}: ΔDec {:+.3}°", e.1);
            !moon_within_stated_accuracy(e)
        }).count()
    };
    assert_eq!(failures(None), 0, "the series as used");
    assert_eq!(failures(Some((&key, 60003.18))), 3, "review 4 found three of the five epochs beyond 0.2°");
}

// ---- 11. Equinox → CIO --------------------------------------------------------

/// 0.1 s of time as an angle (USNO: "accuracy of about 0.1 second of time").
const USNO_GMST_LIMIT: f64 = 0.1 / 86400.0 * TAU;

/// Smallest signed difference of two angles [rad].
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// GMST [rad] by the USNO formula (aa.usno.navy.mil/faq/GAST), with TT = UT1
/// as in its second form: the 69 s between them moves GMST by 7 µs of time.
fn usno_gmst(jd0: f64, hours: f64) -> f64 {
    let (d_ut, t) = (jd0 - 2451545.0, (jd0 + hours / 24.0 - 2451545.0) / 36525.0);
    ((6.697375 + 0.065707485828 * d_ut + 1.0027379 * hours + 0.0854103 * t + 0.0000258 * t * t) / 24.0 * TAU).rem_euclid(TAU)
}

#[test]
fn c104_gmst_matches_the_usno_formula() {
    let mut worst: f64 = 0.0;
    for (jd0, hours) in [(2451544.5, 0.0), (2455197.5, 6.0), (2461041.5, 0.0), (2461187.5, 13.5), (2461405.5, 23.0), (2469807.5, 18.0)] {
        let gmst = era(jd0, hours / 24.0).unwrap() + gmst_minus_era(jd0 + hours / 24.0).unwrap();
        let diff = wrap(gmst - usno_gmst(jd0, hours));
        println!("C104 GMST JD {jd0} + {hours} h: {:+.5} s of time from USNO", diff / TAU * 86400.0);
        worst = worst.max(diff.abs());
        // Counterexample: ERA alone is not GMST once precession has built up.
        if jd0 > 2461000.0 {
            assert!(wrap(era(jd0, hours / 24.0).unwrap() - usno_gmst(jd0, hours)).abs() > USNO_GMST_LIMIT);
        }
    }
    assert!(worst <= USNO_GMST_LIMIT, "{worst} rad");
}

#[test]
fn c104_equinox_to_cio_removes_gmst_minus_era() {
    for jd in epochs() {
        for v in [sun_vector(jd).unwrap(), moon_vector(jd).unwrap()] {
            let w = equinox_to_cio(&v, jd).unwrap();
            let removed = wrap(v.y.atan2(v.x) - w.y.atan2(w.x));
            assert!((removed - gmst_minus_era(jd).unwrap()).abs() < 1e-12, "JD {jd}: {removed}");
            assert_eq!(v.z, w.z);
        }
    }
    assert!(gmst_minus_era(f64::NAN).is_err());
    assert!(equinox_to_cio(&Vector3::new(f64::NAN, 0.0, 0.0), 2461041.5).is_err());
}

#[test]
fn c104_subsolar_longitude_needs_the_conversion() {
    for jd in epochs() {
        let (sun, theta) = (sun_position(jd).unwrap(), era(jd, 0.0).unwrap());
        let expected = sun.ra - usno_gmst(jd, 0.0);
        let error = |v: &Vector3<f64>| {
            let e = eci_to_ecef(v, theta).unwrap();
            wrap(e.y.atan2(e.x) - expected)
        };
        let raw = sun_vector(jd).unwrap();
        let (with, without) = (error(&equinox_to_cio(&raw, jd).unwrap()), error(&raw));
        println!("C104 subsolar JD {jd}: {:+.2} km converted, {:+.2} km not converted (at the equator)", with * WGS84_A / 1e3, without * WGS84_A / 1e3);
        assert!(with.abs() <= USNO_GMST_LIMIT, "JD {jd}: {with} rad");
        assert!(without.abs() * WGS84_A > 30e3, "JD {jd}: {without} rad");
    }
}
