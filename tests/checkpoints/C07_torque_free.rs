//! C07 — Torque-free rigid body (spec §13.3).
//! Pass: rotational energy and inertial angular momentum drift < 1e−6;
//! spin about the intermediate axis is unstable, spin about the major and
//! minor axes is stable (Euler equations, tennis-racket theorem).
//! Inertia diag(1, 2, 3) kg·m² is a test input.

use nalgebra::{Matrix3, Vector3};
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};
use starship_core::PHYSICS_DT;
#[path = "../support/gates.rs"]
mod gates;

fn run(w0: Vector3<f64>, seconds: f64) -> (Vec<BodyState>, Matrix3<f64>) {
    let inertia = Matrix3::from_diagonal(&Vector3::new(1.0, 2.0, 3.0));
    let inv = inertia.try_inverse().unwrap();
    let loads = Loads::default();
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), 1.0).unwrap();
    s.w = w0;
    let steps = (seconds / PHYSICS_DT) as usize;
    let mut out = Vec::with_capacity(steps / 100 + 1);
    let mut t = 0.0;
    for i in 0..steps {
        s = try_rk4_step(t, &s, PHYSICS_DT, |_, x| try_derivative(x, &inertia, &inv, &loads)).unwrap();
        t = (i + 1) as f64 * PHYSICS_DT;
        if i % 100 == 0 {
            out.push(s);
        }
    }
    out.push(s);
    (out, inertia)
}

#[test]
fn c07_conservation() {
    let w0 = Vector3::new(0.3, 1.0, 0.2);
    let (hist, inertia) = run(w0, 100.0);
    let e0 = 0.5 * w0.dot(&(inertia * w0));
    let l0 = inertia * w0; // q = identity at t = 0
    let mut de = 0.0f64;
    let mut dl = 0.0f64;
    for s in &hist {
        de = de.max(((s.try_rotational_energy(&inertia).unwrap() - e0) / e0).abs());
        dl = dl.max((s.try_angular_momentum_eci(&inertia).unwrap() - l0).norm() / l0.norm());
    }
    println!("C07: 100 s, max |ΔE/E| = {de:.3e}, max |ΔL|/|L| = {dl:.3e}");
    gates::gate("C07.energy_rel_drift", de);
    gates::gate("C07.angmom_rel_drift", dl);
    assert!(de < 1e-6);
    assert!(dl < 1e-6);
}

#[test]
fn c07_intermediate_axis_instability() {
    let eps = 1e-3;
    // Intermediate axis (y, I = 2): ω_y must reverse sign.
    let (h, _) = run(Vector3::new(eps, 1.0, eps), 60.0);
    let min_wy = h.iter().map(|s| s.w.y).fold(f64::INFINITY, f64::min);
    // Major (z) and minor (x) axes: spin component stays near its start.
    let (hz, _) = run(Vector3::new(eps, eps, 1.0), 60.0);
    let min_wz = hz.iter().map(|s| s.w.z).fold(f64::INFINITY, f64::min);
    let (hx, _) = run(Vector3::new(1.0, eps, eps), 60.0);
    let min_wx = hx.iter().map(|s| s.w.x).fold(f64::INFINITY, f64::min);
    println!("C07: min ω_y (intermediate) = {min_wy:.4}, min ω_z (major) = {min_wz:.6}, min ω_x (minor) = {min_wx:.6}");
    assert!(min_wy < -0.9, "intermediate-axis spin did not flip");
    assert!(min_wz > 0.99, "major-axis spin not stable");
    assert!(min_wx > 0.99, "minor-axis spin not stable");
}
