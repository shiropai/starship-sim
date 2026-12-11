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
use starship_core::raptor::l1::{design_turbines, solve, L1Error, L1Params};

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

fn ratios_at(p0: &L1Params, t_opb: f64, t_fpb: f64) -> Result<[f64; 4], L1Error> {
    let d = design_turbines(p0, P0, t_opb, t_fpb)?;
    let mut p = p0.clone();
    p.opb_mixture_ratio = d.opb_mixture_ratio;
    p.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let s = solve(&p, P0)?;
    Ok([s.p_pump_ox_out / p.chamber_pressure, s.p_pump_fuel_out / p.chamber_pressure, s.pr_turbine_ox, s.pr_turbine_fuel])
}

/// Lowest temperature in [lo, lo + 1000] at which `closes` holds, scanning up
/// in 5 K and bisecting to 0.01 K; None if the table ends first.
fn lowest_closing(lo: f64, closes: impl Fn(f64) -> Result<[f64; 4], L1Error>) -> Option<f64> {
    let mut hi = lo;
    loop {
        match closes(hi) {
            Ok(_) => break,
            Err(L1Error::OutOfTable(..)) => return None,
            Err(_) => hi += 5.0,
        }
        if hi > lo + 1000.0 { return None; }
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
    if let Some(t) = lowest_closing(tf, |t| ratios_at(&p, to, t)) {
        return State { t_fpb_lowest_closing: Some(t), ratios: ratios_at(&p, to, t).unwrap(), ..base };
    }
    let t = lowest_closing(to, |t| ratios_at(&p, t, tf)).expect("no closing design point in either preburner table");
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
