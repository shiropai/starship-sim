//! C60 — Conservation at the runtime step sizes (spec §15.4, reinforcing C05).
//! Pass: over one orbital period, with the step sizes the simulator actually
//! uses — 50 ms in vacuum coast and 1 ms in powered flight (vehicle.yaml
//! sim.coast_dt / sim.physics_dt) — the relative drift of
//!   * specific energy and |angular momentum| (point-mass gravity), and
//!   * specific energy incl. the J2 potential and the polar angular momentum h_z
//!     (J2 gravity, both exact invariants of an axisymmetric field)
//! stays ≤ 1e−6. The test orbit (400 km, 51.6° inclination) is a test input.

use nalgebra::{Matrix3, Vector3};
use starship_core::env::constants::{J2, MU_EARTH, R_EARTH_EQ};
use starship_core::env::gravity::{accel, point_mass};
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};
#[path = "../support/gates.rs"]
mod gates;

fn yaml_dt(key: &str) -> f64 {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    assert_eq!(doc["sim"][key]["status"].as_str(), Some("design"));
    doc["sim"][key]["value"].as_f64().unwrap()
}

fn initial() -> (BodyState, f64) {
    let r0 = R_EARTH_EQ + 400e3;
    let inc = 51.6f64.to_radians();
    let v = (MU_EARTH / r0).sqrt();
    let s = BodyState::try_new(Vector3::new(r0, 0.0, 0.0), Vector3::new(0.0, v * inc.cos(), v * inc.sin()), 1.0).unwrap();
    (s, 2.0 * std::f64::consts::PI * (r0.powi(3) / MU_EARTH).sqrt())
}

fn potential_j2(r: &Vector3<f64>) -> f64 {
    let rn = r.norm();
    let sin_phi = r.z / rn;
    let p2 = 0.5 * (3.0 * sin_phi * sin_phi - 1.0);
    -MU_EARTH / rn * (1.0 - J2 * (R_EARTH_EQ / rn).powi(2) * p2)
}

/// Max relative drift of (energy, angular-momentum measure) over one period.
fn run(dt: f64, j2: bool) -> (f64, f64) {
    let (mut s, period) = initial();
    let inertia = Matrix3::identity();
    let energy = |s: &BodyState| 0.5 * s.v.norm_squared() + if j2 { potential_j2(&s.r) } else { -MU_EARTH / s.r.norm() };
    let mom = |s: &BodyState| {
        let h = s.r.cross(&s.v);
        if j2 { h.z } else { h.norm() }
    };
    let (e0, h0) = (energy(&s), mom(&s));
    let steps = (period / dt).ceil() as usize;
    let (mut de, mut dh) = (0.0f64, 0.0f64);
    for i in 0..steps {
        s = try_rk4_step(i as f64 * dt, &s, dt, |_, x| {
            let a = if j2 { accel(&x.r) } else { point_mass(&x.r) };
            try_derivative(x, &inertia, &inertia, &Loads { accel_eci: a, ..Default::default() })
        }).unwrap();
        de = de.max(((energy(&s) - e0) / e0).abs());
        dh = dh.max(((mom(&s) - h0) / h0).abs());
    }
    (de, dh)
}

#[test]
fn c60_conservation_at_runtime_steps() {
    let coast = yaml_dt("coast_dt");
    let powered = yaml_dt("physics_dt");
    for (label, dt) in [("coast", coast), ("powered", powered)] {
        for j2 in [false, true] {
            let (de, dh) = run(dt, j2);
            println!("C60: {label} dt = {dt} s, {}: max |ΔE/E| = {de:.2e}, max |Δh/h| = {dh:.2e}", if j2 { "J2 (E incl. J2 potential, h_z)" } else { "point mass (E, |h|)" });
            gates::gate("C60.max_conservation_drift", de.max(dh));
            assert!(de <= 1e-6 && dh <= 1e-6, "{label} dt {dt} j2 {j2}: drift {de:.2e}/{dh:.2e}");
        }
    }
}
