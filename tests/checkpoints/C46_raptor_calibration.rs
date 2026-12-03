//! C46 — Raptor 3 calibration (spec §13.5; user chose option 3 on 2026-12-01:
//! identifiability calibration + RVac 3 area-ratio fit).
//! Pass:
//!  1. Identifiability: with the one public sea-level target (2,452 kN, S3)
//!     only one thrust-chamber parameter can be fitted. Measured log-sensitivity
//!     of thrust: c* efficiency 0 (unidentifiable), CF efficiency and chamber
//!     pressure both ≈ 1 and collinear → only Pc is calibrated; CF and c*
//!     efficiencies must not be `calibrated` in vehicle.yaml.
//!  2. Calibration-solver convergence: fitted values reproduce their sourced
//!     targets to ≤ 1e−6 (not a ±3 % validation — a fit reproducing its own
//!     target validates nothing; supervisor review 1, P1-2) and lie in
//!     their declared physical ranges: Pc → 2,452 kN; RVac 3 area ratio →
//!     2,697 kN vacuum thrust (S3, the vacuum variant), assuming a shared
//!     chamber and throat (listed in vehicle.yaml assumptions).
//!  3. Held-out data: no Raptor 3 hold-out exists in public data. The test
//!     states that explicitly (no validation.yaml entry for a raptor3 config)
//!     and keeps two report-only cross-checks: the 2019 FAA operating point
//!     (same data as C26; it does not exercise the calibrated Pc) and the
//!     model's sea-level and vacuum Isp against the 350 s in SpaceX's August 2024
//!     table — unlabelled (sea level or vacuum) and for the 280 tf target design,
//!     a different configuration.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::calibration::{rvac_thrust_vac, thrust_log_sensitivity, Knob};
use starship_core::raptor::l1::{thrust_chamber, L1Params};

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn node<'a>(doc: &'a Value, path: &str) -> &'a Value {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v
}
fn val(doc: &Value, path: &str) -> f64 {
    node(doc, path)["value"].as_f64().or(node(doc, path)["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
}
fn status<'a>(doc: &'a Value, path: &str) -> &'a str {
    node(doc, path)["status"].as_str().unwrap()
}
fn params(doc: &Value, pc: f64) -> L1Params {
    let r = val(doc, "raptor.raptor3.l1.throat_radius");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.raptor3.l1.nozzle_area_ratio"),
        chamber_pressure: pc,
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.raptor3.l1.cstar_efficiency"),
        cf_efficiency: l1("cf_efficiency"),
        film_fraction: val(doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l1("opb_mixture_ratio"),
        fpb_mixture_ratio: l1("fpb_mixture_ratio"),
        eta_pump_ox: l1("eta_pump_ox"),
        eta_pump_fuel: l1("eta_pump_fuel"),
        eta_turbine_ox: l1("eta_turbine_ox"),
        eta_turbine_fuel: l1("eta_turbine_fuel"),
        k_main_injector: l1("k_main_injector"),
        k_preburner_injector: l1("k_preburner_injector"),
        k_cooling_jacket: l1("k_cooling_jacket"),
        pump_inlet_ox: l1("pump_inlet_ox"),
        pump_inlet_fuel: l1("pump_inlet_fuel"),
    }
}

#[test]
fn c46_identifiability() {
    let doc = vehicle();
    let p = params(&doc, val(&doc, "raptor.raptor3.l1.chamber_pressure_100"));
    let s_pc = thrust_log_sensitivity(&p, Knob::ChamberPressure, P0).unwrap();
    let s_cf = thrust_log_sensitivity(&p, Knob::CfEfficiency, P0).unwrap();
    let s_cs = thrust_log_sensitivity(&p, Knob::CstarEfficiency, P0).unwrap();
    println!("C46: d lnF / d lnθ at sea level: Pc {s_pc:.4}, CF eff {s_cf:.4}, c* eff {s_cs:.2e}");
    // c* efficiency does not enter steady thrust (F = CF·Pc·A*).
    assert!(s_cs.abs() < 1e-9);
    // One target, two non-zero sensitivities → a 1×2 Jacobian of rank 1:
    // Pc and CF efficiency cannot both be fitted.
    assert!(s_pc > 0.5 && s_cf > 0.5);
    // Exactly one of them is calibrated to the sea-level target; the others stay design/sourced.
    assert_eq!(status(&doc, "raptor.raptor3.l1.chamber_pressure_100"), "calibrated");
    assert_ne!(status(&doc, "raptor.raptor3.l1.cf_efficiency"), "calibrated");
    assert_ne!(status(&doc, "raptor.raptor3.l1.cstar_efficiency"), "calibrated");
}

#[test]
fn c46_fits_reproduce_targets_in_range() {
    let doc = vehicle();
    let pc = val(&doc, "raptor.raptor3.l1.chamber_pressure_100");
    let p = params(&doc, pc);
    let in_range = |path: &str, x: f64| {
        let lo = val(&doc, &format!("{path}.physical_range.min"));
        let hi = val(&doc, &format!("{path}.physical_range.max"));
        assert!(x >= lo && x <= hi, "{path} = {x} outside [{lo}, {hi}]");
    };
    // Sea-level engine: Pc → 2,452 kN.
    let f_sl = thrust_chamber(&p, P0).unwrap().4;
    let t_sl = val(&doc, "raptor.raptor3.thrust_sl");
    in_range("raptor.raptor3.l1.chamber_pressure_100", pc);
    // RVac 3: area ratio → 2,697 kN vacuum (shared chamber and throat assumed).
    let eps = val(&doc, "raptor.rvac3.area_ratio");
    let f_rv = rvac_thrust_vac(pc, p.throat_area, p.cf_efficiency, eps).unwrap();
    let t_rv = val(&doc, "raptor.rvac3.thrust_vac");
    in_range("raptor.rvac3.area_ratio", eps);
    let asm = node(&doc, "raptor.rvac3.area_ratio")["assumptions"].as_sequence().unwrap();
    assert!(asm.iter().any(|a| a["text"].as_str().unwrap().contains("shares the sea-level Raptor 3 chamber")));
    let r1 = (f_sl - t_sl) / t_sl;
    let r2 = (f_rv - t_rv) / t_rv;
    println!("C46: Pc {:.2} bar → F_sl {:.1} kN ({r1:+.1e}); RVac ε {eps:.2} → F_vac {:.1} kN ({r2:+.1e})", pc / 1e5, f_sl / 1e3, f_rv / 1e3);
    assert!(r1.abs() <= 1e-6 && r2.abs() <= 1e-6, "calibration solver did not converge");
    // RVac must out-thrust the sea-level engine in vacuum (larger nozzle).
    assert!(f_rv > thrust_chamber(&p, 0.0).unwrap().3);
}

#[test]
fn c46_no_raptor3_holdout_and_report_only_cross_checks() {
    let doc = vehicle();
    // Review S2-1: Raptor 3 itself has NO hold-out data. No independent public
    // Raptor 3 operating point exists (chamber pressure, flow and Isp are not
    // published), so every Raptor 3 number here is calibrated or analog, and
    // the only independent check of the method is C26 on the 2019 engine.
    let reg: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/validation.yaml")).unwrap()).unwrap();
    let gated_raptor3 = reg["validations"].as_sequence().unwrap().iter().any(|v| v["model_config"].as_str() == Some("raptor3") && v["report_only"].as_bool() != Some(true));
    assert!(!gated_raptor3, "a gated Raptor 3 validation appeared — update C46 to use it");

    // Report only (1): 2019 FAA operating point (C26 data; calibrated Pc not involved).
    let p19 = params(&doc, val(&doc, "raptor.family.chamber_pressure_2019"));
    let mdot = thrust_chamber(&p19, P0).unwrap().0;
    let refv = val(&doc, "raptor.family.total_flow_2019");
    // Report only (2): model sea-level Isp vs the 2024 chart value (280 tf target design).
    let p3 = params(&doc, val(&doc, "raptor.raptor3.l1.chamber_pressure_100"));
    let (md3, _, _, _, f_sl) = thrust_chamber(&p3, P0).unwrap();
    let (_, _, _, f_vac, _) = thrust_chamber(&p3, P0).unwrap();
    let isp_sl = f_sl / (md3 * 9.80665);
    let isp_vac = f_vac / (md3 * 9.80665);
    let chart = val(&doc, "raptor.raptor3_2024_target.isp_unlabelled");
    println!(
        "C46 report-only: 2019 FAA point ṁ {mdot:.1} vs {refv:.1} kg/s ({:+.2} %); model Isp SL {isp_sl:.1} s / vac {isp_vac:.1} s vs 2024 table {chart:.0} s (unlabelled, 280 tf target design: {:+.2} % / {:+.2} %)",
        100.0 * (mdot - refv) / refv,
        100.0 * (isp_sl - chart) / chart,
        100.0 * (isp_vac - chart) / chart
    );
}
