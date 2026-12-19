//! C133 part 0 (D-52): flow-separation criteria of over-expanded nozzles,
//! `core/src/nozzle_flow/separation.rs`, against published hot-fire data.
//! Pass: hot-fire separation points lie within TOL of the Schmucker criterion,
//! no-side-load rows bound it, the Summerfield guideline holds on its rows, the
//! isentropic relations match NACA 1135 Table II, and the Schilling and
//! out-of-range Summerfield counterexamples fail the same check.
//!
//! Data: data/reference/nozzle_separation/tm_x_64890_hotfire.yaml, transcribed
//! from Schmucker, NASA TM X-64890 (1974, NTRS 19750003989), Tables A-1, A-3,
//! A-4, A-5, A-6 (printed p. 46–50), γ from Table I (p. 14).
//!
//! Tolerance (fixed before any comparison was run): Schmucker, NASA TM-77396
//! (1984, NTRS 19840011402) p. 24, "in all flow separation tests on rocket
//! nozzles, the minimum wall pressure pi can only be determined within an
//! accuracy of 5 to 10%" (again p. 31). A measured point therefore has to lie
//! within TOL = 0.10 of the criterion, widened by the table's own ±Δp_i/p_i
//! where the table gives one (a blank cell adds nothing).
//!
//! What the comparison can and cannot show: eq. (11) of TM-77396 (p. 38) was
//! fitted by the same author to averaged data of chemical engines (Fig. 25),
//! and the TM X-64890 rows overlap that data set. The test shows that the
//! module reproduces the published correlation within the scatter the source
//! states; it is not an independent validation of the correlation.
//!
//! Roles (TM X-64890 p. 13):
//! - `point`: measured first pressure-rise points → two-sided check.
//! - `upper_limit`: "no side loads" rows; the nozzle flowed full at p_i, so the
//!   criterion may not lie more than TOL above p_i/p_a (one-sided).
//! - `summerfield`: low-pressure rows (15 ≤ p_c/p_a ≤ 20) for eq. (7). TM-77396
//!   p. 37 calls 0.4 "a guideline value" that decreases at higher pressure; the
//!   check is one-sided (data may not exceed 0.4 by more than TOL), and the
//!   deviations are printed. Disclosed: the deviations of these rows below 0.4
//!   (−1.5 % to −12.5 %) were computed while transcribing, before this
//!   one-sided form was chosen; a two-sided 10 % check would fail one row.
//!
//! Counterexample: Schilling's eq. (9) of TM-77396 (p. 37),
//! p_i/p_a = 0.583 (p_c/p_a)^−0.195, which the source says gives "far too
//! small separation pressures", must fail the same check on the same rows.

use starship_core::gnc::InputError;
use starship_core::nozzle_flow::separation::{
    try_area_ratio, try_check_exit, try_check_nozzle, try_schmucker, try_separation_mach, try_summerfield,
    try_supersonic_mach, try_wall_pressure_ratio, SCHMUCKER_MACH_MAX, SCHMUCKER_MACH_MIN,
};

const DATA: &str = include_str!("../../data/reference/nozzle_separation/tm_x_64890_hotfire.yaml");

/// TM-77396 p. 24 and p. 31: p_i known within 5 to 10 %.
const TOL: f64 = 0.10;

#[derive(Clone, Debug)]
struct Row {
    engine: String,
    role: String,
    gamma: f64,
    p_i: f64,
    dp_i: f64,
    ratio: f64,
    mach_i: f64,
    p_c: f64,
    p_a: f64,
}

impl Row {
    fn tol(&self) -> f64 {
        TOL + self.dp_i / self.p_i
    }
    fn pc_over_pa(&self) -> f64 {
        self.p_c / self.p_a
    }
}

fn rows() -> Vec<Row> {
    let doc: serde_yaml::Value = serde_yaml::from_str(DATA).expect("yaml");
    let mut out = Vec::new();
    for e in doc["engines"].as_sequence().expect("engines") {
        let name = e["name"].as_str().unwrap().to_string();
        let role = e["role"].as_str().unwrap().to_string();
        let gamma = e["gamma"].as_f64().unwrap();
        for r in e["rows"].as_sequence().unwrap() {
            let r = r.as_sequence().unwrap();
            assert_eq!(r.len(), 6, "{name}: row {r:?}");
            let f = |i: usize| r[i].as_f64().unwrap_or_else(|| r[i].as_i64().map(|v| v as f64).expect("number"));
            let dp_i = if r[1].is_null() { 0.0 } else { f(1) };
            out.push(Row { engine: name.clone(), role: role.clone(), gamma, p_i: f(0), dp_i, ratio: f(2), mach_i: f(3), p_c: f(4), p_a: f(5) });
        }
    }
    out
}

fn by_role(role: &str) -> Vec<Row> {
    rows().into_iter().filter(|r| r.role == role).collect()
}

// ---- independent closed forms (written here, not taken from the module) ----

fn p_over_pt(m: f64, g: f64) -> f64 {
    (1.0 + 0.5 * (g - 1.0) * m * m).powf(-g / (g - 1.0))
}

fn schmucker_eq11(m: f64) -> f64 {
    (1.88 * m - 1.0).powf(-0.64)
}

fn schilling_eq9(pc_over_pa: f64) -> f64 {
    0.583 * pc_over_pa.powf(-0.195)
}

/// Root of (p_c/p_a)·p(M)/p_t = scale·eq11(M) on [lo, hi] by bisection.
fn root(pc_over_pa: f64, g: f64, scale: f64, lo: f64, hi: f64) -> Option<f64> {
    let f = |m: f64| pc_over_pa * p_over_pt(m, g) - scale * schmucker_eq11(m);
    let (mut a, mut b) = (lo, hi);
    if f(a) <= 0.0 || f(b) >= 0.0 {
        return None;
    }
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if f(m) > 0.0 { a = m } else { b = m }
    }
    Some(0.5 * (a + b))
}

// ---- tests ----

#[test]
fn c133_transcription_counts_and_consistency() {
    let all = rows();
    let count = |role: &str, eng: &str| all.iter().filter(|r| r.role == role && r.engine.starts_with(eng)).count();
    // Row counts of the tables as printed (TM X-64890 p. 46–50).
    assert_eq!(count("point", "Atlas"), 4);
    assert_eq!(count("point", "J-2 "), 10);
    assert_eq!(count("upper_limit", "J-2 "), 1);
    assert_eq!(count("upper_limit", "J-2S"), 1);
    assert_eq!(count("summerfield", "Forster"), 6);
    assert_eq!(count("summerfield", "Sunnley"), 2);
    // If the printed p_i/p_a came from the unrounded pressures, the rounded
    // columns (p_i and p_a to 0.1 N/cm²) would bound it within
    // ±(0.05/p_i + 0.05/p_a) in relative terms; a transcription slip of one
    // digit breaks this. Three printed rows do not meet it in the source
    // itself (checked against the page images): J-2 p_c 200 and 201
    // (3.8/9.8 = 0.388 printed .379 and .380) and Gamma p_c 147
    // (3.9/9.7 = 0.402 printed .392). They are kept as printed, listed here,
    // and held to 3 %; the comparisons use the printed p_i/p_a column.
    let known = [("J-2 ", 200.0), ("J-2 ", 201.0), ("Sunnley", 147.0)];
    for r in &all {
        let rel = (r.p_i / r.p_a) / r.ratio - 1.0;
        let bound = 0.05 / r.p_i + 0.05 / r.p_a;
        if known.iter().any(|(e, pc)| r.engine.starts_with(e) && r.p_c == *pc) {
            println!("C133 source inconsistency kept as printed: {} p_c {}: p_i/p_a {:.3} vs printed {} ({rel:+.4})", r.engine, r.p_c, r.p_i / r.p_a, r.ratio);
            assert!(rel.abs() > bound && rel.abs() <= 0.03, "{} p_c {}: {rel:+.4}", r.engine, r.p_c);
            continue;
        }
        assert!(rel.abs() <= bound, "{} p_i {} p_a {}: printed ratio {} differs by {rel:+.4} > {bound:.4}", r.engine, r.p_i, r.p_a, r.ratio);
    }
    // Summerfield rows are the ones with 15 ≤ p_c/p_a ≤ 20.
    for r in by_role("summerfield") {
        assert!((15.0..=20.0).contains(&r.pc_over_pa()), "{} p_c/p_a {}", r.engine, r.pc_over_pa());
    }
}

#[test]
fn c133_isentropic_relations_match_naca_1135_table_ii() {
    // NACA Report 1135 (1953, NTRS 19930091059) Table II, γ = 7/5:
    // p. 634 row M = 2.00: p/p_t = .1278, A/A* = 1.688;
    // p. 635 row M = 3.00: p/p_t = .2722e-1, A/A* = 4.235.
    // Tolerance: half a unit of the last printed digit.
    let g = 1.4;
    for (m, p, a, dp, da) in [(2.0, 0.1278, 1.688, 0.5e-4, 0.5e-3), (3.0, 0.02722, 4.235, 0.5e-5, 0.5e-3)] {
        let pm = try_wall_pressure_ratio(m, g).unwrap();
        let am = try_area_ratio(m, g).unwrap();
        assert!((pm - p).abs() <= dp + 1e-12, "M {m}: p/p_t {pm} vs {p}");
        assert!((am - a).abs() <= da + 1e-12, "M {m}: A/A* {am} vs {a}");
        // Inverse: the supersonic Mach for that area ratio.
        let back = try_supersonic_mach(am, g).unwrap();
        assert!((back - m).abs() <= 1e-9, "M {m}: inverse gave {back}");
    }
}

#[test]
fn c133_schmucker_matches_hot_fire_separation_points() {
    let pts = by_role("point");
    assert_eq!(pts.len(), 14);
    for r in &pts {
        let c = try_schmucker(r.mach_i).unwrap();
        assert!((c / schmucker_eq11(r.mach_i) - 1.0).abs() <= 1e-14, "module vs eq. (11) at {}", r.mach_i);
        let dev = r.ratio / c - 1.0;
        println!("C133 {:<55} Mi {:.2}: data {:.3} eq.(11) {:.4} dev {:+.3} tol {:.3}", r.engine, r.mach_i, r.ratio, c, dev, r.tol());
        assert!(dev.abs() <= r.tol(), "{} Mi {}: {:+.3} outside ±{:.3}", r.engine, r.mach_i, dev, r.tol());
    }
}

#[test]
fn c133_no_side_load_rows_bound_the_criterion() {
    let lim = by_role("upper_limit");
    assert_eq!(lim.len(), 2);
    for r in &lim {
        let c = try_schmucker(r.mach_i).unwrap();
        println!("C133 {:<55} Mi {:.2}: full flow at {:.3}, eq.(11) {:.4}", r.engine, r.mach_i, r.ratio, c);
        assert!(c <= r.ratio * (1.0 + r.tol()), "{}: criterion {c:.4} above the full-flow wall pressure {:.3}", r.engine, r.ratio);
    }
}

#[test]
fn c133_predicted_separation_mach_brackets_measured_mi() {
    // The module solves (p_c/p_a)·p(M)/p_c = eq. (11) for M. The measured M_i
    // must lie between the roots for eq. (11) scaled by (1 ± tol), i.e. the
    // pressure tolerance carried over to Mach number.
    for r in by_role("point") {
        let x = r.pc_over_pa();
        let m = try_separation_mach(x, r.gamma).unwrap();
        let m_ref = root(x, r.gamma, 1.0, SCHMUCKER_MACH_MIN, SCHMUCKER_MACH_MAX).unwrap();
        assert!((m - m_ref).abs() <= 1e-9, "{}: module {m} vs independent root {m_ref}", r.engine);
        // Wider bracket for the scaled roots: they may sit just outside [2.79, 5].
        let lo = root(x, r.gamma, 1.0 + r.tol(), 1.5, 8.0).unwrap();
        let hi = root(x, r.gamma, 1.0 - r.tol(), 1.5, 8.0).unwrap();
        println!("C133 {:<55} pc/pa {:.1}: predicted Mi {:.3} [{:.3}, {:.3}], measured {:.2}", r.engine, x, m, lo, hi, r.mach_i);
        assert!(lo <= r.mach_i && r.mach_i <= hi, "{}: measured Mi {} outside [{lo:.3}, {hi:.3}]", r.engine, r.mach_i);
    }
}

#[test]
fn c133_summerfield_guideline_on_low_pressure_rows() {
    let rows = by_role("summerfield");
    assert_eq!(rows.len(), 8);
    for r in &rows {
        let s = try_summerfield(r.pc_over_pa()).unwrap();
        assert_eq!(s, 0.4);
        let dev = r.ratio / s - 1.0;
        println!("C133 {:<55} pc/pa {:.1}: data {:.3} vs 0.4, dev {:+.3}", r.engine, r.pc_over_pa(), r.ratio, dev);
        assert!(dev <= r.tol(), "{}: {:.3} above 0.4 by more than {:.2}", r.engine, r.ratio, r.tol());
    }
}

#[test]
fn c133_counterexample_schilling_fails_the_same_check() {
    // TM-77396 p. 37: eq. (9) "provides far too small separation pressures".
    let pts = by_role("point");
    let fails: Vec<_> = pts.iter().filter(|r| (r.ratio / schilling_eq9(r.pc_over_pa()) - 1.0).abs() > r.tol()).collect();
    for r in &fails {
        println!("C133 Schilling eq.(9) fails {} pc/pa {:.1}: data {:.3} vs {:.4}", r.engine, r.pc_over_pa(), r.ratio, schilling_eq9(r.pc_over_pa()));
    }
    assert!(!fails.is_empty(), "Schilling eq. (9) passed every row: the check cannot tell a rejected criterion apart");
}

#[test]
fn c133_counterexample_summerfield_outside_its_range_fails() {
    // TM-77396 p. 37: 0.4 is a low-pressure guideline (15 ≤ p_c/p_a ≤ 20) and
    // "at higher pressure conditions, this value decreases". Applied to the
    // large-engine points (p_c/p_a 20 to 43) it must fail the point check.
    // (The module itself refuses this: try_summerfield returns an error there.)
    let pts = by_role("point");
    assert!(pts.iter().any(|r| (r.ratio / 0.4 - 1.0).abs() > r.tol()));
    assert!(pts.iter().any(|r| try_summerfield(r.pc_over_pa()).is_err()));
}

#[test]
fn c133_resolution_of_the_point_check_is_reported() {
    // Disclosed: a first counterexample changed 1.88 to 2.0 in eq. (11) and it
    // passed the point check (about −4 % on these Mach numbers, inside the
    // 5–10 % accuracy of the data). This test reports how large a uniform
    // error of the criterion the check detects (about +7 % / −6 % on these
    // rows) and asserts only that some error within 10 % is detected, so the
    // check is not empty.
    let pts = by_role("point");
    let fails = |s: f64| pts.iter().any(|r| (r.ratio / (s * schmucker_eq11(r.mach_i)) - 1.0).abs() > r.tol());
    let mut up = 1.0;
    while !fails(up) { up += 0.001; }
    let mut down = 1.0;
    while !fails(down) { down -= 0.001; }
    println!("C133 point check detects a criterion scaled by ≥ {up:.3} or ≤ {down:.3}");
    assert!(up > 1.0 && down < 1.0);
    assert!(up - 1.0 <= 0.10 + 1e-9 || 1.0 - down <= 0.10 + 1e-9, "check detects nothing within 10 %");
}

#[test]
fn c133_exit_checks() {
    // Exit at M_e with p_e/p_a below / above the criterion.
    let m = 3.5;
    let c = schmucker_eq11(m);
    let sep = try_check_exit(0.9 * c, 1.0, m).unwrap();
    assert!(sep.separated && (sep.criterion - c).abs() <= 1e-15);
    let full = try_check_exit(1.1 * c, 1.0, m).unwrap();
    assert!(!full.separated);
    // Nozzle form agrees with the exit form built from the closed forms.
    let (x, eps, g) = (40.0, 27.5, 1.26);
    let n = try_check_nozzle(x, eps, g).unwrap();
    let me = try_supersonic_mach(eps, g).unwrap();
    assert!((n.exit_mach - me).abs() <= 1e-12);
    assert!((n.exit_over_ambient - x * p_over_pt(me, g)).abs() <= 1e-12);
    assert_eq!(n.separated, n.exit_over_ambient < schmucker_eq11(me));
}

#[test]
fn c133_out_of_range_and_illegal_inputs_return_errors() {
    let oor = |e: InputError| matches!(e, InputError::OutOfDomain(s) if s.contains("超出關聯式範圍"));
    // Summerfield only for 15 ≤ pc/pa ≤ 20.
    assert!(oor(try_summerfield(14.99).unwrap_err()));
    assert!(oor(try_summerfield(20.01).unwrap_err()));
    assert!(try_summerfield(15.0).is_ok() && try_summerfield(20.0).is_ok());
    // Schmucker only for 2.79 ≤ Mi ≤ 5 (no extrapolation).
    assert!(oor(try_schmucker(2.78).unwrap_err()));
    assert!(oor(try_schmucker(5.01).unwrap_err()));
    assert!(try_schmucker(2.79).is_ok() && try_schmucker(5.0).is_ok());
    // Separation predicted outside [2.79, 5]: low pc/pa separates early,
    // very high pc/pa does not separate before Mi = 5.
    assert!(oor(try_separation_mach(5.0, 1.24).unwrap_err()));
    assert!(oor(try_separation_mach(1.0e5, 1.24).unwrap_err()));
    // Exit Mach outside the range.
    assert!(oor(try_check_exit(1.0, 10.0, 2.0).unwrap_err()));
    assert!(oor(try_check_nozzle(40.0, 2.0, 1.24).unwrap_err()));
    // Illegal inputs.
    assert_eq!(try_summerfield(f64::NAN), Err(InputError::NotFinite("pc_over_pa")));
    assert_eq!(try_summerfield(-1.0), Err(InputError::OutOfDomain("pc_over_pa")));
    assert_eq!(try_schmucker(f64::INFINITY), Err(InputError::NotFinite("mach_i")));
    assert_eq!(try_wall_pressure_ratio(-0.1, 1.4), Err(InputError::OutOfDomain("mach")));
    assert_eq!(try_wall_pressure_ratio(2.0, 1.0), Err(InputError::OutOfDomain("gamma")));
    assert_eq!(try_wall_pressure_ratio(2.0, 1.7), Err(InputError::OutOfDomain("gamma")));
    assert_eq!(try_wall_pressure_ratio(2.0, f64::NAN), Err(InputError::NotFinite("gamma")));
    assert_eq!(try_area_ratio(0.0, 1.4), Err(InputError::OutOfDomain("mach")));
    assert_eq!(try_supersonic_mach(0.9, 1.4), Err(InputError::OutOfDomain("area_ratio")));
    assert_eq!(try_supersonic_mach(1.0, 1.4), Ok(1.0));
    assert_eq!(try_check_exit(0.0, 1.0, 3.0), Err(InputError::OutOfDomain("p_exit")));
    assert_eq!(try_check_exit(1.0, f64::NAN, 3.0), Err(InputError::NotFinite("p_ambient")));
    assert_eq!(try_separation_mach(40.0, 0.9), Err(InputError::OutOfDomain("gamma")));
}
