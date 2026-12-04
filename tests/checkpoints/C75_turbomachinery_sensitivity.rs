//! C75 — Turbomachinery efficiency sensitivity (review 9 R9-4; supervisor
//! ruling 2026-12-04 item 1).
//! Pass: each of the four efficiencies is moved, one at a time, to the ends
//! of its same-class range in NASA SP-8107 (staged-combustion high-pressure
//! SSME stages only, not gas-generator or low-pressure units): pumps
//! 69.6–78.1 % (Table II: SSME HPOTP 78.1 % main / 69.6 % preburner-boost
//! stage, HPFTP 74.1 %), turbines 72.9–79.0 % (Table III: SSME HPOT 72.9 %,
//! HPFT 79.0 %). For each case the lowest closable fuel-rich design
//! temperature, preburner pressures and mixture ratios are reported in
//! data/reports/sensitivity_turbomachinery.json, which must be current; the
//! MA-002 adjustment (design fuel-rich temperature minus the SSME analog) is
//! compared with the spread and the comparison printed. If the adjustment is
//! not smaller than the spread, the design value must carry the flag
//! "⚠ 模型調整（超出類比不確定度）" (supervisor ruling 8 item 4.3).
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
    n["value"].as_f64().or(n["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
}

#[test]
fn c75_efficiency_sensitivity() {
    let d = doc();
    let l = |k: &str| val(&d, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    let base = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(&d, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(&d, "raptor.family.film_fraction_2019"),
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
    };
    let t_opb = l("turbine_inlet_temperature_opb");
    let run = |p: &L1Params| -> String {
        let closes = |t: f64| design_turbines(p, P0, t_opb, t).is_ok();
        // Supervisor note on ruling 8: scan in 2 K steps from 900 K up to the
        // top of the fuel-rich preburner table (where the requested
        // temperature leaves the table: OutOfTable "FPB_T"), then bisect.
        let table_top = FPB_T[FPB_T.len() - 1].iter().cloned().fold(0.0, f64::max);
        let mut first = None;
        let mut top = Some(table_top);
        for i in 0.. {
            let t = 900.0 + 2.0 * i as f64;
            if t > table_top {
                break;
            }
            match design_turbines(p, P0, t_opb, t) {
                Ok(_) => {
                    first = Some(t);
                    break;
                }
                Err(L1Error::OutOfTable("FPB_T", ..)) => {
                    top = Some(t);
                    break;
                }
                Err(_) => {}
            }
        }
        let Some(f) = first else {
            let top = top.unwrap();
            return format!("\"min_closable_fpb_K\": null, \"note\": \"no design point anywhere in the fuel-rich preburner table (scanned in 2 K steps up to its top, {top:.0} K)\"");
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
        format!(
            "\"min_closable_fpb_K\": {hi:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.2}, \"fpb_of\": {:.4}",
            s.p_opb / 1e5,
            s.p_fpb / 1e5,
            dsg.opb_mixture_ratio,
            dsg.fpb_mixture_ratio
        )
    };
    let mut rows = vec![format!("  {{\"case\": \"nominal (SP-8107 SSME values)\", {}}}", run(&base))];
    type Set = fn(&mut L1Params, f64);
    let knobs: [(&str, (f64, f64), Set); 4] = [
        ("eta_pump_ox", (0.696, 0.781), |p, v| p.eta_pump_ox = v),
        ("eta_pump_fuel", (0.696, 0.781), |p, v| p.eta_pump_fuel = v),
        ("eta_turbine_ox", (0.729, 0.790), |p, v| p.eta_turbine_ox = v),
        ("eta_turbine_fuel", (0.729, 0.790), |p, v| p.eta_turbine_fuel = v),
    ];
    let mut mins = Vec::new();
    for (name, (lo, hi), set) in knobs {
        for (lab, v) in [("low", lo), ("high", hi)] {
            let mut p = base.clone();
            set(&mut p, v);
            let line = run(&p);
            if let Some(x) = line.split("\"min_closable_fpb_K\": ").nth(1).and_then(|t| t.split(',').next()).and_then(|t| t.parse::<f64>().ok()) {
                mins.push(x);
            }
            println!("C75: {name} {lab} = {v}: {line}");
            rows.push(format!("  {{\"case\": \"{name} {lab} = {v}\", {line}}}"));
        }
    }
    let spread = mins.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - mins.iter().cloned().fold(f64::INFINITY, f64::min);
    let adjust = l("turbine_inlet_temperature_fpb") - l("turbine_inlet_temperature_fpb_analog");
    println!("C75: MA-002 adjustment {adjust:.2} K vs spread of the lowest closable temperature over the same-class efficiency range {spread:.1} K (some cases do not close at all)");
    let text = format!(
        "{{\n \"note\": \"Review 9 R9-4: one-at-a-time efficiency sensitivity over the same-class (SSME high-pressure staged-combustion) ranges of NASA SP-8107 Tables II-III. min_closable_fpb_K = lowest fuel-rich design turbine inlet temperature that closes the design point (ox-rich 932 K). MA-002 adjustment {adjust:.2} K, spread {spread:.1} K over the closing cases ({}); cases with null have no design point anywhere in the fuel-rich preburner table.\",\n \"cases\": [\n{}\n ]\n}}\n",
        if adjust.abs() < spread { "within the analog uncertainty" } else { "the adjustment EXCEEDS the analog uncertainty, flagged per supervisor ruling 8 item 4.3" },
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_turbomachinery.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_turbomachinery.json out of date");
    let note = d["raptor"]["raptor3"]["l1"]["turbine_inlet_temperature_fpb"]["note"].as_str().unwrap_or("");
    assert!(adjust.abs() < spread || note.contains("超出類比不確定度"), "MA-002 adjustment {adjust:.2} K exceeds the analog uncertainty {spread:.1} K but the design value is not flagged");
}
