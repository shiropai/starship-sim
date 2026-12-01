//! C46 — Raptor 3 calibration (spec §13.5; user chose option 3 on 2026-12-01:
//! identifiability calibration + RVac 3 area-ratio fit).
//! Pass:
//!  1. Identifiability: with the one public sea-level target (2,452 kN, S3)
//!     only one thrust-chamber parameter can be fitted. Measured log-sensitivity
//!     of thrust: c* efficiency 0 (unidentifiable), CF efficiency and chamber
//!     pressure both ≈ 1 and collinear → only Pc is calibrated; CF and c*
//!     efficiencies must not be `calibrated` in vehicle.yaml.
//!  2. Fitted values reproduce their sourced targets within ±3 % and lie in
//!     their declared physical ranges: Pc → 2,452 kN; RVac 3 area ratio →
//!     2,697 kN vacuum thrust (S3, the vacuum variant), assuming a shared
//!     chamber and throat (listed in vehicle.yaml assumptions).
//!  3. Held-out validation (not used in any fit): the 2019 FAA operating point
//!     mass flow within ±3 % (same data as C26, registered in validation.yaml).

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
    node(doc, path)["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}
fn status<'a>(doc: &'a Value, path: &str) -> &'a str {
    node(doc, path)["status"].as_str().unwrap()
}
fn params(doc: &Value, pc: f64) -> L1Params {
    let r = val(doc, "raptor.family.throat_radius_2019");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.family.nozzle_area_ratio_booster"),
        chamber_pressure: pc,
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.family.cstar_efficiency_2019"),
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
    assert_ne!(status(&doc, "raptor.family.cstar_efficiency_2019"), "calibrated");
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
    assert!(r1.abs() <= 0.03 && r2.abs() <= 0.03);
    // RVac must out-thrust the sea-level engine in vacuum (larger nozzle).
    assert!(f_rv > thrust_chamber(&p, 0.0).unwrap().3);
}

#[test]
fn c46_held_out_2019_point() {
    let doc = vehicle();
    let p = params(&doc, val(&doc, "raptor.family.chamber_pressure_2019"));
    let mdot = thrust_chamber(&p, P0).unwrap().0;
    let refv = val(&doc, "raptor.family.total_flow_2019");
    let rel = (mdot - refv) / refv;
    println!("C46 held-out (2019 FAA point, not used in any fit): ṁ {mdot:.1} vs {refv:.1} kg/s ({:+.2} %)", 100.0 * rel);
    assert!(rel.abs() <= 0.03);
}
