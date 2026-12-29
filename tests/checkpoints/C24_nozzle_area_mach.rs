//! C24 — L2 nozzle: isentropic area–Mach relation (spec §13.3).
//! Pass: solver output satisfies the analytic relation within 0.1 %.
//! Reference: analytic solution; area ratio 34.34 from data/vehicle.yaml
//! (raptor.family.nozzle_area_ratio_booster, source S3). The γ values are a
//! test sweep; the engine's real γ comes from the combustion table (C23).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{area_ratio, mach_from_area_ratio, pressure_ratio, temperature_ratio, thrust_coefficient};
#[path = "../support/gates.rs"]
mod gates;

const RAPTOR_BOOSTER_AREA_RATIO: f64 = 34.34; // vehicle.yaml, S3

#[test]
fn c24_closed_form_points() {
    // M = 1 is the throat for every γ.
    for g in [1.1, 1.2, 1.3, 1.4] {
        assert!((area_ratio(1.0, g) - 1.0).abs() < 1e-15);
    }
    // γ = 1.4, M = 2: A/A* = ½ (1.5)³ = 1.6875 exactly; p/p₀ = 1.8^−3.5; T/T₀ = 1/1.8.
    assert!((area_ratio(2.0, 1.4) - 1.6875).abs() < 1e-14);
    assert!((pressure_ratio(2.0, 1.4) - 1.8f64.powf(-3.5)).abs() < 1e-15);
    assert!((temperature_ratio(2.0, 1.4) - 1.0 / 1.8).abs() < 1e-15);
    assert!((mach_from_area_ratio(1.6875, 1.4, true) - 2.0).abs() < 1e-12);
}

#[test]
fn c24_inverse_matches_analytic_relation() {
    let mut worst = 0.0f64;
    for &g in &[1.10, 1.15, 1.20, 1.25, 1.30, 1.40] {
        for &eps in &[1.01, 1.5, 5.0, 10.0, RAPTOR_BOOSTER_AREA_RATIO, 80.0, 200.0] {
            for sup in [true, false] {
                let m = mach_from_area_ratio(eps, g, sup);
                assert_eq!(m > 1.0, sup, "wrong branch for eps={eps}, γ={g}");
                let rel = ((area_ratio(m, g) - eps) / eps).abs();
                worst = worst.max(rel);
            }
        }
    }
    let me = mach_from_area_ratio(RAPTOR_BOOSTER_AREA_RATIO, 1.2, true);
    println!("C24: worst |A/A*(M) − ε|/ε = {worst:.2e}; ε = 34.34, γ = 1.2 → M_e = {me:.6}");
    gates::gate("C24.area_ratio_worst_rel", worst);
    assert!(worst < 1e-3);
}

#[test]
fn c24_thrust_coefficient_limits() {
    // Optimum expansion (pa = pe) removes the pressure term; vacuum adds pe/pc·ε.
    let (g, eps, pc) = (1.2, RAPTOR_BOOSTER_AREA_RATIO, 1.0);
    let pe = pressure_ratio(mach_from_area_ratio(eps, g, true), g) * pc;
    let cf_opt = thrust_coefficient(eps, g, pc, pe);
    let cf_vac = thrust_coefficient(eps, g, pc, 0.0);
    assert!((cf_vac - cf_opt - pe / pc * eps).abs() < 1e-12);
    // Momentum term → its ε → ∞ limit sqrt(2γ²/(γ−1) (2/(γ+1))^((γ+1)/(γ−1))) from below.
    let cf_inf = (2.0 * g * g / (g - 1.0) * (2.0 / (g + 1.0)).powf((g + 1.0) / (g - 1.0))).sqrt();
    assert!(cf_opt < cf_inf);
    println!("C24: γ = 1.2, ε = 34.34: C_F(opt) = {cf_opt:.5}, C_F(vac) = {cf_vac:.5}, C_F(∞) = {cf_inf:.5}");
}

// C129 (independent reference, spec §16.9): the inverse test above checks the
// solver against the same closed form it inverts. Independent of that closed
// form, the quasi-one-dimensional conservation laws give the area–velocity
// relation [推導]: continuity d(ρVA) = 0, Euler dp = −ρV dV and isentropic
// dp = a² dρ give dA/A = (M² − 1) dV/V; with V = M a and
// a² = a₀² / (1 + (γ−1)M²/2), dV/V = dM / (M (1 + (γ−1)M²/2)). So
//   ln(A/A*) = ∫₁^M (m² − 1) / (m (1 + (γ−1)m²/2)) dm,
// integrated here numerically (composite Simpson, 4000 panels; convergence:
// the error of the 4000-panel value is about (S₄₀₀₀ − S₂₀₀₀)/15, required
// ≤ 1e−10, ten times below the check). The library's A/A*(M) must match it to ≤ 1e−9 relative
// (set before running), and a deliberately broken closed form (exponent
// (γ+1)/(γ−1) instead of (γ+1)/(2(γ−1))) must fail the same check.

/// ln(A/A*) from the area–velocity relation, Simpson with `n` panels.
pub fn ln_area_ratio_ode(m: f64, g: f64, n: usize) -> f64 {
    let f = |x: f64| (x * x - 1.0) / (x * (1.0 + 0.5 * (g - 1.0) * x * x));
    let h = (m - 1.0) / n as f64;
    let mut s = f(1.0) + f(m);
    for i in 1..n {
        s += f(1.0 + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

fn worst_vs_ode(ar: &dyn Fn(f64, f64) -> f64) -> (f64, f64) {
    let (mut worst, mut conv) = (0.0f64, 0.0f64);
    for &g in &[1.10, 1.15, 1.20, 1.25, 1.30, 1.40] {
        for &m in &[0.05, 0.3, 0.7, 0.99, 1.01, 1.5, 2.0, 3.0, 4.5, 6.0] {
            let fine = ln_area_ratio_ode(m, g, 4000);
            conv = conv.max((fine - ln_area_ratio_ode(m, g, 2000)).abs());
            worst = worst.max((ar(m, g) / fine.exp() - 1.0).abs());
        }
    }
    (worst, conv)
}

#[test]
fn c24_area_ratio_matches_conservation_law_integral() {
    let (worst, conv) = worst_vs_ode(&area_ratio);
    let broken = |m: f64, g: f64| (1.0 / m) * ((2.0 / (g + 1.0)) * (1.0 + 0.5 * (g - 1.0) * m * m)).powf((g + 1.0) / (g - 1.0));
    let (worst_broken, _) = worst_vs_ode(&broken);
    println!("C24/C129: A/A*(M) vs ∫ of the area–velocity relation: worst rel {worst:.2e} (Simpson 2000→4000 change {conv:.1e}); broken exponent {worst_broken:.2e}");
    assert!(conv / 15.0 <= 1e-10, "quadrature not converged: {conv:e}");
    assert!(worst <= 1e-9, "A/A*(M) disagrees with the conservation-law integral: {worst:e}");
    assert!(worst_broken > 1e-9, "the check would not catch a wrong exponent");
    // The inverse, through the same independent reference.
    let me = mach_from_area_ratio(RAPTOR_BOOSTER_AREA_RATIO, 1.2, true);
    assert!((ln_area_ratio_ode(me, 1.2, 4000).exp() / RAPTOR_BOOSTER_AREA_RATIO - 1.0).abs() <= 1e-9);
}
