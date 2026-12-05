//! C20 — Sloshing: first-mode frequency of a cylindrical tank (spec §13.3).
//! Pass: the time-domain slosh model oscillates at the analytic frequency of
//! Abramson, NASA SP-106 (1966), eq. 2.19 (report p. 22), within 1 %.
//! Tank radius / fill depths / accelerations are test inputs, not vehicle data.

use starship_core::fluid::slosh::{first_mode_omega, xi11, SloshPendulum};
use starship_core::PHYSICS_DT;
#[path = "../support/gates.rs"]
mod gates;

#[test]
fn c20_first_root_matches_sp106_table() {
    // SP-106 lists ε₁ = 1.841 (3 decimals).
    let xi = xi11();
    println!("C20: ξ11 = {xi:.9}");
    assert!((xi - 1.841).abs() < 5e-4);
}

/// Measure the oscillation period from upward zero crossings.
fn measured_omega(p: &mut SloshPendulum, g: f64, seconds: f64) -> f64 {
    p.theta = 1e-3;
    p.theta_dot = 0.0;
    let steps = (seconds / PHYSICS_DT) as usize;
    let mut crossings = Vec::new();
    let mut prev = p.theta;
    for i in 0..steps {
        p.step(PHYSICS_DT, g, 0.0);
        if prev < 0.0 && p.theta >= 0.0 {
            let f = -prev / (p.theta - prev);
            crossings.push((i as f64 + f) * PHYSICS_DT);
        }
        prev = p.theta;
    }
    let n = crossings.len() - 1;
    let period = (crossings[n] - crossings[0]) / n as f64;
    2.0 * std::f64::consts::PI / period
}

#[test]
fn c20_time_domain_model_matches_analytic_frequency() {
    let radius = 4.5; // test input
    let mut worst = 0.0f64;
    for &g in &[9.80665, 20.0, 40.0] {
        for &depth in &[0.5, 2.0, 4.5, 20.0] {
            let w = first_mode_omega(g, radius, depth);
            let mut p = SloshPendulum::for_cylinder(g, radius, depth, 0.0);
            let wm = measured_omega(&mut p, g, 60.0);
            let rel = ((wm - w) / w).abs();
            worst = worst.max(rel);
            println!("C20: g = {g:>7.3}, h/a = {:.3}: ω analytic = {w:.6} rad/s, model = {wm:.6} rad/s, rel = {rel:.2e}", depth / radius);
        }
    }
    gates::gate("C20.worst_rel_error", worst);
    assert!(worst < 1e-2);
}

#[test]
fn c20_baffle_damping_decays() {
    let mut p = SloshPendulum::for_cylinder(9.80665, 4.5, 4.5, 0.05);
    p.theta = 0.01;
    let mut peak_late = 0.0f64;
    for i in 0..60_000 {
        p.step(PHYSICS_DT, 9.80665, 0.0);
        if i > 50_000 {
            peak_late = peak_late.max(p.theta.abs());
        }
    }
    assert!(peak_late < 0.01 * 0.05, "damped slosh did not decay: {peak_late}");
}
