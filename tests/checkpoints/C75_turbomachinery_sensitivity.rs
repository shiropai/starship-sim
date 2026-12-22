//! C75 — Turbomachinery efficiency sensitivity (review 9 R9-4; supervisor
//! ruling 2026-12-04 item 1).
//! Pass: each of the four efficiencies is moved, one at a time, to the ends
//! of the envelope of every sourced same-class value (supervisor ruling 26
//! §4): pumps 69.6–78.1 % (NASA SP-8107 Table II: SSME HPOTP 78.1 % main /
//! 69.6 % preburner-boost stage, HPFTP 74.1 %; BC98-04 71.8, 75.0, 75.8 %
//! lie inside), turbines 72.9–81.1 % (SP-8107 Table III: SSME HPOT 72.9 %,
//! HPFT 79.0 %; BC98-04 HPFTP turbine 81.1 %). The nominal case is BC98-04
//! (vehicle.yaml). For each case the lowest closable fuel-rich design
//! temperature, preburner pressures and mixture ratios are reported in
//! data/reports/sensitivity_turbomachinery.json, which must be current.
//! Ruling 26 E-1: the scan goes up to the true top of the fuel-rich table; a
//! lookup that leaves a table on the way is recorded in full (table, looked-up
//! values, requested temperature) and does not end the scan. E-2: a case with
//! no design point up to the table top leaves the analog uncertainty without
//! an upper bound. The design value carries the flag
//! "⚠ 模型調整（超出類比不確定度）" exactly when the MA-002 adjustment (design
//! fuel-rich temperature minus the SSME analog) is not smaller than the
//! spread, or when such a case exists (supervisor ruling 8 item 4.3).
//! Since ruling 8 the pump inlet pressures and the cooling-jacket Δp are
//! analog values (NASA CR 19810014653 Tables III and IX).

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve, L1Error, L1Params};
use starship_core::raptor::l1_tables::FPB_T;

fn doc() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(d: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(d, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

const FLAG: &str = "⚠ 模型調整（超出類比不確定度）";

/// One efficiency case: the lowest closable fuel-rich design temperature
/// (None: no design point up to the table top) and its report fields.
struct Case {
    min_k: Option<f64>,
    json: String,
}

/// Supervisor rulings 8 item 4.3 and 26 E-2.
fn exceeds_uncertainty(adjust: f64, spread: f64, no_design_point: usize) -> bool {
    no_design_point > 0 || adjust.abs() >= spread
}

fn params(d: &Value) -> L1Params {
    let l = |k: &str| val(d, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(d, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(d, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l("opb_mixture_ratio"),
        fpb_mixture_ratio: l("fpb_mixture_ratio"),
        eta_pump_ox: l("eta_pump_ox"),
        eta_pump_fuel: l("eta_pump_fuel"),
        eta_turbine_ox: l("eta_turbine_ox"),
        eta_turbine_fuel: l("eta_turbine_fuel"),
        k_main_injector: l("k_main_injector"),
        k_preburner_injector: l("k_preburner_injector"),
        k_cooling_jacket: l("k_cooling_jacket"),
        pump_inlet_ox: l("pump_inlet_ox"),
        pump_inlet_fuel: l("pump_inlet_fuel"),
    }
}

#[test]
fn c75_efficiency_sensitivity() {
    let d = doc();
    let l = |k: &str| val(&d, &format!("raptor.raptor3.l1.{k}"));
    let base = params(&d);
    let t_opb = l("turbine_inlet_temperature_opb");
    let run = |p: &L1Params| -> Case {
        let closes = |t: f64| design_turbines(p, P0, t_opb, t).is_ok();
        // Scan in 2 K steps from 900 K to the true top of the fuel-rich table.
        let table_top = FPB_T.iter().flatten().cloned().fold(0.0, f64::max);
        let (mut first, mut out_of_table, mut last_error) = (None, Vec::new(), None);
        for t in (0..).map(|i| 900.0 + 2.0 * i as f64).take_while(|t| *t <= table_top) {
            match design_turbines(p, P0, t_opb, t) {
                Ok(_) => {
                    first = Some(t);
                    break;
                }
                Err(L1Error::OutOfTable(name, a, b)) => out_of_table.push(format!("{{\"design_fpb_K\": {t:.0}, \"table\": \"{name}\", \"looked_up\": [{a:.4}, {b:.1}]}}")),
                Err(e) => last_error = Some((t, e)),
            }
        }
        let lookups = format!("\"out_of_table\": [{}]", out_of_table.join(", "));
        let Some(f) = first else {
            return Case { min_k: None, json: format!("\"min_closable_fpb_K\": null, \"scanned_to_K\": {table_top:.0}, \"last_error\": \"{}\", {lookups}", last_error.map_or("none".into(), |(t, e)| format!("{t:.0} K: {e:?}").replace('"', "'"))) };
        };
        let (mut lo, mut hi) = (f - 2.0, f);
        while hi - lo > 0.005 {
            let m = 0.5 * (lo + hi);
            if closes(m) {
                hi = m;
            } else {
                lo = m;
            }
        }
        let dsg = design_turbines(p, P0, t_opb, hi).unwrap();
        let mut q = p.clone();
        q.opb_mixture_ratio = dsg.opb_mixture_ratio;
        q.fpb_mixture_ratio = dsg.fpb_mixture_ratio;
        let s = solve(&q, P0).unwrap();
        let json = format!(
            "\"min_closable_fpb_K\": {hi:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.2}, \"fpb_of\": {:.4}, {lookups}",
            s.p_opb / 1e5,
            s.p_fpb / 1e5,
            dsg.opb_mixture_ratio,
            dsg.fpb_mixture_ratio
        );
        Case { min_k: Some(hi), json }
    };
    let nominal = run(&base);
    let mut rows = vec![format!("  {{\"case\": \"nominal (SSME Block IIA, BC98-04)\", {}}}", nominal.json)];
    type Set = fn(&mut L1Params, f64);
    let knobs: [(&str, (f64, f64), Set); 4] = [
        ("eta_pump_ox", (0.696, 0.781), |p, v| p.eta_pump_ox = v),
        ("eta_pump_fuel", (0.696, 0.781), |p, v| p.eta_pump_fuel = v),
        ("eta_turbine_ox", (0.729, 0.811), |p, v| p.eta_turbine_ox = v),
        ("eta_turbine_fuel", (0.729, 0.811), |p, v| p.eta_turbine_fuel = v),
    ];
    let mut mins = vec![nominal.min_k];
    for (name, (lo, hi), set) in knobs {
        for (lab, v) in [("low", lo), ("high", hi)] {
            let mut p = base.clone();
            set(&mut p, v);
            let c = run(&p);
            println!("C75: {name} {lab} = {v}: {}", c.json);
            rows.push(format!("  {{\"case\": \"{name} {lab} = {v}\", {}}}", c.json));
            mins.push(c.min_k);
        }
    }
    let closing: Vec<f64> = mins.iter().flatten().copied().collect();
    let no_design_point = mins.len() - closing.len();
    let spread = closing.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - closing.iter().cloned().fold(f64::INFINITY, f64::min);
    let adjust = l("turbine_inlet_temperature_fpb") - l("turbine_inlet_temperature_fpb_analog");
    let exceeds = exceeds_uncertainty(adjust, spread, no_design_point);
    println!("C75: MA-002 adjustment {adjust:.2} K vs spread {spread:.1} K; cases without a design point {no_design_point}; exceeds the analog uncertainty: {exceeds}");
    let text = format!(
        "{{\n \"note\": \"Review 9 R9-4, supervisor ruling 26: one-at-a-time efficiency sensitivity over the envelope of the sourced same-class (SSME high-pressure staged-combustion) values, NASA SP-8107 Tables II-III and BC98-04. min_closable_fpb_K = lowest fuel-rich design turbine inlet temperature that closes the design point (ox-rich 932 K), scanned in 2 K steps up to the top of the fuel-rich preburner table; out_of_table lists every lookup that left a table during the scan. The analog uncertainty has no upper bound if any case has no design point; otherwise it is the spread of min_closable_fpb_K over all cases.\",\n \"adjustment_K\": {adjust:.2},\n \"spread_K\": {spread:.1},\n \"cases_without_design_point\": {no_design_point},\n \"exceeds_analog_uncertainty\": {exceeds},\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_turbomachinery.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_turbomachinery.json out of date");
    let note = d["raptor"]["raptor3"]["l1"]["turbine_inlet_temperature_fpb"]["note"].as_str().unwrap_or("");
    assert_eq!(note.contains(FLAG), exceeds, "adjustment {adjust:.2} K, spread {spread:.1} K, {no_design_point} cases without a design point: the note of the design value must carry {FLAG} exactly when the analog uncertainty is exceeded");
}

#[test]
fn c75_flag_rule_counts_cases_without_a_design_point() {
    // Ruling 26 E-2 counterexample: the same adjustment and spread, but one
    // case without a design point, leaves the uncertainty unbounded.
    assert!(!exceeds_uncertainty(37.64, 91.7, 0));
    assert!(exceeds_uncertainty(37.64, 91.7, 1));
    assert!(exceeds_uncertainty(91.7, 91.7, 0));
}

#[test]
fn c75_diverging_iterate_is_not_reported_as_out_of_table() {
    // Ruling 26 E-1: at these efficiencies and 1048 K the Newton step of the
    // solver used to pass the 2,500 bar table top unnoticed; the lookup error
    // was then read as the top of the temperature table.
    let d = doc();
    let base = params(&d);
    let t_opb = val(&d, "raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let cases = [L1Params { eta_pump_ox: 0.781, ..base.clone() }, L1Params { eta_turbine_ox: 0.79, ..base }];
    for p in cases {
        let e = design_turbines(&p, P0, t_opb, 1048.0).unwrap_err();
        assert!(matches!(e, L1Error::PowerInfeasible(_)), "{e:?}");
    }
}
