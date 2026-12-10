//! C99 (part 1) — Raptor L1 physical-plausibility gates (supervisor ruling
//! 19 §2; Gemini G-04, supervisor review G-04-review-2).
//! Pass (fixed before any analog replacement): (1) the reference values in
//! data/reference/raptor/c99_reference_engines.yaml give the sourced upper
//! ends 2.433 (SSME HPOTP preburner pump discharge / Pc) and 1.92 (RD-170
//! main turbine pressure ratio); the RD-170 pump ratio (> 2.40) is a lower
//! bound and never sets the upper end; the gates are 1.25 x those, 3.04 and
//! 2.40; (2) the Raptor 3 L1 design-point ratios (both pumps' discharge / Pc,
//! both turbine pressure ratios) are computed by the model and written to
//! data/reports/c99_steps.json as step 0 (before any replacement); the file
//! must match the model (regenerate with UPDATE_C99=1). Whether the gates
//! pass is reported, not asserted, until the replacements of ruling 19 §3
//! are done (the gates may not be moved to make them pass).

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve, L1Params};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn yaml(p: &str) -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{ROOT}/{p}")).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
}

/// Gates from the reference file: (pump discharge / Pc gate, turbine PR gate,
/// pump upper end, turbine upper end).
fn gates(r: &Value) -> (f64, f64, f64, f64) {
    let pc = val(r, "ssme_block2a_104_5.chamber_pressure");
    let pump_hi = ["hpotp_main_pump_discharge", "hpotp_preburner_pump_discharge", "hpftp_pump_discharge"]
        .iter()
        .map(|k| val(r, &format!("ssme_block2a_104_5.{k}")) / pc)
        .fold(f64::MIN, f64::max);
    let pr_hi = [
        val(r, "ssme_block2a_104_5.hpotp_turbine_pressure_ratio"),
        val(r, "ssme_block2a_104_5.hpftp_turbine_pressure_ratio"),
        val(r, "rd170_rated.main_turbine_pressure_ratio"),
        val(r, "soviet_guideline.turbine_pressure_ratio_max"),
    ]
    .into_iter()
    .fold(f64::MIN, f64::max);
    let f = val(r, "gate.factor");
    (f * pump_hi, f * pr_hi, pump_hi, pr_hi)
}

fn params(doc: &Value) -> L1Params {
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l1("throat_radius");
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l1("nozzle_area_ratio"),
        chamber_pressure: l1("chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: l1("cstar_efficiency"),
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

/// Design-point ratios [ox pump / Pc, fuel pump / Pc, ox turbine PR, fuel turbine PR].
fn design_ratios(doc: &Value) -> [f64; 4] {
    let mut p = params(doc);
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let d = design_turbines(&p, P0, l1("turbine_inlet_temperature_opb"), l1("turbine_inlet_temperature_fpb")).expect("MA-002 design point");
    p.opb_mixture_ratio = d.opb_mixture_ratio;
    p.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let s = solve(&p, P0).unwrap();
    [s.p_pump_ox_out / p.chamber_pressure, s.p_pump_fuel_out / p.chamber_pressure, s.pr_turbine_ox, s.pr_turbine_fuel]
}

#[test]
fn c99_reference_gates() {
    let r = yaml("data/reference/raptor/c99_reference_engines.yaml");
    let (g_pump, g_pr, pump_hi, pr_hi) = gates(&r);
    println!("C99: pump discharge/Pc upper end {pump_hi:.4} -> gate {g_pump:.4}; turbine PR upper end {pr_hi:.3} -> gate {g_pr:.3}");
    assert!((pump_hi - 6970.0 / 2865.0).abs() < 1e-12, "upper end must be the SSME preburner pump stage");
    assert!((g_pump - 3.04).abs() < 0.005 && (g_pr - 2.40).abs() < 1e-12);
    // The RD-170 ratio is a lower bound: it is above 2.40 but must not raise the gate.
    let rd = val(&r, "rd170_rated.pump_discharge_lower_bound") / val(&r, "rd170_rated.chamber_pressure");
    assert!(rd >= 2.40 - 1e-12 && rd < pump_hi);
}

#[test]
fn c99_step0_report_matches_model() {
    let doc = yaml("data/vehicle.yaml");
    let r = yaml("data/reference/raptor/c99_reference_engines.yaml");
    let (g_pump, g_pr, _, _) = gates(&r);
    let x = design_ratios(&doc);
    let pass = [x[0] <= g_pump, x[1] <= g_pump, x[2] <= g_pr, x[3] <= g_pr];
    println!("C99 step 0: ox pump/Pc {:.4}, fuel pump/Pc {:.4} (gate {g_pump:.3}); PR ox {:.4}, fuel {:.4} (gate {g_pr:.2}); within gates {pass:?}", x[0], x[1], x[2], x[3]);
    let path = format!("{ROOT}/data/reports/c99_steps.json");
    let entry = serde_json::json!({
        "step": 0,
        "change": "none (baseline before ruling 19 §3 replacements)",
        "ox_pump_discharge_over_pc": (x[0] * 1e4).round() / 1e4,
        "fuel_pump_discharge_over_pc": (x[1] * 1e4).round() / 1e4,
        "turbine_pr_ox": (x[2] * 1e4).round() / 1e4,
        "turbine_pr_fuel": (x[3] * 1e4).round() / 1e4,
        "gate_pump_over_pc": (g_pump * 1e4).round() / 1e4,
        "gate_turbine_pr": g_pr,
        "within_gates": pass,
    });
    if std::env::var("UPDATE_C99").is_ok() {
        let doc = serde_json::json!({ "note": "C99 replacement log (ruling 19 §4): one analog replaced per step; recorded to show the effect, never to decide a replacement. Raptor at its rated design point, SSME references at 104.5 % RPL.", "steps": [entry] });
        std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
    }
    let stored: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("run with UPDATE_C99=1")).unwrap();
    assert_eq!(stored["steps"][0], entry, "data/reports/c99_steps.json step 0 is stale");
}
