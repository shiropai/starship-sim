// Checks shared by C50, C80, C82 and C95 (review 18 R18-2): each checkpoint
// test calls the same function that C95 feeds a deliberately broken
// implementation, so C95 proves the check can fail.
#![allow(dead_code)]

#[path = "error_range.rs"]
mod error_range;
use error_range::{is_above, is_below};

/// Decision 0009 error range (ruling 48): "below" if peak / 0.60 ≤ limit,
/// "above" if peak / 1.45 > limit, otherwise "within band".
pub fn heat_verdict(peak: f64, limit: f64) -> &'static str {
    if is_below(peak, limit) {
        "below"
    } else if is_above(peak, limit) {
        "above"
    } else {
        "within band"
    }
}

/// C80: settle times at increasing accelerations must fall, every point must
/// have a time, and at least 3 points must be checked. `settle(a)` returns
/// the collection time at acceleration `a` (None = no time).
pub fn check_settle_monotone(accels: &[f64], settle: impl Fn(f64) -> Option<f64>) -> Result<usize, String> {
    let mut last = f64::INFINITY;
    let mut checked = 0;
    for &a in accels {
        let t = settle(a).ok_or_else(|| format!("a {a:e}: no collection time"))?;
        if !(t < last) {
            return Err(format!("a {a:e}: settle time {t} does not fall (previous {last})"));
        }
        last = t;
        checked += 1;
    }
    if checked < 3 {
        return Err(format!("only {checked} points checked"));
    }
    Ok(checked)
}

/// C82: a value an in-progress checkpoint may read (spec §16.2): never an
/// unverified one's stand-in number.
pub fn checked_value(v: &serde_yaml::Value, path: &str) -> Result<f64, String> {
    if v["status"].as_str() == Some("unverified") {
        return Err(format!("{path} is unverified"));
    }
    v["value"].as_f64().ok_or_else(|| format!("{path}: no value"))
}

/// C50 check 4: fewest reachable draws for a verdict (ruling 38 §2.6).
pub const FEWEST_REACHABLE: usize = 30;

/// Outcome of [`check_feedback`]: worst misses over the reachable draws [m].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feedback {
    Works { guided: f64, held: f64 },
    TooFewDraws(usize),
}

/// C50 check 4 (rulings 33 §7 and 38 §2): each draw is (miss with guidance
/// re-solved, miss with the first command held, target within the draw's own
/// reach). Among the reachable draws the first command alone must miss by more
/// than `allowed` at worst and guidance must have the smaller worst miss. In a
/// draw that cannot reach the target guidance must not miss by more than the
/// held command plus `allowed`.
pub fn check_feedback(draws: &[(f64, f64, bool)], allowed: f64) -> Result<Feedback, String> {
    for (k, (guided, held, reachable)) in draws.iter().enumerate() {
        if !reachable && guided.abs() > held.abs() + allowed {
            return Err(format!("draw {k} cannot reach the target and guidance makes it worse: {guided:.1} m, held {held:.1} m"));
        }
    }
    let inside: Vec<_> = draws.iter().filter(|d| d.2).collect();
    if inside.len() < FEWEST_REACHABLE {
        return Ok(Feedback::TooFewDraws(inside.len()));
    }
    let guided = inside.iter().map(|d| d.0.abs()).fold(0.0, f64::max);
    let held = inside.iter().map(|d| d.1.abs()).fold(0.0, f64::max);
    if !(held > allowed && guided < held) {
        return Err(format!("worst miss {guided:.1} m guided, {held:.1} m with the first command held, allowed {allowed:.1} m"));
    }
    Ok(Feedback::Works { guided, held })
}
