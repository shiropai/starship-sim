//! C08 — Variable mass: burn in vacuum without gravity (spec §13.3).
//! Pass: Δv within 0.01 % of Tsiolkovsky Δv = vₑ ln(m₀/m_f).
//! Thrust, exhaust velocity and masses are test inputs (not vehicle values).

use nalgebra::{Matrix3, Vector3};
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};
use starship_core::PHYSICS_DT;
#[path = "../support/gates.rs"]
mod gates;

#[test]
fn c08_rocket_equation() {
    let (m0, mf) = (1000.0, 400.0);
    let thrust = 10_000.0;
    let ve = 3000.0;
    let mdot = -thrust / ve;
    let burn = (m0 - mf) / (-mdot);
    let steps = (burn / PHYSICS_DT).round() as usize;

    let inertia = Matrix3::identity();
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), m0).unwrap();
    let mut t = 0.0;
    for i in 0..steps {
        s = try_rk4_step(t, &s, PHYSICS_DT, |_, x| {
            // Thrust along body +X, rotated into ECI.
            let f = x.try_attitude().unwrap() * Vector3::new(thrust, 0.0, 0.0);
            let loads = Loads { force_eci: f, mdot, ..Default::default() };
            try_derivative(x, &inertia, &inertia, &loads)
        }).unwrap();
        t = (i + 1) as f64 * PHYSICS_DT;
    }
    let dv_sim = s.v.norm();
    let dv_exact = ve * (m0 / s.m).ln();
    let dv_nominal = ve * (m0 / mf).ln();
    let rel = ((dv_sim - dv_exact) / dv_exact).abs();
    println!("C08: burn {burn} s, m_f = {:.6} kg, Δv sim = {dv_sim:.6} m/s, Tsiolkovsky = {dv_exact:.6} m/s (nominal {dv_nominal:.6}), rel err = {rel:.3e}", s.m);
    assert!((s.m - mf).abs() < 1e-6);
    gates::gate("C08.rocket_equation_rel_error", rel);
    assert!(rel < 1e-4);
}
