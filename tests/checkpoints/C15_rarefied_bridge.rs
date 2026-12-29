//! C15 — Rarefied-flow bridging (spec §13.3).
//! Pass: (1) the free-molecular panel formulas, integrated over a meshed
//! sphere, reproduce the closed-form free-molecular sphere drag (diffuse
//! reflection) within 1e−3 — two independent analytic results agreeing;
//! (2) the bridged model tends to the continuum (modified Newtonian) result
//! for Kn → 0 and to the free-molecular result for Kn → ∞: within 1e−6
//! (relative) once the erf-log weight P_b is below 1e−6 or above 1 − 1e−6
//! (C81: Wilmoth et al. 1998 erf-log bridge replaced the sine-squared form,
//! which reached the limits exactly at chosen Knudsen numbers);
//! (3) in between it is smooth and monotone across the transition.
//! s, T_w/T∞, Mach and γ are test inputs; the bridge constants are the
//! vehicle.yaml values (aerothermo.bridge_*).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{bridge, bridged_force_over_q as force_over_q, newton_force_over_q as newton, sphere};
use nalgebra::Vector3;
use starship_core::aero::rarefied::Bridge;
#[path = "../support/gates.rs"]
mod gates;

fn bridge_params() -> Bridge {
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let v = |k: &str| d["aerothermo"][k]["value"].as_f64().unwrap();
    Bridge { delta_kn: v("bridge_delta_kn"), kn_m: v("bridge_kn_m") }
}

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
        let f = force_over_q(&panels, &v, 10.0, 1.4, s, tau, 1e6, &bridge_params());
        let cd = f.dot(&v) / (std::f64::consts::PI * r * r);
        let cd_a = cd_sphere_fm(s, tau);
        let rel = ((cd - cd_a) / cd_a).abs();
        worst = worst.max(rel);
        println!("C15: FM sphere s {s}, τ {tau}: panels CD {cd:.5}, closed form {cd_a:.5} ({rel:.1e})");
    }
    gates::gate("C15.free_molecular_worst_rel", worst);
    assert!(worst < 1e-3);
}

#[test]
fn c15_limits_are_reached() {
    let b = bridge_params();
    let panels = sphere(1.0, 60, 120);
    let v = Vector3::new(0.3, 0.0, -1.0).normalize();
    let (fc, _) = newton(&panels, &v, 10.0, 1.4);
    let fm = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, 1e12, &b);
    // Knudsen numbers where P_b < 1e−6 and P_b > 1 − 1e−6.
    let lo = b.kn_m * (-3.5 * b.delta_kn / std::f64::consts::PI.sqrt()).exp();
    let hi = b.kn_m * (3.5 * b.delta_kn / std::f64::consts::PI.sqrt()).exp();
    assert!(bridge(lo, &b) < 1e-6 && bridge(hi, &b) > 1.0 - 1e-6);
    for kn in [lo, lo / 10.0] {
        let f = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn, &b);
        assert!((f - fc).norm() <= 1e-6 * fc.norm(), "Kn {kn:e} not continuum");
    }
    for kn in [hi, hi * 10.0] {
        let f = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn, &b);
        assert!((f - fm).norm() <= 1e-6 * fm.norm(), "Kn {kn:e} not free molecular");
    }
    println!("C15: continuum within 1e-6 below Kn {lo:.2e}, free molecular above Kn {hi:.2e}");
}

#[test]
fn c15_transition_is_smooth_and_monotone() {
    let b = bridge_params();
    let panels = sphere(1.0, 60, 120);
    let v = Vector3::new(0.0, 0.0, -1.0);
    let mut last = f64::NEG_INFINITY;
    let mut max_jump = 0.0f64;
    for i in 0..=400 {
        let kn = 10f64.powf(-5.0 + 8.0 * i as f64 / 400.0);
        let cd = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, kn, &b).dot(&v);
        if last.is_finite() {
            assert!(cd >= last - 1e-12, "not monotone at Kn {kn}");
            max_jump = max_jump.max(cd - last);
        }
        last = cd;
    }
    let first = force_over_q(&panels, &v, 10.0, 1.4, 8.0, 0.2, 1e-5, &b).dot(&v);
    println!("C15: largest step between neighbouring Kn samples {max_jump:.4} (of ΔCD {:.3})", last - first);
    assert!(max_jump < 0.05 * (last - first));
}
