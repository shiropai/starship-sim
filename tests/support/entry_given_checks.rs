// Checks 2, 3 and 4 of C136 part 1 over all cases (method, section 6), written
// before the full run. A flight is judged by numbers only, so that the rules can
// be tried on made-up ones.
#![allow(dead_code)]

use super::entry_given_cases::Reach;
use serde_json::{json, Value};

/// Largest change of the flip range ÷ χ_f, and of the flip speed, when the step
/// is halved 【本專案自訂】.
const RANGE_CHANGE: f64 = 0.1;
const SPEED_CHANGE: f64 = 1e-3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flown {
    pub reach: Reach,
    pub range_error: f64,
    pub crossrange: f64,
    pub allowed: f64,
    pub speed: f64,
}

impl Flown {
    /// None for a flight that stopped with an error.
    pub fn read(row: &Value) -> Option<Self> {
        let r = row.get("result")?;
        let n = |v: &Value| v.as_f64().expect("a number");
        Some(Self { reach: [Reach::Yes, Reach::Border, Reach::No].into_iter().find(|x| r["within_reach"] == x.name()).expect("a known reach"), range_error: n(&r["range_error_m"]), crossrange: n(&r["crossrange_m"]), allowed: n(&r["allowed_m"]), speed: n(&r["flip"]["speed_m_s"]) })
    }

    pub fn arrives(&self) -> bool {
        self.range_error.abs() < self.allowed && self.crossrange.abs() < self.allowed
    }
}

/// Check 2 for one case: the same with the step and with half of it.
pub fn step_is_fine(a: &Flown, half: &Flown) -> bool {
    (a.range_error - half.range_error).abs() < RANGE_CHANGE * a.allowed && (a.speed / half.speed - 1.0).abs() < SPEED_CHANGE
}

/// Flights within reach whose crossrange is not inside χ_f.
fn strays(flown: &[Option<Flown>]) -> usize {
    flown.iter().flatten().filter(|f| f.reach == Reach::Yes && f.crossrange.abs() >= f.allowed).count()
}

/// Verdicts over all cases, the four lists in the same order. An error in any
/// flight fails the checks it belongs to. "Worse" in check 4 means more strays.
pub fn verdicts(plain: &[Option<Flown>], half: &[Option<Flown>], never: &[Option<Flown>], wrong: &[Option<Flown>]) -> Value {
    assert!(!plain.is_empty() && [half, never, wrong].iter().all(|l| l.len() == plain.len()));
    let errors = [plain, half, never, wrong].map(|l| l.iter().filter(|f| f.is_none()).count());
    let coarse: Vec<usize> = plain.iter().zip(half).enumerate().filter(|(_, (a, b))| !matches!((a, b), (Some(a), Some(b)) if step_is_fine(a, b))).map(|(i, _)| i).collect();
    let missed: Vec<usize> = plain.iter().enumerate().filter(|(_, f)| f.is_none_or(|f| f.reach == Reach::Yes && !f.arrives())).map(|(i, _)| i).collect();
    let reachable = plain.iter().flatten().filter(|f| f.reach == Reach::Yes).count();
    let border: Vec<usize> = plain.iter().enumerate().filter(|(_, f)| f.is_some_and(|f| f.reach == Reach::Border)).map(|(i, _)| i).collect();
    let [kept, without, against] = [plain, never, wrong].map(strays);
    json!({
        "errors_plain_half_never_wrong": errors, "reachable": reachable, "border": border, "cases": plain.len(),
        "check_2": { "pass": coarse.is_empty(), "cases_not_passing": coarse },
        "check_3": { "pass": missed.is_empty() && reachable > 0, "cases_not_passing": missed, "note": "range is the length of the track flown: the flight did not fly to the landing point; see distance_to_landing_point_m" },
        "check_4": { "pass": errors[2] + errors[3] == 0 && without > 0 && against > kept, "strays_with_the_logic": kept, "strays_without_reversals": without, "strays_with_the_wrong_sign": against },
    })
}
