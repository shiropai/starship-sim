//! C107 part 2a, comparison with wind-tunnel sets A to J: this file only turns
//! shapes written by tools/c107_compare.py into loads of the panel program under
//! test (starship_core::aero::flapped_body). Pairing, errors and ratios are in the
//! Python tool. Without C107_REQUESTS only the checks of this file run.
//! Pass: closed forms of a flap behind a wing plate hold; the comparison itself
//! has no pass line, it measures the model error (rulings 49 to 53).

use nalgebra::Vector3;
use serde_json::{json, Value};
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::loads;
use starship_core::aero::flapped_body::{Blocker, Flap, Loads, Revolution};
use std::f64::consts::PI;

type V3 = Vector3<f64>;

const FLAP_CELLS: usize = 24;
const RINGS_PER_SEGMENT: usize = 24;
const RINGS_FINE_PROFILE: usize = 1;
const FINE_PROFILE_POINTS: usize = 20;
const AROUND: usize = 360;

fn point(v: &Value) -> V3 {
    V3::from_iterator(v.as_array().expect("point").iter().map(|x| x.as_f64().expect("number")))
}

fn quad(v: &Value) -> Flap {
    Flap { hinge: [point(&v["hinge"][0]), point(&v["hinge"][1])], tip: [point(&v["tip"][0]), point(&v["tip"][1])] }
}

fn body(v: &Value) -> Option<Revolution> {
    let points: Vec<(f64, f64)> = v.as_array()?.iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect();
    Some(Revolution::try_new(&points).expect("convex profile"))
}

/// Sum of body and flaps for Cp_max = 1. Body panels are shaded by the flaps;
/// flap panels by the body, the other flaps and the plates that stand for the
/// wing or fuselage ahead of the hinge. The plates carry no load themselves.
fn evaluate(case: &Value) -> Loads {
    let a = case["alpha_deg"].as_f64().expect("alpha").to_radians();
    let v = V3::new(a.cos(), 0.0, a.sin());
    let reference = point(&case["reference"]);
    let hull = body(&case["body"]);
    let list = |key: &str| case[key].as_array().cloned().unwrap_or_default();
    let flaps: Vec<Flap> = list("flaps").iter().map(|f| quad(f).deflected(f["angle_deg"].as_f64().unwrap().to_radians())).collect();
    let plates: Vec<Flap> = list("plates").iter().map(quad).collect();
    let mut parts = Vec::new();
    if let Some(r) = &hull {
        let blockers: Vec<Blocker> = flaps.iter().map(Blocker::Plate).collect();
        let rings = if case["body"].as_array().unwrap().len() > FINE_PROFILE_POINTS { RINGS_FINE_PROFILE } else { RINGS_PER_SEGMENT };
        parts.push(loads(&r.panels(rings, AROUND), &blockers, &v, &reference));
    }
    for (i, f) in flaps.iter().enumerate() {
        let others = flaps.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| Blocker::Plate(g));
        let blockers: Vec<Blocker> = hull.iter().map(Blocker::Body).chain(others).chain(plates.iter().map(Blocker::Plate)).collect();
        parts.push(loads(&f.panels(FLAP_CELLS), &blockers, &v, &reference));
    }
    let zero = Loads { force: V3::zeros(), moment: V3::zeros() };
    parts.iter().fold(zero, |s, p| Loads { force: s.force + p.force, moment: s.moment + p.moment })
}

fn plate_case(alpha: f64, turn: f64, with_wing: bool) -> Value {
    let wing = json!([{"hinge": [[0.0, -2.0, 0.0], [0.0, 2.0, 0.0]], "tip": [[-9.0, -2.0, 0.0], [-9.0, 2.0, 0.0]]}]);
    json!({
        "alpha_deg": alpha, "reference": [-3.0, 0.0, 0.0], "plates": if with_wing { wing } else { json!([]) },
        "flaps": [{"hinge": [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]], "tip": [[2.0, -0.5, 0.0], [2.0, 0.5, 0.0]], "angle_deg": turn}],
    })
}

#[test]
fn flap_behind_a_wing_has_closed_form_loads() {
    for (alpha, turn) in [(20.0_f64, 0.0_f64), (30.0, 10.0), (40.0, -20.0), (50.0, 40.0)] {
        let got = evaluate(&plate_case(alpha, turn, true));
        let (theta, t) = ((alpha + turn).to_radians(), turn.to_radians());
        let push = 2.0 * theta.sin().powi(2); // area 2
        let force = V3::new(push * t.sin(), 0.0, push * t.cos()); // trailing edge down is positive
        let centre = V3::new(t.cos(), 0.0, -t.sin());
        let moment = (centre + V3::new(3.0, 0.0, 0.0)).cross(&force);
        assert!((got.force - force).norm() < 1e-9, "{alpha} {turn}: {} {}", got.force, force);
        assert!((got.moment - moment).norm() < 1e-9, "{alpha} {turn}");
        assert!(got.moment.y < 0.0, "a flap behind the reference point pushes the nose down");
    }
}

#[test]
fn wing_ahead_shades_the_upper_face() {
    let shaded = evaluate(&plate_case(20.0, -40.0, true));
    let open = evaluate(&plate_case(20.0, -40.0, false));
    assert_eq!(shaded.force.norm(), 0.0);
    assert!(open.force.z < 0.0);
}

#[test]
fn cylinder_side_force_is_two_thirds() {
    let case = json!({"alpha_deg": 90.0, "reference": [2.0, 0.0, 0.0], "body": [[0.0, 0.5], [4.0, 0.5]]});
    let got = evaluate(&case);
    assert!((got.force.z - 4.0 * 2.0 / 3.0).abs() < 1e-3);
    let ends = PI * 0.25;
    let axial = evaluate(&json!({"alpha_deg": 0.0, "reference": [2.0, 0.0, 0.0], "body": [[0.0, 0.5], [4.0, 0.5]]}));
    assert!((axial.force.x - ends).abs() < 1e-9);
}

#[test]
fn run_the_requests_of_the_comparison_tool() {
    let Ok(path) = std::env::var("C107_REQUESTS") else { return };
    let out = std::env::var("C107_RESULTS").expect("C107_RESULTS");
    let cases: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let result: serde_json::Map<String, Value> = cases
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, case)| {
            let l = evaluate(case);
            (id.clone(), json!([l.force.x, l.force.z, l.moment.y]))
        })
        .collect();
    std::fs::write(out, serde_json::to_string(&result).unwrap()).unwrap();
}
