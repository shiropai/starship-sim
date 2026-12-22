//! C45 — Raptor 3 self-test generator (spec §13.5).
//! Pass: the generated campaign (throttle sweep, sea-level→vacuum back-pressure
//! sweep, O/F sweep, quasi-static start and shutdown ramps, full-power-level
//! point) runs entirely through the L1 network with mass conservation < 1e−9
//! at every node, turbine/pump power balance < 0.1 % on both shafts, and thrust
//! monotonic in throttle and back pressure. Campaign settings are design
//! values in vehicle.yaml (raptor.raptor3.selftest / l0); a deliberately broken
//! engine must be caught.
//! MA-002 (supervisor rulings 1-6, 2026-12-04): turbines have fixed geometry
//! sized at the design point; preburner mixture ratios and pressures are
//! solved per case by pseudo-arclength continuation from the design point
//! (ruling 6 F-2), which follows the balance branch through loop gain 1 onto
//! the high-pressure branch where the branch goes there. Every case must
//! balance (ruling 6 F-1: points on the high-pressure branch are balanced
//! cases; their stability cannot be judged by L1 and the branch choice waits
//! for the dynamic analysis of ruling 6 F-4). The full-power-level point (109 %
//! rated Pc, SSME FPL analog) must balance; its fuel-rich inlet is compared
//! with 1111.1 K report-only (ruling 8 item 4.3: a 1981 study design
//! criterion, never a sourced material limit). No sourced turbine-temperature
//! limit exists (review 9 R9-2): temperatures are report-only. PowerInfeasible only where no balance
//! point exists (ruling 6 F-2); the design-temperature fold is located by
//! continuation in temperature (F-3). A stable case cut short by the pass
//! limit stays NotConverged (ruling 5 E-3).
//! C73 (spec §16): since supervisor ruling 8 every input has a basis (sourced,
//! analog, calibrated, unofficial or simulated); none is read from a
//! `value: null` entry, so `val` takes `value` only.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::arclength::follow;
use starship_core::raptor::l1::L1Params;
use starship_core::raptor::l1::{balance_equations, design_turbines, solve, solve_off_design, solve_with_pass_limit, L1Error, LOOP_GAIN_EPS};
use starship_core::raptor::selftest::{generate, run, run_design, Campaign, SelfTestError, Sweep};

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn report(name: &str) -> serde_json::Value {
    let path = format!("{}/../data/reports/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
}
fn base(doc: &Value) -> L1Params {
    let r = val(doc, "raptor.raptor3.l1.throat_radius");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.raptor3.l1.nozzle_area_ratio"),
        chamber_pressure: l1("chamber_pressure_100"),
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
fn campaign(doc: &Value) -> Campaign {
    let s = |k: &str| val(doc, &format!("raptor.raptor3.selftest.{k}"));
    Campaign {
        throttle_min: val(doc, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
        full_power_level: s("full_power_level"),
    }
}

/// Design-point fold in the fuel-rich design temperature (ruling 6 F-3):
/// pseudo-arclength continuation of the design point in y = (ln r_o, ln r_f,
/// p_opb/p_ref, p_fpb/p_ref, T_fpb/1000 K) with the two pressure balances and
/// the two turbine-inlet temperatures (ox-rich fixed at `t_opb`), starting at
/// `t_start` and walking towards lower temperature. Returns (lowest
/// temperature on the branch, loop gain there, whether the branch turned).
fn design_fold(b: &L1Params, t_opb: f64, t_start: f64) -> (f64, f64, bool) {
    let d = design_turbines(b, P0, t_opb, t_start).unwrap();
    let mut q = b.clone();
    q.opb_mixture_ratio = d.opb_mixture_ratio;
    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let s0 = solve(&q, P0).unwrap();
    let pr = s0.p_turbine_exit;
    let f = |y: &[f64]| -> Result<Vec<f64>, L1Error> {
        let mut q = b.clone();
        q.opb_mixture_ratio = y[0].exp();
        q.fpb_mixture_ratio = y[1].exp();
        let bl = balance_equations(&q, P0, y[2] * pr, y[3] * pr)?;
        Ok(vec![bl.g[0] / pr, bl.g[1] / pr, (bl.t[0] - t_opb) / 1000.0, bl.t[1] / 1000.0 - y[4]])
    };
    let y0 = [d.opb_mixture_ratio.ln(), d.fpb_mixture_ratio.ln(), s0.p_opb / pr, s0.p_fpb / pr, t_start / 1000.0];
    let (mut tmin, mut lg_min, mut turned) = (f64::INFINITY, 0.0, false);
    follow(&f, &y0, &[0.0, 0.0, 0.0, 0.0, -1.0], 0.002, |_| 0.005, 2000, |_, n, t| {
        let mut q = b.clone();
        q.opb_mixture_ratio = n[0].exp();
        q.fpb_mixture_ratio = n[1].exp();
        let lg = balance_equations(&q, P0, n[2] * pr, n[3] * pr).unwrap().loop_gain;
        if n[4] < tmin {
            tmin = n[4];
            lg_min = lg;
        }
        if t[4] > 0.0 {
            turned = true;
        }
        // Stop once the branch has turned and risen 1 K above its minimum.
        !(turned && n[4] > tmin + 1e-3)
    });
    (tmin * 1000.0, lg_min, turned)
}

#[test]
fn c45_generated_campaign_passes_all_invariants() {
    let doc = vehicle();
    let b = base(&doc);
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let design = design_turbines(&b, P0, l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb")).expect("design point must close");
    // Report-only references (review 9 R9-2): no sourced limits exist.
    // 800 K: Soviet ox-rich design maximum (NTRS 19910018906 p.22), shown at
    // the full-power-level point as ruling 4 asks.
    let (ref_ox, ref_f, ref_ox_soviet) = (932.0, 1111.1, 800.0);
    assert!(doc["raptor"]["raptor3"]["l1"]["turbine_inlet_temperature_limit_ox_rich"]["value"].is_null());
    assert!(doc["raptor"]["raptor3"]["l1"]["turbine_inlet_temperature_limit_fuel_rich"]["value"].is_null());
    let tf_design = l("turbine_inlet_temperature_fpb");
    let (fold, lg_fold, _) = design_fold(&b, l("turbine_inlet_temperature_opb"), tf_design + 2.0);
    println!("C45: design point {tf_design:.2} K is {:.2} K above the design-point fold {fold:.4} K (ruling 7)", tf_design - fold);
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    // Every case must reach a balanced point (ruling 6 F-1).
    let res = run_design(&b, &design, &cases).unwrap_or_else(|e| panic!("self-test failed: {e:?}"));
    assert_eq!(res.len(), cases.len());
    let fpl = res.iter().find(|r| r.case.sweep == Sweep::FullPowerLevel).expect("full-power-level case");
    println!("C45: full power level {:.2} x rated: thrust {:.0} kN, turbine inlets {:.2} K ox-rich, {:.2} K fuel-rich, loop gain {:.4}", fpl.case.throttle, fpl.thrust / 1e3, fpl.t_opb, fpl.t_fpb, fpl.loop_gain);
    // Report-only since ruling 8 item 4.3.
    println!("C45: full-power-level fuel-rich inlet {:+.1} K against the 1111.1 K study criterion (report-only)", fpl.t_fpb - ref_f);
    let worst_mass = res.iter().map(|r| r.mass_residual).fold(0.0, f64::max);
    let worst_pow = res.iter().map(|r| r.power_residual[0].max(r.power_residual[1])).fold(0.0, f64::max);
    for sw in [Sweep::Throttle, Sweep::BackPressure, Sweep::MixtureRatio, Sweep::StartRamp, Sweep::ShutdownRamp, Sweep::FullPowerLevel] {
        let rs: Vec<_> = res.iter().filter(|r| r.case.sweep == sw).collect();
        println!(
            "C45: {sw:?}: {} cases, thrust {:.0} … {:.0} kN, preburner O/F {:.1}–{:.1} / {:.3}–{:.3}, loop gain {:.4}–{:.4}",
            rs.len(),
            rs[0].thrust / 1e3,
            rs[rs.len() - 1].thrust / 1e3,
            rs.iter().map(|r| r.opb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.opb_mixture_ratio).fold(0.0, f64::max),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(0.0, f64::max),
            rs.iter().map(|r| r.loop_gain).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.loop_gain).fold(0.0, f64::max)
        );
    }
    println!("C45: {} cases; worst mass residual {worst_mass:.2e}, worst power residual {worst_pow:.2e}", res.len());
    // High-pressure-branch points (loop gain > 1): balanced, stability open.
    let high: Vec<String> = res
        .iter()
        .filter(|r| r.loop_gain > 1.0)
        .map(|r| format!("  {{\"sweep\": \"{:?}\", \"engine_of\": {:.1}, \"pc_over_rated\": {:.3}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"ox_rich_K\": {:.2}, \"fuel_rich_K\": {:.2}, \"loop_gain\": {:.4}, \"branch\": \"high-pressure (loop gain > 1), F-4 dynamically stable (ruling 9)\"}}", r.case.sweep, r.case.mixture_ratio, r.case.throttle, r.p_opb / 1e5, r.p_fpb / 1e5, r.t_opb, r.t_fpb, r.loop_gain))
        .collect();
    let rows: Vec<String> = res
        .iter()
        .filter(|r| r.case.sweep == Sweep::MixtureRatio)
        .map(|r| format!("  {{\"engine_of\": {:.1}, \"ox_rich_minus_932K\": {:.3}, \"fuel_rich_minus_1111K\": {:.3}, \"loop_gain\": {:.4}}}", r.case.mixture_ratio, r.t_opb - ref_ox, r.t_fpb - ref_f, r.loop_gain))
        .collect();
    let c75 = report("sensitivity_turbomachinery.json");
    let text = format!(
        "{{\n \"note\": \"C45 / MA-002, review 9 R9-2, supervisor rulings 3-8: O/F sweep at 100 % throttle, sea level, fixed turbine geometry, and the full-power-level point (109 % rated Pc, SSME FPL analog). Every case balances (mass and power residuals within spec 13.5). Cases are reached by pseudo-arclength continuation from the design point; where the balance branch passes loop gain 1 they lie on the high-pressure branch (listed under high_pressure_branch): balanced; the shaft-speed analysis of ruling 6 F-4 (data/reports/branch_stability.json, accepted in ruling 9) finds both branches dynamically stable, and L1 keeps the low-pressure branch where it exists. No sourced turbine-temperature limit exists, so no case is judged inoperable on temperature; references are report-only (932 K demonstrated ox-rich, ARES; 800 K Soviet ox-rich design maximum, NTRS 19910018906; 1111.1 K = 2000 R fuel-rich 1981 study ground rule; ruling 8 item 4.3 made it report-only at the full-power-level point as well). Fuel-rich temperatures: gas-phase equilibrium (gri30, no solid carbon), supported by the Astrium LOX/CH4 fuel-rich gas generator measurements, which read 7-24 % below equilibrium (supervisor ruling 10; data/reports/fuel_rich_uncertainty.json).\",\n \"design_point\": {{\"fuel_rich_design_K\": {:.2}, \"fold_K\": {:.4}, \"loop_gain_at_fold\": {:.4}, \"margin_to_fold_K\": {:.2}, \"analog_K\": 1028.15, \"above_analog_K\": {:.2}, \"analog_uncertainty_K\": {}, \"exceeds_analog_uncertainty\": {}, \"note\": \"rulings 7 and 8: lowest value on the low-pressure branch closing the nominal envelope and the full-power-level point; the design point has no balance point below the fold, so the rated point sits right above no solution. Rederived after the supervisor ruling 19 analog replacements (C99: SSME Block IIA turbopump efficiencies, sub-cooled propellant inlet state, gas-gas main injector dP; data/reports/c99_steps.json). analog_uncertainty_K: spread over the sourced same-class efficiency envelope (C75, data/reports/sensitivity_turbomachinery.json, ruling 26); null would mean no upper bound\"}},\n \"full_power_level\": {{\"pc_over_rated\": {:.2}, \"ox_rich_K\": {:.3}, \"fuel_rich_K\": {:.3}, \"ox_rich_minus_932K\": {:.3}, \"ox_rich_minus_800K\": {:.3}, \"fuel_rich_minus_1111K\": {:.3}, \"loop_gain\": {:.4}}},\n \"power_limited\": [],\n \"high_pressure_branch\": [\n{}\n ],\n \"cases\": [\n{}\n ]\n}}\n",
        tf_design,
        fold,
        lg_fold,
        tf_design - fold,
        tf_design - 1028.15,
        if c75["cases_without_design_point"] == 0 { c75["spread_K"].to_string() } else { "null".into() },
        c75["exceeds_analog_uncertainty"],
        fpl.case.throttle,
        fpl.t_opb,
        fpl.t_fpb,
        fpl.t_opb - ref_ox,
        fpl.t_opb - ref_ox_soviet,
        fpl.t_fpb - ref_f,
        fpl.loop_gain,
        high.join(",\n"),
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/operable_of_range.json");
    if std::env::var("UPDATE_SELFTEST").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "operable_of_range.json out of date");
}

#[test]
fn c45_off_design_reaches_the_high_pressure_branch() {
    // Ruling 6 F-2: an O/F point whose balance lies on the high-pressure
    // branch must be returned, not PowerInfeasible. Which O/F values those are
    // depends on the analogs, so they are taken from the O/F sweep computed
    // here (ruling 26 §5), and each must be stable in branch_stability.json.
    let doc = vehicle();
    let b = base(&doc);
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let d = design_turbines(&b, P0, l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb")).unwrap();
    let stability = report("branch_stability.json");
    let points = stability["points"].as_array().unwrap();
    let mut high = 0;
    for c in generate(&campaign(&doc), b.mixture_ratio).into_iter().filter(|c| c.sweep == Sweep::MixtureRatio) {
        let of = c.mixture_ratio;
        let p = L1Params { mixture_ratio: of, chamber_pressure: c.throttle * b.chamber_pressure, ..b.clone() };
        let (s, ..) = solve_off_design(&p, c.p_amb, &d).unwrap_or_else(|e| panic!("O/F {of:.1}: {e:?}"));
        if s.loop_gain <= 1.0 {
            continue;
        }
        high += 1;
        println!("C45: O/F {of:.1} balances at loop gain {:.4}, preburners {:.1} / {:.1} bar", s.loop_gain, s.p_opb / 1e5, s.p_fpb / 1e5);
        let case = points
            .iter()
            .find(|x| x["case"].as_str().is_some_and(|n| n.starts_with("MixtureRatio") && n.ends_with(&format!("O/F {of:.2}"))))
            .unwrap_or_else(|| panic!("O/F {of:.1} is not in branch_stability.json"));
        assert_eq!(case["branch"], "high", "O/F {of:.1}");
        assert_eq!(case["stable_any_inertia"], true, "O/F {of:.1}");
        assert!((case["loop_gain"].as_f64().unwrap() - s.loop_gain).abs() < 1e-4, "O/F {of:.1}: branch_stability.json is stale");
    }
    assert!(high > 0, "no O/F point of the sweep lies on the high-pressure branch; this check would test nothing");
}

#[test]
fn c45_design_temperature_fold_and_one_kelvin() {
    // Ruling 6 F-3 and ruling 4 D-1 item 3. The design point has a fold in
    // the fuel-rich design temperature: below it the two pressure balances
    // merge and vanish (no balance point at all). The design value must lie
    // above the fold; +1 K closes every case; −1 K, below the fold, gives
    // PowerInfeasible and never NotConverged, OutOfTable or NegativeFlow.
    let doc = vehicle();
    let b = base(&doc);
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let (to, tf) = (l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb"));
    let (fold, lg_fold, turned) = design_fold(&b, to, tf + 2.0);
    println!("C45: design-point fold at fuel-rich {fold:.4} K (turned {turned}, loop gain there {lg_fold:.4}); design value {tf:.2} K");
    assert!(turned, "no fold found in the design temperature");
    assert!(fold < tf && tf - 1.0 < fold, "design {tf} K is not within 1 K above the fold {fold:.4} K");
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    let d = design_turbines(&b, P0, to, tf + 1.0).unwrap_or_else(|e| panic!("design +1 K: {e:?}"));
    run_design(&b, &d, &cases).unwrap_or_else(|e| panic!("campaign at +1 K: {e:?}"));
    let err = design_turbines(&b, P0, to, tf - 1.0).expect_err("design -1 K is below the fold");
    assert!(matches!(err, L1Error::PowerInfeasible(_)), "design -1 K: expected PowerInfeasible, got {err:?}");
}

#[test]
fn c45_pass_limit_stays_not_converged() {
    // Ruling 5 E-3 counter-example: a stable case (loop gain well below 1)
    // cut short by the pass limit must report NotConverged, never
    // PowerInfeasible.
    let doc = vehicle();
    let b = base(&doc);
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let d = design_turbines(&b, P0, l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb")).unwrap();
    let mut q = b.clone();
    q.opb_mixture_ratio = d.opb_mixture_ratio;
    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let full = solve(&q, P0).unwrap();
    assert!(full.loop_gain < 1.0 - LOOP_GAIN_EPS);
    assert_eq!(solve_with_pass_limit(&q, P0, 3).unwrap_err(), L1Error::NotConverged);
}

#[test]
fn c45_catches_a_broken_engine() {
    // A preburner mixture ratio that cannot pass all the oxidiser (flow split
    // goes negative) must be reported, not silently produce numbers.
    let doc = vehicle();
    let mut b = base(&doc);
    b.opb_mixture_ratio = 1.0;
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    match run(&b, &cases) {
        Err(SelfTestError::Solve(..)) => {}
        other => panic!("broken engine not caught: {other:?}"),
    }
}
