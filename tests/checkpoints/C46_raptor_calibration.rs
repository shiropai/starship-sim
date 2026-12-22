//! C46 — Raptor 3 calibration (spec §13.5; user chose option 3 on 2026-12-01:
//! identifiability calibration + RVac 3 fit; ruling 27, 2026-12-22: RVac 3 area
//! ratio from the official exit diameter, its chamber pressure from the thrust).
//! Pass:
//!  1. Identifiability: with the one public sea-level target (2,452 kN, S3)
//!     only one thrust-chamber parameter can be fitted. Measured log-sensitivity
//!     of thrust: c* efficiency 0 (unidentifiable), CF efficiency and chamber
//!     pressure both ≈ 1 and collinear → only Pc is calibrated; CF and c*
//!     efficiencies must not be `calibrated` in vehicle.yaml.
//!  2. Calibration-solver convergence: fitted values reproduce their sourced
//!     targets to ≤ 1e−6 (not a ±3 % validation — a fit reproducing its own
//!     target validates nothing; supervisor review 1, P1-2) and lie in
//!     their declared physical ranges: Pc → 2,452 kN; RVac 3 chamber
//!     pressure → 2,697 kN vacuum thrust (S3a), assuming the sea-level throat
//!     and CF efficiency (listed in vehicle.yaml assumptions; MA-005).
//!  2b. RVac 3 (ruling 27): thrust 275 tf and exit diameter 2.3 m hold
//!     together, each within its published rounding; ±0.5 tf moves the fitted
//!     pressure by < 0.3 % but the former area-ratio fit by > 4 %;
//!     counterexample: the former area ratio 81.75 fails the diameter check.
//!     Report only: data/reports/rvac3_sensitivity.json (nozzle efficiency or
//!     own throat instead of pressure). Regenerate with UPDATE_C46=1.
//!  3. Held-out data: no Raptor 3 hold-out exists in public data. The test
//!     states that explicitly (no validation.yaml entry for a raptor3 config)
//!     and keeps two report-only cross-checks: the 2019 FAA operating point
//!     (same data as C26; it does not exercise the calibrated Pc) and the
//!     model's sea-level and vacuum Isp against the 350 s in SpaceX's August 2024
//!     table — unlabelled (sea level or vacuum) and for the 280 tf target design,
//!     a different configuration.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::calibration::{fit_rvac_area_ratio, fit_rvac_chamber_pressure, rvac_thrust_vac, thrust_log_sensitivity, Knob};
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
    // RVac 3: chamber pressure → 2,697 kN vacuum (sea-level throat assumed).
    let eps = val(&doc, "raptor.rvac3.area_ratio");
    let pc_rv = val(&doc, "raptor.rvac3.chamber_pressure_100");
    let f_rv = rvac_thrust_vac(pc_rv, p.throat_area, p.cf_efficiency, eps).unwrap();
    let t_rv = val(&doc, "raptor.rvac3.thrust_vac");
    in_range("raptor.rvac3.chamber_pressure_100", pc_rv);
    let asm = node(&doc, "raptor.rvac3.chamber_pressure_100")["assumptions"].as_sequence().unwrap();
    assert!(asm.iter().any(|a| a["text"].as_str().unwrap().contains("same throat as the sea-level Raptor 3")));
    let r1 = (f_sl - t_sl) / t_sl;
    let r2 = (f_rv - t_rv) / t_rv;
    println!("C46: Pc {:.2} bar → F_sl {:.1} kN ({r1:+.1e}); RVac 3 ε {eps:.2}, Pc {:.2} bar → F_vac {:.1} kN ({r2:+.1e})", pc / 1e5, f_sl / 1e3, pc_rv / 1e5, f_rv / 1e3);
    assert!(r1.abs() <= 1e-6 && r2.abs() <= 1e-6, "calibration solver did not converge");
    // RVac must out-thrust the sea-level engine in vacuum (larger nozzle).
    assert!(f_rv > thrust_chamber(&p, 0.0).unwrap().3);
}

const G0: f64 = 9.80665;
/// Half of the last published digit: 275 tf and 2.3 m.
const THRUST_ROUNDING_N: f64 = 0.5e3 * G0;
const DIAMETER_ROUNDING_M: f64 = 0.05;
/// The thrust-fitted area ratio that ruling 27 replaced.
const FORMER_AREA_RATIO: f64 = 81.75303812;

fn exit_diameter(throat_radius: f64, eps: f64) -> f64 {
    2.0 * throat_radius * eps.sqrt()
}

#[test]
fn c46_rvac3_matches_official_thrust_and_diameter_together() {
    let doc = vehicle();
    let p = params(&doc, val(&doc, "raptor.rvac3.chamber_pressure_100"));
    let rt = val(&doc, "raptor.raptor3.l1.throat_radius");
    let eps = val(&doc, "raptor.rvac3.area_ratio");
    let (d_official, t) = (val(&doc, "raptor.rvac3.exit_diameter"), val(&doc, "raptor.rvac3.thrust_vac"));
    assert_eq!(status(&doc, "raptor.rvac3.exit_diameter"), "sourced");
    assert_eq!(status(&doc, "raptor.rvac3.area_ratio"), "simulated"); // from an analog throat
    let diameter_ok = |e: f64| (exit_diameter(rt, e) - d_official).abs() <= DIAMETER_ROUNDING_M;
    let f = thrust_chamber(&L1Params { area_ratio: eps, ..p.clone() }, 0.0).unwrap().3;
    assert!((f - t).abs() <= THRUST_ROUNDING_N, "thrust {f}");
    assert!(diameter_ok(eps), "exit diameter {}", exit_diameter(rt, eps));
    assert!((eps / (0.5 * d_official / rt).powi(2) - 1.0).abs() < 1e-8, "area ratio is not the one of the official diameter");
    // Counterexample: the former fit reproduces the thrust but not the diameter.
    assert!(!diameter_ok(FORMER_AREA_RATIO), "2.00 m must fail against the official 2.3 m");

    // Identifiability: the same thrust rounding, old fit against new fit.
    let (a, eta) = (p.throat_area, p.cf_efficiency);
    let pc_sl = val(&doc, "raptor.raptor3.l1.chamber_pressure_100");
    let new = |t: f64| fit_rvac_chamber_pressure(a, eta, eps, t).unwrap();
    let old = |t: f64| fit_rvac_area_ratio(pc_sl, a, eta, t).unwrap();
    for dt in [-THRUST_ROUNDING_N, THRUST_ROUNDING_N] {
        let (dn, dold) = (new(t + dt) / new(t) - 1.0, old(t + dt) / old(t) - 1.0);
        println!("C46: {:+.1} tf moves RVac 3 Pc by {:+.3} %, the former area-ratio fit by {:+.2} %", dt / G0 / 1e3, dn * 100.0, dold * 100.0);
        assert!(dn.abs() < 0.003 && dold.abs() > 0.04);
    }
    // No solution inside the table is reported as None, not as an edge value.
    assert_eq!(fit_rvac_chamber_pressure(a, eta, eps, 2.0 * t), None);
    assert_eq!(fit_rvac_chamber_pressure(a, eta, eps, 0.1 * t), None);
    assert_eq!(fit_rvac_chamber_pressure(a, eta, f64::NAN, t), None);
}

/// Report only (ruling 27 §3.4): the same thrust and diameter with the 1.1 %
/// put into the nozzle efficiency (a) or the throat (b) instead of the pressure.
#[test]
fn c46_rvac3_sensitivity_report_is_current() {
    let doc = vehicle();
    let pc_sl = val(&doc, "raptor.raptor3.l1.chamber_pressure_100");
    let p = params(&doc, pc_sl);
    let (d, t) = (val(&doc, "raptor.rvac3.exit_diameter"), val(&doc, "raptor.rvac3.thrust_vac"));
    let eps = val(&doc, "raptor.rvac3.area_ratio");
    let sl = thrust_chamber(&p, 0.0).unwrap();
    let area = |r: f64| core::f64::consts::PI * r * r;
    let eps_of = |r: f64| (0.5 * d / r).powi(2);
    let eta = t / rvac_thrust_vac(pc_sl, p.throat_area, 1.0, eps).unwrap();
    // Own throat: bisection on the radius at the sea-level pressure.
    let (mut lo, mut hi) = (0.9 * val(&doc, "raptor.raptor3.l1.throat_radius"), 1.1 * val(&doc, "raptor.raptor3.l1.throat_radius"));
    for _ in 0..100 {
        let r = 0.5 * (lo + hi);
        if rvac_thrust_vac(pc_sl, area(r), p.cf_efficiency, eps_of(r)).unwrap() < t { lo = r } else { hi = r }
    }
    let cases = [
        ("adopted (MA-005): own chamber pressure", L1Params { chamber_pressure: val(&doc, "raptor.rvac3.chamber_pressure_100"), area_ratio: eps, ..p.clone() }),
        ("(a) nozzle efficiency", L1Params { cf_efficiency: eta, area_ratio: eps, ..p.clone() }),
        ("(b) own throat", L1Params { throat_area: area(lo), area_ratio: eps_of(lo), ..p.clone() }),
    ];
    let rows: Vec<serde_json::Value> = cases
        .iter()
        .map(|(name, q)| {
            let r = thrust_chamber(q, 0.0).unwrap();
            assert!((r.3 / t - 1.0).abs() < 1e-6, "{name}: thrust {}", r.3);
            let round = |x: f64, n: i32| (x * 10f64.powi(n)).round() / 10f64.powi(n);
            serde_json::json!({
                "case": name,
                "chamber_pressure_bar": round(q.chamber_pressure / 1e5, 2),
                "throat_radius_m": round((q.throat_area / core::f64::consts::PI).sqrt(), 5),
                "cf_efficiency": round(q.cf_efficiency, 4),
                "mass_flow_kg_s": round(r.0, 2),
                "isp_vac_s": round(r.3 / (r.0 * G0), 2),
                "ship_v3_isp_vac_s": round((sl.3 + r.3) / ((sl.0 + r.0) * G0), 2)
            })
        })
        .collect();
    let text = serde_json::to_string_pretty(&serde_json::json!({
        "note": "Report only (supervisor ruling 27, MA-005): RVac 3 at 2,697 kN and 2.3 m exit diameter. Public data cannot tell whether the 1.1 % difference to the sea-level engine lies in the pressure, the nozzle efficiency or the throat. ship_v3_isp_vac_s: three Raptor 3 and three RVac 3 in vacuum. Any Ship V3 payload or dry-mass result carries the range from the adopted case to case (a).",
        "cases": rows
    }))
    .unwrap() + "\n";
    println!("{text}");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/rvac3_sensitivity.json");
    if std::env::var("UPDATE_C46").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "rvac3_sensitivity.json out of date (UPDATE_C46=1)");
    // data/ascent.yaml carries the adopted Ship V3 values.
    let asc: Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/ascent.yaml")).unwrap()).unwrap();
    let rv = thrust_chamber(&cases[0].1, 0.0).unwrap();
    let isp = (sl.3 + rv.3) / ((sl.0 + rv.0) * G0);
    assert!((val(&asc, "vehicle_v3.isp_vac") - isp).abs() < 5e-4, "ascent.yaml vehicle_v3.isp_vac is stale: {isp:.4}");
    assert!((val(&asc, "vehicle_v3.thrust") - 3.0 * (sl.3 + rv.3)).abs() < 1.0, "ascent.yaml vehicle_v3.thrust is stale");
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
