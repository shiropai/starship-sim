//! C49 — Ascent guidance convergence, vacuum phase, no perturbations (spec §13.6).
//! Pass: closed-loop guidance (re-solved every 2 s) drives the vehicle from
//! a post-staging state to cutoff on the target orbit: apogee 192 km and
//! inclination 26.4° (Flight 11, JSR #850 / GCAT via vehicle.yaml, unofficial
//! since C130) and perigee −1 km (midpoint of the JSR #850 estimate −6…4 km),
//! within the tolerances.
//! C78: thrust and Isp come from the L1 Raptor 2 model (simulated), the
//! initial state from the Flight 11 webcast just before separation (sourced /
//! derived; its speed is Earth-relative, so the rotation of the Earth is added,
//! supervisor review 2026-12-22-c), the cutoff altitude from the same webcast at SECO; the
//! deliberate out-of-plane error and the tolerances are numerical design
//! values (tolerances backed by a step-refinement study). The initial mass is scanned over the whole Ship dry-mass range (ruling
//! 13); the same scenario runs with the V3 vehicle (vehicle_v3: Raptor 3 +
//! RVac 3, simulated per C85, V2 Flight 11 boundary conditions).

use nalgebra::Vector3;
use starship_core::env::constants::R_EARTH_EQ;
use starship_core::env::earth::WGS84_OMEGA;
use starship_core::gnc::ascent::{try_frame, try_initial_guess, try_orbit, try_predict, try_solve, try_target_plane_normal, State, Target, Vehicle};


/// Flight 11 target orbit: an independent post-flight estimate (JSR #850,
/// unofficial since C130 / Gemini G-02; never a validation reference).
fn flight11_orbit(doc: &serde_yaml::Value, path: &[&str]) -> f64 {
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

/// Guidance run from the separation state with initial mass `m0`; returns
/// [apogee error m, perigee error m, inclination error deg, apogee tol,
/// perigee tol, inclination tol, cutoff mass kg].
fn run_with(vehicle_key: &str, cycle: f64, dt: f64, m0: f64) -> [f64; 7] {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let apogee = flight11_orbit(&doc, &["flights", "flight11", "orbit", "apogee_altitude"]);
    let inc = flight11_orbit(&doc, &["flights", "flight11", "orbit", "inclination"]).to_radians();
    let a: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/ascent.yaml")).unwrap()).unwrap();
    let d = |x: &str, y: &str| {
        assert!(matches!(a[x][y]["status"].as_str(), Some("design") | Some("sourced") | Some("derived") | Some("simulated")));
        a[x][y]["value"].as_f64().unwrap()
    };
    let tgt = Target {
        r_apogee: R_EARTH_EQ + apogee,
        r_perigee: R_EARTH_EQ + d("target", "perigee_altitude"),
        inclination: inc,
        r_cutoff: R_EARTH_EQ + d("target", "cutoff_altitude"),
    };
    let thrust = d(vehicle_key, "thrust");
    let veh = Vehicle { thrust, mdot: thrust / (d(vehicle_key, "isp_vac") * 9.80665) };
    let lat = d("initial_state", "latitude").to_radians();
    let r0 = (R_EARTH_EQ + d("initial_state", "altitude")) * Vector3::new(lat.cos(), 0.0, lat.sin());
    let up = r0.normalize();
    let n0 = try_target_plane_normal(&r0, &Vector3::new(0.0, 1.0, 0.0), inc).unwrap();
    let hor = n0.cross(&up).normalize();
    let fpa = d("initial_state", "flight_path").to_radians();
    let v0 = inertial_velocity(&r0, &hor, &up, d("initial_state", "speed"), fpa) + d("initial_state", "out_of_plane_speed") * n0;
    let mut s = State { r: r0, v: v0, m: m0 };
    let (apogee_tol, perigee_tol, inc_tol) = (d("tolerances", "apogee"), d("tolerances", "perigee"), d("tolerances", "inclination"));

    // Review 12 R12-1: physically derived start, not fixed numbers.
    let mut p = try_initial_guess(&s, &try_target_plane_normal(&s.r, &s.v, inc).unwrap(), &tgt, &veh).unwrap();
    let mut t = 0.0;
    loop {
        let n = try_target_plane_normal(&s.r, &s.v, inc).unwrap();
        p = try_solve(&s, &n, &tgt, &veh, p, dt).unwrap().expect("guidance failed to converge");
        let fr = try_frame(&s, &n).unwrap();
        if p[3] <= cycle {
            s = try_predict(&s, &fr, &p, p[3], &veh, dt).unwrap();
            t += p[3];
            break;
        }
        s = try_predict(&s, &fr, &p, cycle, &veh, dt).unwrap();
        t += cycle;
        p[0] += p[1] * cycle; // re-reference the linear term to the new cycle start
        p[3] -= cycle;
        assert!(t < 2000.0);
    }
    let (ra, rp, i) = try_orbit(&s).unwrap();
    let (ea, ep, ei) = (ra - tgt.r_apogee, rp - tgt.r_perigee, (i - inc).to_degrees());
    println!(
        "C49 [{vehicle_key}, cycle {cycle} s, dt {dt} s]: cutoff after {t:.1} s, mass {:.0} kg; apogee {:.2} km (err {ea:.1} m), perigee {:.2} km (err {ep:.1} m), inclination {:.4}° (err {ei:.2e}°)",
        s.m,
        (ra - R_EARTH_EQ) / 1e3,
        (rp - R_EARTH_EQ) / 1e3,
        i.to_degrees()
    );
    [ea, ep, ei, apogee_tol, perigee_tol, inc_tol, s.m]
}

#[test]
fn c49_closed_loop_reaches_target_orbit() {
    // Supervisor ruling 13: the guidance must converge over the whole Ship
    // dry-mass range (numerical check, A5), for V2 (calibration base) and V3
    // (the product; V2 Flight 11 boundary conditions). A dry mass at which the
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
    let (lat, fpa) = (s("latitude").to_radians(), s("flight_path").to_radians());
    let inc = flight11_orbit(&yaml("vehicle.yaml"), &["flights", "flight11", "orbit", "inclination"]).to_radians();
    let r = (R_EARTH_EQ + s("altitude")) * Vector3::new(lat.cos(), 0.0, lat.sin());
    let up = r.normalize();
    let n = try_target_plane_normal(&r, &Vector3::new(0.0, 1.0, 0.0), inc).unwrap();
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
        println!("C49 [{key}] largest dry mass that still reaches the Flight 11 target: {:.1} t (propellant {:.0} t, no pre-separation use)", lo / 1e3, prop / 1e3);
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
