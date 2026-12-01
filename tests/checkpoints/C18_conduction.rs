//! C18 — 1D conduction: semi-infinite solid with constant surface heat flux
//! (spec §13.3). Pass: the Crank–Nicolson finite-volume solver matches the
//! analytic solution within 1 % at the surface and at interior depths:
//!   T(x,t) − T0 = (2q/k)√(αt/π) e^{−x²/(4αt)} − (q x / k) erfc(x / (2√(αt)))
//! (Carslaw & Jaeger). Energy absorbed equals q·t. Material values and flux
//! are test inputs (a generic insulator), not Starship tile data.

use starship_core::thermo::conduction::Wall;

fn erfc(x: f64) -> f64 {
    // Independent series / asymptotic evaluation (no shared code with core).
    if x < 3.0 {
        let (mut sum, mut term, mut n) = (0.0f64, x, 0.0f64);
        while n < 200.0 {
            sum += term / (2.0 * n + 1.0);
            n += 1.0;
            term *= -x * x / n;
            if term.abs() < 1e-18 {
                break;
            }
        }
        1.0 - 2.0 / std::f64::consts::PI.sqrt() * sum
    } else {
        let mut t = 1.0;
        let mut s = 1.0;
        for k in 1..8 {
            t *= -(2.0 * k as f64 - 1.0) / (2.0 * x * x);
            s += t;
        }
        (-x * x).exp() / (x * std::f64::consts::PI.sqrt()) * s
    }
}

#[test]
fn c18_semi_infinite_constant_flux() {
    let (k, rho, cp, q, t0) = (0.05, 150.0, 1000.0, 2.0e4, 300.0);
    let alpha = k / (rho * cp);
    let t_end = 60.0;
    // Graded mesh, total depth ≫ thermal penetration 4√(αt) ≈ 0.02 m.
    let mut w = Wall::graded(2.0e-5, 1.03, 200, k, rho, cp, t0);
    let depth: f64 = w.dx.iter().sum();
    assert!(depth > 10.0 * (alpha * t_end).sqrt());
    let dt = 1e-3;
    let steps = (t_end / dt) as usize;
    for _ in 0..steps {
        w.step(dt, q);
    }
    let xs = w.centres();
    let exact = |x: f64| t0 + 2.0 * q / k * (alpha * t_end / std::f64::consts::PI).sqrt() * (-x * x / (4.0 * alpha * t_end)).exp()
        - q * x / k * erfc(x / (2.0 * (alpha * t_end).sqrt()));
    let mut worst = 0.0f64;
    for (i, &x) in xs.iter().enumerate() {
        let rise_exact = exact(x) - t0;
        if rise_exact < 0.05 * (exact(0.0) - t0) {
            break; // compare where the rise is significant
        }
        let rel = ((w.t[i] - t0) - rise_exact).abs() / rise_exact;
        worst = worst.max(rel);
    }
    // Surface: extrapolate the first cell centre to x = 0 is not needed — the
    // first cell centre is at 10 µm; compare it directly (included above).
    let e = w.energy(t0);
    let e_rel = (e - q * t_end).abs() / (q * t_end);
    println!("C18: surface rise {:.2} K (exact {:.2} K); worst relative error over the heated layer {worst:.2e}; energy balance {e_rel:.1e}", w.t[0] - t0, exact(xs[0]) - t0);
    assert!(worst < 0.01);
    assert!(e_rel < 1e-9);
}
