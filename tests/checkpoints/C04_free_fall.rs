//! C04 — Integrator: vacuum free fall for 10 s (spec §13.3).
//! Pass: |h_sim − ½ g t²| < 1 mm. Reference: analytic solution.
//! g = g₀ = 9.80665 m/s² (exact by definition) in a uniform field.

use nalgebra::{Matrix3, Vector3};
use starship_core::env::constants::G0;
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};
use starship_core::PHYSICS_DT;
#[path = "../support/gates.rs"]
mod gates;

#[test]
fn c04_vacuum_free_fall_10s() {
    let inertia = Matrix3::identity();
    let loads = Loads { accel_eci: Vector3::new(0.0, 0.0, -G0), ..Default::default() };
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), 1.0).unwrap();
    let steps = (10.0 / PHYSICS_DT).round() as usize;
    let mut t = 0.0;
    for i in 0..steps {
        s = try_rk4_step(t, &s, PHYSICS_DT, |_, x| try_derivative(x, &inertia, &inertia, &loads)).unwrap();
        t = (i + 1) as f64 * PHYSICS_DT;
    }
    let drop_sim = -s.r.z;
    let drop_exact = 0.5 * G0 * t * t;
    let err = (drop_sim - drop_exact).abs();
    println!("C04: t = {t} s, sim drop = {drop_sim:.9} m, exact = {drop_exact:.9} m, |err| = {err:.3e} m");
    assert!((t - 10.0).abs() < 1e-12);
    gates::gate("C04.free_fall_error", err);
    assert!(err < 1e-3, "free-fall error {err} m ≥ 1 mm");
}
