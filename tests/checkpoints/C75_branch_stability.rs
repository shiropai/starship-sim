//! C75 — Branch stability of the L1 balance points (supervisor ruling 6 F-4).
//! Pass: every balance point of the C45 campaign (60 cases, low- and
//! high-pressure branch) and the high-pressure balance point at the design
//! valve settings is analysed with the minimal shaft-speed dynamic model of
//! core::raptor::stability (I·dω/dt = (P_t − P_p)/ω, pump Δp ∝ ω² by NASA
//! SP-8109 eq. (7), fixed orifices, choked fixed-geometry turbines, chamber
//! continuity); the model reproduces each L1 balance point (residual < 1e−9);
//! the eigenvalue signs agree with the D-stability verdict for time-constant
//! ratios 0.1, 1 and 10; the results are written to
//! data/reports/branch_stability.json, which must be current.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::arclength::{jacobian, lin_solve};
use starship_core::raptor::l1::{balance_equations, design_turbines, solution_at, solve, L1Error, L1Params};
use starship_core::raptor::selftest::{generate, run_design, Campaign};
use starship_core::raptor::stability::{equilibria_fixed_valves, shaft_stability, ShaftStability};

fn val(doc: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(doc, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
}

fn row(label: &str, lg: f64, s: &ShaftStability) -> String {
    format!(
        "  {{\"case\": \"{label}\", \"loop_gain\": {lg:.4}, \"branch\": \"{}\", \"a\": [[{:.4}, {:.4}], [{:.4}, {:.4}]], \"stable_any_inertia\": {}, \"unstable_any_inertia\": {}, \"max_real_part_tau_ratio_0.1_1_10\": [{:.4}, {:.4}, {:.4}]}}",
        if lg > 1.0 { "high" } else { "low" },
        s.a[0][0], s.a[0][1], s.a[1][0], s.a[1][1], s.stable_any_inertia, s.unstable_any_inertia, s.max_real_part[0], s.max_real_part[1], s.max_real_part[2]
    )
}

fn check(s: &ShaftStability) {
    assert!(s.equilibrium_residual < 1e-9, "dynamic model does not reproduce the balance point: {s:?}");
    if s.stable_any_inertia {
        assert!(s.max_real_part.iter().all(|&x| x < 0.0), "{s:?}");
    }
    if s.unstable_any_inertia {
        assert!(s.max_real_part.iter().all(|&x| x > 0.0), "{s:?}");
    }
}

#[test]
fn c75_branch_stability() {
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
    let s = |k: &str| val(&doc, &format!("raptor.raptor3.selftest.{k}"));
    let camp = Campaign {
        throttle_min: val(&doc, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
        full_power_level: s("full_power_level"),
    };
    let d = design_turbines(&b, P0, l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb")).unwrap();
    let mut rows = Vec::new();
    let (mut n_low, mut n_high, mut n_stable, mut n_unstable) = (0, 0, 0, 0);
    // Design valve settings: the low-pressure balance point (L1) and the
    // high-pressure one (second fixed point of the pressure map, by Newton
    // from the first point beyond the low one where F(p) − p is positive again).
    let mut q = b.clone();
    q.opb_mixture_ratio = d.opb_mixture_ratio;
    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let low = solve(&q, P0).unwrap();
    let g = |x: &[f64]| -> Result<Vec<f64>, L1Error> {
        let bl = balance_equations(&q, P0, x[0] * low.p_opb, x[1] * low.p_fpb)?;
        Ok(vec![bl.g[0] / low.p_opb, bl.g[1] / low.p_fpb])
    };
    let s0 = (4..400).map(|i| 1.0 + 0.01 * i as f64).find(|&s| g(&[s, s]).is_ok_and(|r| r[0] > 0.0 && r[1] > 0.0)).expect("no second fixed point along the ray");
    let mut x = vec![s0, s0];
    for _ in 0..60 {
        let rr = g(&x).unwrap();
        if rr.iter().all(|v| v.abs() < 1e-14) {
            break;
        }
        let dx = lin_solve(jacobian(&g, &x).unwrap(), rr.iter().map(|v| -v).collect()).unwrap();
        x.iter_mut().zip(&dx).for_each(|(a, b)| *a += b);
    }
    let high = solution_at(&q, P0, x[0] * low.p_opb, x[1] * low.p_fpb).unwrap();
    assert!(low.loop_gain < 1.0 && high.loop_gain > 1.0);
    // Ruling 9 G-1: both roots share the design preburner mixture ratios but
    // not the valve areas (each orifice coefficient follows its own flows).
    for (label, sol) in [("design preburner mixture ratios, low-pressure root (design valves)", &low), ("design preburner mixture ratios, high-pressure root (its own valve areas)", &high)] {
        let st = shaft_stability(&q, P0, sol).unwrap();
        check(&st);
        println!("C75: {label}: loop gain {:.4}, preburners {:.1} / {:.1} bar: {st:?}", sol.loop_gain, sol.p_opb / 1e5, sol.p_fpb / 1e5);
        rows.push(row(label, sol.loop_gain, &st));
    }
    // Ruling 9 G-1 (report-only, for C37): valves fixed at the design point,
    // every shaft-speed equilibrium from a grid of starts (relative speeds
    // 0.3-2.0 in steps of 0.1).
    let starts: Vec<[f64; 2]> = (3..=20).flat_map(|i| (3..=20).map(move |j| [0.1 * i as f64, 0.1 * j as f64])).collect();
    let eq = equilibria_fixed_valves(&q, P0, &low, &starts);
    let eq_rows: Vec<String> = eq
        .iter()
        .map(|e| format!("  {{\"w_ox\": {:.6}, \"w_fuel\": {:.6}, \"stable_any_inertia\": {}, \"unstable_any_inertia\": {}, \"saddle\": {}}}", e.w[0], e.w[1], e.stability.stable_any_inertia, e.stability.unstable_any_inertia, e.stability.a[0][0] * e.stability.a[1][1] - e.stability.a[0][1] * e.stability.a[1][0] < 0.0))
        .collect();
    println!("C75: valves fixed at the design point: {} shaft-speed equilibria: {eq:?}", eq.len());
    for c in generate(&camp, b.mixture_ratio) {
        let res = run_design(&b, &d, &[c]).unwrap().remove(0);
        let mut p = b.clone();
        p.chamber_pressure = c.throttle * b.chamber_pressure;
        p.mixture_ratio = c.mixture_ratio;
        p.opb_mixture_ratio = res.opb_mixture_ratio;
        p.fpb_mixture_ratio = res.fpb_mixture_ratio;
        let sol = solution_at(&p, c.p_amb, res.p_opb, res.p_fpb).unwrap();
        let st = shaft_stability(&p, c.p_amb, &sol).unwrap();
        check(&st);
        if res.loop_gain > 1.0 { n_high += 1 } else { n_low += 1 }
        if st.stable_any_inertia { n_stable += 1 }
        if st.unstable_any_inertia { n_unstable += 1 }
        rows.push(row(&format!("{:?} throttle {:.3} p_amb {:.0} Pa O/F {:.2}", c.sweep, c.throttle, c.p_amb, c.mixture_ratio), res.loop_gain, &st));
    }
    println!("C75: C45 campaign: {n_low} low-branch and {n_high} high-branch points; stable for any inertia {n_stable}, unstable for any inertia {n_unstable}");
    let text = format!(
        "{{\n \"note\": \"Supervisor ruling 6 F-4 / spec C75: shaft-speed stability of the L1 balance points. Model (core::raptor::stability): two shafts I*omega*domega/dt = P_t - P_p; pump pressure rise proportional to omega^2 at fixed head coefficient (NASA SP-8109 eq. 7, NTRS 19740020848 PDF p.20); preburner, film and jacket paths as fixed orifices (valves fixed); choked fixed-geometry turbine nozzles; chamber continuity through the throat; pressures and flows quasi-steady. a = linearised shaft power surplus, (omega_j/P_i) d(P_t - P_p)_i/d omega_j. Verdict by D-stability of a (independent of the unpublished shaft inertias); max_real_part = largest eigenvalue real part of diag(1, 1/r) a for tau_f/tau_o = r = 0.1, 1, 10, in units of 1/tau_o. Result: {n_low} low-branch and {n_high} high-branch points of the C45 campaign; {n_stable} stable for any inertia, {n_unstable} unstable for any inertia. The loop gain of the fixed-Pc pressure map (branch label) does not decide dynamic stability: with flows free, a speed rise raises pump power faster than turbine power on both branches. The two design rows share the preburner mixture ratios but not the valve areas (ruling 9 G-1). fixed_design_valves_equilibria (report-only, for the C37 start transient): valves fixed at the design point, all shaft-speed equilibria found by Newton from a 18x18 grid of relative speeds 0.3-2.0; a saddle (det a < 0) between two stable points would be a start-up threshold. Neglected: head-coefficient change with flow (a falling head-flow curve adds damping), fluid inertia and preburner/manifold volumes (fast compared with the shafts only if those dynamics are stable themselves).\",\n \"points\": [\n{}\n ],\n \"fixed_design_valves_equilibria\": [\n{}\n ]\n}}\n",
        rows.join(",\n"),
        eq_rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/branch_stability.json");
    if std::env::var("UPDATE_STABILITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "branch_stability.json out of date");
}
