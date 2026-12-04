//! C45 — Raptor 3 self-test generator (spec §13.5).
//! Pass: the generated campaign (throttle sweep, sea-level→vacuum back-pressure
//! sweep, O/F sweep, quasi-static start and shutdown ramps) runs entirely
//! through the L1 network with mass conservation < 1e−9 at every node,
//! turbine/pump power balance < 0.1 % on both shafts, and thrust monotonic in
//! throttle and back pressure. Campaign settings are design values in
//! vehicle.yaml (raptor.raptor3.selftest / l0); a deliberately broken engine
//! must be caught.
//! MA-002 (supervisor ruling 2026-12-04, spec rev 257 §7.2/C45): turbines have
//! fixed geometry sized at the design point (turbine inlet temperatures from
//! vehicle.yaml), and the preburner mixture ratios are solved per case. Every
//! case of the nominal envelope (O/F 3.6: throttle sweep, back-pressure sweep,
//! start and shutdown ramps) must close. A case could be judged inoperable
//! only above a sourced turbine-temperature limit; review 9 R9-2 found none
//! (both limits unverified), so no case is judged inoperable: turbine inlet
//! temperatures are reported against the report-only reference values (932 K
//! demonstrated ox-rich, 1111.1 K 1981 fuel-rich ground rule) in
//! data/reports/operable_of_range.json. Solver failures still fail.
//! Supervisor rulings 3 and 4 (2026-12-04): the nominal envelope (O/F 3.6:
//! throttle sweep, back-pressure sweep, ramps) includes a full-power-level
//! point (sea level, O/F 3.6, chamber pressure 109 % of rated, SSME FPL
//! analog); every nominal case must balance, the full-power-level one with
//! its fuel-rich turbine inlet at or below 1111.1 K. The O/F sweep does not
//! decide the design temperature: an O/F point with no balance point is
//! power_limited, reported with evidence (error kind, where the continuation
//! stops and its loop gain, and a residual scan over the whole preburner
//! table). Robustness: design +1 K keeps the nominal envelope closed and the
//! power_limited set no larger; design −1 K fails with PowerInfeasible;
//! neither side may show NotConverged, OutOfTable or NegativeFlow in the
//! nominal envelope.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::L1Params;
use starship_core::raptor::l1::{design_turbines, off_design_path_end, solve, L1Error, TurbineDesign};
use starship_core::raptor::l1_tables::{FPB_OF, OPB_OF};
use starship_core::raptor::selftest::{generate, run, run_design, Campaign, Case, CaseResult, SelfTestError, Sweep};

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().or(v["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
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

/// Nominal envelope (every case must balance) and O/F sweep cases.
fn split(cases: &[Case]) -> (Vec<Case>, Vec<Case>) {
    (cases.iter().copied().filter(|c| c.sweep != Sweep::MixtureRatio).collect(), cases.iter().copied().filter(|c| c.sweep == Sweep::MixtureRatio).collect())
}

fn at(b: &L1Params, c: &Case) -> L1Params {
    let mut p = b.clone();
    p.chamber_pressure = c.throttle * b.chamber_pressure;
    p.mixture_ratio = c.mixture_ratio;
    p
}

/// O/F sweep: balanced results, and the cases without a balance point with
/// the error of the off-design solve.
fn of_sweep(b: &L1Params, d: &TurbineDesign, cases: &[Case]) -> (Vec<CaseResult>, Vec<(Case, L1Error)>) {
    let (mut ok, mut limited) = (Vec::new(), Vec::new());
    for c in cases {
        match run_design(b, d, std::slice::from_ref(c)) {
            Ok(mut r) => ok.push(r.remove(0)),
            Err(SelfTestError::Solve(_, e)) => limited.push((*c, e)),
            Err(e) => panic!("O/F {:.1}: invariant violated: {e:?}", c.mixture_ratio),
        }
    }
    (ok, limited)
}

/// Lowest flow-capacity mismatch over a log grid spanning the whole preburner
/// tables (ox-rich O/F 25-130, fuel-rich 0.08-0.6; pressures up to the table
/// top are covered by the inner solve): (solvable points, points without a
/// shaft balance, min mismatch, ro, rf).
fn table_scan(p: &L1Params, d: &TurbineDesign, n: usize) -> (usize, usize, f64, f64, f64) {
    let (o0, o1, f0, f1) = (OPB_OF[0], OPB_OF[OPB_OF.len() - 1], FPB_OF[0], FPB_OF[FPB_OF.len() - 1]);
    let (mut ok, mut none, mut best) = (0, 0, (f64::INFINITY, 0.0, 0.0));
    for i in 0..n {
        for j in 0..n {
            let mut q = p.clone();
            q.opb_mixture_ratio = o0 * (o1 / o0).powf(i as f64 / (n - 1) as f64);
            q.fpb_mixture_ratio = f0 * (f1 / f0).powf(j as f64 / (n - 1) as f64);
            match solve(&q, P0) {
                Ok(s) => {
                    ok += 1;
                    let co = (s.opb_ox + s.opb_fuel) * s.t_opb.sqrt() / s.p_opb / d.cap_ox - 1.0;
                    let cf = (s.fpb_ox + s.fpb_fuel) * s.t_fpb.sqrt() / s.p_fpb / d.cap_fuel - 1.0;
                    let r = co.abs().max(cf.abs());
                    if r < best.0 {
                        best = (r, q.opb_mixture_ratio, q.fpb_mixture_ratio);
                    }
                }
                Err(_) => none += 1,
            }
        }
    }
    (ok, none, best.0, best.1, best.2)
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
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    let (nominal, ofs) = split(&cases);
    // Every nominal case must reach a balanced point.
    let res = run_design(&b, &design, &nominal).unwrap_or_else(|e| panic!("nominal envelope failed: {e:?}"));
    assert_eq!(res.len(), nominal.len());
    let fpl = res.iter().find(|r| r.case.sweep == Sweep::FullPowerLevel).expect("full-power-level case");
    println!("C45: full power level {:.2} x rated: thrust {:.0} kN, turbine inlets {:.2} K ox-rich, {:.2} K fuel-rich", fpl.case.throttle, fpl.thrust / 1e3, fpl.t_opb, fpl.t_fpb);
    assert!(fpl.t_fpb <= ref_f, "ruling 3: fuel-rich turbine inlet {:.2} K above 1111.1 K at the full power level", fpl.t_fpb);
    let (of_ok, limited) = of_sweep(&b, &design, &ofs);
    let worst_mass = res.iter().chain(&of_ok).map(|r| r.mass_residual).fold(0.0, f64::max);
    let worst_pow = res.iter().chain(&of_ok).map(|r| r.power_residual[0].max(r.power_residual[1])).fold(0.0, f64::max);
    for sw in [Sweep::Throttle, Sweep::BackPressure, Sweep::StartRamp, Sweep::ShutdownRamp, Sweep::FullPowerLevel] {
        let rs: Vec<_> = res.iter().filter(|r| r.case.sweep == sw).collect();
        println!(
            "C45: {sw:?}: {} cases, thrust {:.0} … {:.0} kN, preburner O/F {:.1}–{:.1} / {:.3}–{:.3}",
            rs.len(),
            rs[0].thrust / 1e3,
            rs[rs.len() - 1].thrust / 1e3,
            rs.iter().map(|r| r.opb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.opb_mixture_ratio).fold(0.0, f64::max),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(0.0, f64::max)
        );
    }
    // power_limited evidence (ruling 2 item 3, ruling 4 D-1 item 2).
    let mut limited_rows = Vec::new();
    for (c, e) in &limited {
        assert!(matches!(e, L1Error::NotConverged | L1Error::PowerInfeasible(_)), "O/F {:.1}: {e:?} is not a power limit", c.mixture_ratio);
        let pe = off_design_path_end(&at(&b, c), P0, &design).expect("path end");
        // The continuation must stop at the edge of the power-feasible region:
        // preburner-pressure loop gain within 0.1 % of 1 (balanced cases of
        // this envelope stay at or below about 0.99).
        assert!(pe.reached < 1.0 && pe.loop_gain >= 0.999, "O/F {:.1}: path end {pe:?} is not at the power limit", c.mixture_ratio);
        let sc = table_scan(&at(&b, c), &design, 80);
        println!("C45: O/F {:.1} power_limited ({e:?}): continuation stops at {:.4} of the way from the design point, loop gain {:.6}, preburners {:.1} / {:.1} bar, O/F {:.3} / {:.5}; table scan 80x80: {} solvable, {} without shaft balance, min capacity mismatch {:.4} at {:.2} / {:.4}", c.mixture_ratio, pe.reached, pe.loop_gain, pe.p_opb / 1e5, pe.p_fpb / 1e5, pe.opb_mixture_ratio, pe.fpb_mixture_ratio, sc.0, sc.1, sc.2, sc.3, sc.4);
        limited_rows.push(format!(
            "  {{\"engine_of\": {:.1}, \"solver\": \"{}\", \"continuation_reached\": {:.4}, \"loop_gain_at_stop\": {:.6}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.3}, \"fpb_of\": {:.5}, \"table_scan_80x80\": {{\"solvable\": {}, \"no_shaft_balance\": {}, \"min_capacity_mismatch\": {:.4}, \"at_opb_of\": {:.2}, \"at_fpb_of\": {:.4}}}}}",
            c.mixture_ratio,
            match e { L1Error::PowerInfeasible(_) => "PowerInfeasible", _ => "NotConverged" },
            pe.reached, pe.loop_gain, pe.p_opb / 1e5, pe.p_fpb / 1e5, pe.opb_mixture_ratio, pe.fpb_mixture_ratio, sc.0, sc.1, sc.2, sc.3, sc.4
        ));
    }
    let above: Vec<(f64, f64, f64)> = of_ok.iter().map(|r| (r.case.mixture_ratio, r.t_opb - ref_ox, r.t_fpb - ref_f)).collect();
    println!("C45: {} nominal + {} O/F cases balanced, {} power_limited; worst mass residual {worst_mass:.2e}, worst power residual {worst_pow:.2e}; O/F sweep turbine inlet minus reference (K, report-only): {above:?}", res.len(), of_ok.len(), limited.len());
    let rows: Vec<String> = above.iter().map(|(of, o, f)| format!("  {{\"engine_of\": {of:.1}, \"ox_rich_minus_932K\": {o:.3}, \"fuel_rich_minus_1111K\": {f:.3}}}")).collect();
    let text = format!(
        "{{\n \"note\": \"C45 / MA-002, review 9 R9-2, supervisor rulings 3 and 4: O/F sweep at 100 % throttle, sea level, fixed turbine geometry, and the full-power-level point (109 % rated Pc, SSME FPL analog). No sourced turbine-temperature limit exists, so no case is judged inoperable on temperature; temperatures are shown against report-only references (932 K demonstrated ox-rich, ARES; 800 K Soviet ox-rich design maximum, NTRS 19910018906; 1111.1 K = 2000 R fuel-rich 1981 study ground rule, which ruling 3 applies to the full-power-level point). O/F points without a balance point are power_limited: the lower the engine O/F, the more fuel the fuel pump must deliver and the fuel-rich turbine cannot supply that power. Evidence per point: the off-design continuation from the design point stops where the preburner-pressure loop gain reaches 1 (edge of the power-feasible region, beyond which the turbines cannot drive the pumps at any pressure). The 80x80 table scan is reported as ruling 4 asks, but it cannot by itself prove absence: balanced points lie in a narrow band of preburner O/F next to that edge, and the same grid also misses the balance points of the O/F cases that do close. Fuel-rich temperatures are equilibrium values (finite-rate chemistry pending C75).\",\n \"full_power_level\": {{\"pc_over_rated\": {:.2}, \"ox_rich_K\": {:.3}, \"fuel_rich_K\": {:.3}, \"ox_rich_minus_932K\": {:.3}, \"ox_rich_minus_800K\": {:.3}, \"fuel_rich_minus_1111K\": {:.3}}},\n \"power_limited\": [\n{}\n ],\n \"cases\": [\n{}\n ]\n}}\n",
        fpl.case.throttle,
        fpl.t_opb,
        fpl.t_fpb,
        fpl.t_opb - ref_ox,
        fpl.t_opb - ref_ox_soviet,
        fpl.t_fpb - ref_f,
        limited_rows.join(",\n"),
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/operable_of_range.json");
    if std::env::var("UPDATE_SELFTEST").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "operable_of_range.json out of date");
}

#[test]
fn c45_design_temperature_sits_on_the_power_limit() {
    // Ruling 4 D-1 item 3. The fuel-rich design temperature is the lowest
    // value closing the nominal envelope and the full-power-level point.
    let doc = vehicle();
    let b = base(&doc);
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let (to, tf) = (l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb"));
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    let (nominal, ofs) = split(&cases);
    let limited_at = |t: f64| -> Vec<f64> {
        let d = design_turbines(&b, P0, to, t).unwrap();
        of_sweep(&b, &d, &ofs).1.iter().map(|(c, _)| c.mixture_ratio).collect()
    };
    let base_limited = limited_at(tf);
    // +1 K: nominal envelope and full-power-level point all close; the
    // power_limited set does not grow.
    let d = design_turbines(&b, P0, to, tf + 1.0).unwrap_or_else(|e| panic!("design +1 K: {e:?}"));
    run_design(&b, &d, &nominal).unwrap_or_else(|e| panic!("nominal envelope at +1 K: {e:?}"));
    let plus = limited_at(tf + 1.0);
    assert!(plus.iter().all(|x| base_limited.contains(x)), "power_limited grew at +1 K: {plus:?} vs {base_limited:?}");
    // −1 K: the design point or the first nominal case that fails must report
    // PowerInfeasible (a physical limit), never a numerical failure.
    let err = match design_turbines(&b, P0, to, tf - 1.0) {
        Err(e) => e,
        Ok(d) => match run_design(&b, &d, &nominal) {
            Err(SelfTestError::Solve(_, e)) => e,
            other => panic!("design -1 K should not close the nominal envelope: {other:?}"),
        },
    };
    assert!(matches!(err, L1Error::PowerInfeasible(_)), "design -1 K: expected PowerInfeasible, got {err:?}");
    println!("C45: design {tf:.2} K; +1 K closes the nominal envelope (power_limited {plus:?} vs {base_limited:?}); -1 K: {err:?}");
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
