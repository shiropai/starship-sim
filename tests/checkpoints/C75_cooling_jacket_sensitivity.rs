//! C75 — Cooling-jacket pressure-drop sensitivity (supervisor ruling 8 item 3).
//! Pass: for jacket ΔP/Pc = 0.52, 0.75 and 0.977 (NASA CR 19810014653 Table IX,
//! 2669 kN methane cooling at 4000 psia, midway, and 5000 psia) the fuel-rich
//! design temperature is re-derived with the ruling 4/7/8 rule (lowest value,
//! bisection to 0.01 K, at which the rated nominal envelope and the 109 %
//! full-power-level point all balance on the low-pressure branch, ox-rich
//! 932 K), and the design-point preburner pressures and the full-power-level
//! turbine temperatures are reported in data/reports/sensitivity_cooling_jacket.json,
//! which must be current. Report-only: the uncertainty of the adopted 0.977 is
//! not quantified (two opposite biases, see vehicle.yaml k_cooling_jacket).
//! D-101: at every jacket value the design point and every point of the rated
//! nominal envelope pass the independent mass, pressure-chain and shaft-power
//! checks of `point_errors` (below), with the jacket term of that case; no
//! case is unsolved and the report holds one numeric row per case; and a bad
//! implementation that drops the jacket pressure drop (k = 0 in the fuel pump
//! discharge) at the same preburner pressures is rejected, and so is a
//! converged solver whose CH4 turbine equation doubles the exponent
//! (gamma-1)/gamma.
//! D-101 review 1 R1: the checks recompute the turbine powers on their own,
//! W_t = mdot_t eta_t cp T_in (1 - PR^-(gamma-1)/gamma), with T_in, cp and
//! gamma looked up in the l1_tables preburner gas tables at the point's O/F
//! and pressure (PCHIP, as the tables are tabulated), and compare them with
//! the independently computed pump powers (tolerance 1e-9); c* for the throat
//! continuity check is looked up in the CEA main chamber table at (Pc, O/F),
//! not taken from the solver.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solution_at, solve, with_fpb_tables, L1Params, L1Solution};
use starship_core::raptor::l1_tables::{FPB_CP, FPB_GAMMA, FPB_OF, FPB_T, MAIN_CSTAR, MAIN_OF, MAIN_PC_BAR, OPB_CP, OPB_GAMMA, OPB_OF, OPB_T, PB_P_BAR, RHO_LCH4, RHO_LOX};
use starship_core::raptor::selftest::{generate, run_design, Campaign, Sweep};

fn doc() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(d: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(d, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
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

// ---- D-101 review 1 R1: turbine power and c* recomputed from the tables ----
// The turbine side is no longer taken from the solver: W_t = eta_t m_t cp T
// (1 - PR^-(gamma-1)/gamma), with T, cp and gamma looked up here in the
// preburner gas tables of l1_tables at the point's own O/F and preburner
// pressure, and PR = p_pb / (Pc (1 + k_main_injector)). c* is looked up in
// the CEA table at (Pc, O/F) times the c* efficiency. The lookup is written
// here, not called from the solver: tensor-product monotone cubic (PCHIP,
// Fritsch-Carlson with the Fritsch-Butland 1984 weighted-harmonic interior
// slopes and one-sided secant end slopes), interpolating along the pressure
// axis first and then along O/F, the same interpolant the L1 tables are
// documented with (decision 0007), so a correct solver agrees to rounding.
type GasTables = [[[f64; 8]; 12]; 3];
const NOMINAL_FPB: GasTables = [FPB_T, FPB_CP, FPB_GAMMA];

fn fb_slope(xs: &[f64], ys: &[f64], k: usize) -> f64 {
    let n = xs.len();
    let sec = |i: usize| (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]);
    if k == 0 {
        return sec(0);
    }
    if k == n - 1 {
        return sec(n - 2);
    }
    let (a, b) = (sec(k - 1), sec(k));
    if a * b <= 0.0 {
        return 0.0;
    }
    let (h0, h1) = (xs[k] - xs[k - 1], xs[k + 1] - xs[k]);
    let (w1, w2) = (2.0 * h1 + h0, h1 + 2.0 * h0);
    (w1 + w2) / (w1 / a + w2 / b)
}

fn pchip_at(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    assert!(x >= xs[0] && x <= xs[xs.len() - 1], "{x} outside the table axis {}..{}", xs[0], xs[xs.len() - 1]);
    let mut i = 0;
    while i + 2 < xs.len() && x > xs[i + 1] {
        i += 1;
    }
    let h = xs[i + 1] - xs[i];
    let t = (x - xs[i]) / h;
    let (m0, m1) = (fb_slope(xs, ys, i), fb_slope(xs, ys, i + 1));
    let (h00, h10, h01, h11) = (2.0 * t * t * t - 3.0 * t * t + 1.0, t * t * t - 2.0 * t * t + t, -2.0 * t * t * t + 3.0 * t * t, t * t * t - t * t);
    h00 * ys[i] + h10 * h * m0 + h01 * ys[i + 1] + h11 * h * m1
}

fn table_at<const R: usize, const C: usize>(rows: &[f64; R], cols: &[f64; C], z: &[[f64; C]; R], r: f64, c: f64) -> f64 {
    let along_cols: Vec<f64> = z.iter().map(|row| pchip_at(cols, row, c)).collect();
    pchip_at(rows, &along_cols, r)
}

/// (T, cp, gamma) of a preburner's gas from the tables.
fn gas_state(opb: bool, of: f64, p_pa: f64, fpb: &GasTables) -> (f64, f64, f64) {
    let pb = p_pa / 1e5;
    if opb {
        (table_at(&OPB_OF, &PB_P_BAR, &OPB_T, of, pb), table_at(&OPB_OF, &PB_P_BAR, &OPB_CP, of, pb), table_at(&OPB_OF, &PB_P_BAR, &OPB_GAMMA, of, pb))
    } else {
        (table_at(&FPB_OF, &PB_P_BAR, &fpb[0], of, pb), table_at(&FPB_OF, &PB_P_BAR, &fpb[1], of, pb), table_at(&FPB_OF, &PB_P_BAR, &fpb[2], of, pb))
    }
}

/// Isentropic turbine power with efficiency: eta m cp T (1 - PR^-(gamma-1)/gamma).
fn turbine_power(eta: f64, mdot: f64, (t, cp, g): (f64, f64, f64), pr: f64) -> f64 {
    eta * mdot * cp * t * (1.0 - pr.powf(-(g - 1.0) / g))
}

/// c* from the CEA table at (Pc, O/F), times the c* efficiency.
fn cstar_table(p: &L1Params) -> f64 {
    p.cstar_efficiency * table_at(&MAIN_OF, &MAIN_PC_BAR, &MAIN_CSTAR, p.mixture_ratio, p.chamber_pressure / 1e5)
}

/// Turbine powers of a point from the tables: (LOX turbine, CH4 turbine).
fn turbine_powers(p: &L1Params, s: &L1Solution, fpb: &GasTables) -> (f64, f64) {
    let p_te = p.chamber_pressure * (1.0 + p.k_main_injector);
    let go = gas_state(true, p.opb_mixture_ratio, s.p_opb, fpb);
    let gf = gas_state(false, p.fpb_mixture_ratio, s.p_fpb, fpb);
    (
        turbine_power(p.eta_turbine_ox, s.opb_ox + s.opb_fuel, go, s.p_opb / p_te),
        turbine_power(p.eta_turbine_fuel, s.fpb_ox + s.fpb_fuel, gf, s.p_fpb / p_te),
    )
}

fn point_errors(p: &L1Params, s: &L1Solution) -> Vec<String> {
    point_errors_with(p, s, &NOMINAL_FPB)
}

fn point_errors_with(p: &L1Params, s: &L1Solution, fpb: &GasTables) -> Vec<String> {
    let mut e = Vec::new();
    let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
    let mut same = |name: &str, a: f64, b: f64, tol: f64| {
        if !(rel(a, b) <= tol) {
            e.push(format!("{name}: {a:e} vs {b:e} (rel {:e})", rel(a, b)));
        }
    };
    let pc = p.chamber_pressure;
    let cstar = cstar_table(p);
    same("c* from the CEA table", s.cstar, cstar, EXACT);
    same("throat continuity mdot c* = Pc At", s.mdot_total * cstar, pc * p.throat_area, EXACT);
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
    let go = gas_state(true, p.opb_mixture_ratio, s.p_opb, fpb);
    let gf = gas_state(false, p.fpb_mixture_ratio, s.p_fpb, fpb);
    same("OPB gas temperature from the table", s.t_opb, go.0, EXACT);
    same("FPB gas temperature from the table", s.t_fpb, gf.0, EXACT);
    let (wt_ox, wt_f) = turbine_powers(p, s, fpb);
    same("LOX shaft power balance (turbine from the tables)", wt_ox, w_ox, POWER_TOL);
    same("CH4 shaft power balance (turbine from the tables)", wt_f, w_f, POWER_TOL);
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
    let (wt_ox, wt_f) = turbine_powers(p, s, &NOMINAL_FPB);
    ((wt_ox - w_ox) / w_ox).abs().max(((wt_f - w_f) / w_f).abs())
}

#[test]
fn c75_cooling_jacket_sensitivity() {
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
    let s = |k: &str| val(&d, &format!("raptor.raptor3.selftest.{k}"));
    let camp = Campaign {
        throttle_min: val(&d, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
        full_power_level: s("full_power_level"),
    };
    let t_opb = l("turbine_inlet_temperature_opb");
    let mut rows = Vec::new();
    let (mut worst, mut n_points): (f64, usize) = (0.0, 0);
    let mut counterexample = None;
    for k in [0.52, 0.75, 0.977] {
        let mut b = base.clone();
        b.k_cooling_jacket = k;
        let nominal: Vec<_> = generate(&camp, b.mixture_ratio).into_iter().filter(|c| c.sweep != Sweep::MixtureRatio).collect();
        let ok = |t: f64| design_turbines(&b, P0, t_opb, t).ok().and_then(|dd| run_design(&b, &dd, &nominal).ok()).is_some_and(|r| r.iter().all(|x| x.loop_gain < 1.0));
        // First closing value on a 2 K grid from 1000 K, then bisection to 0.01 K.
        let first = (0..=150).map(|i| 1000.0 + 2.0 * i as f64).find(|&t| ok(t)).expect("no design temperature up to 1300 K");
        let (mut lo, mut hi) = (first - 2.0, first);
        while hi - lo > 0.005 {
            let m = 0.5 * (lo + hi);
            if ok(m) {
                hi = m
            } else {
                lo = m
            }
        }
        let t = (hi * 100.0).ceil() / 100.0;
        let dd = design_turbines(&b, P0, t_opb, t).unwrap();
        let mut q = b.clone();
        q.opb_mixture_ratio = dd.opb_mixture_ratio;
        q.fpb_mixture_ratio = dd.fpb_mixture_ratio;
        let s0 = solve(&q, P0).unwrap();
        let errs = point_errors(&q, &s0);
        assert!(errs.is_empty(), "jacket {k}, design point: {errs:?}");
        worst = worst.max(power_residual(&q, &s0));
        let envelope = run_design(&b, &dd, &nominal).unwrap();
        // D-101: every point of the nominal envelope, re-evaluated at its
        // balanced preburner pressures with this case's parameters.
        for res in &envelope {
            let mut pp = b.clone();
            pp.chamber_pressure = res.case.throttle * b.chamber_pressure;
            pp.mixture_ratio = res.case.mixture_ratio;
            pp.opb_mixture_ratio = res.opb_mixture_ratio;
            pp.fpb_mixture_ratio = res.fpb_mixture_ratio;
            let sol = solution_at(&pp, res.case.p_amb, res.p_opb, res.p_fpb).unwrap();
            let errs = point_errors(&pp, &sol);
            assert!(errs.is_empty(), "jacket {k}, {:?}: {errs:?}", res.case);
            worst = worst.max(power_residual(&pp, &sol));
            n_points += 1;
        }
        assert_eq!(envelope.len(), nominal.len(), "jacket {k}: unsolved envelope points");
        if k == 0.977 {
            counterexample = Some((q.clone(), s0.clone()));
        }
        let fpl = envelope.into_iter().find(|x| x.case.sweep == Sweep::FullPowerLevel).unwrap();
        println!("C75: jacket dP/Pc {k}: design fuel-rich {t:.2} K, preburners {:.1} / {:.1} bar; full power level {:.1} / {:.1} K", s0.p_opb / 1e5, s0.p_fpb / 1e5, fpl.t_opb, fpl.t_fpb);
        rows.push(format!(
            "  {{\"k_cooling_jacket\": {k}, \"design_fuel_rich_K\": {t:.2}, \"above_analog_K\": {:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.3}, \"fpb_of\": {:.4}, \"full_power_level_ox_rich_K\": {:.1}, \"full_power_level_fuel_rich_K\": {:.1}}}",
            t - 1028.15,
            s0.p_opb / 1e5,
            s0.p_fpb / 1e5,
            dd.opb_mixture_ratio,
            dd.fpb_mixture_ratio,
            fpl.t_opb,
            fpl.t_fpb
        ));
    }
    let text = format!(
        "{{\n \"note\": \"Supervisor ruling 8 item 3: report-only sensitivity of the cooling-jacket pressure drop (dP/Pc). 0.52 and 0.977 are NASA CR 19810014653 Table IX (2669 kN, methane cooling, coolant fraction 1.0) at 4000 and 5000 psia; 0.75 lies between. Fuel-rich design temperature by the ruling 4/7/8 rule (lowest value with the rated nominal envelope and the 109 % full-power-level point balanced on the low-pressure branch; ox-rich 932 K); analog 1028.15 K (SSME). The adopted value is 0.977; its uncertainty is not quantified.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_cooling_jacket.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_cooling_jacket.json out of date");
    println!("C75: {n_points} envelope points and 3 design points checked; largest shaft power residual {worst:.2e} (tolerance {POWER_TOL:e})");
    // D-101: no unsolved case; the report has one numeric row per jacket value.
    let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let ks: Vec<f64> = rep["cases"].as_array().unwrap().iter().map(|r| {
        assert!(r["design_fuel_rich_K"].is_number() && r["p_opb_bar"].is_number(), "unsolved row in the report: {r}");
        r["k_cooling_jacket"].as_f64().unwrap()
    }).collect();
    assert_eq!(ks, vec![0.52, 0.75, 0.977]);

    // D-101 counterexample: a bad implementation that leaves the jacket
    // pressure drop out of the fuel pump discharge (k = 0) at the design
    // preburner pressures of the adopted 0.977 case: its fuel pump discharge
    // and fuel pump power are 21 % low (the turbine side is unchanged).
    let (q, s0) = counterexample.unwrap();
    let mut bad = q.clone();
    bad.k_cooling_jacket = 0.0;
    let wrong = solution_at(&bad, P0, s0.p_opb, s0.p_fpb).unwrap();
    let errs = point_errors(&q, &wrong);
    println!("C75: counterexample (jacket dP left out): {errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("CH4 pump discharge")) && errs.iter().any(|e| e.starts_with("CH4 pump power")), "jacket-free implementation accepted: {errs:?}");

    // D-101 counterexample (review 1 R1): a solver whose CH4 turbine equation
    // doubles the exponent, 2 (gamma-1)/gamma in place of (gamma-1)/gamma
    // (fed to the solver as gamma' = gamma/(2-gamma) in its fuel-rich gas
    // table), still converges and is self-consistent; the turbine power from
    // the true tables rejects it.
    let mut doubled = NOMINAL_FPB;
    for row in doubled[2].iter_mut() {
        for g in row.iter_mut() {
            *g = *g / (2.0 - *g);
        }
    }
    let wrong = with_fpb_tables(&doubled, || solve(&q, P0)).expect("the bad solver converges");
    assert!(((wrong.power_turbine_fuel - wrong.power_pump_fuel) / wrong.power_pump_fuel).abs() <= POWER_TOL, "the bad solver is not self-consistent");
    let errs = point_errors(&q, &wrong);
    println!("C75: counterexample (solver with the CH4 turbine exponent doubled, converged at {:.1} / {:.1} bar): {errs:?}", wrong.p_opb / 1e5, wrong.p_fpb / 1e5);
    assert!(errs.iter().any(|e| e.starts_with("CH4 shaft power balance")), "doubled turbine exponent accepted: {errs:?}");
}
