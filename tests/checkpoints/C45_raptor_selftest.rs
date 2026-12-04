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
//! Supervisor ruling 5 (E-1 to E-3): each power_limited point carries the
//! critical engine O/F of its balance branch, found by pseudo-arclength
//! continuation in all unknowns (preburner mixture ratios and pressures, and
//! engine O/F) from the design point: below it the branch's balance points
//! have loop gain ≥ 1 (statically unstable). The critical O/F moves
//! monotonically with the design temperature and agrees with the off-design
//! solves. PowerInfeasible needs loop gain ≥ 1 − ε (ε = LOOP_GAIN_EPS); a
//! stable case cut short by the pass limit stays NotConverged.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::L1Params;
use starship_core::raptor::l1::{balance_equations, design_turbines, off_design_path_end, solve, solve_with_pass_limit, L1Error, TurbineDesign, LOOP_GAIN_EPS};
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

/// Pseudo-arclength continuation (ruling 5 E-1 a) of the balance branch at
/// sea level and rated Pc, from the design point towards lower engine O/F.
/// Unknowns y = (ln r_o, ln r_f, p_opb/p_te, p_fpb/p_te, O/F); four equations:
/// both pressure fixed points F(p) − p = 0 and both turbine flow capacities
/// equal to the design ones. Returns (O/F where the loop gain crosses 1, by
/// linear interpolation between the bracketing points; the two bracketing
/// (O/F, loop gain) points; whether O/F reversed direction (a fold) before).
fn branch_critical_of(b: &L1Params, d: &TurbineDesign) -> (f64, (f64, f64), (f64, f64), bool) {
    let mut q = b.clone();
    q.opb_mixture_ratio = d.opb_mixture_ratio;
    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let s0 = solve(&q, P0).unwrap();
    let pte = s0.p_turbine_exit;
    let res = |y: &[f64; 5]| -> Option<([f64; 4], f64)> {
        let mut q = b.clone();
        q.opb_mixture_ratio = y[0].exp();
        q.fpb_mixture_ratio = y[1].exp();
        q.mixture_ratio = y[4];
        let (g, c, lg) = balance_equations(&q, P0, y[2] * pte, y[3] * pte).ok()?;
        Some(([g[0] / pte, g[1] / pte, c[0] / d.cap_ox - 1.0, c[1] / d.cap_fuel - 1.0], lg))
    };
    let jac = |y: &[f64; 5]| -> Option<[[f64; 5]; 4]> {
        let (r0, _) = res(y)?;
        let mut j = [[0.0; 5]; 4];
        for k in 0..5 {
            let h = 1e-7;
            let mut yy = *y;
            yy[k] += h;
            let (r1, _) = res(&yy)?;
            for i in 0..4 {
                j[i][k] = (r1[i] - r0[i]) / h;
            }
        }
        Some(j)
    };
    let solve5 = |a: [[f64; 5]; 5], mut rhs: [f64; 5]| -> Option<[f64; 5]> {
        let mut m = a;
        for c in 0..5 {
            let piv = (c..5).max_by(|&i, &k| m[i][c].abs().partial_cmp(&m[k][c].abs()).unwrap())?;
            if m[piv][c] == 0.0 {
                return None;
            }
            m.swap(c, piv);
            rhs.swap(c, piv);
            for r in 0..5 {
                if r != c {
                    let f = m[r][c] / m[c][c];
                    for k in 0..5 {
                        m[r][k] -= f * m[c][k];
                    }
                    rhs[r] -= f * rhs[c];
                }
            }
        }
        Some(std::array::from_fn(|i| rhs[i] / m[i][i]))
    };
    let mut y = [d.opb_mixture_ratio.ln(), d.fpb_mixture_ratio.ln(), s0.p_opb / pte, s0.p_fpb / pte, b.mixture_ratio];
    let mut lg_y = s0.loop_gain;
    let mut tprev = [0.0, 0.0, 0.0, 0.0, -1.0];
    let (mut ds, mut folded) = (0.02, false);
    for _ in 0..1000 {
        let j = jac(&y).expect("branch Jacobian");
        let mut a = [[0.0; 5]; 5];
        a[..4].copy_from_slice(&j);
        a[4] = tprev;
        let mut t = solve5(a, [0.0, 0.0, 0.0, 0.0, 1.0]).expect("tangent");
        let n = t.iter().map(|x| x * x).sum::<f64>().sqrt();
        t.iter_mut().for_each(|x| *x /= n);
        if t[4] > 0.0 {
            folded = true; // O/F started to rise again: a fold
        }
        let mut next = None;
        for _ in 0..30 {
            let yp: [f64; 5] = std::array::from_fn(|k| y[k] + ds * t[k]);
            let mut yn = yp;
            let mut conv = false;
            for _ in 0..30 {
                let (Some((r, _)), Some(jj)) = (res(&yn), jac(&yn)) else { break };
                let mut a = [[0.0; 5]; 5];
                a[..4].copy_from_slice(&jj);
                a[4] = t;
                let arc: f64 = (0..5).map(|k| t[k] * (yn[k] - yp[k])).sum();
                let Some(dx) = solve5(a, [-r[0], -r[1], -r[2], -r[3], -arc]) else { break };
                (0..5).for_each(|k| yn[k] += dx[k]);
                if dx.iter().fold(0.0f64, |m, x| m.max(x.abs())) < 1e-11 {
                    conv = true;
                    break;
                }
            }
            if conv {
                next = Some(yn);
                break;
            }
            ds *= 0.5;
        }
        let yn = next.expect("arclength corrector");
        let lg_n = res(&yn).unwrap().1;
        if lg_n >= 1.0 {
            let w = (1.0 - lg_y) / (lg_n - lg_y);
            return (y[4] + w * (yn[4] - y[4]), (y[4], lg_y), (yn[4], lg_n), folded);
        }
        tprev = t;
        y = yn;
        lg_y = lg_n;
        // Small steps close to the crossing, for the interpolation.
        ds = (ds * 1.3).min(if lg_y > 0.99 { 0.002 } else { 0.05 });
        assert!(y[4] > 2.5, "no loop-gain crossing above O/F 2.5");
    }
    panic!("continuation did not reach a loop-gain crossing");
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
    // power_limited evidence (ruling 2 item 3, ruling 4 D-1 item 2, ruling 5).
    let (of_crit, before, after, folded) = branch_critical_of(&b, &design);
    println!("C45: balance branch from the design point: no fold = {}, loop gain crosses 1 at O/F {of_crit:.4} (between {before:?} and {after:?})", !folded);
    assert!(!folded, "the branch folds in O/F: the evidence must then be the fold, not the loop-gain crossing");
    for r in &of_ok {
        assert!(r.case.mixture_ratio > of_crit, "O/F {:.1} balances below the critical O/F {of_crit:.4}", r.case.mixture_ratio);
    }
    // E-3: the threshold separates balanced cases from the power limit.
    let max_balanced_lg = res.iter().chain(&of_ok).map(|r| {
        let mut q = at(&b, &r.case);
        q.opb_mixture_ratio = r.opb_mixture_ratio;
        q.fpb_mixture_ratio = r.fpb_mixture_ratio;
        solve(&q, r.case.p_amb).unwrap().loop_gain
    }).fold(0.0, f64::max);
    println!("C45: largest loop gain of a balanced case {max_balanced_lg:.6}; PowerInfeasible threshold 1 - eps = {:.4}", 1.0 - LOOP_GAIN_EPS);
    assert!(max_balanced_lg < 1.0 - LOOP_GAIN_EPS, "a balanced case reaches the PowerInfeasible threshold");
    let mut limited_rows = Vec::new();
    for (c, e) in &limited {
        assert!(matches!(e, L1Error::NotConverged | L1Error::PowerInfeasible(_)), "O/F {:.1}: {e:?} is not a power limit", c.mixture_ratio);
        let pe = off_design_path_end(&at(&b, c), P0, &design).expect("path end");
        // The continuation must stop at the edge of the power-feasible region:
        // preburner-pressure loop gain within 0.1 % of 1 (balanced cases of
        // this envelope stay at or below about 0.99).
        assert!(pe.reached < 1.0 && pe.loop_gain >= 1.0 - LOOP_GAIN_EPS, "O/F {:.1}: path end {pe:?} is not at the power limit", c.mixture_ratio);
        assert!(c.mixture_ratio < of_crit, "O/F {:.1} judged power_limited above the critical O/F {of_crit:.4}", c.mixture_ratio);
        let sc = table_scan(&at(&b, c), &design, 80);
        println!("C45: O/F {:.1} power_limited ({e:?}): continuation stops at {:.4} of the way from the design point, loop gain {:.6}, preburners {:.1} / {:.1} bar, O/F {:.3} / {:.5}; table scan 80x80: {} solvable, {} without shaft balance, min capacity mismatch {:.4} at {:.2} / {:.4}", c.mixture_ratio, pe.reached, pe.loop_gain, pe.p_opb / 1e5, pe.p_fpb / 1e5, pe.opb_mixture_ratio, pe.fpb_mixture_ratio, sc.0, sc.1, sc.2, sc.3, sc.4);
        limited_rows.push(format!(
            "  {{\"engine_of\": {:.1}, \"evidence\": \"pseudo-arclength continuation of the balance branch (ruling 5 E-1 a): no fold in O/F; the loop gain crosses 1 at the critical O/F, below which the branch's balance points are statically unstable\", \"critical_engine_of\": {:.4}, \"solver\": \"{}\", \"continuation_reached\": {:.4}, \"loop_gain_at_stop\": {:.6}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.3}, \"fpb_of\": {:.5}, \"table_scan_80x80_not_evidence\": {{\"solvable\": {}, \"no_shaft_balance\": {}, \"min_capacity_mismatch\": {:.4}, \"at_opb_of\": {:.2}, \"at_fpb_of\": {:.4}}}}}",
            c.mixture_ratio,
            of_crit,
            match e { L1Error::PowerInfeasible(_) => "PowerInfeasible", _ => "NotConverged" },
            pe.reached, pe.loop_gain, pe.p_opb / 1e5, pe.p_fpb / 1e5, pe.opb_mixture_ratio, pe.fpb_mixture_ratio, sc.0, sc.1, sc.2, sc.3, sc.4
        ));
    }
    let above: Vec<(f64, f64, f64)> = of_ok.iter().map(|r| (r.case.mixture_ratio, r.t_opb - ref_ox, r.t_fpb - ref_f)).collect();
    println!("C45: {} nominal + {} O/F cases balanced, {} power_limited; worst mass residual {worst_mass:.2e}, worst power residual {worst_pow:.2e}; O/F sweep turbine inlet minus reference (K, report-only): {above:?}", res.len(), of_ok.len(), limited.len());
    let rows: Vec<String> = above.iter().map(|(of, o, f)| format!("  {{\"engine_of\": {of:.1}, \"ox_rich_minus_932K\": {o:.3}, \"fuel_rich_minus_1111K\": {f:.3}}}")).collect();
    let text = format!(
        "{{\n \"note\": \"C45 / MA-002, review 9 R9-2, supervisor rulings 3 and 4: O/F sweep at 100 % throttle, sea level, fixed turbine geometry, and the full-power-level point (109 % rated Pc, SSME FPL analog). No sourced turbine-temperature limit exists, so no case is judged inoperable on temperature; temperatures are shown against report-only references (932 K demonstrated ox-rich, ARES; 800 K Soviet ox-rich design maximum, NTRS 19910018906; 1111.1 K = 2000 R fuel-rich 1981 study ground rule, which ruling 3 applies to the full-power-level point). O/F points without a balance point are power_limited: the lower the engine O/F, the more fuel the fuel pump must deliver and the fuel-rich turbine cannot supply that power. Evidence per point (ruling 5): pseudo-arclength continuation of the balance branch in all unknowns (preburner mixture ratios and pressures, engine O/F) from the design point. The branch does not fold in O/F; its preburner-pressure loop gain rises to 1 at the critical O/F, and below that O/F its balance points have loop gain > 1, i.e. they are statically unstable (a small pressure rise raises the pump power demand faster than the turbine power), so no stable operating point exists there. The off-design solve stops at the same place (loop gain at stop >= 1 - eps). Newton's own error there is NotConverged because the pressure sensitivity diverges near loop gain 1; the judgement does not use the error type. The 80x80 table scan is kept as ruling 4 asked but is not evidence: balanced points lie in a narrow band of preburner O/F, and the same grid also misses the balance points of the O/F cases that do close. Fuel-rich temperatures are equilibrium values (finite-rate chemistry pending C75).\",\n \"full_power_level\": {{\"pc_over_rated\": {:.2}, \"ox_rich_K\": {:.3}, \"fuel_rich_K\": {:.3}, \"ox_rich_minus_932K\": {:.3}, \"ox_rich_minus_800K\": {:.3}, \"fuel_rich_minus_1111K\": {:.3}}},\n \"critical_engine_of\": {:.4},\n \"power_limited_threshold_loop_gain\": {:.4},\n \"largest_loop_gain_of_balanced_cases\": {:.6},\n \"power_limited\": [\n{}\n ],\n \"cases\": [\n{}\n ]\n}}\n",
        fpl.case.throttle,
        fpl.t_opb,
        fpl.t_fpb,
        fpl.t_opb - ref_ox,
        fpl.t_opb - ref_ox_soviet,
        fpl.t_fpb - ref_f,
        of_crit,
        1.0 - LOOP_GAIN_EPS,
        max_balanced_lg,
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
fn c45_critical_of_moves_with_design_temperature() {
    // Ruling 5 E-2: the critical O/F falls monotonically as the fuel-rich
    // design temperature rises and crosses 3.3 and then 3.2 between 1037.90
    // and 1038.90 K, in agreement with the off-design solves.
    let doc = vehicle();
    let b = base(&doc);
    let to = val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let tf0 = val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb");
    let temps = [tf0, 1038.2, 1038.59, tf0 + 1.0];
    let mut crit = Vec::new();
    for &tf in &temps {
        let d = design_turbines(&b, P0, to, tf).unwrap();
        let (c, ..) = branch_critical_of(&b, &d);
        for of in [3.2, 3.3] {
            let case = Case { sweep: Sweep::MixtureRatio, throttle: 1.0, p_amb: P0, mixture_ratio: of };
            let balances = run_design(&b, &d, &[case]).is_ok();
            assert_eq!(balances, of > c, "FPB {tf} K, O/F {of}: off-design solve {} but critical O/F {c:.4}", if balances { "balances" } else { "fails" });
        }
        crit.push(c);
    }
    println!("C45: critical O/F at fuel-rich design {temps:?} K: {crit:?}");
    assert!(crit.windows(2).all(|w| w[1] < w[0]), "critical O/F not monotonic: {crit:?}");
    let first_below = |x: f64| crit.iter().position(|&c| c < x).expect("never crosses");
    assert!(crit[0] > 3.3 && first_below(3.3) <= first_below(3.2) && crit[crit.len() - 1] < 3.2, "crossing order: {crit:?}");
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
