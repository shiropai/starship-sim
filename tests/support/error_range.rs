// Error range of the heating formulas (decision 0009, rulings 47 and 48),
// included by the rules of C50 and C95. Formula over measurement of the three
// axisymmetric sets (C76 part 9): the largest and smallest set mean, rounded
// outward to 5 %. Chosen after seeing the data: an ERROR RANGE, not a
// validation. A fully catalytic wall is not covered by it.
#![allow(dead_code)]

pub const FORMULA_HIGH: f64 = 1.45;
pub const FORMULA_LOW: f64 = 0.60;
/// ±25 %, the range the turbulent formula met in cold air (C76 part 7);
/// reported beside the wider one and decides nothing (ruling 48 §4c).
pub const OWN_BAND: f64 = 0.25;

/// Even a formula as low as the lowest set leaves the flux within the limit.
pub fn is_below(q: f64, limit: f64) -> bool {
    q / FORMULA_LOW <= limit
}
/// Even a formula as high as the highest set leaves the flux above the limit.
pub fn is_above(q: f64, limit: f64) -> bool {
    q / FORMULA_HIGH > limit
}
pub fn is_below_own_band(q: f64, limit: f64) -> bool {
    q / (1.0 - OWN_BAND) <= limit
}
pub fn is_above_own_band(q: f64, limit: f64) -> bool {
    (1.0 - OWN_BAND) * q > limit
}
