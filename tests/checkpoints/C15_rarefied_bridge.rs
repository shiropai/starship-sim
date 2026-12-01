//! C15 — Rarefied-flow bridging (spec §13.3).
//! Pass: (1) the free-molecular panel formulas, integrated over a meshed
//! sphere, reproduce the closed-form free-molecular sphere drag (diffuse
//! reflection) within 1e−3 — two independent analytic results agreeing;
//! (2) the bridged model equals the continuum (modified Newtonian) result
//! exactly for Kn ≤ 1e−3 and the free-molecular result exactly for Kn ≥ 10;
//! (3) in between it is smooth: no jump at either end (value and slope vs
//! log Kn continuous) and monotone across the transition.
//! s, T_w/T∞, Mach and γ are test inputs.

use nalgebra::Vector3;
use starship_core::aero::newtonian::{force_over_q as newton, sphere};
use starship_core::aero::rarefied::{bridge, force_over_q};

/// Independent erf for the reference formula: Taylor series for x < 3,
/// asymptotic erfc series beyond (both standard; no shared code with core).
fn erf(x: f64) -> f64 {
    if x < 3.0 {
        return libm_erf(x);
    }
    let sp = std::f64::consts::PI.sqrt();
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..8 {
        term *= -(2.0 * k as f64 - 1.0) / (2.0 * x * x);
        sum += term;
    }
    1.0 - (-x * x).exp() / (x * sp) * sum
}
fn libm_erf(x: f64) -> f64 {
    // Independent evaluation by Taylor series (converges for |x| < ~6 with f64).
    let mut sum: f64 = 0.0;
    let mut term = x;
    let mut n: f64 = 0.0;
    while term.abs() > 1e-17 * sum.abs().max(1e-300) || n < 5.0 {
        sum += term / (2.0 * n + 1.0);
        n += 1.0;
        term *= -x * x / n;
        if n > 200.0 {
            break;
        }
    }
    2.0 / std::f64::consts::PI.sqrt() * sum
}

/// Closed-form free-molecular sphere drag, diffuse reflection.
fn cd_sphere_fm(s: f64, tau: f64) -> f64 {
    let sp = std::f64::consts::PI.sqrt();
    (2.0 * s * s + 1.0) / (sp * s.powi(3)) * (-s * s).exp() + (4.0 * s.powi(4) + 4.0 * s * s - 1.0) / (2.0 * s.powi(4)) * erf(s)
        + 2.0 * sp / (3.0 * s) * tau.sqrt()
}

#[test]
fn c15_fm_panels_reproduce_fm_sphere() {
    let r = 1.0;
    let panels = sphere(r, 240, 480);
    let v = Vector3::new(0.0, 0.0, -1.0);
    let mut worst = 0.0f64;
    for (s, tau) in [(2.0, 1.0), (5.0, 0.3), (10.0, 0.1), (20.0, 0.05)] {
        let f = force_over_q(&panels, &v, 10.0, 1.4, s, tau, 100.0);
        let cd = f.dot(&v) / (std::f64::consts::PI * r * r);
        let cd_a = cd_sphere_fm(s, tau);
        let rel = ((cd - cd_a) / cd_a).abs();
        worst = worst.max(rel);
        println!("C15: FM sphere s {s}, τ {tau}: panels CD {cd:.5}, closed form {cd_a:.5} ({rel:.1e})");
    }
    assert!(worst < 1e-3);
}

#[test]
fn c15_limits_are_exact() {
    let panels = sphere(1.0, 60, 120);
    let v = Vector3::new(0.3, 0.0, -1.0).normalize();
    let (fc, _) = newton(&panels, &v, 10.0, 1.4);
    let fm = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, 1e3);
    for kn in [1e-6, 1e-4, 1e-3] {
        assert_eq!(force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn), fc, "Kn {kn} must be pure continuum");
    }
    for kn in [10.0, 100.0] {
        assert_eq!(force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn), fm, "Kn {kn} must be pure free molecular");
    }
}

#[test]
fn c15_transition_is_smooth_and_monotone() {
    assert_eq!(bridge(1e-3), 0.0);
    assert!((bridge(10.0) - 1.0).abs() < 1e-15);
    // Slope vs log10 Kn vanishes at both ends (no kink).
    let d = |x: f64| (bridge(10f64.powf(x + 1e-6)) - bridge(10f64.powf(x - 1e-6))) / 2e-6;
    assert!(d(-3.0 + 1e-6).abs() < 1e-4 && d(1.0 - 1e-6).abs() < 1e-4);
    let panels = sphere(1.0, 60, 120);
    let v = Vector3::new(0.0, 0.0, -1.0);
    let mut last = f64::NEG_INFINITY;
    let mut max_jump = 0.0f64;
    for i in 0..=400 {
        let kn = 10f64.powf(-4.0 + 6.0 * i as f64 / 400.0);
        let cd = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn).dot(&v);
        if last.is_finite() {
            assert!(cd >= last - 1e-12, "not monotone at Kn {kn}");
            max_jump = max_jump.max(cd - last);
        }
        last = cd;
    }
    println!("C15: largest step between neighbouring Kn samples {max_jump:.4} (of ΔCD {:.3})", last - force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, 1e-4).dot(&v));
    assert!(max_jump < 0.05 * last);
}
