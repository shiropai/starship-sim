//! C133 (D-103): NASA TP-1207 eq. (10), the contoured-nozzle separation
//! criterion added to `core/src/nozzle_flow/separation.rs`, against
//! independent bell-nozzle data, and its range check on the Raptor 3
//! sea-level nozzle.
//!
//! Eq. (10) (E. L. Morrisette, T. J. Goldberg, NASA TP-1207, August 1978,
//! NTRS 19780022611, printed p. 9 = PDF p. 13, checked on the page image in
//! D-91): p_s/p_a = 1.082 − 0.363 M_s + 0.0386 M_s², "a second-order curve
//! fit to the data (other than ref. 33) between M_s = 2.4 and M_s = 4.5".
//!
//! Independent data: Ruf, McDaniels, Brown, NASA MSFC, AIAA JPC 2010, NTRS
//! 20100033270, Appendix A Tables A1b, A2b (truncated ideal contour, TIC) and
//! A3b, A4b (parabolic contour, PAR, free shock separation rows only): every
//! separation pressure ratio Psep (red bold cell), transcribed in
//! data/reference/nozzle_separation_bell/ruf2010_psep.yaml (method and
//! uncertainty in capture.md, cell locator tools/c133_digitize_bell_tables.py).
//! A 2007 MSFC cold-flow test, neither TP-1207 data nor by the authors of the
//! criteria in separation.rs.
//!
//! Pass conditions, written down before any Psep value was read (Duet notes,
//! 2026-12-20, and the PR description):
//! - M_s is the isentropic Mach number (γ = 1.4, dry air 【推導】) of
//!   Pw/Pc = Psep / NPR of the red row (NACA Report 1135 eq. (44)).
//! - The separation ratio of a station lies between p_lo = Psep·NPR_prev/NPR
//!   (the row above, lower NPR, where the station was separated) and Psep; a
//!   first row has no lower bound.
//! - A point agrees with eq. (10) if eq10(M_s) ∈ [p_lo (1 − TOL), Psep (1 + TOL)],
//!   TOL = 0.10, the same basis as D-52 and D-91 (NASA TM-77396 pp. 24, 31:
//!   p_i is known within 5 to 10 %).
//! - B1: for each nozzle and azimuth, at least 68 % of the points with M_s in
//!   [2.4, 4.5] agree.
//! - Counterexamples: the normal-shock pressure ratio (the inviscid limit
//!   TP-1207 draws), eq. (10) with its M_s coefficient off by +10 %, and
//!   eq. (10) with its M_s² coefficient off by +25 % must each fail B1 for at
//!   least one table. The range check: outside [2.4, 4.5] every eq. (10)
//!   function returns 「超出關聯式範圍」, where the bare polynomial would give
//!   a finite number.
//! - Report only: the median of Psep / eq10 − 1 per table, and Schmucker's
//!   eq. (11) against Psep (cross-check kept, as the dispatch asks).
//!
//! Results, reported as they came out (nothing relaxed):
//! - B1 passes for all four tables: TIC 0° 22 of 22, TIC 180° 23 of 23,
//!   PAR 0° 8 of 8, PAR 180° 6 of 7.
//! - Psep, the attached-side bound, lies a median +9.7 % (TIC 0°), +9.6 %
//!   (TIC 180°), +3.1 % (PAR 0°) and +3.7 % (PAR 180°) above eq. (10); the
//!   intervals [p_lo, Psep] are 4 % to 34 % wide, so B1 is a loose test of the
//!   level and the medians are the better measure of it.
//! - Schmucker's eq. (11) lies −2 % to +16 % (TIC) and +6 % to +27 % (PAR)
//!   above Psep, a median 9 % to 10 % above; it agrees by B1 with 11 of 22,
//!   12 of 23, 3 of 8 and 2 of 7 points (report only).
//! - Raptor 3 at sea level: γ_eff 1.131, exit Mach 3.79 (inside the fit);
//!   p_e/p_a 1.16 at 100 % and 0.46 at the minimum throttle against eq. (10)
//!   0.26, so no separation is predicted; the eq. (10) separation Mach is
//!   above 4.5 at 100 % (range error) and 4.08 at the minimum throttle,
//!   beyond the 3.79 exit.
//!
//! Raptor 3 (sea-level nozzle, data/vehicle.yaml raptor.raptor3.l1: area ratio
//! 34.34, the 2019 analog; 100 % Pc calibrated; throttle_min_fraction): γ_eff
//! is the ideal-gas γ that reproduces the NASA CEA cf_vac of
//! data/combustion/raptor_l1_tables.json at O/F 3.6 and the 100 % Pc at the
//! same area ratio 【推導】 (the tables give no γ). Its exit Mach number must
//! lie in [2.4, 4.5], where eq. (10) applies; with γ = 1.4 it does not and
//! the check returns the range error.

use starship_core::nozzle_flow::separation::{
    try_check_nozzle_tp1207, try_supersonic_mach, try_tp1207_contoured, try_tp1207_separation_mach,
    try_wall_pressure_ratio, TP1207_EQ10_A0, TP1207_EQ10_A1, TP1207_EQ10_A2, TP1207_MACH_MAX, TP1207_MACH_MIN,
};
use starship_core::gnc::InputError;

const DATA: &str = include_str!("../../data/reference/nozzle_separation_bell/ruf2010_psep.yaml");
const CAPTURE: &str = include_str!("../../data/reference/nozzle_separation_bell/capture.md");
const TOOL: &str = include_str!("../../tools/c133_digitize_bell_tables.py");
const VEHICLE: &str = include_str!("../../data/vehicle.yaml");
const TABLES: &str = include_str!("../../data/combustion/raptor_l1_tables.json");

const TOL: f64 = 0.10;
const FRACTION: f64 = 0.68;
const GAMMA_AIR: f64 = 1.4;
/// US Standard Atmosphere 1976 sea-level pressure, Pa (NOAA-S/T 76-1562 Table I).
const P_SL: f64 = 101_325.0;

struct Point {
    x: f64,
    npr: f64,
    npr_prev: Option<f64>,
    psep: f64,
}

struct Table {
    id: String,
    tool_cells: usize,
    points: Vec<Point>,
}

fn num(v: &serde_yaml::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_i64().map(|i| i as f64).expect("number"))
}

fn tables() -> Vec<Table> {
    let doc: serde_yaml::Value = serde_yaml::from_str(DATA).unwrap();
    doc["tables"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|t| Table {
            id: t["id"].as_str().unwrap().to_string(),
            tool_cells: t["tool_red_cells"].as_u64().unwrap() as usize,
            points: t["points"]
                .as_sequence()
                .unwrap()
                .iter()
                .map(|p| Point {
                    x: num(&p["x_over_rt"]),
                    npr: num(&p["pc_psia"]) / num(&p["pamb_psia"]),
                    npr_prev: p["prev_pc_pamb_psia"].as_sequence().map(|s| num(&s[0]) / num(&s[1])),
                    psep: num(&p["psep"]),
                })
                .collect(),
        })
        .collect()
}

/// Isentropic Mach number from p/p0 (NACA Report 1135 eq. (44) inverted),
/// written out here so that it does not reuse the code under test.
fn mach_from_pressure_ratio(pr: f64, g: f64) -> f64 {
    (2.0 / (g - 1.0) * (pr.powf(-(g - 1.0) / g) - 1.0)).sqrt()
}

fn eq10(m: f64) -> f64 {
    1.082 - 0.363 * m + 0.0386 * m * m
}

fn normal_shock(m: f64) -> f64 {
    1.0 / (1.0 + 2.0 * GAMMA_AIR / (GAMMA_AIR + 1.0) * (m * m - 1.0))
}

/// (points in range, points that agree, median of Psep / criterion − 1).
fn b1(t: &Table, crit: &dyn Fn(f64) -> f64) -> (usize, usize, f64) {
    let mut n = 0;
    let mut ok = 0;
    let mut dev = Vec::new();
    for p in &t.points {
        let m = mach_from_pressure_ratio(p.psep / p.npr, GAMMA_AIR);
        if !(2.4..=4.5).contains(&m) {
            continue;
        }
        let lo = p.npr_prev.map_or(p.psep, |q| p.psep * q / p.npr);
        let c = crit(m);
        if !c.is_finite() {
            continue; // outside the criterion's own range (Schmucker below M = 2.79)
        }
        n += 1;
        if lo * (1.0 - TOL) <= c && c <= p.psep * (1.0 + TOL) {
            ok += 1;
        }
        dev.push(p.psep / c - 1.0);
    }
    dev.sort_by(f64::total_cmp);
    let med = if dev.is_empty() { f64::NAN } else if dev.len() % 2 == 1 { dev[dev.len() / 2] } else { 0.5 * (dev[dev.len() / 2 - 1] + dev[dev.len() / 2]) };
    (n, ok, med)
}

fn passes(n: usize, ok: usize) -> bool {
    n > 0 && ok as f64 >= FRACTION * n as f64
}

#[test]
fn c133_bell_eq10_constants_are_the_printed_ones() {
    assert_eq!((TP1207_EQ10_A0, TP1207_EQ10_A1, TP1207_EQ10_A2), (1.082, 0.363, 0.0386));
    assert_eq!((TP1207_MACH_MIN, TP1207_MACH_MAX), (2.4, 4.5));
    for m in [2.4, 3.0, 3.5, 4.0, 4.5] {
        assert!((try_tp1207_contoured(m).unwrap() - eq10(m)).abs() < 1e-15, "M_s {m}");
    }
}

#[test]
fn c133_bell_range_check() {
    for m in [2.3999, 4.5001, 1.0, 5.0, 6.0] {
        assert_eq!(
            try_tp1207_contoured(m),
            Err(InputError::OutOfDomain("mach_s 超出關聯式範圍（TP-1207 式 (10)：2.4 ≤ Ms ≤ 4.5）")),
            "M_s {m}"
        );
        // Without the range check the polynomial would give a finite number.
        assert!(eq10(m).is_finite() && eq10(m) > 0.0);
    }
    assert_eq!(try_tp1207_contoured(f64::NAN), Err(InputError::NotFinite("mach_s")));
    // Separation-Mach root: a low p_c/p_a separates below M_s = 2.4, a high
    // one is still attached at 4.5; both are outside the fit and return errors.
    assert!(try_tp1207_separation_mach(5.0, 1.4).is_err());
    assert!(try_tp1207_separation_mach(5000.0, 1.4).is_err());
    let m = try_tp1207_separation_mach(40.0, 1.4).unwrap();
    let lhs = 40.0 * try_wall_pressure_ratio(m, 1.4).unwrap();
    assert!((lhs / eq10(m) - 1.0).abs() < 1e-12, "root {m}: {lhs} vs {}", eq10(m));
}

#[test]
fn c133_bell_transcription_and_tool() {
    let t = tables();
    let ids: Vec<&str> = t.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["tic_0", "tic_180", "par_0", "par_180"]);
    let counts: Vec<usize> = t.iter().map(|x| x.points.len()).collect();
    assert_eq!(counts, [28, 27, 8, 7]);
    // TIC: every red cell the tool finds is transcribed; PAR: only the free
    // shock separation rows (Ruf et al. p. 19), out of all red cells.
    assert_eq!(t[0].tool_cells, 28);
    assert_eq!(t[1].tool_cells, 27);
    assert!(t[2].tool_cells > 8 && t[3].tool_cells > 7);
    for tab in &t {
        for w in tab.points.windows(2) {
            assert!(w[1].x > w[0].x && w[1].npr > w[0].npr, "{}: stations and NPR rise down the table", tab.id);
            assert_eq!(w[1].npr_prev.map(|q| (q / w[0].npr - 1.0).abs() < 1e-12), Some(true), "{}: previous row", tab.id);
        }
        for p in &tab.points {
            assert!(p.psep > 0.2 && p.psep < 0.5, "{}: Psep {}", tab.id, p.psep);
        }
    }
    assert!(TOOL.contains("cc1dfe5252b68b05632d4c4452cce918c86fbbc17aca4aac84b5571a11764f8c"));
    assert!(DATA.contains("cc1dfe5252b68b05632d4c4452cce918c86fbbc17aca4aac84b5571a11764f8c"));
    assert!(CAPTURE.contains("2.981E-02") && CAPTURE.contains("2.944E-02"), "spot checks against the Pw/Pc tables are recorded");
}

#[test]
fn c133_bell_eq10_against_ruf2010() {
    let t = tables();
    let expect = [("tic_0", 22, 22), ("tic_180", 23, 23), ("par_0", 8, 8), ("par_180", 7, 6)];
    for (tab, (id, n_want, ok_want)) in t.iter().zip(expect) {
        assert_eq!(tab.id, id);
        // The implementation under test, not the local copy of eq. (10).
        let (n, ok, med) = b1(tab, &|m: f64| try_tp1207_contoured(m).unwrap());
        let (_, ok_s, med_s) = b1(tab, &|m: f64| if m >= 2.79 { (1.88 * m - 1.0).powf(-0.64) } else { f64::NAN });
        println!("C133 bell {id}: eq. (10) {ok}/{n} agree, median Psep/eq10 - 1 = {med:+.4}; Schmucker (M_s >= 2.79) {ok_s} agree, median Psep/Schmucker - 1 = {med_s:+.4}");
        assert_eq!((n, ok), (n_want, ok_want), "{id}: result changed");
        assert!(passes(n, ok), "{id}: B1 fails ({ok}/{n})");
    }
}

#[test]
fn c133_bell_counterexamples_fail() {
    let t = tables();
    let fails = |crit: &dyn Fn(f64) -> f64| t.iter().any(|tab| {
        let (n, ok, _) = b1(tab, crit);
        !passes(n, ok)
    });
    assert!(fails(&normal_shock), "normal shock passed");
    assert!(fails(&|m: f64| 1.082 - 1.1 * 0.363 * m + 0.0386 * m * m), "M_s coefficient +10 % passed");
    assert!(fails(&|m: f64| 1.082 - 0.363 * m + 1.25 * 0.0386 * m * m), "M_s^2 coefficient +25 % passed");
    for tab in &t {
        let (n, ok, _) = b1(tab, &normal_shock);
        println!("C133 bell {}: normal shock {ok}/{n}", tab.id);
    }
}

fn yaml_value(path: &[&str]) -> f64 {
    let doc: serde_yaml::Value = serde_yaml::from_str(VEHICLE).unwrap();
    let mut v = &doc;
    for k in path {
        v = &v[*k];
    }
    num(&v["value"])
}

/// Ideal CF_vac of a calorically perfect gas at area ratio eps (Sutton &
/// Biblarz, Rocket Propulsion Elements, eqs. 3-30 and 3-25 summed).
fn cf_vac_ideal(g: f64, eps: f64) -> f64 {
    let m = try_supersonic_mach(eps, g).unwrap();
    let pr = try_wall_pressure_ratio(m, g).unwrap();
    let big_gamma = g.sqrt() * (2.0 / (g + 1.0)).powf((g + 1.0) / (2.0 * (g - 1.0)));
    big_gamma * (2.0 * g / (g - 1.0) * (1.0 - pr.powf((g - 1.0) / g))).sqrt() + pr * eps
}

fn cea_cf_vac(of: f64, pc_bar: f64) -> f64 {
    let doc: serde_json::Value = serde_json::from_str(TABLES).unwrap();
    let rows: Vec<&serde_json::Value> = doc["main"].as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap().iter()).collect();
    let at = |p: f64| rows.iter().find(|r| r["of"].as_f64() == Some(of) && r["pc_bar"].as_f64() == Some(p)).map(|r| r["cf_vac"].as_f64().unwrap());
    // Linear between the bracketing 25 bar grid points (cf_vac changes by
    // about 0.1 % per 25 bar there).
    let lo = (pc_bar / 25.0).floor() * 25.0;
    let (a, b) = (at(lo).unwrap(), at(lo + 25.0).unwrap());
    a + (b - a) * (pc_bar - lo) / 25.0
}

#[test]
fn c133_bell_raptor3_exit_mach_inside_eq10_range() {
    let eps = yaml_value(&["raptor", "raptor3", "l1", "nozzle_area_ratio"]);
    let pc = yaml_value(&["raptor", "raptor3", "l1", "chamber_pressure_100"]);
    let thr = yaml_value(&["raptor", "raptor3", "throttle_min_fraction"]);
    let of = yaml_value(&["raptor", "family", "mixture_ratio"]);
    assert_eq!(eps, 34.34);
    let cf = cea_cf_vac(of, pc / 1e5);
    // γ_eff: the ideal γ whose CF_vac at eps equals CEA's 【推導】 (CF_vac
    // falls with γ).
    let (mut lo, mut hi) = (1.05, 1.4);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if cf_vac_ideal(mid, eps) > cf { lo = mid } else { hi = mid }
    }
    let g_eff = 0.5 * (lo + hi);
    let m_exit = try_supersonic_mach(eps, g_eff).unwrap();
    println!("C133 bell Raptor 3: CEA cf_vac {cf:.4} at O/F {of}, Pc {:.1} bar -> gamma_eff {g_eff:.4}, exit Mach {m_exit:.3}", pc / 1e5);
    assert!((TP1207_MACH_MIN..=TP1207_MACH_MAX).contains(&m_exit), "exit Mach {m_exit} outside eq. (10)");
    for (label, frac) in [("100 %", 1.0), ("minimum throttle", thr)] {
        let x = frac * pc / P_SL;
        let c = try_check_nozzle_tp1207(x, eps, g_eff).unwrap();
        let ms = try_tp1207_separation_mach(x, g_eff);
        println!("C133 bell Raptor 3 sea level, {label}: pc/pa {x:.1}, pe/pa {:.3} vs eq. (10) {:.3}, separated {}; separation M_s {ms:?}", c.exit_over_ambient, c.criterion, c.separated);
        assert!(!c.separated, "{label}: eq. (10) predicts separation at sea level");
    }
    // Range check on the same nozzle: with γ = 1.4 the exit Mach number is
    // about 5.4, outside the fit, and the check refuses.
    assert!(try_supersonic_mach(eps, 1.4).unwrap() > TP1207_MACH_MAX);
    assert_eq!(
        try_check_nozzle_tp1207(pc / P_SL, eps, 1.4),
        Err(InputError::OutOfDomain("mach_s 超出關聯式範圍（TP-1207 式 (10)：2.4 ≤ Ms ≤ 4.5）"))
    );
}
