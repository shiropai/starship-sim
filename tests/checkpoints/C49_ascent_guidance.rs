//! C49 — Ascent guidance convergence, vacuum phase, no perturbations (spec §13.6).
//! Pass: closed-loop guidance (re-solved every 2 s) drives the vehicle from
//! a post-staging state to cutoff on the target orbit: apogee 192 km and
//! inclination 26.5° (Flight 11, S5 via vehicle.yaml) and perigee 0 km
//! (design: inside the sourced −6…4 km range), within the design thresholds
//! below. Vehicle mass/thrust and the initial state are test inputs.

use nalgebra::{Vector3, Vector4};
use starship_core::env::constants::R_EARTH_EQ;
use starship_core::gnc::ascent::{frame, orbit, predict, solve, target_plane_normal, State, Target, Vehicle};

const APOGEE_TOL_M: f64 = 1000.0; // design
const PERIGEE_TOL_M: f64 = 1000.0; // design
const INC_TOL_DEG: f64 = 0.05; // design

fn sourced(doc: &serde_yaml::Value, path: &[&str]) -> f64 {
    let mut v = doc;
    for k in path {
        v = &v[*k];
    }
    assert_eq!(v["status"].as_str(), Some("sourced"));
    v["value"].as_f64().unwrap()
}

#[test]
fn c49_closed_loop_reaches_target_orbit() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let apogee = sourced(&doc, &["flights", "flight11", "orbit", "apogee_altitude"]);
    let inc = sourced(&doc, &["flights", "flight11", "orbit", "inclination"]).to_radians();
    let tgt = Target { r_apogee: R_EARTH_EQ + apogee, r_perigee: R_EARTH_EQ, inclination: inc, r_cutoff: R_EARTH_EQ + 150e3 };
    let veh = Vehicle { thrust: 1.4e7, mdot: 1.4e7 / (370.0 * 9.80665) };
    // Post-staging state (test input): 70 km, 1.6 km/s, 20° flight path, slightly out of plane.
    let lat = 25.99f64.to_radians();
    let r0 = (R_EARTH_EQ + 70e3) * Vector3::new(lat.cos(), 0.0, lat.sin());
    let up = r0.normalize();
    let n0 = target_plane_normal(&r0, &Vector3::new(0.0, 1.0, 0.0), inc);
    let hor = n0.cross(&up).normalize();
    let v0 = 1600.0 * (20f64.to_radians().cos() * hor + 20f64.to_radians().sin() * up) + 15.0 * n0;
    let mut s = State { r: r0, v: v0, m: 1.6e6 };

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
        "C49: cutoff after {t:.1} s, mass {:.0} kg; apogee {:.2} km (err {ea:.1} m), perigee {:.2} km (err {ep:.1} m), inclination {:.4}° (err {ei:.2e}°)",
        s.m,
        (ra - R_EARTH_EQ) / 1e3,
        (rp - R_EARTH_EQ) / 1e3,
        i.to_degrees()
    );
    assert!(ea.abs() < APOGEE_TOL_M && ep.abs() < PERIGEE_TOL_M && ei.abs() < INC_TOL_DEG);
}
