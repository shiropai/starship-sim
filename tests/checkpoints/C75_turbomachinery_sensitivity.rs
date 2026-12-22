//! C75 — Turbomachinery efficiency sensitivity (review 9 R9-4; supervisor
//! ruling 2026-12-04 item 1).
//! Pass: each of the four efficiencies is moved, one at a time, to the ends
//! of the envelope of every sourced same-class value (supervisor ruling 26
//! §4): pumps 69.6–78.1 % (NASA SP-8107 Table II: SSME HPOTP 78.1 % main /
//! 69.6 % preburner-boost stage, HPFTP 74.1 %; BC98-04 71.8, 75.0, 75.8 %
//! lie inside), turbines 72.9–81.1 % (SP-8107 Table III: SSME HPOT 72.9 %,
//! HPFT 79.0 %; BC98-04 HPFTP turbine 81.1 %). The nominal case is BC98-04
//! (vehicle.yaml). For each case the lowest closable fuel-rich design
//! temperature, preburner pressures and mixture ratios are reported in
//! data/reports/sensitivity_turbomachinery.json, which must be current.
//! Ruling 26 E-1: the scan goes up to the true top of the fuel-rich table; a
//! lookup that leaves a table on the way is recorded in full (table, looked-up
//! values, requested temperature) and does not end the scan. E-2: a case with
//! no design point up to the table top leaves the analog uncertainty without
//! an upper bound. The design value carries the flag
//! "⚠ 模型調整（超出類比不確定度）" exactly when the MA-002 adjustment (design
//! fuel-rich temperature minus the SSME analog) is not smaller than the
//! spread, or when such a case exists (supervisor ruling 8 item 4.3).
//! Since ruling 8 the pump inlet pressures and the cooling-jacket Δp are
//! analog values (NASA CR 19810014653 Tables III and IX).
//! D-101: every closing case's design point passes the independent mass,
//! pressure-chain and shaft-power checks of `point_errors` (below) with that
//! case's efficiencies; every case without a design point is listed with the
//! errors met along its scan and where the scan stopped, none of them is a
//! solver failure (NotConverged), and the list equals the report's null rows;
//! and a bad implementation that ignores the changed efficiency (nominal
//! efficiencies at the preburner pressures of a changed case) is rejected,
//! and so is a converged solver whose CH4 turbine efficiency is 5 % high.
//! D-101 review 1 R1: the checks recompute the turbine powers on their own,
//! W_t = mdot_t eta_t cp T_in (1 - PR^-(gamma-1)/gamma), with T_in, cp and
//! gamma looked up in the l1_tables preburner gas tables at the point's O/F
//! and pressure (PCHIP, as the tables are tabulated), and compare them with
//! the independently computed pump powers (tolerance 1e-9); c* for the throat
//! continuity check is looked up in the CEA main chamber table at (Pc, O/F),
//! not taken from the solver.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solution_at, solve, L1Error, L1Params, L1Solution};
use starship_core::raptor::l1_tables::{FPB_CP, FPB_GAMMA, FPB_OF, FPB_T, MAIN_CSTAR, MAIN_OF, MAIN_PC_BAR, OPB_CP, OPB_GAMMA, OPB_OF, OPB_T, PB_P_BAR, RHO_LCH4, RHO_LOX};

fn doc() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(d: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(d, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

const FLAG: &str = "⚠ 模型調整（超出類比不確定度）";

/// One efficiency case: the lowest closable fuel-rich design temperature
/// (None: no design point up to the table top), its report fields, and for
/// the D-101 checks the design point or the scan record.
struct Case {
    min_k: Option<f64>,
    json: String,
    point: Option<(L1Params, L1Solution)>,
    scan: Option<Scan>,
}

/// Scan of a case without a design point: where it stopped, the last error as
/// the report prints it, and every kind of error met.
#[derive(Clone, Debug)]
struct Scan {
    top_k: f64,
    last_error: String,
    kinds: Vec<String>,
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

/// Supervisor rulings 8 item 4.3 and 26 E-2.
fn exceeds_uncertainty(adjust: f64, spread: f64, no_design_point: usize) -> bool {
    no_design_point > 0 || adjust.abs() >= spread
}

fn params(d: &Value) -> L1Params {
    let l = |k: &str| val(d, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(d, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(d, "raptor.family.film_fraction_2019"),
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
    }
}

/// Lowest closable fuel-rich design temperature of one parameter set, scanned
/// up to the top of the fuel-rich table, with the design point or the scan.
fn run_case(p: &L1Params, t_opb: f64) -> Case {
    let closes = |t: f64| design_turbines(p, P0, t_opb, t).is_ok();
    // Scan in 2 K steps from 900 K to the true top of the fuel-rich table.
    let table_top = FPB_T.iter().flatten().cloned().fold(0.0, f64::max);
    let (mut first, mut out_of_table, mut last_error) = (None, Vec::new(), None);
    let mut kinds: Vec<String> = Vec::new();
    for t in (0..).map(|i| 900.0 + 2.0 * i as f64).take_while(|t| *t <= table_top) {
        match design_turbines(p, P0, t_opb, t) {
            Ok(_) => {
                first = Some(t);
                break;
            }
            Err(e) => {
                // D-101: every kind of error met, once (a table lookup by its table).
                let kind = match &e {
                    L1Error::OutOfTable(name, ..) => format!("OutOfTable({name})"),
                    other => format!("{other:?}"),
                };
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
                match e {
                    L1Error::OutOfTable(name, a, b) => out_of_table.push(format!("{{\"design_fpb_K\": {t:.0}, \"table\": \"{name}\", \"looked_up\": [{a:.4}, {b:.1}]}}")),
                    e => last_error = Some((t, e)),
                }
            }
        }
    }
    let lookups = format!("\"out_of_table\": [{}]", out_of_table.join(", "));
    let Some(f) = first else {
        let last_error = last_error.map_or("none".into(), |(t, e)| format!("{t:.0} K: {e:?}").replace('"', "'"));
        return Case {
            min_k: None,
            json: format!("\"min_closable_fpb_K\": null, \"scanned_to_K\": {table_top:.0}, \"last_error\": \"{last_error}\", {lookups}"),
            point: None,
            scan: Some(Scan { top_k: table_top, last_error, kinds }),
        };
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
    let json = format!(
        "\"min_closable_fpb_K\": {hi:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.2}, \"fpb_of\": {:.4}, {lookups}",
        s.p_opb / 1e5,
        s.p_fpb / 1e5,
        dsg.opb_mixture_ratio,
        dsg.fpb_mixture_ratio
    );
    Case { min_k: Some(hi), json, point: Some((q, s)), scan: None }
}

/// D-101: a scan that met a solver failure says nothing about closability.
fn met_solver_failure(kinds: &[String]) -> bool {
    kinds.iter().any(|k| k.contains("NotConverged"))
}

#[test]
fn c75_efficiency_sensitivity() {
    let d = doc();
    let l = |k: &str| val(&d, &format!("raptor.raptor3.l1.{k}"));
    let base = params(&d);
    let t_opb = l("turbine_inlet_temperature_opb");
    // D-101: checks on each case's output.
    let mut worst: f64 = 0.0;
    let mut unsolved: Vec<(String, Scan)> = Vec::new();
    let mut points: Vec<(String, L1Params, L1Solution)> = Vec::new();
    let mut record = |name: &str, o: &Case| {
        if let Some((q, s)) = &o.point {
            let errs = point_errors(q, s);
            assert!(errs.is_empty(), "{name}: {errs:?}");
            worst = worst.max(power_residual(q, s));
            points.push((name.to_string(), q.clone(), s.clone()));
        }
        if let Some(scan) = &o.scan {
            assert!(!met_solver_failure(&scan.kinds), "{name}: the scan met a solver failure {:?}", scan.kinds);
            unsolved.push((name.to_string(), scan.clone()));
        }
    };
    let nominal = run_case(&base, t_opb);
    record("nominal (SSME Block IIA, BC98-04)", &nominal);
    let mut rows = vec![format!("  {{\"case\": \"nominal (SSME Block IIA, BC98-04)\", {}}}", nominal.json)];
    type Set = fn(&mut L1Params, f64);
    let knobs: [(&str, (f64, f64), Set); 4] = [
        ("eta_pump_ox", (0.696, 0.781), |p, v| p.eta_pump_ox = v),
        ("eta_pump_fuel", (0.696, 0.781), |p, v| p.eta_pump_fuel = v),
        ("eta_turbine_ox", (0.729, 0.811), |p, v| p.eta_turbine_ox = v),
        ("eta_turbine_fuel", (0.729, 0.811), |p, v| p.eta_turbine_fuel = v),
    ];
    let mut mins = vec![nominal.min_k];
    for (name, (lo, hi), set) in knobs {
        for (lab, v) in [("low", lo), ("high", hi)] {
            let mut p = base.clone();
            set(&mut p, v);
            let c = run_case(&p, t_opb);
            record(&format!("{name} {lab} = {v}"), &c);
            println!("C75: {name} {lab} = {v}: {}", c.json);
            rows.push(format!("  {{\"case\": \"{name} {lab} = {v}\", {}}}", c.json));
            mins.push(c.min_k);
        }
    }
    let closing: Vec<f64> = mins.iter().flatten().copied().collect();
    let no_design_point = mins.len() - closing.len();
    let spread = closing.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - closing.iter().cloned().fold(f64::INFINITY, f64::min);
    let adjust = l("turbine_inlet_temperature_fpb") - l("turbine_inlet_temperature_fpb_analog");
    let exceeds = exceeds_uncertainty(adjust, spread, no_design_point);
    println!("C75: MA-002 adjustment {adjust:.2} K vs spread {spread:.1} K; cases without a design point {no_design_point}; exceeds the analog uncertainty: {exceeds}");
    let text = format!(
        "{{\n \"note\": \"Review 9 R9-4, supervisor ruling 26: one-at-a-time efficiency sensitivity over the envelope of the sourced same-class (SSME high-pressure staged-combustion) values, NASA SP-8107 Tables II-III and BC98-04. min_closable_fpb_K = lowest fuel-rich design turbine inlet temperature that closes the design point (ox-rich 932 K), scanned in 2 K steps up to the top of the fuel-rich preburner table; out_of_table lists every lookup that left a table during the scan. The analog uncertainty has no upper bound if any case has no design point; otherwise it is the spread of min_closable_fpb_K over all cases.\",\n \"adjustment_K\": {adjust:.2},\n \"spread_K\": {spread:.1},\n \"cases_without_design_point\": {no_design_point},\n \"exceeds_analog_uncertainty\": {exceeds},\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_turbomachinery.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_turbomachinery.json out of date");
    // D-101: the unsolved cases and their reasons equal the report's null rows.
    println!("C75: {} closing design points checked, largest shaft power residual {worst:.2e} (tolerance {POWER_TOL:e}); without a design point: {unsolved:?}", points.len());
    let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    // Ruling 26 replaced the null rows' note by where the scan ended and its last error.
    let nulls: Vec<(String, String, String)> = rep["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["min_closable_fpb_K"].is_null())
        .map(|r| (r["case"].as_str().unwrap().to_string(), r["scanned_to_K"].to_string(), r["last_error"].as_str().unwrap().to_string()))
        .collect();
    let ours: Vec<(String, String, String)> = unsolved.iter().map(|(n, s)| (n.clone(), format!("{:.0}", s.top_k), s.last_error.clone())).collect();
    assert_eq!(ours, nulls, "cases without a design point differ from the report");
    assert_eq!(points.len() + unsolved.len(), 9);
    // D-101 counterexample: a bad implementation that ignores the changed
    // efficiency: the nominal efficiencies evaluated at the preburner
    // pressures of a case whose design point moved (eta_pump_fuel high).
    let (name, q, s) = points.iter().find(|(n, ..)| n.starts_with("eta_pump_fuel high")).unwrap();
    let mut ignored = q.clone();
    ignored.eta_pump_fuel = base.eta_pump_fuel;
    let wrong = solution_at(&ignored, P0, s.p_opb, s.p_fpb).unwrap();
    let errs = point_errors(q, &wrong);
    println!("C75: counterexample ({name} with the nominal pump efficiency): {errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("CH4 pump power")), "efficiency-blind implementation accepted: {errs:?}");
    // D-101 counterexample (review 1 R1): a solver whose CH4 turbine uses an
    // CH4 turbine efficiency 5 % high still converges and is self-consistent;
    // the turbine power from the tables with the true efficiency rejects it.
    let mut swapped = base.clone();
    swapped.eta_turbine_fuel *= 1.05;
    let wrong = solve(&swapped, P0).expect("the bad solver converges");
    assert!(((wrong.power_turbine_fuel - wrong.power_pump_fuel) / wrong.power_pump_fuel).abs() <= POWER_TOL, "the bad solver is not self-consistent");
    let errs = point_errors(&base, &wrong);
    println!("C75: counterexample (solver with eta_turbine_fuel x 1.05, converged at {:.1} / {:.1} bar): {errs:?}", wrong.p_opb / 1e5, wrong.p_fpb / 1e5);
    assert!(errs.iter().any(|e| e.starts_with("CH4 shaft power balance")), "wrong turbine efficiency accepted: {errs:?}");
    let note = d["raptor"]["raptor3"]["l1"]["turbine_inlet_temperature_fpb"]["note"].as_str().unwrap_or("");
    assert_eq!(note.contains(FLAG), exceeds, "adjustment {adjust:.2} K, spread {spread:.1} K, {no_design_point} cases without a design point: the note of the design value must carry {FLAG} exactly when the analog uncertainty is exceeded");
}

#[test]
fn c75_case_without_a_design_point_is_recorded() {
    // Program logic only, not a physical claim, and not in the report: with
    // PR 127's analogs every reported case closes, so the null-row check above
    // compares two empty lists. A made-up 30 % CH4 pump efficiency (far below
    // the sourced 69.6-78.1 %) cannot close and exercises that path.
    let d = doc();
    let t_opb = val(&d, "raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let c = run_case(&L1Params { eta_pump_fuel: 0.30, ..params(&d) }, t_opb);
    println!("C75: synthetic case without a design point: {} {:?}", c.json, c.scan);
    assert!(c.min_k.is_none() && c.point.is_none());
    let scan = c.scan.expect("a case without a design point keeps its scan");
    assert!(!scan.kinds.is_empty(), "no error recorded along the scan");
    assert!(!met_solver_failure(&scan.kinds), "{:?}", scan.kinds);
    let table_top = FPB_T.iter().flatten().cloned().fold(0.0, f64::max);
    assert_eq!(scan.top_k, table_top);
    let row: serde_json::Value = serde_json::from_str(&format!("{{{}}}", c.json)).unwrap();
    assert!(row["min_closable_fpb_K"].is_null());
    assert_eq!(row["scanned_to_K"].to_string(), format!("{table_top:.0}"));
    assert_eq!(row["last_error"].as_str(), Some(scan.last_error.as_str()));

    // Counterexample: the same list with a solver failure in it is rejected.
    let with_failure = [scan.kinds, vec![format!("{:?}", L1Error::NotConverged)]].concat();
    assert!(met_solver_failure(&with_failure), "{with_failure:?}");
}

#[test]
fn c75_flag_rule_counts_cases_without_a_design_point() {
    // Ruling 26 E-2 counterexample: the same adjustment and spread, but one
    // case without a design point, leaves the uncertainty unbounded.
    assert!(!exceeds_uncertainty(37.64, 91.7, 0));
    assert!(exceeds_uncertainty(37.64, 91.7, 1));
    assert!(exceeds_uncertainty(91.7, 91.7, 0));
}

#[test]
fn c75_diverging_iterate_is_not_reported_as_out_of_table() {
    // Ruling 26 E-1: at these efficiencies and 1048 K the Newton step of the
    // solver used to pass the 2,500 bar table top unnoticed; the lookup error
    // was then read as the top of the temperature table.
    let d = doc();
    let base = params(&d);
    let t_opb = val(&d, "raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let cases = [L1Params { eta_pump_ox: 0.781, ..base.clone() }, L1Params { eta_turbine_ox: 0.79, ..base }];
    for p in cases {
        let e = design_turbines(&p, P0, t_opb, 1048.0).unwrap_err();
        assert!(matches!(e, L1Error::PowerInfeasible(_)), "{e:?}");
    }
}
