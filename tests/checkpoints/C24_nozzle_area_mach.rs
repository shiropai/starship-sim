//! C24 — L2 nozzle: isentropic area–Mach relation (spec §13.3).
//! Pass: solver output satisfies the analytic relation within 0.1 %.
//! Reference: analytic solution; area ratio 34.34 from data/vehicle.yaml
//! (raptor.family.nozzle_area_ratio_booster, source S3). The γ values are a
//! test sweep; the engine's real γ comes from the combustion table (C23).

use starship_core::raptor::nozzle::{area_ratio, mach_from_area_ratio, pressure_ratio, temperature_ratio, thrust_coefficient};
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
