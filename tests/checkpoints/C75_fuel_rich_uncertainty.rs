//! C75 — Fuel-rich gas temperature uncertainty propagated to the design point
//! (supervisor ruling 10 K-1, K-3; report-only).
//! Pass: with the fuel-rich preburner gas temperature scaled by the measured
//! deviation from equilibrium of the Astrium LOX/CH4 fuel-rich gas generator
//! (Soller et al., EUCASS 2013, Fig. 8 p.6, read off the figure: thermocouple
//! readings 0.942-0.995 and 0.811-0.825 T_ref against the equilibrium line at
//! 1.071 T_ref, i.e. 7-24 % below equilibrium, error bars about +-0.02-0.03
//! T_ref), the design point at the adopted design temperature and the lowest
//! closable design temperature (fold) are computed for factors 1, 0.93 and
//! 0.76 and written to data/reports/fuel_rich_uncertainty.json, which must be
//! current. Ruling 11 L-1: the cooler gas is an adiabatic, energy-conserving
//! mixture of equilibrium products and unreacted propellant
//! (tools/fuel_rich_partial.py), with its own cp, gamma and molecular weight.
//! D-101: every design point found (at the adopted design temperature and at
//! the lowest closable one, for each factor) passes the independent mass,
//! pressure-chain and shaft-power checks of `point_errors` (below) with the
//! factor's own gas tables; the unsolved rows are listed with their reason,
//! each reason is a physical infeasibility (PowerInfeasible), not a solver
//! failure, and the list equals the report; and a bad implementation that
//! evaluates the turbines with the cooler 0.93 gas at the equilibrium design
//! point is rejected.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solution_at, solve, with_fpb_tables, FpbTables, L1Params, L1Solution};
use starship_core::raptor::l1_tables::{FPB_CP, FPB_GAMMA, FPB_T, RHO_LCH4, RHO_LOX};

fn val(doc: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(doc, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
}

// D-101 (supervisor test-review-2026-12-18-b item 1(a), external audit line
// 180): independent checks of every balanced L1 point, recomputed here from
// the point's own parameters rather than taken from the solver:
//  - mass: throat continuity mdot = Pc At / c*, the engine mixture ratio, the
//    film fraction, the full-flow split (all oxygen and all non-film fuel
//    through the two preburners) and both preburner mixture ratios;
//  - pressure chain: turbine exit Pc (1 + k_main_injector), turbine pressure
//    ratios p_pb / p_te, pump discharge (1 + k_preburner_injector) max(p_opb,
//    p_fpb), fuel pump discharge plus k_cooling_jacket Pc;
//  - energy: both pump powers mdot dp / (rho eta) with the l1_tables liquid
//    densities, and per shaft the turbine - pump power residual.
// The identities hold to rounding (EXACT = 1e-12 relative, a few floating
// operations each). POWER_TOL = 1e-9 【推導】: the solver stops when
// |F(p) - p| <= 1e-13 p (core/src/raptor/l1.rs, solve), so the turbine
// pressure ratio is within 1e-13 of the one that delivers the pump power, and
// the turbine power moves by dlnW/dlnPR = k x / (1 - x) times that (x =
// PR^-k, k = (gamma - 1) / gamma). With u = k ln PR this is k / (e^u - 1) <=
// 1 / ln PR for any gamma, so for every turbine pressure ratio >= 1.05
// (checked) the power residual is below 21 x 1e-13 = 2e-12; 1e-9 is above
// every converged point and far below a wrong efficiency or enthalpy term.
// These checks are pass/fail physics, not the report-only sensitivities
// (rulings 8 and 10).
const EXACT: f64 = 1e-12;
const POWER_TOL: f64 = 1e-9;

fn point_errors(p: &L1Params, s: &L1Solution) -> Vec<String> {
    let mut e = Vec::new();
    let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
    let mut same = |name: &str, a: f64, b: f64, tol: f64| {
        if !(rel(a, b) <= tol) {
            e.push(format!("{name}: {a:e} vs {b:e} (rel {:e})", rel(a, b)));
        }
    };
    let pc = p.chamber_pressure;
    same("throat continuity mdot c* = Pc At", s.mdot_total * s.cstar, pc * p.throat_area, EXACT);
    same("mdot_ox + mdot_fuel = mdot", s.mdot_ox + s.mdot_fuel, s.mdot_total, EXACT);
    same("engine O/F", s.mdot_ox / s.mdot_fuel, p.mixture_ratio, EXACT);
    same("film = film_fraction mdot", s.mdot_film, p.film_fraction * s.mdot_total, EXACT);
    same("oxygen through the preburners", s.opb_ox + s.fpb_ox, s.mdot_ox, EXACT);
    same("non-film fuel through the preburners", s.opb_fuel + s.fpb_fuel + s.mdot_film, s.mdot_fuel, EXACT);
    same("ox-rich preburner O/F", s.opb_ox / s.opb_fuel, p.opb_mixture_ratio, EXACT);
    same("fuel-rich preburner O/F", s.fpb_ox / s.fpb_fuel, p.fpb_mixture_ratio, EXACT);
    let p_te = pc * (1.0 + p.k_main_injector);
    same("turbine exit pressure", s.p_turbine_exit, p_te, EXACT);
    same("LOX turbine pressure ratio", s.pr_turbine_ox, s.p_opb / p_te, EXACT);
    same("CH4 turbine pressure ratio", s.pr_turbine_fuel, s.p_fpb / p_te, EXACT);
    let p_inj = (1.0 + p.k_preburner_injector) * s.p_opb.max(s.p_fpb);
    same("LOX pump discharge", s.p_pump_ox_out, p_inj, EXACT);
    same("CH4 pump discharge (jacket)", s.p_pump_fuel_out, p_inj + p.k_cooling_jacket * pc, EXACT);
    let w_ox = s.mdot_ox * (p_inj - p.pump_inlet_ox) / (RHO_LOX * p.eta_pump_ox);
    let w_f = s.mdot_fuel * (p_inj + p.k_cooling_jacket * pc - p.pump_inlet_fuel) / (RHO_LCH4 * p.eta_pump_fuel);
    same("LOX pump power", s.power_pump_ox, w_ox, EXACT);
    same("CH4 pump power", s.power_pump_fuel, w_f, EXACT);
    same("LOX shaft power balance", s.power_turbine_ox, w_ox, POWER_TOL);
    same("CH4 shaft power balance", s.power_turbine_fuel, w_f, POWER_TOL);
    for (n, pr) in [("LOX turbine", s.pr_turbine_ox), ("CH4 turbine", s.pr_turbine_fuel)] {
        if !(pr >= 1.05) {
            e.push(format!("{n} pressure ratio {pr} below 1.05 (outside the POWER_TOL derivation)"));
        }
    }
    for (n, v) in [("opb_ox", s.opb_ox), ("opb_fuel", s.opb_fuel), ("fpb_ox", s.fpb_ox), ("fpb_fuel", s.fpb_fuel), ("mdot_film", s.mdot_film), ("power_turbine_ox", s.power_turbine_ox), ("power_turbine_fuel", s.power_turbine_fuel)] {
        if !(v > 0.0) {
            e.push(format!("{n} = {v} is not positive"));
        }
    }
    e
}

/// Largest shaft power residual of a point (printed with the checks).
fn power_residual(p: &L1Params, s: &L1Solution) -> f64 {
    let p_inj = (1.0 + p.k_preburner_injector) * s.p_opb.max(s.p_fpb);
    let w_ox = s.mdot_ox * (p_inj - p.pump_inlet_ox) / (RHO_LOX * p.eta_pump_ox);
    let w_f = s.mdot_fuel * (p_inj + p.k_cooling_jacket * p.chamber_pressure - p.pump_inlet_fuel) / (RHO_LCH4 * p.eta_pump_fuel);
    ((s.power_turbine_ox - w_ox) / w_ox).abs().max(((s.power_turbine_fuel - w_f) / w_f).abs())
}

#[test]
fn c75_fuel_rich_uncertainty() {
    let doc: Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    let b = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(&doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(&doc, "raptor.family.film_fraction_2019"),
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
    let (to, tf) = (l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb"));
    // Ruling 11 L-1: partially reacted gas (equilibrium products + unreacted
    // propellant, adiabatic, energy-conserving) from tools/fuel_rich_partial.py.
    let partial: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/fuel_rich_partial_tables.json")).unwrap()).unwrap();
    let table = |factor: f64| -> FpbTables {
        if factor == 1.0 {
            return [FPB_T, FPB_CP, FPB_GAMMA];
        }
        let tb = &partial["tables"][format!("{factor}")];
        let mut out = [[[0.0; 8]; 12]; 3];
        for (k, key) in ["T", "cp", "gamma"].iter().enumerate() {
            for i in 0..12 {
                for j in 0..8 {
                    out[k][i][j] = tb[key][i][j].as_f64().unwrap();
                }
            }
        }
        out
    };
    let mut rows = Vec::new();
    // D-101: unsolved rows (factor, what, reason) and the checked points.
    let mut unsolved: Vec<(f64, String, String)> = Vec::new();
    let (mut worst, mut n_checked): (f64, usize) = (0.0, 0);
    let mut equilibrium_design: Option<(L1Params, L1Solution)> = None;
    for factor in [1.0, 0.93, 0.76] {
        let tables = table(factor);
        let top = tables[0][11].iter().cloned().fold(0.0, f64::max);
        let row = with_fpb_tables(&tables, || {
            let at_design = match design_turbines(&b, P0, to, tf) {
                Ok(d) => {
                    let mut q = b.clone();
                    q.opb_mixture_ratio = d.opb_mixture_ratio;
                    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
                    let s = solve(&q, P0).unwrap();
                    let errs = point_errors(&q, &s);
                    assert!(errs.is_empty(), "factor {factor}, design point: {errs:?}");
                    worst = worst.max(power_residual(&q, &s));
                    n_checked += 1;
                    if factor == 1.0 {
                        equilibrium_design = Some((q.clone(), s.clone()));
                    }
                    format!("\"fpb_of\": {:.4}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"loop_gain\": {:.4}", d.fpb_mixture_ratio, s.p_opb / 1e5, s.p_fpb / 1e5, s.loop_gain)
                }
                Err(e) => {
                    unsolved.push((factor, "design point".into(), format!("{e:?}")));
                    format!("\"design_point\": \"{}\"", format!("{e:?}").replace('"', "'"))
                }
            };
            // Lowest closable design temperature: 2 K scan from 900 K up to
            // the scaled table top, then bisection to 0.01 K.
            let closes = |t: f64| design_turbines(&b, P0, to, t).is_ok();
            let first = (0..).map(|i| 900.0 + 2.0 * i as f64).take_while(|&t| t <= top).find(|&t| closes(t));
            let fold = first.map(|f| {
                let (mut lo, mut hi) = (f - 2.0, f);
                while hi - lo > 0.005 {
                    let m = 0.5 * (lo + hi);
                    if closes(m) {
                        hi = m
                    } else {
                        lo = m
                    }
                }
                // D-101: the fold's own design point passes the same checks.
                let d = design_turbines(&b, P0, to, hi).unwrap();
                let mut q = b.clone();
                q.opb_mixture_ratio = d.opb_mixture_ratio;
                q.fpb_mixture_ratio = d.fpb_mixture_ratio;
                let s = solve(&q, P0).unwrap();
                let errs = point_errors(&q, &s);
                assert!(errs.is_empty(), "factor {factor}, fold {hi} K: {errs:?}");
                worst = worst.max(power_residual(&q, &s));
                n_checked += 1;
                hi
            });
            if fold.is_none() {
                unsolved.push((factor, "lowest closable design temperature".into(), format!("no design point from 900 K to the scaled table top {top:.1} K")));
            }
            format!(
                "  {{\"fpb_temperature_factor\": {factor}, \"at_design_temperature_{tf:.2}_K\": {{{at_design}}}, \"lowest_closable_design_K\": {}}}",
                fold.map(|x| format!("{x:.2}")).unwrap_or_else(|| "null".into())
            )
        });
        println!("C75: {row}");
        rows.push(row);
    }
    let text = format!(
        "{{\n \"note\": \"Supervisor ruling 10 K-1/K-3, report-only. Fuel-rich preburner gas: factor 1 = gri30 gas-phase equilibrium; factors 0.93 / 0.76 = adiabatic frozen mixture of equilibrium products and unreacted propellant whose temperature is factor x equilibrium (supervisor ruling 11 L-1, data/reports/fuel_rich_partial_tables.json; energy and mass conserved, cp / gamma / MW from the mixture). Factors from the Astrium LOX/CH4 fuel-rich gas generator (Soller et al., EUCASS 2013, Fig. 8 p.6, 47-63 bar, O/F 0.27-0.46): thermocouple readings 7-24 % below the equilibrium line (error bars about +-2-3 % of T_ref; thermocouple radiation and conduction losses bias readings low and are not quantified; T_ref and the test O/F are not given). Rows: design point at the adopted fuel-rich design temperature (same actual gas temperature, so the preburner O/F moves) and the lowest closable design temperature (design-point fold); null = no design point within the scaled fuel-rich table.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/fuel_rich_uncertainty.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "fuel_rich_uncertainty.json out of date");
    println!("C75: {n_checked} design points checked; largest shaft power residual {worst:.2e} (tolerance {POWER_TOL:e}); unsolved: {unsolved:?}");
    // D-101: each unsolved design point is a physical "no shaft balance",
    // not a solver failure.
    for (f, what, why) in &unsolved {
        if what == "design point" {
            assert!(why.starts_with("PowerInfeasible"), "factor {f}: unsolved for a non-physical reason {why}");
        }
    }
    // The unsolved list equals the report's rows without a solution.
    let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut from_report: Vec<(f64, String, String)> = Vec::new();
    for r in rep["cases"].as_array().unwrap() {
        let f = r["fpb_temperature_factor"].as_f64().unwrap();
        let dp = r.as_object().unwrap().iter().find(|(k, _)| k.starts_with("at_design_temperature_")).unwrap().1;
        if let Some(why) = dp["design_point"].as_str() {
            from_report.push((f, "design point".into(), why.to_string()));
        }
        if r["lowest_closable_design_K"].is_null() {
            from_report.push((f, "lowest closable design temperature".into(), String::new()));
        }
    }
    let ours: Vec<(f64, String, String)> = unsolved.iter().map(|(f, w, y)| (*f, w.clone(), if w == "design point" { y.replace('"', "'") } else { String::new() })).collect();
    assert_eq!(ours, from_report, "unsolved rows differ from the report");

    // D-101 counterexample: a bad implementation that uses the cooler 0.93
    // gas tables at the equilibrium design point (same pressures, mixture
    // ratios and flows) delivers too little CH4 turbine power.
    let (q, s) = equilibrium_design.unwrap();
    let wrong = with_fpb_tables(&table(0.93), || solution_at(&q, P0, s.p_opb, s.p_fpb).unwrap());
    let errs = point_errors(&q, &wrong);
    println!("C75: counterexample (0.93 gas at the equilibrium design point): {errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("CH4 shaft power balance")), "wrong gas table accepted: {errs:?}");
}
