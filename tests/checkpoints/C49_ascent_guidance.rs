//! C49 — Ascent guidance convergence, vacuum phase, no perturbations (spec §13.6).
//! Pass: closed-loop guidance (re-solved every 2 s) drives the vehicle from
//! a post-staging state to cutoff on the target orbit: apogee 192 km and
//! inclination 26.5° (Flight 11, S5 via vehicle.yaml) and perigee 0 km
//! (design: inside the sourced −6…4 km range), within the design thresholds.
//! C78: thrust and Isp come from the L1 Raptor 2 model (simulated), the
//! initial state from the Flight 11 webcast just before separation (sourced /
//! derived); the deliberate out-of-plane error and the tolerances are
//! numerical design values; the initial mass and the cutoff altitude are
//! still unverified. The same scenario runs with the V3 vehicle
//! (vehicle_v3: Raptor 3 + RVac 3, simulated per C85).
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use nalgebra::{Vector3, Vector4};
use starship_core::env::constants::R_EARTH_EQ;
use starship_core::gnc::ascent::{frame, orbit, predict, solve, target_plane_normal, State, Target, Vehicle};


fn sourced(doc: &serde_yaml::Value, path: &[&str]) -> f64 {
    let mut v = doc;
    for k in path {
        v = &v[*k];
    }
    assert_eq!(v["status"].as_str(), Some("sourced"));
    v["value"].as_f64().or(v["placeholder"].as_f64()).unwrap()
}

fn run_case(vehicle_key: &str) {
    let e = run_with(vehicle_key, 2.0, 0.05);
    assert!(e[0].abs() < e[3] && e[1].abs() < e[4] && e[2].abs() < e[5]);
}

/// Returns [apogee error m, perigee error m, inclination error deg, tolerances...].
fn run_with(vehicle_key: &str, cycle: f64, dt: f64) -> [f64; 6] {
    run_mass(vehicle_key, cycle, dt, 1.0)
}

fn run_mass(vehicle_key: &str, cycle: f64, dt: f64, mass_factor: f64) -> [f64; 6] {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let apogee = sourced(&doc, &["flights", "flight11", "orbit", "apogee_altitude"]);
    let inc = sourced(&doc, &["flights", "flight11", "orbit", "inclination"]).to_radians();
    let a: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/ascent.yaml")).unwrap()).unwrap();
    let d = |x: &str, y: &str| {
        assert!(matches!(a[x][y]["status"].as_str(), Some("design") | Some("unverified") | Some("sourced") | Some("derived") | Some("simulated")));
        a[x][y]["value"].as_f64().or(a[x][y]["placeholder"].as_f64()).unwrap()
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
    let n0 = target_plane_normal(&r0, &Vector3::new(0.0, 1.0, 0.0), inc);
    let hor = n0.cross(&up).normalize();
    let fpa = d("initial_state", "flight_path").to_radians();
    let v0 = d("initial_state", "speed") * (fpa.cos() * hor + fpa.sin() * up) + d("initial_state", "out_of_plane_speed") * n0;
    let mut s = State { r: r0, v: v0, m: mass_factor * d(vehicle_key, "initial_mass") };
    let (apogee_tol, perigee_tol, inc_tol) = (d("tolerances", "apogee"), d("tolerances", "perigee"), d("tolerances", "inclination"));

    let mut p = Vector4::new(0.3, -0.002, 0.0, 300.0);
    let mut t = 0.0;
    loop {
        let n = target_plane_normal(&s.r, &s.v, inc);
        p = solve(&s, &n, &tgt, &veh, p, dt).expect("guidance failed to converge");
        let fr = frame(&s, &n);
        if p[3] <= cycle {
            s = predict(&s, &fr, &p, p[3], &veh, dt);
            t += p[3];
            break;
        }
        s = predict(&s, &fr, &p, cycle, &veh, dt);
        t += cycle;
        p[0] += p[1] * cycle; // re-reference the linear term to the new cycle start
        p[3] -= cycle;
        assert!(t < 2000.0);
    }
    let (ra, rp, i) = orbit(&s);
    let (ea, ep, ei) = (ra - tgt.r_apogee, rp - tgt.r_perigee, (i - inc).to_degrees());
    println!(
        "C49 [{vehicle_key}, cycle {cycle} s, dt {dt} s]: cutoff after {t:.1} s, mass {:.0} kg; apogee {:.2} km (err {ea:.1} m), perigee {:.2} km (err {ep:.1} m), inclination {:.4}° (err {ei:.2e}°)",
        s.m,
        (ra - R_EARTH_EQ) / 1e3,
        (rp - R_EARTH_EQ) / 1e3,
        i.to_degrees()
    );
    [ea, ep, ei, apogee_tol, perigee_tol, inc_tol]
}

#[test]
fn c49_closed_loop_reaches_target_orbit() {
    // V2 (Block 2 Ship, Raptor 2: calibration base) and V3 (the product:
    // Ship V3, Raptor 3 + RVac 3; supervisor note 2026-12-05).
    run_case("vehicle");
    run_case("vehicle_v3");
}

#[test]
fn c49_tolerances_rest_on_converged_errors() {
    // Supervisor ruling 12 (tolerance evidence): refine the guidance cycle
    // (2 -> 1 -> 0.5 s) and the integration step (0.05 -> 0.025 s); the
    // orbit errors stay converged and the tolerances are at least 10 times
    // the largest error found.
    for key in ["vehicle", "vehicle_v3"] {
        let mut worst = [0.0f64; 3];
        let mut tol = [0.0f64; 3];
        for (cycle, dt) in [(2.0, 0.05), (1.0, 0.05), (0.5, 0.05), (2.0, 0.025), (1.0, 0.025), (0.5, 0.025)] {
            let e = run_with(key, cycle, dt);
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
fn c49_initial_mass_sensitivity_report_only() {
    // Supervisor ruling 12: the initial mass is still provisional; report
    // whether the guidance still converges with it changed by -20 % / +20 %
    // (report-only: no pass criterion beyond convergence of the solver).
    for key in ["vehicle", "vehicle_v3"] {
        for f in [0.8, 1.2] {
            match std::panic::catch_unwind(|| run_mass(key, 2.0, 0.05, f)) {
                Ok(e) => println!("C49 [{key}] initial mass x{f}: converges; apogee err {:.1} m, perigee err {:.1} m, inclination err {:.2e} deg", e[0], e[1], e[2]),
                Err(_) => println!("C49 [{key}] initial mass x{f}: guidance does NOT converge (report-only)"),
            }
        }
    }
}
