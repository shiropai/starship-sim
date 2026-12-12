//! C21 — Feed-line pressure drop (spec §13.3).
//! Pass: model Δp within 1 % of Darcy–Weisbach with the Colebrook friction
//! factor solved exactly (bisection to machine precision). Reynolds numbers
//! and roughness values are a test sweep, not vehicle data.

use starship_core::fluid::pipe::{try_friction_factor, try_pressure_drop, RE_LAMINAR};
#[path = "../support/gates.rs"]
mod gates;

/// Colebrook solved by bisection on x = 1/√f: g(x) = x + 2 log10(ε/3.7D + 2.51 x / Re).
fn colebrook_exact(re: f64, rr: f64) -> f64 {
    let g = |x: f64| x + 2.0 * (rr / 3.7 + 2.51 * x / re).log10();
    let (mut lo, mut hi) = (0.1f64, 100.0f64);
    assert!(g(lo) < 0.0 && g(hi) > 0.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if g(mid) > 0.0 { hi = mid } else { lo = mid }
    }
    let x = 0.5 * (lo + hi);
    1.0 / (x * x)
}

#[test]
fn c21_friction_factor_matches_colebrook() {
    let mut worst = 0.0f64;
    for &re in &[4.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7, 1.0e8] {
        for &rr in &[0.0, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 5e-2] {
            let f = try_friction_factor(re, rr).unwrap();
            let fe = colebrook_exact(re, rr);
            worst = worst.max(((f - fe) / fe).abs());
        }
    }
    println!("C21: worst |f − f_Colebrook| / f_Colebrook = {worst:.2e}");
    gates::gate("C21.colebrook_worst_rel", worst);
    assert!(worst < 1e-2);
}

#[test]
fn c21_laminar_is_hagen_poiseuille() {
    for re in [10.0, 100.0, 1000.0, RE_LAMINAR - 1.0] {
        assert!((try_friction_factor(re, 1e-3).unwrap() - 64.0 / re).abs() < 1e-15);
    }
}

#[test]
fn c21_pressure_drop_is_darcy_weisbach() {
    // Test inputs only.
    let (rho, mu, v, d, l, eps) = (1000.0, 1.0e-3, 5.0, 0.1, 20.0, 1.0e-5);
    let re = rho * v * d / mu;
    let dp = try_pressure_drop(rho, mu, v, d, l, eps).unwrap();
    let dp_exact = colebrook_exact(re, eps / d) * (l / d) * 0.5 * rho * v * v;
    let rel = ((dp - dp_exact) / dp_exact).abs();
    println!("C21: Re = {re:.3e}, Δp = {dp:.3} Pa, exact = {dp_exact:.3} Pa, rel = {rel:.2e}");
    gates::gate("C21.pressure_drop_rel", rel);
    assert!(rel < 1e-2);
    // Reversing the flow reverses the sign of Δp.
    assert_eq!(try_pressure_drop(rho, mu, -v, d, l, eps).unwrap(), -dp);
}
