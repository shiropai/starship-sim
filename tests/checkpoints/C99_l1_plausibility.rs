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
//! must match the model; (3) supervisor ruling 26: the design-point ratios,
//! gates, excesses, internal pressures and powers, the fuel-pump split and
//! the diagnostic scan in data/reports/c99_plausibility.json match the model
//! (regenerate with UPDATE_C99=1), and each of the four ratios is above its
//! gate exactly when MA-004 (data/reports/model_adjustments.json) flags it.
//! The gates may not be moved, and no value may be chosen from the scan.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve, solve_off_design, L1Error, L1Params, L1Solution};
use starship_core::raptor::l1_tables::{FPB_T, OPB_T};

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

/// Design-point state for the replacement log (ruling 19 §4). The design
/// temperatures stay at the vehicle.yaml values until every replacement is
/// done (§4: rederived afterwards). If the design point does not close there,
/// the lowest fuel-rich design temperature that closes it is found (scan up
/// in 5 K, then bisect to 0.01 K) and the ratios are given there, so the log
/// shows how far the replacement moved the engine.
struct State {
    t_opb_design: f64,
    t_fpb_design: f64,
    closes_at_design: bool,
    /// Lowest closing fuel-rich temperature (ox-rich at its design value), if any in the table.
    t_fpb_lowest_closing: Option<f64>,
    /// Diagnostic only, when no fuel-rich temperature closes: lowest closing
    /// ox-rich temperature with the fuel-rich one at its design value.
    t_opb_lowest_closing: Option<f64>,
    ratios: [f64; 4],
}

fn solution_at_design(p0: &L1Params, t_opb: f64, t_fpb: f64) -> Result<L1Solution, L1Error> {
    let d = design_turbines(p0, P0, t_opb, t_fpb)?;
    let mut p = p0.clone();
    p.opb_mixture_ratio = d.opb_mixture_ratio;
    p.fpb_mixture_ratio = d.fpb_mixture_ratio;
    solve(&p, P0)
}

fn ratios_at(p: &L1Params, t_opb: f64, t_fpb: f64) -> Result<[f64; 4], L1Error> {
    let s = solution_at_design(p, t_opb, t_fpb)?;
    Ok([s.p_pump_ox_out / p.chamber_pressure, s.p_pump_fuel_out / p.chamber_pressure, s.pr_turbine_ox, s.pr_turbine_fuel])
}

fn table_top<const R: usize, const C: usize>(t: &[[f64; C]; R]) -> f64 {
    t.iter().flatten().cloned().fold(0.0, f64::max)
}

/// Lowest temperature in [lo, top] at which `closes` holds, scanning up in
/// 5 K and bisecting to 0.01 K; None if nothing closes up to `top`, the true
/// top of the preburner table. Errors on the way are printed in full and
/// never end the scan (ruling 26 E-1).
fn lowest_closing(lo: f64, top: f64, closes: impl Fn(f64) -> Result<[f64; 4], L1Error>) -> Option<f64> {
    let mut hi = lo;
    while let Err(e) = closes(hi) {
        println!("C99: {hi:.2} K does not close: {e:?}");
        hi += 5.0;
        if hi > top {
            return None;
        }
    }
    let mut l = (hi - 5.0).max(lo);
    while hi - l > 0.01 {
        let m = 0.5 * (l + hi);
        if closes(m).is_ok() { hi = m } else { l = m }
    }
    Some(hi)
}

fn design_state(doc: &Value) -> State {
    let p = params(doc);
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let (to, tf) = (l1("turbine_inlet_temperature_opb"), l1("turbine_inlet_temperature_fpb"));
    let base = State { t_opb_design: to, t_fpb_design: tf, closes_at_design: false, t_fpb_lowest_closing: None, t_opb_lowest_closing: None, ratios: [f64::NAN; 4] };
    if let Ok(r) = ratios_at(&p, to, tf) {
        return State { closes_at_design: true, ratios: r, ..base };
    }
    if let Some(t) = lowest_closing(tf, table_top(&FPB_T), |t| ratios_at(&p, to, t)) {
        return State { t_fpb_lowest_closing: Some(t), ratios: ratios_at(&p, to, t).unwrap(), ..base };
    }
    let t = lowest_closing(to, table_top(&OPB_T), |t| ratios_at(&p, t, tf)).expect("no closing design point in either preburner table");
    State { t_opb_lowest_closing: Some(t), ratios: ratios_at(&p, t, tf).unwrap(), ..base }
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

/// The last step of data/reports/c99_steps.json must match the model as it
/// stands; earlier steps are the frozen record of the replacements already
/// made (each was checked by this test when it was the last one).
#[test]
fn c99_latest_step_matches_model() {
    let doc = yaml("data/vehicle.yaml");
    let r = yaml("data/reference/raptor/c99_reference_engines.yaml");
    let (g_pump, g_pr, _, _) = gates(&r);
    let st = design_state(&doc);
    let x = st.ratios;
    let pass = [x[0] <= g_pump, x[1] <= g_pump, x[2] <= g_pr, x[3] <= g_pr];
    println!("C99 latest: design ox-rich {:.2} K / fuel-rich {:.2} K closes {}; lowest closing fuel-rich {:?} K, ox-rich (diagnostic) {:?} K; ox pump/Pc {:.4}, fuel pump/Pc {:.4} (gate {g_pump:.3}); PR ox {:.4}, fuel {:.4} (gate {g_pr:.2}); within gates {pass:?}", st.t_opb_design, st.t_fpb_design, st.closes_at_design, st.t_fpb_lowest_closing, st.t_opb_lowest_closing, x[0], x[1], x[2], x[3]);
    let r4 = |v: f64| (v * 1e4).round() / 1e4;
    let model = serde_json::json!({
        "ox_rich_design_K": st.t_opb_design,
        "fuel_rich_design_K": st.t_fpb_design,
        "closes_at_design_temperatures": st.closes_at_design,
        "lowest_closing_fuel_rich_K": st.t_fpb_lowest_closing.map(|t| (t * 100.0).round() / 100.0),
        "diagnostic_lowest_closing_ox_rich_K": st.t_opb_lowest_closing.map(|t| (t * 100.0).round() / 100.0),
        "ox_pump_discharge_over_pc": r4(x[0]),
        "fuel_pump_discharge_over_pc": r4(x[1]),
        "turbine_pr_ox": r4(x[2]),
        "turbine_pr_fuel": r4(x[3]),
        "gate_pump_over_pc": r4(g_pump),
        "gate_turbine_pr": g_pr,
        "within_gates": pass,
    });
    let path = format!("{ROOT}/data/reports/c99_steps.json");
    let stored: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let last = stored["steps"].as_array().unwrap().last().unwrap();
    for (k, v) in model.as_object().unwrap() {
        assert_eq!(&last[k], v, "c99_steps.json last step, field {k}: stored {} vs model {v}", last[k]);
    }
}

/// Ruling 19 §4: after the replacements the fuel-rich design temperature is
/// rederived by the unchanged method of rulings 3-8 (vehicle.yaml
/// turbine_inlet_temperature_fpb.method): the lowest value at which the
/// design point closes and, on the low-pressure branch (loop gain < 1), the
/// rated nominal envelope (throttle, back pressure, ramps; not the O/F sweep,
/// ruling 4 D-1) and the full-power-level point all balance; scan in 1 K, then
/// bisect to 0.01 K and round up to the next 0.01 K. The ox-rich design
/// temperature stays at its analog (ruling 3).
fn envelope_closes(p: &L1Params, doc: &Value, t_opb: f64, t_fpb: f64) -> bool {
    use starship_core::raptor::selftest::{generate, run_design, Campaign, Sweep};
    let Ok(d) = design_turbines(p, P0, t_opb, t_fpb) else { return false };
    let s = |k: &str| val(doc, &format!("raptor.raptor3.selftest.{k}"));
    let c = Campaign {
        throttle_min: val(doc, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
        full_power_level: s("full_power_level"),
    };
    let cases: Vec<_> = generate(&c, p.mixture_ratio).into_iter().filter(|c| c.sweep != Sweep::MixtureRatio).collect();
    match run_design(p, &d, &cases) {
        Ok(r) => r.iter().all(|x| x.loop_gain < 1.0),
        Err(_) => false,
    }
}

fn rederived_fuel_rich_design_temperature(doc: &Value) -> Option<f64> {
    let p = params(doc);
    let to = val(doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let mut t = 900.0;
    while !envelope_closes(&p, doc, to, t) {
        t += 1.0;
        if t > 1600.0 {
            return None;
        }
    }
    let (mut lo, mut hi) = (t - 1.0, t);
    while hi - lo > 0.001 {
        let m = 0.5 * (lo + hi);
        if envelope_closes(&p, doc, to, m) { hi = m } else { lo = m }
    }
    Some((hi * 100.0).ceil() / 100.0)
}

#[test]
fn c99_design_temperature_is_rederived() {
    let doc = yaml("data/vehicle.yaml");
    let t = rederived_fuel_rich_design_temperature(&doc).expect("no fuel-rich design temperature closes the envelope");
    let stored = val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb");
    println!("C99: rederived fuel-rich design temperature {t:.2} K; vehicle.yaml {stored:.2} K");
    assert!((t - stored).abs() < 0.005, "vehicle.yaml turbine_inlet_temperature_fpb is stale: method gives {t:.2} K");
}

const RATIOS: [&str; 4] = ["ox_pump_discharge_over_pc", "fuel_pump_discharge_over_pc", "turbine_pr_ox", "turbine_pr_fuel"];

/// Ruling 26 §2: a ratio is flagged by MA-004 exactly when it exceeds its gate.
fn flag_problems(ratios: [f64; 4], gates: [f64; 4], flagged: &[String]) -> Vec<String> {
    let mut out: Vec<String> = flagged.iter().filter(|f| !RATIOS.contains(&f.as_str())).map(|f| format!("unknown ratio {f}")).collect();
    for i in 0..4 {
        let (exceeds, has_flag) = (ratios[i] > gates[i], flagged.iter().any(|f| f == RATIOS[i]));
        if exceeds != has_flag {
            out.push(format!("{}: {:.4} against gate {:.4}, flagged {has_flag}", RATIOS[i], ratios[i], gates[i]));
        }
    }
    out
}

fn ma004_flags() -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/data/reports/model_adjustments.json")).unwrap()).unwrap();
    let a = v["adjustments"].as_array().unwrap().iter().find(|a| a["id"] == "MA-004").expect("MA-004 is not recorded");
    a["flagged_ratios"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn round_to(v: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (v * k).round() / k
}

/// Loop gain of the full-power-level point (109 % rated Pc) with the turbine
/// geometry of the design point.
fn full_power_loop_gain(p: &L1Params, doc: &Value, t_opb: f64, t_fpb: f64) -> f64 {
    let d = design_turbines(p, P0, t_opb, t_fpb).unwrap();
    let mut q = p.clone();
    q.chamber_pressure *= val(doc, "raptor.raptor3.selftest.full_power_level");
    solve_off_design(&q, P0, &d).unwrap().0.loop_gain
}

fn plausibility_report(doc: &Value, r: &Value, flagged: &[String]) -> (serde_json::Value, [f64; 4], [f64; 4]) {
    let p = params(doc);
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let (to, tf) = (l1("turbine_inlet_temperature_opb"), l1("turbine_inlet_temperature_fpb"));
    let s = solution_at_design(&p, to, tf).unwrap();
    let pc = p.chamber_pressure;
    let ratios = [s.p_pump_ox_out / pc, s.p_pump_fuel_out / pc, s.pr_turbine_ox, s.pr_turbine_fuel];
    let (g_pump, g_pr, _, _) = gates(r);
    let gate = [g_pump, g_pump, g_pr, g_pr];
    let rows: Vec<_> = (0..4)
        .map(|i| serde_json::json!({ "ratio": RATIOS[i], "value": round_to(ratios[i], 4), "gate": round_to(gate[i], 4), "excess_percent": round_to((ratios[i] / gate[i] - 1.0) * 100.0, 1), "flagged": flagged.iter().any(|f| f == RATIOS[i]) }))
        .collect();
    // Diagnostic scan, for explanation only (ruling 26 §2).
    let scan: Vec<_> = [tf, 1080.0, 1100.0, 1160.0, 1200.0, 1250.0]
        .iter()
        .map(|&t| {
            let x = ratios_at(&p, to, t).unwrap().map(|v| round_to(v, 2));
            serde_json::json!({ "fuel_rich_K": t, "ox_pump_over_pc": x[0], "fuel_pump_over_pc": x[1], "turbine_pr_ox": x[2], "turbine_pr_fuel": x[3] })
        })
        .collect();
    let (t_min, fuel_min) = (0..)
        .map(|i| tf + i as f64)
        .take_while(|t| *t <= table_top(&FPB_T))
        .filter_map(|t| ratios_at(&p, to, t).ok().map(|x| (t, x[1])))
        .fold((f64::NAN, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
    let ssme_drop = (val(r, "report_only.hpftp_discharge") - val(r, "report_only.fuel_preburner_pressure")) / val(r, "ssme_block2a_104_5.chamber_pressure");
    let json = serde_json::json!({
        "note": "C99, supervisor rulings 19 and 26 (MA-004): Raptor 3 L1 design point against the plausibility gates. The gates are 1.25 x the upper end of the reference engines and are not moved; the diagnostic scan explains and never selects a value.",
        "design_point": { "ox_rich_K": to, "fuel_rich_K": tf, "loop_gain": round_to(s.loop_gain, 4), "full_power_level_loop_gain": round_to(full_power_loop_gain(&p, doc, to, tf), 4) },
        "ratios": rows,
        "internal_state": {
            "p_pump_ox_out_bar": round_to(s.p_pump_ox_out / 1e5, 1), "p_pump_fuel_out_bar": round_to(s.p_pump_fuel_out / 1e5, 1),
            "p_preburner_ox_bar": round_to(s.p_opb / 1e5, 1), "p_preburner_fuel_bar": round_to(s.p_fpb / 1e5, 1),
            "power_pump_ox_MW": round_to(s.power_pump_ox / 1e6, 2), "power_pump_fuel_MW": round_to(s.power_pump_fuel / 1e6, 2),
            "turbine_pr_ox": round_to(s.pr_turbine_ox, 3), "turbine_pr_fuel": round_to(s.pr_turbine_fuel, 3)
        },
        "fuel_pump_ratio_split": { "cooling_jacket_term": p.k_cooling_jacket, "preburner_term": round_to((1.0 + p.k_preburner_injector) * s.p_opb.max(s.p_fpb) / pc, 4), "lowest_over_fuel_rich_table": round_to(fuel_min, 3), "lowest_at_K": round_to(t_min, 0), "above_gate_everywhere": fuel_min > g_pump },
        "diagnostic_scan": scan,
        "report_only": {
            "jacket_inlet_over_pc": { "model": round_to(ratios[1], 2), "usual_practice_below": val(r, "report_only.jacket_inlet_usual_practice_over_pc"), "study_assumption": val(r, "report_only.jacket_inlet_study_assumption_over_pc") },
            "ssme_pump_to_preburner_drop_over_pc": round_to(ssme_drop, 4),
            "fuel_pump_over_pc_with_ssme_drop": round_to(s.p_fpb / pc + ssme_drop, 3),
            "ssme_note": "【類比】【推導】 (HPFTP discharge 5950 - fuel preburner 4793 psia) / Pc 2865 psia, BC98-04; includes the preburner injector. Applied at the model's preburner pressure without re-balancing. Differences: hydrogen coolant, chamber and nozzle cooled in parallel. Does not replace 0.977.",
            "bias_direction": "0.977 is the 5000 psia value; Raptor 3 runs at about 5178 psia, and the same table rises 0.28, 0.52, 0.977 at 3000, 4000, 5000 psia. Without film cooling the true value would be higher, with film cooling lower."
        }
    });
    (json, ratios, gate)
}

#[test]
fn c99_exceeded_gates_are_exactly_the_ones_flagged_by_ma004() {
    let (doc, r) = (yaml("data/vehicle.yaml"), yaml("data/reference/raptor/c99_reference_engines.yaml"));
    let flagged = ma004_flags();
    let (report, ratios, gate) = plausibility_report(&doc, &r, &flagged);
    println!("C99: {}", serde_json::to_string(&report["ratios"]).unwrap());
    println!("C99: {}", serde_json::to_string(&report["fuel_pump_ratio_split"]).unwrap());
    assert_eq!(flag_problems(ratios, gate, &flagged), Vec::<String>::new());
    // Counterexamples: a missing flag, a flag on a ratio inside its gate and
    // an unknown name are each caught.
    assert_eq!(flag_problems(ratios, gate, &flagged[1..]).len(), 1);
    assert_eq!(flag_problems([0.0; 4], gate, &flagged).len(), flagged.len());
    assert_eq!(flag_problems([0.0; 4], gate, &["thrust".to_string()]).len(), 1);
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    let path = format!("{ROOT}/data/reports/c99_plausibility.json");
    if std::env::var("UPDATE_C99").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "c99_plausibility.json out of date (UPDATE_C99=1)");
}
