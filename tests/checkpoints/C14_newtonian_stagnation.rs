//! C14 — Panel method: blunt-body stagnation pressure (spec §13.3).
//! Pass: Cp,max of the panel method agrees within 1 % with the analytic
//! normal-shock + modified-Newtonian value, (a) as a formula, checked against
//! an independent normal-shock + isentropic computation, (b) on the
//! stagnation panel of a meshed sphere, and (c) integrated: the sphere's drag
//! coefficient equals the analytic modified-Newtonian result Cp,max/2.
//! Reference: analytic solutions (Rayleigh pitot formula; Newtonian sphere).
//! γ = 1.4 and Mach 5–25 are test inputs (spec: panel method for Mach > 5).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{cp_max, newton_force_over_q as force_over_q, panel_cp, sphere};
use nalgebra::Vector3;
#[path = "../support/gates.rs"]
mod gates;

/// Independent path: normal-shock jump, then isentropic stagnation behind it.
fn cp_max_two_step(m1: f64, g: f64) -> f64 {
    let m1s = m1 * m1;
    let p2_p1 = 1.0 + 2.0 * g / (g + 1.0) * (m1s - 1.0);
    let m2s = (1.0 + 0.5 * (g - 1.0) * m1s) / (g * m1s - 0.5 * (g - 1.0));
    let p02_p2 = (1.0 + 0.5 * (g - 1.0) * m2s).powf(g / (g - 1.0));
    (p02_p2 * p2_p1 - 1.0) / (0.5 * g * m1s)
}

#[test]
fn c14_cp_max_formula() {
    for m in [5.0, 8.0, 12.0, 20.0, 25.0] {
        let a = cp_max(m, 1.4);
        let b = cp_max_two_step(m, 1.4);
        assert!(((a - b) / b).abs() < 1e-12, "M {m}: {a} vs {b}");
    }
    // Large-Mach limit for γ = 1.4: Cp,max → 1.839.
    println!("C14: Cp,max(γ 1.4): M5 {:.4}, M25 {:.4}", cp_max(5.0, 1.4), cp_max(25.0, 1.4));
}

#[test]
fn c14_stagnation_panel_and_sphere_drag() {
    let r = 4.5; // test input
    let panels = sphere(r, 180, 360);
    let v_hat = Vector3::new(0.0, 0.0, -1.0); // flow towards −z hits the +z pole
    let mut worst = 0.0f64;
    for m in [5.0, 10.0, 25.0] {
        let cpm = cp_max(m, 1.4);
        // Stagnation panel: the one whose normal is most opposed to the flow.
        let stag = panels.iter().max_by(|a, b| (-a.normal.dot(&v_hat)).partial_cmp(&(-b.normal.dot(&v_hat))).unwrap()).unwrap();
        let cp_stag = panel_cp(stag, &v_hat, cpm);
        let (f, _) = force_over_q(&panels, &v_hat, m, 1.4);
        let cd = f.dot(&v_hat) / (core::f64::consts::PI * r * r);
        let e1 = ((cp_stag - cpm) / cpm).abs();
        let e2 = ((cd - 0.5 * cpm) / (0.5 * cpm)).abs();
        worst = worst.max(e1.max(e2));
        println!("C14: M {m}: Cp,max {cpm:.5}, stagnation panel {cp_stag:.5} ({e1:.1e}); sphere CD {cd:.5} vs Cp,max/2 {:.5} ({e2:.1e})", 0.5 * cpm);
    }
    gates::gate("C14.worst_rel_error", worst);
    assert!(worst < 0.01);
}
