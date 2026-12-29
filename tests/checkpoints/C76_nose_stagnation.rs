//! C76 part 8 — laminar stagnation point with two different radii of curvature
//! (NASA TM-84580 eq. (7)) and the range of the Ship's nose radii (supervisor
//! rulings 44, 45 and 46; method in docs/findings/C50_nose_stagnation_heat.md).
//!
//! THE MEASURED COMPARISON (1) DID NOT PASS: computed over measured 0.60–0.87,
//! 16 of 28 rows outside ±25 % (first run, gates committed before it in
//! 61bc991). The band, the comparison and the rows are unchanged and the
//! failure is locked in, so it can neither be dropped nor turn into a pass
//! unnoticed. The cause is only partly known: eq. (6) is used correctly (own
//! solution of the similar equations of NACA TN 3513, which takes the wall's
//! ρμ through the whole layer, 365 W/(m² K) on a sphere of radius R_B against
//! 337 here; the supervisor's compressible solution agrees with eq. (6) within
//! 0.4 % in all rows); the specific heat of real air adds about 4 %; the rest
//! is unexplained. So nothing supports the assumption that the formula is at
//! most 25 % low, and C50 may not call the nose "below" with q/0.75. C76
//! can be ticked only when a new axisymmetric measurement passes with gates
//! committed first, decision 0009 states the range of use and records this
//! failure, this record and test stay, the other parts are complete, and the
//! owner agrees to the wording (ruling 46 section 7).
//!
//! Pass, except (1):
//!  (1) FAILED, see above. NASA TN D-5121 table I, MEASURED, nine blunt bodies at Mach 8 and
//!      0–20°: with the two measured velocity gradients, every one of the 28
//!      rows that hold a heat-transfer value within ±25 %, at both ends of the
//!      wall temperature (300 and 400 K; not published, transient test). Its
//!      own error is "±10 percent" (p. 7). Stagnation enthalpy 0.8 MJ/kg is
//!      below the range of Sutton–Graves, so the axisymmetric part is TM-84580
//!      eq. (6) with Le = 1 in perfect air (Sutherland viscosity);
//!  (2) TM-84580 tables II and III, CALCULATED boundary layers on a sphere and
//!      a cylinder along the STS-2 entry: Sutton–Graves with curvatures (1, 1)
//!      and (1, 0) per foot within ±25 %. 14 values, 12 judged: case 7 has
//!      2.19 MJ/kg, below the formula's 2.3, and is reported only (ruling 45
//!      section 5). The wall temperature is not stated; it is inferred from the
//!      report's own Le = 1 column, which is not the column compared. Where the
//!      sphere and the cylinder disagree by more than 100 K, or the result is
//!      outside 250–1,900 K, both 300 K and 1,111 K must pass instead;
//!  (3) NASA CR-817 table I (exact similar solutions, cold wall): √((1+c)/2)
//!      within 5 % at c = 1, 0.5 and 0;
//!  (4) with the sum of the gradients instead of the mean, or with the smaller
//!      gradient alone, (1) or (2) fails;
//!  (5) the shapes: junctions are continuous and tangent, a sphere gives its own
//!      radius everywhere, and noses drawn with known radii and rounded to
//!      whole pixels are found inside the range;
//!  (6) at every angle of attack of C50 the lower edge without a shape family
//!      is not above the one with families;
//!      Where a family still fits with the smallest tip sphere tried, the photo
//!      sets no lower bound on the tip radius and the report says so;
//!  (7) data/reports/c76_nose_stagnation.json equals the values computed here.
//! Report only: Newtonian gradients from the geometry of the TN D-5121 bodies
//! at 0°, and the subsonic-region curvature on the same bodies.
//!
//! Not blind: the tables, with the authors' own calculated columns, had been
//! read before the gates were written, and eq. (6) had been evaluated for the
//! STS-2 cases to see whether a wall temperature can be inferred. The
//! comparison of (2) itself had not been made. No k below 0.49 was measured;
//! there the formula rests on (2)'s cylinder and on (3).

#[path = "../support/nose_shape.rs"]
mod nose_shape;
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use nose_shape::*;
use serde_json::{json, Value};
use unwrapped::us1976::viscosity;
use starship_core::thermo::attachment_line::{AirProperties, AirRow, EquilibriumAir};
use starship_core::thermo::nose_stagnation::*;
use starship_core::thermo::stagnation::{SUTTON_GRAVES_K_AIR, TAUBER_SWEPT_CYL_C};

const REPORT: &str = "data/reports/c76_nose_stagnation.json";
const BAND: f64 = 0.25;
const LIBBY_BAND: f64 = 0.05;
const GAMMA: f64 = 1.4;
const GAS_CONSTANT: f64 = 287.053;
const CP: f64 = GAMMA * GAS_CONSTANT / (GAMMA - 1.0);
const PRANDTL: f64 = 0.72; // TN D-5121 and TM-84580
const FOOT: f64 = 0.3048;
const PSF: f64 = 47.880_258_98;
const BTU_FT2_S: f64 = 11_356.526_7; // W/m²
const TN_REFERENCE: f64 = 204.0; // W/(m² K), TN D-5121 p. 2
const TN_BODY_RADIUS: f64 = 0.0508;
const TN_MACH: f64 = 8.0;
const TN_TOTAL: (f64, f64) = (811.0, 6.895e6); // K, Pa
const TN_WALLS: [f64; 2] = [300.0, 400.0];
const SG_WALLS: [f64; 2] = [300.0, 1111.0]; // TR R-376
const SG_LOWEST_ENTHALPY: f64 = 2.3e6;
const INFERRED_WALLS: (f64, f64) = (250.0, 1900.0);
const INFERRED_AGREE: f64 = 100.0;
const ANGLES_OF_ATTACK: [f64; 3] = [28.0, 38.0, 64.0];

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn csv(p: &str) -> Vec<Vec<Option<f64>>> {
    let text = std::fs::read_to_string(root(p)).unwrap();
    text.lines().filter(|l| !l.starts_with('#')).skip(1).map(|l| l.split(',').map(|x| x.parse().ok()).collect()).collect()
}

fn air_table() -> EquilibriumAir {
    let rows: Vec<AirRow> = csv("data/reference/c76/equilibrium_air.csv")
        .iter()
        .map(|r| r.iter().map(|x| x.unwrap()).collect::<Vec<_>>())
        .map(|v| AirRow { temperature: v[0], log10_pressure: v[1], enthalpy: v[2], log10_density_over_pressure: v[3], log10_viscosity: v[4] })
        .collect();
    EquilibriumAir::try_new(&rows).unwrap()
}

fn round(x: f64, digits: i32) -> f64 {
    let s = 10f64.powi(digits);
    (x * s).round() / s
}

/// How the two principal gradients (or curvatures) are combined.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    Mean,
    Sum,
    SmallerOnly,
}

impl Rule {
    fn of(self, a: f64, b: f64) -> f64 {
        match self {
            Rule::Mean => 0.5 * (a + b),
            Rule::Sum => a + b,
            Rule::SmallerOnly => a.min(b),
        }
    }
}

/// TM-84580 eq. (6) with Le = 1; wall and edge as (ρμ, enthalpy).
fn fay_riddell(wall: (f64, f64), edge: (f64, f64), gradient: f64) -> f64 {
    0.76 * PRANDTL.powf(-0.6) * wall.0.powf(0.1) * edge.0.powf(0.4) * (edge.1 - wall.1) * gradient.sqrt()
}

/// TN D-5121: computed over measured heat transfer of every row with data.
fn tn_d5121(rule: Rule, t_w: f64) -> Vec<(Vec<f64>, f64)> {
    let (t, p_t) = TN_TOTAL;
    let m2 = TN_MACH * TN_MACH;
    // Pitot pressure behind a normal shock (Rayleigh), perfect air.
    let g = GAMMA;
    let p_s = p_t
        * (((g + 1.0) * m2) / ((g - 1.0) * m2 + 2.0)).powf(g / (g - 1.0))
        * ((g + 1.0) / (2.0 * g * m2 - (g - 1.0))).powf(1.0 / (g - 1.0));
    let state = |t: f64| (p_s / (GAS_CONSTANT * t) * viscosity(t), CP * t);
    let v_max = (2.0 * CP * t).sqrt();
    csv("data/reference/c76/tn_d5121_table1.csv")
        .iter()
        .filter_map(|r| r[6].map(|h| (r, h)))
        .map(|(r, h)| {
            let gradient = rule.of(r[3].unwrap(), r[4].unwrap()) * v_max / TN_BODY_RADIUS;
            let q = fay_riddell(state(t_w), state(t), gradient);
            ((0..3).map(|k| r[k].unwrap()).collect(), q / (t - t_w) / (h * TN_REFERENCE))
        })
        .collect()
}

struct Case {
    p_s: f64,
    h_s: f64,
    /// [Le = 1 column, boundary layer], sphere then cylinder [W/m²].
    tables: [[f64; 2]; 2],
    /// Wall temperature inferred from each Le = 1 column [K]; none if outside the search.
    inferred: [Option<f64>; 2],
    walls: Vec<f64>,
}

/// Curvatures of the two bodies [1/m].
const BODIES: [(&str, (f64, f64)); 2] = [("sphere", (1.0 / FOOT, 1.0 / FOOT)), ("cylinder", (1.0 / FOOT, 0.0))];

/// Wall temperature at which eq. (6) gives `q`.
fn infer_wall(air: &EquilibriumAir, p: f64, h_s: f64, gradient: f64, q: f64) -> Option<f64> {
    let state = |t: f64| (air.density(t, p).unwrap() * air.viscosity(t, p).unwrap(), air.enthalpy(t, p).unwrap());
    let edge = state(air.temperature(h_s, p).unwrap());
    let excess = |t: f64| fay_riddell(state(t), edge, gradient) - q;
    let (mut a, mut b) = (200.0, 3000.0f64.min(air.temperature(h_s, p).unwrap()));
    if !(excess(a) > 0.0 && excess(b) < 0.0) {
        return None;
    }
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        (a, b) = if excess(m) > 0.0 { (m, b) } else { (a, m) };
    }
    Some(0.5 * (a + b))
}

fn sts2(air: &EquilibriumAir) -> Vec<Case> {
    csv("data/reference/c76/tm84580_sts2.csv")
        .iter()
        .map(|r| {
            let x = |k: usize| r[k].unwrap();
            let (v, p, t) = (x(1) * FOOT, x(2) * PSF, x(3) / 1.8);
            let rho = p / (GAS_CONSTANT * t);
            // Newtonian, as in the flight program.
            let (p_s, h_s) = (p + rho * v * v, CP * t + 0.5 * v * v);
            let rho_s = air.density(air.temperature(h_s, p_s).unwrap(), p_s).unwrap();
            let tables = [[x(4), x(5)], [x(6), x(7)]].map(|t| t.map(|q| q * BTU_FT2_S));
            let inferred = [0, 1].map(|b| {
                let (a, c) = BODIES[b].1;
                infer_wall(air, p_s, h_s, 0.5 * (a + c) * (2.0 * (p_s - p) / rho_s).sqrt(), tables[b][0])
            });
            let walls = match inferred {
                [Some(a), Some(b)] if (a - b).abs() <= INFERRED_AGREE && [a, b].iter().all(|t| (INFERRED_WALLS.0..=INFERRED_WALLS.1).contains(t)) => vec![0.5 * (a + b)],
                _ => SG_WALLS.to_vec(),
            };
            Case { p_s, h_s, tables, inferred, walls }
        })
        .collect()
}

/// Sutton–Graves over the boundary-layer value.
fn ratio(air: &EquilibriumAir, c: &Case, body: usize, rule: Rule, t_w: f64) -> f64 {
    let (a, b) = BODIES[body].1;
    let k = rule.of(a, b);
    if k == 0.0 {
        return 0.0;
    }
    try_stagnation_flux(c.p_s, (k, k), c.h_s, air.enthalpy(t_w, c.p_s).unwrap()).unwrap() / c.tables[body][1]
}

fn judged(c: &Case) -> bool {
    c.h_s >= SG_LOWEST_ENTHALPY
}

fn inside(x: f64) -> bool {
    (x - 1.0).abs() <= BAND
}

fn measured_gate(rule: Rule) -> bool {
    TN_WALLS.iter().all(|t| tn_d5121(rule, *t).iter().all(|(_, x)| inside(*x)))
}

fn calculated_gate(air: &EquilibriumAir, cases: &[Case], rule: Rule) -> bool {
    cases.iter().filter(|c| judged(c)).all(|c| (0..2).all(|b| c.walls.iter().all(|t| inside(ratio(air, c, b, rule, *t)))))
}

/// The nose of a TN D-5121 body at 0°, lengths in base radii: (Newtonian
/// curvature at the axis, subsonic-region curvature), K = R_B/R_N, R = R_C/R_B.
fn tn_body(k: f64, r: f64) -> (f64, f64) {
    // Angle where the corner begins, and the arc length up to it.
    let (corner, arc) = if k == 0.0 { (0.0, 1.0 - r) } else { ((1.0 - r) / (1.0 / k - r)).asin().max(0.0).pipe(|t| (t, t / k)) };
    let average = if corner >= SUBSONIC_ANGLE { k } else { SUBSONIC_ANGLE / (arc + r * (SUBSONIC_ANGLE - corner)) };
    (k, average)
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl Pipe for f64 {}

fn profile() -> Profile {
    let y: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(root("data/models/ship_nose_profile.yaml")).unwrap()).unwrap();
    let list = |k: &str| y[k].as_sequence().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let one = |k: &str| y[k].as_f64().unwrap();
    Profile {
        rows_from_tip: list("rows_px").iter().map(|r| r - one("tip_row")).collect(),
        radius: list("radius_m"),
        pixel: one("scale_m") / one("scale_px"),
        barrel: 0.5 * one("scale_m"),
    }
}

fn report() -> Value {
    let air = air_table();
    let cases = sts2(&air);
    let measured: Vec<Value> = (tn_d5121(Rule::Mean, TN_WALLS[0]).iter().zip(tn_d5121(Rule::Mean, TN_WALLS[1])))
        .map(|((b, a), (_, c))| json!({ "K": b[0], "R": b[1], "alpha_deg": b[2], "computed_over_measured": [round(*a, 3), round(c, 3)] }))
        .collect();
    let calculated: Vec<Value> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let of = |b: usize| {
                let shifted = |t: f64| [-200.0f64, 200.0].map(|d| round(ratio(&air, c, b, Rule::Mean, (t + d).max(200.0)), 3));
                let around: Vec<Value> = c.walls.iter().map(|t| json!({ "wall_K": t.round(), "ratio": round(ratio(&air, c, b, Rule::Mean, *t), 3), "wall_200_K_colder_and_hotter": shifted(*t) })).collect();
                json!({ "inferred_wall_K": c.inferred[b].map(f64::round), "computed_over_boundary_layer": around })
            };
            json!({ "case": i + 1, "enthalpy_MJ_kg": round(c.h_s / 1e6, 2), "judged": judged(c), "sphere": of(0), "cylinder": of(1) })
        })
        .collect();
    let bodies: Vec<Value> = csv("data/reference/c76/tn_d5121_table1.csv")
        .iter()
        .map(|r| r.iter().map(|x| x.unwrap_or(f64::NAN)).collect::<Vec<_>>())
        .filter(|r| r[2] == 0.0)
        .map(|r| {
            let (newton, average) = tn_body(r[0], r[1]);
            json!({ "K": r[0], "R": r[1], "measured_effective": r[5], "newtonian_at_the_axis": newton, "subsonic_region": round(average, 3) })
        })
        .collect();
    let p = profile();
    let f = fit(&p);
    let curvature = |x: f64| round(x, 4);
    let ranges = |shapes: &[Shape]| -> Vec<Value> {
        ANGLES_OF_ATTACK
            .iter()
            .map(|a| {
                let r = range(&p, shapes, a.to_radians());
                json!({ "angle_of_attack_deg": a, "lower": curvature(r.lower), "lower_local_only": curvature(r.local_lower), "stagnation_point_upper": curvature(r.local_upper), "lower_without_a_family": curvature(r.family_free_lower) })
            })
            .collect()
    };
    let families: Vec<Value> = FAMILIES
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let own: Vec<Shape> = f.allowed.iter().filter(|s| s.family == k).cloned().collect();
            json!({ "family": name, "allowed_shapes": own.len(), "tip_radius_has_no_lower_bound": f.unbounded_tip[k], "ranges": if own.is_empty() { vec![] } else { ranges(&own) } })
        })
        .collect();
    json!({
        "title": "C76 part 8: stagnation point with two radii of curvature, and the Ship's nose",
        "note": "Written by C76_nose_stagnation.rs (UPDATE_C76_NOSE=1). THE MEASURED COMPARISON DID NOT PASS (tn_d5121_measured.pass is false): the formula is lower than every measured row, cause only partly known, so C50 may not use q/0.75 as an upper edge for the nose (ruling 46). TN D-5121 is measured (its error: ±10 %); the STS-2 tables of TM-84580 are calculated, not measured, 14 values of which 12 are judged and 2 lie below the enthalpy range of the formula. Curvatures 1/R_eq in 1/m, the mean of the two principal curvatures. The nose is an UNOFFICIAL photo estimate of a V3 ship. The largest curvature anywhere on the nose is not given: Haack curves have an infinite curvature where they meet the barrel.",
        "tn_d5121_measured": { "band": BAND, "wall_K": TN_WALLS, "pass": measured_gate(Rule::Mean), "rows": measured },
        "tm84580_calculated": { "band": BAND, "pass": calculated_gate(&air, &cases, Rule::Mean), "cases": calculated },
        "counterexamples_fail": { "sum_of_the_gradients": !(measured_gate(Rule::Sum) && calculated_gate(&air, &cases, Rule::Sum)), "smaller_gradient_only": !(measured_gate(Rule::SmallerOnly) && calculated_gate(&air, &cases, Rule::SmallerOnly)) },
        "tn_d5121_bodies_at_0_deg_report_only": bodies,
        "ship_nose": { "tip_radius_has_no_lower_bound": f.unbounded_tip.contains(&true), "ranges": ranges(&f.allowed), "families": families },
    })
}

/// The record of the failure (ruling 46): not a gate that passes.
fn measured_comparison_did_not_pass(measured: &Value) {
    const OUTSIDE: usize = 16;
    const LOWEST_AND_HIGHEST: (f64, f64) = (0.603, 0.868);
    let message = "TN D-5121 did NOT pass and its record changed: ask the supervisor, do not adjust";
    assert_eq!(measured["pass"], false, "{message}");
    assert_eq!(measured["band"], BAND);
    let ratios: Vec<Vec<f64>> = measured["rows"].as_array().unwrap().iter().map(|r| serde_json::from_value(r["computed_over_measured"].clone()).unwrap()).collect();
    assert_eq!(ratios.iter().filter(|r| !r.iter().all(|x| inside(*x))).count(), OUTSIDE, "{message}");
    let all = || ratios.iter().flatten().copied();
    assert_eq!((all().fold(f64::INFINITY, f64::min), all().fold(0.0, f64::max)), LOWEST_AND_HIGHEST, "{message}");
}

#[test]
fn c76_nose_report_and_gates_with_the_measured_comparison_failed() {
    let doc = report();
    if std::env::var("UPDATE_C76_NOSE").is_ok() {
        std::fs::write(root(REPORT), serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
    }
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(root(REPORT)).unwrap()).unwrap();
    assert_eq!(doc, stored, "{REPORT} out of date (UPDATE_C76_NOSE=1)");
    assert_eq!(doc["tn_d5121_measured"]["rows"].as_array().unwrap().len(), 28);
    let cases = doc["tm84580_calculated"]["cases"].as_array().unwrap();
    assert_eq!(cases.iter().filter(|c| c["judged"] == true).count(), 6);
    measured_comparison_did_not_pass(&doc["tn_d5121_measured"]);
    assert_eq!(doc["tm84580_calculated"]["pass"], true, "(2)");
    let wrong = &doc["counterexamples_fail"];
    assert!(wrong["sum_of_the_gradients"] == true || wrong["smaller_gradient_only"] == true, "(4)");
    for r in doc["ship_nose"]["ranges"].as_array().unwrap() {
        let v = |k: &str| r[k].as_f64().unwrap();
        assert!(v("lower_without_a_family") <= v("lower") && v("lower") <= v("lower_local_only") && v("lower_local_only") <= v("stagnation_point_upper"), "(6) {r}");
    }
}

#[test]
fn c76_exact_solutions_with_two_gradients() {
    // CR-817 table I, g_w = 0, f_w = 0: g'_w at c = 1, 0.5 and 0.
    for (c, g) in [(1.0, 0.6058), (0.5, 0.5257), (0.0, 0.4362)] {
        let formula = (try_equivalent_radius(1.0, 1.0).unwrap() / try_equivalent_radius(1.0, c).unwrap()).sqrt();
        let x = formula / (g / 0.6058);
        println!("CR-817, c = {c}: formula over exact {x:.4}");
        assert!((x - 1.0).abs() <= LIBBY_BAND);
    }
    let bad = [(-1.0, 1.0), (1.0, f64::NAN), (0.0, 0.0), (f64::INFINITY, 1.0)];
    assert!(bad.iter().all(|(a, b)| try_equivalent_radius(*a, *b).is_err()));
    // C17's constant is used, not the cylinder's.
    let q = try_stagnation_flux(101_325.0, (1.0, 1.0), 2.0, 1.0).unwrap();
    assert!(q == SUTTON_GRAVES_K_AIR && q != TAUBER_SWEPT_CYL_C);
}

#[test]
fn c76_nose_shapes() {
    let rb = 4.5;
    // A sphere as large as the barrel.
    let ball = ellipse(rb, rb).unwrap();
    for a in ANGLES_OF_ATTACK {
        let s = ball.at_stagnation(a.to_radians());
        assert!((s.local_upper * rb - 1.0).abs() < 1e-3, "{s:?}");
    }
    // At 28° both sides are sonic before the barrel: the average is the sphere's.
    assert!((ball.subsonic_curvature(28f64.to_radians()) * rb - 1.0).abs() < 1e-3);
    // At 64° one side runs onto the barrel and counts as flat.
    assert!((ball.subsonic_curvature(64f64.to_radians()) * rb - 0.5).abs() < 1e-3);

    let known = [sphere_and_arc(rb, 10.0, 1.1).unwrap(), sphere_and_haack(rb, 12.0, 0.5, 0.0).unwrap(), sphere_and_haack(rb, 12.0, 0.5, 1.0 / 3.0).unwrap(), ellipse(rb, 10.0).unwrap()];
    for s in &known {
        // Slope and curvature agree with differences of r(x) along the nose.
        let h = 0.05;
        for x in [2.5, 4.0, 6.0] {
            let slope = (s.radius_at(x + h) - s.radius_at(x - h)) / (2.0 * h);
            let theta = 1f64.atan2(slope);
            let second = (s.radius_at(x + h) - 2.0 * s.radius_at(x) + s.radius_at(x - h)) / (h * h);
            let kappa = -second / (1.0 + slope * slope).powf(1.5);
            let k = s.local_curvature(theta).0;
            assert!((k / kappa - 1.0).abs() < 0.1, "{} at {x}: {k} {kappa}", FAMILIES[s.family]);
            assert!((s.at_stagnation(theta).local_lower - 0.5 * (k + theta.sin() / s.radius_at(x))).abs() < 1e-3);
        }
        // No jump of the outline anywhere, so the sphere meets the curve.
        let steps: Vec<f64> = (0..2000).map(|k| s.radius_at(0.005 * k as f64)).collect();
        assert!(steps[20..].windows(2).all(|w| w[1] - w[0] >= -1e-9 && w[1] - w[0] < 0.02));

        // Drawn on the photo's rows and rounded to whole pixels, it is found.
        let mut p = profile();
        let none = Shift { tip: 0.0, foreshortening: 0.0 };
        p.radius = (0..p.radius.len()).map(|i| (s.radius_at(p.x(i, &none)) / p.pixel).round() * p.pixel).collect();
        assert!(p.allows(s, &none));
        let f = fit(&p);
        let own: Vec<Shape> = f.allowed.iter().filter(|q| q.family == s.family).cloned().collect();
        for a in ANGLES_OF_ATTACK {
            let (a, truth) = (a.to_radians(), s.at_stagnation(a.to_radians()));
            let r = range(&p, &own, a);
            assert!(r.lower <= 1.02 * truth.lower && r.local_upper >= 0.98 * truth.local_upper, "{} {a}: {r:?} {truth:?}", FAMILIES[s.family]);
            assert!(r.family_free_lower <= truth.lower, "{} {a}: {r:?} {truth:?}", FAMILIES[s.family]);
        }
    }
    // A nose much blunter than the drawn one is refused.
    assert!(!profile().allows(&ball, &Shift { tip: 0.0, foreshortening: 0.0 }));
}
