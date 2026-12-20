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
//! D-101: every one of these balance points also passes the independent mass,
//! pressure-chain and shaft-power checks of `point_errors` (below); the
//! campaign has no unsolved point and the report lists all 62 rows; and a bad
//! solver whose LOX turbine equation carries an efficiency 5 % high, which
//! still converges and balances its own turbine against its own pump, is
//! rejected by the same checks.
//! D-101 review 1 R1: the checks recompute the turbine powers on their own,
//! W_t = mdot_t eta_t cp T_in (1 - PR^-(gamma-1)/gamma), with T_in, cp and
//! gamma looked up in the l1_tables preburner gas tables at the point's O/F
//! and pressure (PCHIP, as the tables are tabulated), and compare them with
//! the independently computed pump powers (tolerance 1e-9); c* for the throat
//! continuity check is looked up in the CEA main chamber table at (Pc, O/F),
//! not taken from the solver.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::arclength::{jacobian, lin_solve};
use starship_core::raptor::l1::{balance_equations, design_turbines, solution_at, solve, L1Error, L1Params, L1Solution};
use starship_core::raptor::l1_tables::{FPB_CP, FPB_GAMMA, FPB_OF, FPB_T, MAIN_CSTAR, MAIN_OF, MAIN_PC_BAR, OPB_CP, OPB_GAMMA, OPB_OF, OPB_T, PB_P_BAR, RHO_LCH4, RHO_LOX};
use starship_core::raptor::selftest::{generate, run_design, Campaign};
use starship_core::raptor::stability::{equilibria_fixed_valves, shaft_stability, ShaftStability};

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
    let mut worst: f64 = 0.0;
    for (label, sol) in [("design preburner mixture ratios, low-pressure root (design valves)", &low), ("design preburner mixture ratios, high-pressure root (its own valve areas)", &high)] {
        let errs = point_errors(&q, sol);
        assert!(errs.is_empty(), "{label}: {errs:?}");
        worst = worst.max(power_residual(&q, sol));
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
    let cases = generate(&camp, b.mixture_ratio);
    let mut unsolved = Vec::new();
    for c in cases.iter().copied() {
        let res = match run_design(&b, &d, &[c]) {
            Ok(mut r) => r.remove(0),
            Err(e) => {
                unsolved.push(format!("{c:?}: {e:?}"));
                continue;
            }
        };
        let mut p = b.clone();
        p.chamber_pressure = c.throttle * b.chamber_pressure;
        p.mixture_ratio = c.mixture_ratio;
        p.opb_mixture_ratio = res.opb_mixture_ratio;
        p.fpb_mixture_ratio = res.fpb_mixture_ratio;
        let sol = solution_at(&p, c.p_amb, res.p_opb, res.p_fpb).unwrap();
        let errs = point_errors(&p, &sol);
        assert!(errs.is_empty(), "{c:?}: {errs:?}");
        worst = worst.max(power_residual(&p, &sol));
        let st = shaft_stability(&p, c.p_amb, &sol).unwrap();
        check(&st);
        if res.loop_gain > 1.0 { n_high += 1 } else { n_low += 1 }
        if st.stable_any_inertia { n_stable += 1 }
        if st.unstable_any_inertia { n_unstable += 1 }
        rows.push(row(&format!("{:?} throttle {:.3} p_amb {:.0} Pa O/F {:.2}", c.sweep, c.throttle, c.p_amb, c.mixture_ratio), res.loop_gain, &st));
    }
    // D-101: no unsolved point, and the report holds one row per point.
    println!("C75: {} campaign points, {} unsolved {unsolved:?}; largest shaft power residual {worst:.2e} (tolerance {POWER_TOL:e})", cases.len(), unsolved.len());
    assert!(unsolved.is_empty(), "unsolved campaign points: {unsolved:?}");
    assert_eq!(n_low + n_high, cases.len());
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
    let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let pts = rep["points"].as_array().unwrap();
    assert_eq!(pts.len(), 2 + cases.len(), "report rows vs solved points");
    assert!(pts.iter().all(|r| r["loop_gain"].is_number() && r["a"].is_array()), "a report row has no solution");

    // D-101 counterexample (review 1 R1): a solver whose LOX turbine equation
    // carries an efficiency 5 % high still converges, at other preburner
    // pressures, and its own turbine power equals its own pump power, so the
    // old solver-side comparison could not see the error. The turbine power
    // recomputed from the tables with the true efficiency does.
    let mut bad = q.clone();
    bad.eta_turbine_ox *= 1.05;
    let wrong = solve(&bad, P0).expect("the bad solver converges");
    assert!(((wrong.power_turbine_ox - wrong.power_pump_ox) / wrong.power_pump_ox).abs() <= POWER_TOL, "the bad solver is not self-consistent");
    let errs = point_errors(&q, &wrong);
    println!("C75: counterexample (solver with eta_turbine_ox x 1.05, converged at {:.1} / {:.1} bar): {errs:?}", wrong.p_opb / 1e5, wrong.p_fpb / 1e5);
    assert!(errs.iter().any(|e| e.starts_with("LOX shaft power balance")), "bad turbine efficiency accepted: {errs:?}");
}
