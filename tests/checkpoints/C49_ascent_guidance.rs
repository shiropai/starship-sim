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
    let mut s = State { r: r0, v: v0, m: d(vehicle_key, "initial_mass") };
    let (apogee_tol, perigee_tol, inc_tol) = (d("tolerances", "apogee"), d("tolerances", "perigee"), d("tolerances", "inclination"));

    let cycle = 2.0;
    let dt = 0.05;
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
        "C49 [{vehicle_key}]: cutoff after {t:.1} s, mass {:.0} kg; apogee {:.2} km (err {ea:.1} m), perigee {:.2} km (err {ep:.1} m), inclination {:.4}° (err {ei:.2e}°)",
        s.m,
        (ra - R_EARTH_EQ) / 1e3,
        (rp - R_EARTH_EQ) / 1e3,
        i.to_degrees()
    );
    assert!(ea.abs() < apogee_tol && ep.abs() < perigee_tol && ei.abs() < inc_tol);
}

#[test]
fn c49_closed_loop_reaches_target_orbit() {
    // V2 (Block 2 Ship, Raptor 2: calibration base) and V3 (the product:
    // Ship V3, Raptor 3 + RVac 3; supervisor note 2026-12-05).
    run_case("vehicle");
    run_case("vehicle_v3");
}
