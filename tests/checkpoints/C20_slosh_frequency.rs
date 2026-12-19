//! C20 — Sloshing: first-mode frequency of a cylindrical tank (spec §13.3).
//! Pass: the time-domain slosh model oscillates at the analytic frequency of
//! Abramson, NASA SP-106 (1966), eq. 2.19 (report p. 22), within 1 %.
//! Tank radius / fill depths / accelerations are test inputs, not vehicle data.

use starship_core::fluid::slosh::{try_first_mode_omega, xi11, SloshPendulum};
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
        p.try_step(PHYSICS_DT, g, 0.0).unwrap();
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
            let w = try_first_mode_omega(g, radius, depth).unwrap();
            let mut p = SloshPendulum::try_for_cylinder(g, radius, depth, 0.0).unwrap();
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
    let mut p = SloshPendulum::try_for_cylinder(9.80665, 4.5, 4.5, 0.05).unwrap();
    p.theta = 0.01;
    let mut peak_late = 0.0f64;
    for i in 0..60_000 {
        p.try_step(PHYSICS_DT, 9.80665, 0.0).unwrap();
        if i > 50_000 {
            peak_late = peak_late.max(p.theta.abs());
        }
    }
    assert!(peak_late < 0.01 * 0.05, "damped slosh did not decay: {peak_late}");
}

/// J₁′(x) from the power series of J₁ (Abramowitz & Stegun, NBS AMS 55,
/// 1964, eq. 9.1.10), summed term by term. Independent of the core code.
fn j1_prime_series(x: f64) -> f64 {
    let h = x / 2.0;
    let (mut sum, mut term) = (0.0f64, 0.5f64); // k = 0: (2k+1)/2 · h^{2k} / (k!(k+1)!)
    for k in 0..40u32 {
        let kf = k as f64;
        sum += term;
        // next term ratio: −h² (2k+3) / ((2k+1)(k+1)(k+2))
        term *= -h * h * (2.0 * kf + 3.0) / ((2.0 * kf + 1.0) * (kf + 1.0) * (kf + 2.0));
    }
    sum
}

/// First positive zero of J₁′ by bisection on the series (independent of core).
fn xi11_independent() -> f64 {
    let (mut lo, mut hi) = (1.5f64, 2.5f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if j1_prime_series(lo) * j1_prime_series(mid) <= 0.0 { hi = mid } else { lo = mid }
    }
    0.5 * (lo + hi)
}

/// SP-106 eq. 2.19 (Abramson 1966, p. 22) evaluated independently in the test.
fn omega_independent(xi: f64, g: f64, a: f64, h: f64) -> f64 {
    (g / a * xi * (xi * h / a).tanh()).sqrt()
}

/// C129: C20 compared only the time-domain model against the core's own
/// `first_mode_omega`, which shares ξ₁₁ and the formula with the model.
/// Now both are checked against references that do not come from core/src:
///   * ξ₁₁ against the published table value j′₁,₁ = 1.84118 (Abramowitz &
///     Stegun, NBS AMS 55, 1964, Table 9.5; page not checked from here) and
///     against an independent series + bisection root;
///   * ω against SP-106 eq. 2.19 evaluated in this file with that root.
/// 【找不到】 SP-106's experimental frequency data (its figures comparing
/// theory with tests) could not be read from this environment, so the
/// reference is the published analytic result, not the experiments.
/// Deliberately broken versions (as in C95) must be caught.
#[test]
fn c20_frequency_matches_independent_sp106_and_table_root() {
    let xi_ind = xi11_independent();
    let xi_core = xi11();
    println!("C20: ξ11 core = {xi_core:.9}, series = {xi_ind:.9}, A&S Table 9.5 = 1.84118");
    assert!((xi_ind - 1.84118).abs() < 5e-6, "independent root disagrees with the A&S table");
    assert!((xi_core - xi_ind).abs() < 1e-9);

    let radius = 4.5; // test input
    let (mut worst_formula, mut worst_model) = (0.0f64, 0.0f64);
    let (mut worst_broken_tanh, mut worst_broken_root) = (0.0f64, 0.0f64);
    for &g in &[9.80665, 20.0, 40.0] {
        for &depth in &[0.5, 2.0, 4.5, 20.0] {
            let w_ref = omega_independent(xi_ind, g, radius, depth);
            worst_formula = worst_formula.max(((try_first_mode_omega(g, radius, depth).unwrap() - w_ref) / w_ref).abs());
            let mut p = SloshPendulum::try_for_cylinder(g, radius, depth, 0.0).unwrap();
            worst_model = worst_model.max(((measured_omega(&mut p, g, 60.0) - w_ref) / w_ref).abs());
            // Broken 1: depth factor dropped (deep-tank formula everywhere).
            let b1 = (g / radius * xi_ind).sqrt();
            worst_broken_tanh = worst_broken_tanh.max(((b1 - w_ref) / w_ref).abs());
            // Broken 2: J₁ zero instead of J₁′ zero.
            let b2 = omega_independent(3.8317, g, radius, depth);
            worst_broken_root = worst_broken_root.max(((b2 - w_ref) / w_ref).abs());
        }
    }
    println!("C20: core formula vs independent {worst_formula:.2e}; time-domain model vs independent {worst_model:.2e}");
    println!("C20: broken (no tanh) {worst_broken_tanh:.2e}; broken (J1 root) {worst_broken_root:.2e}");
    assert!(worst_formula < 1e-12);
    assert!(worst_model < 1e-2);
    assert!(worst_broken_tanh >= 1e-2, "dropped depth factor was not caught");
    assert!(worst_broken_root >= 1e-2, "wrong Bessel root was not caught");
}

/// D-70 (2): SP-106 experimental first-mode frequencies, Figure 2.22
/// (Abramson 1966, NASA SP-106, report p. 47 = PDF p. 54; ref. 2.43), as
/// digitized by D-45 in data/reference/slosh/sp106_fig2_22.yaml (affine fit
/// with rotation; each point carries its own bound u fixed before this test).
/// The tank in the experiment is a circular cylinder with a hemispherical
/// bottom; h is measured from the lowest point, so eq. 2.19 (flat bottom) is
/// not the same problem.
///
/// Bracket 【推導】: the first sloshing eigenvalue is the minimum of the
/// Rayleigh quotient ∫_V |∇φ|² / ∫_F φ² over φ with ∫_F φ = 0 (F = free
/// surface). Restricting a trial function of V′ to V ⊂ V′ (same F) keeps the
/// denominator and does not raise the numerator, so λ(V) ≤ λ(V′), with
/// ω² = g·λ. For h > a the liquid lies between a flat-bottom
/// cylinder of depth h − a (inside it) and one of depth h (containing it), all
/// with the same free surface, hence
///   ω_flat(h − a) ≤ ω_exp(h) ≤ ω_flat(h).
/// Only points with h/a > 1.05 are used (for h ≤ a the inner domain is empty).
/// Tolerance: the per-point u_h_over_a and u_lambda1 of the D-45 file. The
/// experimental uncertainty of ref. 2.43 is 【找不到】.
#[test]
fn c20_sp106_fig2_22_experiment_within_domain_bracket() {
    let text = include_str!("../../data/reference/slosh/sp106_fig2_22.yaml");
    // Rows: `  - [D01, h_over_a, lambda1, u_h_over_a, u_lambda1, [..], [..], r]`
    let rows: Vec<(String, f64, f64, f64, f64)> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("- [D"))
        .map(|l| {
            let body = l.trim_start().trim_start_matches("- [");
            let f: Vec<&str> = body.split(',').map(|s| s.trim()).collect();
            let p = |i: usize| f[i].parse::<f64>().unwrap();
            (f[0].to_string(), p(1), p(2), p(3), p(4))
        })
        .collect();
    assert_eq!(rows.len(), 12, "Figure 2.22 has 12 markers");

    let (g, a) = (9.80665f64, 1.0f64);
    let param = |depth: f64| try_first_mode_omega(g, a, depth).unwrap() * (a / g).sqrt();
    let flat = |xi: f64, depth: f64| (xi * (xi * depth / a).tanh()).sqrt();
    let deep = |xi: f64, _depth: f64| xi.sqrt();
    let inside = |f: &dyn Fn(f64) -> f64, h: f64, y: f64, uh: f64, ul: f64| {
        f(h - a - uh) - ul <= y && y <= f(h + uh) + ul
    };

    let xi_ind = xi11_independent();
    let (mut used, mut miss_root, mut miss_tanh) = (0, 0, 0);
    for (id, h, y, uh, ul) in rows.iter().filter(|r| r.1 > 1.05) {
        let (h, y, uh, ul) = (*h, *y, *uh, *ul);
        let (lo, hi) = (param(h - a - uh), param(h + uh));
        let root_in = inside(&|d| flat(3.8317, d), h, y, uh, ul);
        let tanh_in = inside(&|d| deep(xi_ind, d), h, y, uh, ul);
        println!(
            "C20: SP-106 Fig 2.22 {id} h/a = {h:.4} ± {uh}: exp {y:.4} ± {ul}, bracket [{lo:.4}, {hi:.4}], margin to upper {:.4}; broken J1 root {}, broken no-tanh {}",
            hi + ul - y,
            if root_in { "in" } else { "MISS" },
            if tanh_in { "in" } else { "MISS" },
        );
        assert!(lo - ul <= y && y <= hi + ul, "{id} h/a = {h}: {y} outside [{lo}, {hi}] ± {ul}");
        // The core and the independent eq. 2.19 agree at the bracket ends.
        assert!((param(h + uh) - flat(xi_ind, h + uh)).abs() < 1e-12);
        used += 1;
        // Broken 1: J₁ zero (3.8317) in place of J₁′ zero.
        if !root_in { miss_root += 1 }
        // Broken 2: depth factor dropped.
        if !tanh_in { miss_tanh += 1 }
    }
    println!("C20: {used} experimental points in bracket; broken J1 root misses {miss_root}, broken no-tanh misses {miss_tanh}");
    assert_eq!(used, 4);
    assert!(miss_root >= 1, "wrong Bessel root was not caught by the experiment");
    assert!(miss_tanh >= 1, "dropped depth factor was not caught by the experiment");
}
