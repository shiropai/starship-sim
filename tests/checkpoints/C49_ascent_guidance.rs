//! C49 — Ascent guidance convergence, vacuum phase, no perturbations (spec §13.6).
//! Pass: closed-loop guidance (re-solved every 2 s) drives the vehicle from
//! a post-staging state to cutoff on the target orbit: apogee 192 km and
//! inclination 26.5° (Flight 10, JSR #849 via vehicle.yaml, unofficial; Flight 11
//! until ruling 37) and perigee 2 km (midpoint of the JSR #849 estimate −5…9 km),
//! within the tolerances. The webcast heights (start and cutoff) are above the
//! WGS84 ellipsoid (rulings 37 and 40): the cutoff radius is the ellipsoid's at
//! the latitude of the integrated cutoff plus 150 km; apogee and perigee count
//! from the equatorial radius, as JSR gives them.
//! C78: thrust and Isp come from the L1 Raptor 2 model (simulated), the
//! initial state from the Flight 10 webcast just before separation (sourced /
//! derived; its speed is Earth-relative, so the rotation of the Earth is added,
//! supervisor review 2026-12-22-c), the cutoff altitude from the same webcast at SECO; the
//! deliberate out-of-plane error and the tolerances are numerical design
//! values (tolerances backed by a step-refinement study). The initial mass is scanned over the whole Ship dry-mass range (ruling
//! 13); the same scenario runs with the V3 vehicle (vehicle_v3: Raptor 3 +
//! RVac 3, simulated per C85, V2 Flight 10 boundary conditions).

use nalgebra::Vector3;
use starship_core::env::earth::{ecef_to_geodetic, geodetic_to_ecef, Geodetic, EGM2008_GM, WGS84_A, WGS84_OMEGA};
use starship_core::gnc::ascent::{try_frame, try_initial_guess, try_orbit, try_predict, try_solve_at_height, try_target_plane_normal, State, Target, Vehicle};


/// Flight 10 target orbit: an independent post-flight estimate (JSR #849,
/// unofficial; never a validation reference).
fn flight10_orbit(doc: &serde_yaml::Value, path: &[&str]) -> f64 {
    let mut v = doc;
    for k in path {
        v = &v[*k];
    }
    assert_eq!(v["status"].as_str(), Some("unofficial"));
    v["value"].as_f64().unwrap()
}

fn yaml(name: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}
fn value(doc: &serde_yaml::Value, path: &str) -> f64 {
    path.split('.').fold(doc, |v, k| &v[k])["value"].as_f64().unwrap_or_else(|| panic!("{path}: no value"))
}

/// Ship dry-mass scan of ruling 13 for one vehicle: (dry masses, propellant load).
fn scan(vehicle_key: &str) -> (Vec<f64>, f64) {
    let (v, a) = (yaml("vehicle.yaml"), yaml("ascent.yaml"));
    let (engine, prop) = if vehicle_key == "vehicle" {
        (value(&v, "raptor.raptor2.dry_mass"), value(&v, "ship.propellant_mass"))
    } else {
        (value(&v, "raptor.raptor3.dry_mass"), value(&v, "ship.propellant_mass_block3"))
    };
    let low = 6.0 * engine;
    let pts = vec![low, value(&a, "dry_mass_scan.include_low"), 160000.0, 250000.0, value(&a, "dry_mass_scan.include_high"), value(&a, "dry_mass_scan.max")];
    assert!(pts.len() as f64 >= value(&a, "dry_mass_scan.points"));
    (pts, prop)
}

/// Horizontal launch direction at longitude 0 (x up, y east, z north), from
/// the launch azimuth `az` [rad]: it decides between the two planes of one inclination.
fn launch_direction(az: f64, lat: f64) -> Vector3<f64> {
    az.sin() * Vector3::y() + az.cos() * Vector3::new(-lat.sin(), 0.0, lat.cos())
}

/// Speed at which the Earth's surface below `r` moves, ω × r [m/s].
fn ground_motion(r: &Vector3<f64>) -> Vector3<f64> {
    Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(r)
}

/// Inertial velocity in the orbit plane (horizontal direction `hor`, vertical
/// `up`) whose Earth-relative speed is `speed` at flight-path angle `fpa`.
/// ω × r is horizontal, so both frames share the climb rate; the horizontal
/// part x solves |x hor − ω × r| = speed cos(fpa), the larger root.
fn inertial_velocity(r: &Vector3<f64>, hor: &Vector3<f64>, up: &Vector3<f64>, speed: f64, fpa: f64) -> Vector3<f64> {
    let ground = ground_motion(r);
    let along = ground.dot(hor);
    let across2 = ground.norm_squared() - along * along;
    let x = along + ((speed * fpa.cos()).powi(2) - across2).sqrt();
    x * hor + speed * fpa.sin() * up
}

/// Launch azimuth and geodetic position of the separation point [rad].
#[derive(Clone, Copy)]
struct Launch {
    azimuth: f64,
    latitude: f64,
    longitude: f64,
}

/// The launch of ascent.yaml, or with `mirrored` the other azimuth of the same
/// inclination (180 deg - azimuth). The separation point lies on the azimuth
/// line through the pad, so its offset in latitude changes sign.
fn launch(mirrored: bool) -> Launch {
    let (a, v) = (yaml("ascent.yaml"), yaml("vehicle.yaml"));
    let az = value(&a, "target.launch_azimuth").to_radians();
    let pad = value(&v, "launch_site.starbase_latitude").to_radians();
    let north = value(&a, "initial_state.latitude").to_radians() - pad;
    let east = north * az.tan() / pad.cos();
    let (azimuth, north) = if mirrored { (std::f64::consts::PI - az, -north) } else { (az, north) };
    Launch { azimuth, latitude: pad + north, longitude: value(&v, "launch_site.starbase_longitude").to_radians() + east }
}

struct Flight {
    /// Apogee error m, perigee error m, inclination error deg, apogee tol,
    /// perigee tol, inclination tol, cutoff mass kg.
    result: [f64; 7],
    /// (time from separation [s], state) at each guidance cycle and at cutoff.
    path: Vec<(f64, State)>,
    /// Time left [s] at each cycle whose solve failed, so that the last
    /// solution was flown on.
    reused: Vec<f64>,
}

fn run_with(vehicle_key: &str, cycle: f64, dt: f64, m0: f64) -> [f64; 7] {
    fly(vehicle_key, cycle, dt, m0, &launch(false)).result
}

/// Guidance run from the separation state with initial mass `m0`.
fn fly(vehicle_key: &str, cycle: f64, dt: f64, m0: f64, from: &Launch) -> Flight {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let apogee = flight10_orbit(&doc, &["flights", "flight10", "orbit", "apogee_altitude"]);
    let inc = flight10_orbit(&doc, &["flights", "flight10", "orbit", "inclination"]).to_radians();
    let a: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/ascent.yaml")).unwrap()).unwrap();
    let d = |x: &str, y: &str| {
        assert!(matches!(a[x][y]["status"].as_str(), Some("design") | Some("sourced") | Some("derived") | Some("simulated")));
        a[x][y]["value"].as_f64().unwrap()
    };
    let height = d("target", "cutoff_altitude");
    let mut tgt = Target {
        r_apogee: WGS84_A + apogee,
        r_perigee: WGS84_A + d("target", "perigee_altitude"),
        inclination: inc,
        r_cutoff: WGS84_A + height,
    };
    let thrust = d(vehicle_key, "thrust");
    let veh = Vehicle { thrust, mdot: thrust / (d(vehicle_key, "isp_vac") * 9.80665) };
    let r0 = geodetic_to_ecef(&Geodetic { lat: from.latitude, lon: 0.0, h: d("initial_state", "altitude") }).unwrap();
    let lat = (r0.z / r0.norm()).asin();
    let up = r0.normalize();
    let n0 = try_target_plane_normal(&r0, &launch_direction(from.azimuth, lat), inc).unwrap();
    let hor = n0.cross(&up).normalize();
    let fpa = d("initial_state", "flight_path").to_radians();
    let v0 = inertial_velocity(&r0, &hor, &up, d("initial_state", "speed"), fpa) + d("initial_state", "out_of_plane_speed") * n0;
    let mut s = State { r: r0, v: v0, m: m0 };
    let (apogee_tol, perigee_tol, inc_tol) = (d("tolerances", "apogee"), d("tolerances", "perigee"), d("tolerances", "inclination"));

    // Review 12 R12-1: physically derived start, not fixed numbers.
    let mut p = try_initial_guess(&s, &try_target_plane_normal(&s.r, &s.v, inc).unwrap(), &tgt, &veh).unwrap();
    let mut t = 0.0;
    let (mut path, mut reused) = (vec![(t, s)], Vec::new());
    loop {
        let n = try_target_plane_normal(&s.r, &s.v, inc).unwrap();
        match try_solve_at_height(&s, &n, &tgt, height, &veh, p, dt).unwrap() {
            Some(found) => (p, tgt) = found,
            // With less than a cycle left the equations can become singular
            // (north-east side: cutoff at the plane's highest latitude); the
            // last solution then flies on to cutoff, as in mission::ship.
            None => {
                assert!(p[3] <= cycle, "guidance failed to converge");
                reused.push(p[3]);
            }
        }
        let fr = try_frame(&s, &n).unwrap();
        if p[3] <= cycle {
            s = try_predict(&s, &fr, &p, p[3], &veh, dt).unwrap();
            t += p[3];
            path.push((t, s));
            break;
        }
        s = try_predict(&s, &fr, &p, cycle, &veh, dt).unwrap();
        t += cycle;
        path.push((t, s));
        p[0] += p[1] * cycle; // re-reference the linear term to the new cycle start
        p[3] -= cycle;
        assert!(t < 2000.0);
    }
    assert!((ecef_to_geodetic(&s.r).unwrap().h - height).abs() < 1.0, "cutoff height");
    let (ra, rp, i) = try_orbit(&s).unwrap();
    let (ea, ep, ei) = (ra - tgt.r_apogee, rp - tgt.r_perigee, (i - inc).to_degrees());
    println!(
        "C49 [{vehicle_key}, cycle {cycle} s, dt {dt} s]: cutoff after {t:.1} s, mass {:.0} kg; apogee {:.2} km (err {ea:.1} m), perigee {:.2} km (err {ep:.1} m), inclination {:.4}° (err {ei:.2e}°)",
        s.m,
        (ra - WGS84_A) / 1e3,
        (rp - WGS84_A) / 1e3,
        i.to_degrees()
    );
    Flight { result: [ea, ep, ei, apogee_tol, perigee_tol, inc_tol, s.m], path, reused }
}

#[test]
fn c49_closed_loop_reaches_target_orbit() {
    // Supervisor ruling 13: the guidance must converge over the whole Ship
    // dry-mass range (numerical check, A5), for V2 (calibration base) and V3
    // (the product; V2 Flight 10 boundary conditions). A dry mass at which the
    // vehicle cannot reach the target at all (available delta-v below the
    // delta-v the converged runs needed) is reported, never dropped.
    for key in ["vehicle", "vehicle_v3"] {
        let a = yaml("ascent.yaml");
        let isp = value(&a, &format!("{key}.isp_vac"));
        let (pts, prop) = scan(key);
        let mut need = 0.0f64;
        let mut results = Vec::new();
        for &dry in &pts {
            let m0 = dry + prop;
            // The guidance model has no propellant limit: a cutoff mass below
            // the dry mass means the propellant runs out before the target.
            let r = std::panic::catch_unwind(|| run_with(key, 2.0, 0.05, m0));
            if let Ok(e) = &r {
                if e[6] >= dry {
                    assert!(e[0].abs() < e[3] && e[1].abs() < e[4] && e[2].abs() < e[5], "[{key}] dry {dry}: converged outside the tolerances {e:?}");
                    need = need.max(isp * 9.80665 * (m0 / e[6]).ln());
                }
            }
            results.push((dry, m0, r.ok()));
        }
        let mut reached = 0;
        for (dry, m0, r) in results {
            let avail = isp * 9.80665 * (m0 / dry).ln();
            match r {
                Some(e) if e[6] >= dry => {
                    reached += 1;
                    println!("C49 [{key}] dry {:.1} t (m0 {:.1} t): converges and reaches the target, cutoff mass {:.1} t, apogee err {:.1} m", dry / 1e3, m0 / 1e3, e[6] / 1e3, e[0]);
                }
                Some(e) => println!("C49 [{key}] dry {:.1} t (m0 {:.1} t): guidance converges but needs {:.1} t at cutoff, below the dry mass: the target is NOT reachable (delta-v available {:.0} m/s)", dry / 1e3, m0 / 1e3, e[6] / 1e3, avail),
                None => {
                    println!("C49 [{key}] dry {:.1} t (m0 {:.1} t): no convergence; delta-v available {:.0} m/s vs needed {:.0} m/s", dry / 1e3, m0 / 1e3, avail, need);
                    assert!(avail < need, "[{key}] dry {dry}: the guidance failed although the target is within reach");
                }
            }
        }
        assert!(reached > 0, "[{key}] no dry mass in the scan reaches the target");
    }
}

#[test]
fn c49_tolerances_rest_on_converged_errors() {
    // Supervisor ruling 12 (tolerance evidence): refine the guidance cycle
    // (2 -> 1 -> 0.5 s) and the integration step (0.05 -> 0.025 s) at the
    // 85 t test dry mass; the orbit errors stay converged and the tolerances
    // are at least 10 times the largest error found.
    for key in ["vehicle", "vehicle_v3"] {
        let (pts, prop) = scan(key);
        let m0 = pts[1] + prop;
        let mut worst = [0.0f64; 3];
        let mut tol = [0.0f64; 3];
        for (cycle, dt) in [(2.0, 0.05), (1.0, 0.05), (0.5, 0.05), (2.0, 0.025), (1.0, 0.025), (0.5, 0.025)] {
            let e = run_with(key, cycle, dt, m0);
            for k in 0..3 {
                worst[k] = worst[k].max(e[k].abs());
                tol[k] = e[k + 3];
            }
        }
        println!("C49 [{key}] convergence: largest errors apogee {:.1} m, perigee {:.1} m, inclination {:.2e} deg; tolerances {:?}", worst[0], worst[1], worst[2], tol);
        for k in 0..3 {
            assert!(10.0 * worst[k] <= tol[k], "tolerance {} is less than 10x the converged error {}", tol[k], worst[k]);
        }
    }
}

#[test]
fn c49_start_speed_is_earth_relative() {
    // Supervisor review 2026-12-22-c section 2.1: the webcast speed is
    // Earth-relative, so the start state must give it back once the Earth's
    // rotation is taken off; taking it as inertial does not.
    let a = yaml("ascent.yaml");
    let s = |k: &str| value(&a, &format!("initial_state.{k}"));
    let fpa = s("flight_path").to_radians();
    let inc = flight10_orbit(&yaml("vehicle.yaml"), &["flights", "flight10", "orbit", "inclination"]).to_radians();
    let r = geodetic_to_ecef(&Geodetic { lat: s("latitude").to_radians(), lon: 0.0, h: s("altitude") }).unwrap();
    let (lat, up) = ((r.z / r.norm()).asin(), r.normalize());
    let n = try_target_plane_normal(&r, &launch_direction(launch(false).azimuth, lat), inc).unwrap();
    let hor = n.cross(&up).normalize();
    let v = inertial_velocity(&r, &hor, &up, s("speed"), fpa);
    let relative = |v: &Vector3<f64>| v - ground_motion(&r);
    let as_inertial = s("speed") * (fpa.cos() * hor + fpa.sin() * up);
    println!("C49 start: Earth-relative {:.1} m/s, inertial {:.1} m/s; reading taken as inertial gives {:.1} m/s Earth-relative", relative(&v).norm(), v.norm(), relative(&as_inertial).norm());
    assert!((relative(&v).norm() - s("speed")).abs() < 1e-9 && v.dot(&n).abs() < 1e-9);
    assert!((relative(&v).dot(&up) - s("speed") * fpa.sin()).abs() < 1e-9);
    assert!((relative(&as_inertial).norm() - s("speed")).abs() > 100.0);
}

#[test]
fn c49_largest_dry_mass_that_reaches_orbit_report_only() {
    // Supervisor note on ruling 13: bisection for the largest Ship dry mass
    // with which the target is still reached (cutoff mass >= dry mass),
    // between the last reaching and first non-reaching scan points; report-only.
    let mut found = serde_json::Map::new();
    for key in ["vehicle", "vehicle_v3"] {
        let (points, prop) = scan(key);
        let reaches = |dry: f64| run_with(key, 2.0, 0.05, dry + prop)[6] >= dry;
        let (mut lo, mut hi) = (160000.0, 340000.0);
        assert!(reaches(lo) && !reaches(hi));
        while hi - lo > 100.0 {
            let m = 0.5 * (lo + hi);
            if reaches(m) {
                lo = m
            } else {
                hi = m
            }
        }
        println!("C49 [{key}] largest dry mass that still reaches the Flight 10 target: {:.1} t (propellant {:.0} t, no pre-separation use)", lo / 1e3, prop / 1e3);
        found.insert(key.into(), serde_json::json!({"six_engines_dry_kg": points[0], "largest_dry_mass_kg": lo.round(), "propellant_kg": prop, "bisection_width_kg": (hi - lo).round()}));
    }
    // Read by C112 (ruling 28 section 3): the two ends of the V3 Ship dry-mass scan.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c49_dry_mass_range.json");
    let report = serde_json::json!({"note": "Written by C49_ascent_guidance.rs (UPDATE_C49=1). Range of possible Ship dry masses, not estimates.", "vehicles": found});
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    if std::env::var("UPDATE_C49").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "c49_dry_mass_range.json is out of date (UPDATE_C49=1)");
}

/// Azimuth from north [rad] of a horizontal direction at `r`.
fn azimuth_of(r: &Vector3<f64>, v: &Vector3<f64>) -> f64 {
    let east = Vector3::z().cross(r).normalize();
    let north = r.normalize().cross(&east);
    v.dot(&east).atan2(v.dot(&north))
}

/// Two-body RK4 step (ground track after cutoff only).
fn coast_step(s: &State, dt: f64) -> State {
    let f = |r: &Vector3<f64>| -EGM2008_GM / r.norm().powi(3) * r;
    let (k1r, k1v) = (s.v, f(&s.r));
    let (k2r, k2v) = (s.v + 0.5 * dt * k1v, f(&(s.r + 0.5 * dt * k1r)));
    let (k3r, k3v) = (s.v + 0.5 * dt * k2v, f(&(s.r + 0.5 * dt * k2r)));
    let (k4r, k4v) = (s.v + dt * k3v, f(&(s.r + dt * k3r)));
    State { r: s.r + dt / 6.0 * (k1r + 2.0 * k2r + 2.0 * k3r + k4r), v: s.v + dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v), m: s.m }
}

/// Geodetic latitude [deg] at which the ground track crosses `longitude` [deg]; `omega`
/// is the rotation rate of the Earth. The inertial frame has the separation
/// point at longitude 0 at t = 0; the path is continued without thrust.
fn latitude_at(path: &[(f64, State)], from: &Launch, longitude: f64, omega: f64) -> f64 {
    let point = |(t, s): &(f64, State)| ((from.longitude + s.r.y.atan2(s.r.x) - omega * t).to_degrees(), ecef_to_geodetic(&s.r).unwrap().lat.to_degrees());
    let mut track = path.to_vec();
    while point(track.last().unwrap()).0 < longitude {
        let (t, s) = track[track.len() - 1];
        assert!(t < 3000.0, "the track does not reach {longitude} deg");
        track.push((t + 2.0, coast_step(&s, 2.0)));
    }
    let k = track.iter().position(|p| point(p).0 >= longitude).unwrap();
    let ((x0, y0), (x1, y1)) = (point(&track[k - 1]), point(&track[k]));
    y0 + (y1 - y0) * (longitude - x0) / (x1 - x0)
}

/// Meridian on which the two tracks are compared: across the Florida
/// peninsula and the Straits of Florida.
const STRAIT_LONGITUDE_DEG: f64 = -82.0;

#[test]
fn c49_launch_sides_report_only() {
    // Rulings 37 section 5 and 40 sections 1 and 4: ground track and cutoff
    // orbit of both launch azimuths of the target inclination. Report-only;
    // the side is chosen by the FAA text in ascent.yaml, not by this table.
    let a = yaml("ascent.yaml");
    let v = yaml("vehicle.yaml");
    let dry = value(&v, "ship.dry_mass_dlr_v2_model");
    let m0 = dry + scan("vehicle").1;
    let round = |x: f64, digits: i32| (x * 10f64.powi(digits)).round() / 10f64.powi(digits);
    let mut rows = Vec::new();
    let mut latitudes = Vec::new();
    for mirrored in [false, true] {
        let from = launch(mirrored);
        let flight = fly("vehicle", 2.0, 0.05, m0, &from);
        // Ruling 41: the side in use must not need the last solution again.
        assert!(mirrored || flight.reused.is_empty(), "south-east side: a solve failed with {:?} s left", flight.reused);
        let (t, s) = flight.path[flight.path.len() - 1];
        let (ra, rp, i) = try_orbit(&s).unwrap();
        let lat = latitude_at(&flight.path, &from, STRAIT_LONGITUDE_DEG, WGS84_OMEGA);
        let still = latitude_at(&flight.path, &from, STRAIT_LONGITUDE_DEG, 0.0);
        latitudes.push(lat);
        rows.push(serde_json::json!({
            "side": if mirrored { "north-east (not used)" } else { "south-east (used)" },
            "launch_azimuth_inertial_deg": round(from.azimuth.to_degrees(), 3),
            "separation_latitude_deg": round(from.latitude.to_degrees(), 3),
            "cutoff_after_separation_s": round(t, 1),
            "last_solution_flown_on_with_seconds_left": flight.reused.iter().map(|x| round(*x, 2)).collect::<Vec<_>>(),
            "cutoff_inclination_deg": round(i.to_degrees(), 4),
            "cutoff_apogee_altitude_km": round((ra - WGS84_A) / 1e3, 2),
            "cutoff_perigee_altitude_km": round((rp - WGS84_A) / 1e3, 2),
            "cutoff_azimuth_inertial_deg": round(azimuth_of(&s.r, &s.v).to_degrees(), 2),
            "cutoff_azimuth_earth_relative_deg": round(azimuth_of(&s.r, &(s.v - ground_motion(&s.r))).to_degrees(), 2),
            "cutoff_radius_minus_equatorial_radius_km": round((s.r.norm() - WGS84_A) / 1e3, 3),
            "cutoff_height_above_ellipsoid_km": round(ecef_to_geodetic(&s.r).unwrap().h / 1e3, 3),
            "latitude_at_82w_deg": round(lat, 2),
            "latitude_at_82w_without_earth_rotation_deg": round(still, 2),
        }));
    }
    let report = serde_json::json!({
        "note": "Written by C49_ascent_guidance.rs (UPDATE_C49=1). Report-only (ruling 40): the two launch azimuths of the Flight 10 target inclination. The side is chosen by the FAA text cited in ascent.yaml target.launch_azimuth, never by this table. Latitudes are geodetic, on the integrated track (powered flight, then two-body coast), with the rotation of the Earth.",
        "ship_dry_mass_kg": dry,
        "target": {"inclination_deg": value(&v, "flights.flight10.orbit.inclination"), "apogee_altitude_km": value(&v, "flights.flight10.orbit.apogee_altitude") / 1e3, "perigee_altitude_km": value(&a, "target.perigee_altitude") / 1e3, "perigee_range_km": [value(&a, "target.perigee_min") / 1e3, value(&a, "target.perigee_max") / 1e3]},
        "sides": rows,
    });
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c49_launch_sides.json");
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    print!("{text}");
    if std::env::var("UPDATE_C49").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "c49_launch_sides.json is out of date (UPDATE_C49=1)");
    // The sides must be told apart on this meridian.
    assert!(latitudes[1] - latitudes[0] > 1.0);
}

#[test]
fn c49_inertial_and_earth_relative_azimuth() {
    // Ruling 40 section 4: launch_azimuth is the inertial direction of the
    // plane; over the ground the same velocity points further south, because
    // the rotation of the Earth takes away eastward speed only. Checked
    // against the plane triangle of velocities at the pad latitude.
    let (a, v) = (yaml("ascent.yaml"), yaml("vehicle.yaml"));
    let lat = value(&v, "launch_site.starbase_latitude").to_radians();
    let az = value(&a, "target.launch_azimuth").to_radians();
    let r = (WGS84_A + value(&a, "target.cutoff_altitude")) * Vector3::new(lat.cos(), 0.0, lat.sin());
    let speed = (EGM2008_GM / r.norm()).sqrt();
    let inertial = speed * launch_direction(az, lat);
    let relative = inertial - ground_motion(&r);
    let surface = WGS84_OMEGA * r.norm() * lat.cos();
    let expected = (speed * az.sin() - surface).atan2(speed * az.cos());
    println!("C49 azimuth: inertial {:.3} deg, Earth-relative {:.3} deg", az.to_degrees(), azimuth_of(&r, &relative).to_degrees());
    assert!((azimuth_of(&r, &inertial) - az).abs() < 1e-12);
    assert!((azimuth_of(&r, &relative) - expected).abs() < 1e-12);
    assert!((azimuth_of(&r, &(relative + ground_motion(&r))) - az).abs() < 1e-12);
    // Counterexample: leaving the rotation out misses the difference.
    assert!((azimuth_of(&r, &relative) - az).to_degrees() > 0.2);
}

#[test]
fn c49_flight10_cutoff_reading_agrees_with_the_target_perigee() {
    // Ruling 40 section 2, a consistency check and not a validation (JSR may
    // have used the same webcast reading): speed and altitude shown when the
    // speed stops rising, with the apogee and inclination of the target, give
    // a perigee inside the JSR #849 range. The webcast altitude is taken above
    // the WGS84 ellipsoid (ruling 37), the orbit heights of JSR above the
    // equatorial radius. Taking both above the equatorial radius is printed
    // beside it.
    let (a, v) = (yaml("ascent.yaml"), yaml("vehicle.yaml"));
    let read: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/webcast/f10_ascent_end_overlay.json")).unwrap()).unwrap();
    let speed = read["seco"]["rows"].as_array().unwrap().iter().filter_map(|x| x["speed"].as_f64()).fold(0.0, f64::max) / 3.6;
    let inc = value(&v, "flights.flight10.orbit.inclination").to_radians();
    let apogee = WGS84_A + value(&v, "flights.flight10.orbit.apogee_altitude");
    let from = launch(false);
    let m0 = value(&v, "ship.dry_mass_dlr_v2_model") + scan("vehicle").1;
    let cutoff = fly("vehicle", 2.0, 0.05, m0, &from).path.pop().unwrap().1;
    let lat = ecef_to_geodetic(&cutoff.r).unwrap().lat;
    let height = value(&a, "target.cutoff_altitude");
    let ellipsoid = |h: f64| geodetic_to_ecef(&Geodetic { lat, lon: 0.0, h }).unwrap();
    let r = ellipsoid(height);
    let perigee = |r: &Vector3<f64>, speed: f64| {
        let (lat, up) = ((r.z / r.norm()).asin(), r.normalize());
        let direction = launch_direction(std::f64::consts::PI - (inc.cos() / lat.cos()).asin(), lat);
        let hor = try_target_plane_normal(r, &direction, inc).unwrap().cross(&up).normalize();
        let v2 = inertial_velocity(r, &hor, &up, speed, 0.0).norm_squared();
        1.0 / (1.0 / r.norm() - v2 / (2.0 * EGM2008_GM)) - apogee - WGS84_A
    };
    let p = perigee(&r, speed);
    println!(
        "C49 Flight 10 cutoff reading {:.0} km/h at latitude {:.2} deg: perigee {:.1} km ({:.2} km per km/h, {:.2} km per 0.5 km of altitude); altitude above the equatorial radius instead: {:.1} km",
        speed * 3.6,
        lat.to_degrees(),
        p / 1e3,
        (perigee(&r, speed + 1.0 / 3.6) - p) / 1e3,
        (perigee(&ellipsoid(height + 500.0), speed) - p) / 1e3,
        perigee(&((WGS84_A + height) * r.normalize()), speed) / 1e3
    );
    assert!(p > value(&a, "target.perigee_min") && p < value(&a, "target.perigee_max"));
    // Counterexample: the speed taken as inertial gives no such orbit.
    let v2 = speed * speed;
    assert!(1.0 / (1.0 / r.norm() - v2 / (2.0 * EGM2008_GM)) - apogee - WGS84_A < -1e6);
}

#[test]
fn c49_cutoff_height_is_above_the_ellipsoid() {
    // Ruling 40 section 5: the radius follows the latitude of the integrated
    // cutoff. Counterexample: the equatorial radius plus the same height ends
    // kilometres higher.
    let a = yaml("ascent.yaml");
    let height = value(&a, "target.cutoff_altitude");
    let m0 = value(&yaml("vehicle.yaml"), "ship.dry_mass_dlr_v2_model") + scan("vehicle").1;
    let end = fly("vehicle", 2.0, 0.05, m0, &launch(false)).path.pop().unwrap().1;
    let at = ecef_to_geodetic(&end.r).unwrap();
    let below = WGS84_A + height - end.r.norm();
    println!("C49 cutoff at geodetic latitude {:.3} deg: {:.4} km above the ellipsoid, {:.3} km below the equatorial radius plus the same height", at.lat.to_degrees(), at.h / 1e3, below / 1e3);
    assert!((at.h - height).abs() < 1.0);
    let wrong = ecef_to_geodetic(&(end.r.normalize() * (WGS84_A + height))).unwrap().h - height;
    assert!(wrong > 3000.0 && (wrong - below).abs() < 10.0);
}
