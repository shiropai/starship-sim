// The flights that tell apart why cases of batch 1 missed (ruling 127, section 5).
// For telling causes apart only: the cases were seen before, so nothing here is
// evidence that a rule works. The way of flying is that of batch 1.
#![allow(dead_code)]

use super::entry_closed_batch::Listed;
use super::entry_closed_cases::{Case, ClosedWorld, Errors};
use starship_core::gnc::closed::rules::Rules;
use super::entry_given::json as file;
use serde_json::{json, Value};

pub const AS_FLOWN: &str = "causes: as flown";
pub const NO_ATTITUDE: &str = "causes: no attitude error";
pub const NO_SENSORS: &str = "causes: no sensor error";
pub const KNOWN: &str = "causes: everything known";
pub const ORDERS: &str = "causes: the same orders, half step";

/// Flown again as it was: its end has to be the stored one.
const REPEATED: usize = 704;
/// Failed the check of the step (check 4).
const HALF_STEP_FAILED: [usize; 2] = [231, 330];

/// Numbers of the cases of batch 1 that were within reach.
pub fn reached() -> Vec<usize> {
    file("reports/c136_batch1_reached.json")["cases"].as_array().unwrap().iter().map(|c| c["number"].as_u64().unwrap() as usize).collect()
}

/// 119 × 3, one repeated and two with their own orders: 360.
pub fn flights(w: &ClosedWorld) -> Vec<Listed> {
    let all: Vec<Case> = w.development().into_iter().map(|c| Case { rules: Rules::Batch1, ..c }).collect();
    let of = |set: &str, numbers: &[usize], change: &dyn Fn(&Case) -> Case| -> Vec<Listed> { numbers.iter().map(|n| (set.to_string(), change(&all[*n]))).collect() };
    let reached = reached();
    [
        of(AS_FLOWN, &[REPEATED], &Case::clone),
        of(ORDERS, &HALF_STEP_FAILED, &Case::clone),
        of(NO_ATTITUDE, &reached, &|c| Case { errors: Errors::NoAttitude, ..c.clone() }),
        of(NO_SENSORS, &reached, &|c| Case { errors: Errors::None, ..c.clone() }),
        of(KNOWN, &reached, &|c| Case { errors: Errors::None, onboard: c.truth, ..c.clone() }),
    ]
    .concat()
}

pub fn row(w: &ClosedWorld, set: &str, c: &Case) -> Value {
    match set {
        ORDERS => w.orders_again(c),
        AS_FLOWN | NO_ATTITUDE | NO_SENSORS | KNOWN => w.row_with_range(c),
        _ => json!({ "error": format!("no such set: {set}") }),
    }
}
