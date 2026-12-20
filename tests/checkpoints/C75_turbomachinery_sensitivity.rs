//! C75 — Turbomachinery efficiency sensitivity (review 9 R9-4; supervisor
//! ruling 2026-12-04 item 1).
//! Pass: each of the four efficiencies is moved, one at a time, to the ends
//! of its same-class range in NASA SP-8107 (staged-combustion high-pressure
//! SSME stages only, not gas-generator or low-pressure units): pumps
//! 69.6–78.1 % (Table II: SSME HPOTP 78.1 % main / 69.6 % preburner-boost
//! stage, HPFTP 74.1 %), turbines 72.9–79.0 % (Table III: SSME HPOT 72.9 %,
//! HPFT 79.0 %). For each case the lowest closable fuel-rich design
//! temperature, preburner pressures and mixture ratios are reported in
//! data/reports/sensitivity_turbomachinery.json, which must be current; the
//! MA-002 adjustment (design fuel-rich temperature minus the SSME analog) is
//! compared with the spread and the comparison printed. If the adjustment is
//! not smaller than the spread, the design value must carry the flag
//! "⚠ 模型調整（超出類比不確定度）" (supervisor ruling 8 item 4.3).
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

/// One case of the sensitivity: its report fields, the checked design point
/// (if it closes) or the scan record (errors met, where the scan stopped).
struct CaseOut {
    line: String,
    point: Option<(L1Params, L1Solution)>,
    scan: Option<(f64, Vec<String>)>,
}

#[test]
fn c75_efficiency_sensitivity() {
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
    let t_opb = l("turbine_inlet_temperature_opb");
    let run = |p: &L1Params| -> CaseOut {
        let closes = |t: f64| design_turbines(p, P0, t_opb, t).is_ok();
        // Supervisor note on ruling 8: scan in 2 K steps from 900 K up to the
        // top of the fuel-rich preburner table (where the requested
        // temperature leaves the table: OutOfTable "FPB_T"), then bisect.
        let table_top = FPB_T[FPB_T.len() - 1].iter().cloned().fold(0.0, f64::max);
        let mut first = None;
        let mut top = Some(table_top);
        let mut seen: Vec<String> = Vec::new();
        for i in 0.. {
            let t = 900.0 + 2.0 * i as f64;
            if t > table_top {
                break;
            }
            match design_turbines(p, P0, t_opb, t) {
                Ok(_) => {
                    first = Some(t);
                    break;
                }
                Err(L1Error::OutOfTable("FPB_T", ..)) => {
                    top = Some(t);
                    break;
                }
                Err(e) => {
                    let kind = format!("{e:?}");
                    if !seen.contains(&kind) {
                        seen.push(kind);
                    }
                }
            }
        }
        let Some(f) = first else {
            let top = top.unwrap();
            return CaseOut {
                line: format!("\"min_closable_fpb_K\": null, \"note\": \"no design point anywhere in the fuel-rich preburner table (scanned in 2 K steps up to its top, {top:.0} K)\""),
                point: None,
                scan: Some((top, seen)),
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
        let line = format!(
            "\"min_closable_fpb_K\": {hi:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.2}, \"fpb_of\": {:.4}",
            s.p_opb / 1e5,
            s.p_fpb / 1e5,
            dsg.opb_mixture_ratio,
            dsg.fpb_mixture_ratio
        );
        CaseOut { line, point: Some((q, s)), scan: None }
    };
    // D-101: checks on each case's output.
    let mut worst: f64 = 0.0;
    let mut unsolved: Vec<(String, f64, Vec<String>)> = Vec::new();
    let mut points: Vec<(String, L1Params, L1Solution)> = Vec::new();
    let mut record = |name: &str, o: &CaseOut| {
        if let Some((q, s)) = &o.point {
            let errs = point_errors(q, s);
            assert!(errs.is_empty(), "{name}: {errs:?}");
            worst = worst.max(power_residual(q, s));
            points.push((name.to_string(), q.clone(), s.clone()));
        }
        if let Some((top, seen)) = &o.scan {
            assert!(!seen.iter().any(|k| k.contains("NotConverged")), "{name}: the scan met a solver failure {seen:?}");
            unsolved.push((name.to_string(), *top, seen.clone()));
        }
    };
    let nominal = run(&base);
    record("nominal (SP-8107 SSME values)", &nominal);
    let mut rows = vec![format!("  {{\"case\": \"nominal (SP-8107 SSME values)\", {}}}", nominal.line)];
    type Set = fn(&mut L1Params, f64);
    let knobs: [(&str, (f64, f64), Set); 4] = [
        ("eta_pump_ox", (0.696, 0.781), |p, v| p.eta_pump_ox = v),
        ("eta_pump_fuel", (0.696, 0.781), |p, v| p.eta_pump_fuel = v),
        ("eta_turbine_ox", (0.729, 0.790), |p, v| p.eta_turbine_ox = v),
        ("eta_turbine_fuel", (0.729, 0.790), |p, v| p.eta_turbine_fuel = v),
    ];
    let mut mins = Vec::new();
    for (name, (lo, hi), set) in knobs {
        for (lab, v) in [("low", lo), ("high", hi)] {
            let mut p = base.clone();
            set(&mut p, v);
            let out = run(&p);
            record(&format!("{name} {lab} = {v}"), &out);
            let line = out.line;
            if let Some(x) = line.split("\"min_closable_fpb_K\": ").nth(1).and_then(|t| t.split(',').next()).and_then(|t| t.parse::<f64>().ok()) {
                mins.push(x);
            }
            println!("C75: {name} {lab} = {v}: {line}");
            rows.push(format!("  {{\"case\": \"{name} {lab} = {v}\", {line}}}"));
        }
    }
    let spread = mins.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - mins.iter().cloned().fold(f64::INFINITY, f64::min);
    let adjust = l("turbine_inlet_temperature_fpb") - l("turbine_inlet_temperature_fpb_analog");
    println!("C75: MA-002 adjustment {adjust:.2} K vs spread of the lowest closable temperature over the same-class efficiency range {spread:.1} K (some cases do not close at all)");
    let text = format!(
        "{{\n \"note\": \"Review 9 R9-4: one-at-a-time efficiency sensitivity over the same-class (SSME high-pressure staged-combustion) ranges of NASA SP-8107 Tables II-III. min_closable_fpb_K = lowest fuel-rich design turbine inlet temperature that closes the design point (ox-rich 932 K). MA-002 adjustment {adjust:.2} K, spread {spread:.1} K over the closing cases ({}); cases with null have no design point anywhere in the fuel-rich preburner table.\",\n \"cases\": [\n{}\n ]\n}}\n",
        if adjust.abs() < spread { "within the analog uncertainty" } else { "the adjustment EXCEEDS the analog uncertainty, flagged per supervisor ruling 8 item 4.3" },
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
    let nulls: Vec<(String, String)> = rep["cases"].as_array().unwrap().iter().filter(|r| r["min_closable_fpb_K"].is_null()).map(|r| (r["case"].as_str().unwrap().to_string(), r["note"].as_str().unwrap().to_string())).collect();
    let ours: Vec<(String, String)> = unsolved.iter().map(|(n, top, _)| (n.clone(), format!("no design point anywhere in the fuel-rich preburner table (scanned in 2 K steps up to its top, {top:.0} K)"))).collect();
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
    assert!(adjust.abs() < spread || note.contains("超出類比不確定度"), "MA-002 adjustment {adjust:.2} K exceeds the analog uncertainty {spread:.1} K but the design value is not flagged");
}
