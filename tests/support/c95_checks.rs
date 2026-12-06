// Checks shared by C50, C80, C82 and C95 (review 18 R18-2): each checkpoint
// test calls the same function that C95 feeds a deliberately broken
// implementation, so C95 proves the check can fail.
#![allow(dead_code)]

/// Decision 0009 symmetric ±25 % band (re-audit #25): "below" if 1.25 × peak
/// ≤ limit, "above" if 0.75 × peak > limit, otherwise "within band".
pub fn heat_verdict(peak: f64, limit: f64) -> &'static str {
    if 1.25 * peak <= limit {
        "below"
    } else if 0.75 * peak > limit {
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
