//! C76 part 9 — Sutton–Graves at an axisymmetric stagnation point against
//! three measured sets in air (supervisor ruling 47; selection, gates and what
//! follows from either result: docs/findings/C76_axisymmetric_stagnation_method.md).
//!
//! B DID NOT PASS (first run; sets committed in 2bdd1a7, values in ab6c6d2, gates
//! in 34377fa): G = 1.436 for NACA TN 4354, 0.660 and 0.649 for TN D-4255, 0.929
//! for TN D-777; A passes (0.959, 0.953) because the two misses are opposite.
//! The sets, gates and values are unchanged and the failure is locked in below.
//! So the ±25 % of decision 0009 is not supported and is replaced by an ERROR
//! RANGE, not a validation (ruling 47 section 3).
//!
//! Pass (r = formula over measurement, G = geometric mean of a set):
//!  A: the geometric mean of the three G, equal weight, is 1 within 14 %
//!     (0.86 to 1/0.86): root of the squares of the ±10 % of TN D-4255 (p. 5)
//!     and the largest error of the fit in air, 9.8 % (TR R-376 table II);
//!  B: every G is within 0.75 to 1.25 (decision 0009).
//!  Both at both assumed wall temperatures of TN D-4255 (300 and 600 K).
//!  Counterexamples: K divided and multiplied by √2 do not pass.
//! Whether A and B pass is recorded, not chosen: neither the sets nor the gates
//! may change after the result.
//!
//! Not blind: the authors' own comparisons with theory had been read before the
//! gates were written, and one point of TN D-4255 had been estimated by hand
//! after they were committed (capture.md part 9).

#[path = "../support/error_range.rs"]
mod error_range;
use serde_json::{json, Value};
use starship_core::thermo::attachment_line::{AirProperties, AirRow, EquilibriumAir};
use starship_core::thermo::nose_stagnation::try_stagnation_flux;

const REPORT: &str = "data/reports/c76_axisymmetric_stagnation.json";
const COMBINED_LOW: f64 = 0.86;
const SET_BAND: f64 = 0.25;
const ENTHALPY_RANGE: (f64, f64) = (2.3e6, 0.5 * 7500.0 * 7500.0);
const HIGHEST_PRESSURE: f64 = 100.0 * ATM;
const JUDGED_TUBE_IN: f64 = 3.0;
const ASSUMED_WALLS: [f64; 2] = [300.0, 600.0];
const ATM: f64 = 101_325.0;
const INCH: f64 = 0.0254;
const FOOT: f64 = 0.3048;
const RANKINE: f64 = 1.0 / 1.8;
const BTU_FT2_S: f64 = 11_356.526_7; // W/m²

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn csv(p: &str) -> Vec<Vec<f64>> {
    let text = std::fs::read_to_string(root(p)).unwrap();
    text.lines().filter(|l| !l.starts_with('#')).skip(1).map(|l| l.split(',').map(|x| x.parse().unwrap()).collect()).collect()
}

fn air_table() -> EquilibriumAir {
    let row = |v: &Vec<f64>| AirRow { temperature: v[0], log10_pressure: v[1], enthalpy: v[2], log10_density_over_pressure: v[3], log10_viscosity: v[4] };
    EquilibriumAir::try_new(&csv("data/reference/c76/equilibrium_air.csv").iter().map(row).collect::<Vec<_>>()).unwrap()
}

fn round(x: f64, digits: i32) -> f64 {
    let s = 10f64.powi(digits);
    (x * s).round() / s
}

struct Point {
    h_s: f64,
    /// Formula over measurement.
    ratio: f64,
    judged: bool,
}

struct Set {
    name: &'static str,
    points: Vec<Point>,
}

fn in_range(h_s: f64, p_s: f64) -> bool {
    h_s >= ENTHALPY_RANGE.0 && h_s < ENTHALPY_RANGE.1 && p_s <= HIGHEST_PRESSURE
}

/// Heat flux of a sphere [W/m²] with the constant multiplied by `scale`.
fn sphere(scale: f64, p_s: f64, radius: f64, h_s: f64, h_w: f64) -> f64 {
    scale * try_stagnation_flux(p_s, (1.0 / radius, 1.0 / radius), h_s, h_w).unwrap()
}

/// Stagnation enthalpy and pressure behind a normal shock in equilibrium air.
/// From the density ratio ε: p₂ = p + ρV²(1 − ε), h₂ = h + ½V²(1 − ε²); the
/// slow flow behind the shock is brought to rest at constant density.
fn normal_shock(air: &EquilibriumAir, t: f64, p: f64, v: f64) -> (f64, f64) {
    let (rho, h) = (air.density(t, p).unwrap(), air.enthalpy(t, p).unwrap());
    let behind = |e: f64| (p + rho * v * v * (1.0 - e), h + 0.5 * v * v * (1.0 - e * e));
    let mut e = 0.1;
    for _ in 0..100 {
        let (p2, h2) = behind(e);
        e = rho / air.density(air.temperature(h2, p2).unwrap(), p2).unwrap();
    }
    (h + 0.5 * v * v, p + rho * v * v * (1.0 - 0.5 * e))
}

fn tn4354(air: &EquilibriumAir, scale: f64) -> Set {
    let of = |r: &Vec<f64>| {
        let p = r[1] * ATM;
        let (h_s, h_w) = (air.enthalpy(r[2] * RANKINE, p).unwrap(), air.enthalpy(r[0] * RANKINE, p).unwrap());
        Point { h_s, ratio: sphere(scale, p, 0.5 * INCH, h_s, h_w) / (r[3] * BTU_FT2_S), judged: in_range(h_s, p) }
    };
    Set { name: "NACA TN 4354", points: csv("data/reference/c76/tn4354_table1a.csv").iter().map(of).collect() }
}

fn tn_d4255(air: &EquilibriumAir, scale: f64, wall: f64) -> Set {
    let of = |r: &Vec<f64>| {
        let h_s = r[1] * 1e6;
        // Already q√(R/p): 1 m and 1 atm. The wall's enthalpy hardly depends on p.
        let q = sphere(scale, ATM, 1.0, h_s, air.enthalpy(wall, ATM).unwrap());
        Point { h_s, ratio: q / (r[2] * 1e6), judged: r[0] == JUDGED_TUBE_IN && in_range(h_s, ATM) }
    };
    Set { name: "NASA TN D-4255", points: csv("data/reference/c76/tn_d4255_fig4.csv").iter().map(of).collect() }
}

fn tn_d777(air: &EquilibriumAir, scale: f64) -> Set {
    let of = |r: &Vec<f64>| {
        let (h_s, p) = normal_shock(air, 540.0 * RANKINE, 0.1 * ATM, r[0] * FOOT);
        let q = sphere(scale, p, 0.110 * INCH, h_s, air.enthalpy(900.0 * RANKINE, p).unwrap());
        Point { h_s, ratio: q / (r[1] * BTU_FT2_S), judged: in_range(h_s, p) }
    };
    Set { name: "NASA TN D-777", points: csv("data/reference/c76/tn_d777_fig5.csv").iter().map(of).collect() }
}

fn sets(air: &EquilibriumAir, scale: f64, wall: f64) -> [Set; 3] {
    [tn4354(air, scale), tn_d4255(air, scale, wall), tn_d777(air, scale)]
}

fn geometric_mean(x: &[f64]) -> f64 {
    (x.iter().map(|v| v.ln()).sum::<f64>() / x.len() as f64).exp()
}

fn judged(s: &Set) -> Vec<f64> {
    s.points.iter().filter(|p| p.judged).map(|p| p.ratio).collect()
}

struct Verdict {
    means: Vec<f64>,
    combined: f64,
    a: bool,
    b: bool,
}

fn verdict(sets: &[Set]) -> Verdict {
    let means: Vec<f64> = sets.iter().map(|s| geometric_mean(&judged(s))).collect();
    let combined = geometric_mean(&means);
    let a = (COMBINED_LOW..=1.0 / COMBINED_LOW).contains(&combined);
    let b = means.iter().all(|g| (g - 1.0).abs() <= SET_BAND);
    Verdict { means, combined, a, b }
}

fn passes(air: &EquilibriumAir, scale: f64) -> bool {
    ASSUMED_WALLS.iter().all(|w| {
        let v = verdict(&sets(air, scale, *w));
        v.a && v.b
    })
}

fn set_json(s: &Set) -> Value {
    let r = judged(s);
    let (n, g) = (r.len(), geometric_mean(&r));
    let mean = r.iter().sum::<f64>() / n as f64;
    let deviation = (r.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n as f64 - 1.0)).sqrt();
    let points: Vec<Value> = s.points.iter().map(|p| json!({ "enthalpy_MJ_kg": round(p.h_s / 1e6, 2), "ratio": round(p.ratio, 3), "judged": p.judged })).collect();
    json!({
        "set": s.name, "points_judged": n, "few_points": n <= 3,
        "geometric_mean": round(g, 3), "within_25_percent": (g - 1.0).abs() <= SET_BAND,
        "smallest": round(r.iter().copied().fold(f64::INFINITY, f64::min), 3), "largest": round(r.iter().copied().fold(0.0, f64::max), 3),
        "standard_deviation": round(deviation, 3),
        "points_above_1_25": r.iter().filter(|x| **x > 1.25).count(), "points_below_0_75": r.iter().filter(|x| **x < 0.75).count(),
        "points": points,
    })
}

fn report() -> Value {
    let air = air_table();
    let cases: Vec<Value> = ASSUMED_WALLS
        .iter()
        .map(|w| {
            let s = sets(&air, 1.0, *w);
            let v = verdict(&s);
            json!({ "assumed_wall_of_tn_d4255_K": w, "combined_geometric_mean": round(v.combined, 3), "A_combined_within_14_percent": v.a, "B_every_set_within_25_percent": v.b, "sets": s.iter().map(set_json).collect::<Vec<_>>() })
        })
        .collect();
    json!({
        "title": "C76 part 9: Sutton-Graves at an axisymmetric stagnation point against measurements in air",
        "note": "THE COMPARISON DID NOT PASS (B: two of the three sets lie outside 25 percent, in opposite directions). Written by C76_axisymmetric_stagnation.rs (UPDATE_C76_AXISYMMETRIC=1). Ratio: formula over measurement. NOT a blind test: the authors' own comparisons had been read before the gates were fixed. TN D-4255 and TN D-777 are digitised and have only three judged points each. The record of TN D-5121 (did not pass) is not changed by this file.",
        "pass": passes(&air, 1.0),
        "gates": { "A_combined": [COMBINED_LOW, round(1.0 / COMBINED_LOW, 4)], "B_every_set": [1.0 - SET_BAND, 1.0 + SET_BAND] },
        "counterexamples_pass": { "K_divided_by_sqrt_2": passes(&air, 0.5f64.sqrt()), "K_times_sqrt_2": passes(&air, 2f64.sqrt()) },
        "cases": cases,
    })
}

/// The record of the failure (ruling 47 section 3): not a gate that passes.
fn did_not_pass(doc: &Value) {
    const MEANS: [[f64; 3]; 2] = [[1.436, 0.66, 0.929], [1.436, 0.649, 0.929]];
    let message = "the comparison did NOT pass and its record changed: ask the supervisor, do not adjust";
    assert_eq!(doc["pass"], false, "{message}");
    for (case, means) in doc["cases"].as_array().unwrap().iter().zip(MEANS) {
        assert_eq!((&case["A_combined_within_14_percent"], &case["B_every_set_within_25_percent"]), (&json!(true), &json!(false)), "{message}");
        let found: Vec<f64> = case["sets"].as_array().unwrap().iter().map(|s| s["geometric_mean"].as_f64().unwrap()).collect();
        assert_eq!(found, means, "{message}");
    }
}

#[test]
fn c76_axisymmetric_report_with_the_comparison_failed() {
    let doc = report();
    if std::env::var("UPDATE_C76_AXISYMMETRIC").is_ok() {
        std::fs::write(root(REPORT), serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
    }
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(root(REPORT)).unwrap()).unwrap();
    assert_eq!(doc, stored, "{REPORT} out of date (UPDATE_C76_AXISYMMETRIC=1)");
    let wrong = &doc["counterexamples_pass"];
    assert!(wrong["K_divided_by_sqrt_2"] == false && wrong["K_times_sqrt_2"] == false, "{wrong}");
    did_not_pass(&doc);
}

/// Decision 0009's error range follows from the stored means (ruling 47 §3):
/// the extremes of all sets and both walls, rounded outward to 5 %, and never
/// narrower than ±25 %.
#[test]
fn c76_error_range_follows_from_the_means() {
    const STEPS: f64 = 20.0; // 5 %
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(root(REPORT)).unwrap()).unwrap();
    let means: Vec<f64> = stored["cases"].as_array().unwrap().iter().flat_map(|c| c["sets"].as_array().unwrap()).map(|s| s["geometric_mean"].as_f64().unwrap()).collect();
    assert_eq!(means.len(), 6);
    let high = (means.iter().copied().fold(0.0, f64::max) * STEPS).ceil() / STEPS;
    let low = (means.iter().copied().fold(f64::INFINITY, f64::min) * STEPS).floor() / STEPS;
    assert_eq!((high.max(1.0 + SET_BAND), low.min(1.0 - SET_BAND)), (error_range::FORMULA_HIGH, error_range::FORMULA_LOW));
}

#[test]
fn c76_axisymmetric_gate_rule() {
    let set = |r: &[f64]| Set { name: "made up", points: r.iter().map(|x| Point { h_s: 1e7, ratio: *x, judged: true }).collect() };
    let of = |r: [&[f64]; 3]| {
        let v = verdict(&r.map(set));
        (v.a, v.b)
    };
    assert_eq!(of([&[1.0, 1.0], &[1.2], &[0.9]]), (true, true));
    // One set outside is not made up for by the others.
    assert_eq!(of([&[1.3], &[0.9], &[0.9]]), (true, false));
    assert_eq!(of([&[1.2], &[1.2], &[1.2]]), (false, true));
    // Weight belongs to sets, not to points; points not judged do not count.
    assert_eq!(verdict(&[set(&[1.2; 10]), set(&[1.0]), set(&[1.0])]).means.len(), 3);
    assert!((verdict(&[set(&[1.2; 10]), set(&[1.0]), set(&[1.0])]).combined - 1.2f64.cbrt()).abs() < 1e-12);
    let mut s = set(&[1.0, 9.0]);
    s.points[1].judged = false;
    assert_eq!(judged(&s), vec![1.0]);
}

#[test]
fn c76_axisymmetric_shock_and_table_conditions() {
    let air = air_table();
    // A weak-dissociation case against the perfect-gas pitot pressure (Rayleigh, γ = 1.4, Mach 5): real air within 3 %.
    let (t, p) = (300.0, 1000.0);
    let v = 5.0 * (1.4f64 * 287.053 * t).sqrt();
    let (h, p_s) = normal_shock(&air, t, p, v);
    assert!((p_s / p / 32.653 - 1.0).abs() < 0.03, "{}", p_s / p);
    assert!((h - air.enthalpy(t, p).unwrap() - 0.5 * v * v).abs() < 1e-6);
    // The first two rows of TN 4354 lie below the enthalpy range of the formula.
    let flags: Vec<bool> = tn4354(&air, 1.0).points.iter().map(|x| x.judged).collect();
    assert_eq!(flags.iter().filter(|x| !**x).count(), 2);
    assert!(!flags[0] && !flags[1]);
    let tubes: Vec<bool> = tn_d4255(&air, 1.0, 300.0).points.iter().map(|x| x.judged).collect();
    assert_eq!(tubes, [true, true, true, false, false, false, false, false]);
}
