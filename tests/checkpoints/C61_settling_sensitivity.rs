//! C61 — Design-parameter sensitivity, part 1: Bond-number settling threshold
//! (spec §15.4). Pass: the threshold in vehicle.yaml is swept ±20 %; the
//! settling result (time at which a test settling burn — acceleration ramping
//! linearly, test inputs — first declares the propellant settled) is reported
//! in data/reports/sensitivity_bond.json; a parameter whose ±20 % moves the
//! result by more than the ±3 % accuracy target is flagged needs_source, and
//! the flag must also appear in its vehicle.yaml note ("需來源").
//! Regenerate: UPDATE_SENSITIVITY=1 cargo test --release --test C61_settling_sensitivity
//! C80 (2026-12-04): the threshold is the NASA TN D-2267 analog 0.84, the
//! band a numerical debounce setting; Δρ and σ are liquid oxygen (NIST EOS).

use starship_core::fluid::settling::{try_bond_number, Settling, SettlingMonitor};

/// Acceleration ramp [m/s³] of the test burn: slow enough that the 1 ms time
/// grid is below 0.1 % of the settle time (about 4 s), checked below.
const RAMP: f64 = 1e-5;

fn yaml() -> serde_yaml::Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

/// Liquid-oxygen Δρ (liquid − vapour) and surface tension at the normal
/// boiling point from data/fluid_properties.yaml (NIST EOS via CoolProp, C80).
fn lox() -> (f64, f64) {
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/fluid_properties.yaml")).unwrap()).unwrap();
    let o = |k: &str| d["oxygen"][k]["value"].as_f64().unwrap();
    (o("liquid_density") - o("vapor_density"), o("surface_tension"))
}

/// Time [s] at which the monitor first reports Settled during a linear
/// acceleration ramp a(t) = RAMP·t (ramp and the radius L = 0.5 m are test
/// inputs; Δρ and σ are liquid oxygen, C80).
fn settle_time(threshold: f64, band: f64) -> f64 {
    let (drho, sigma) = lox();
    let mut m = SettlingMonitor::try_new(threshold, band, Settling::Unsettled).unwrap();
    let dt = 1e-3;
    for i in 0..10_000_000u64 {
        let t = i as f64 * dt;
        if m.try_update(try_bond_number(drho, RAMP * t, 0.5, sigma).unwrap()).unwrap() == Settling::Settled {
            return t;
        }
    }
    panic!("never settled");
}

#[test]
fn c61_bond_threshold_sensitivity() {
    let doc = yaml();
    let thr = doc["sim"]["settling_bond_threshold"]["value"].as_f64().unwrap();
    let band = doc["sim"]["settling_hysteresis_band"]["value"].as_f64().unwrap();
    let note = doc["sim"]["settling_bond_threshold"]["note"].as_str().unwrap();
    let t0 = settle_time(thr, band);
    assert!(1e-3 / t0 < 1e-3, "the time grid is {} of the settle time", 1e-3 / t0);
    let mut cases = Vec::new();
    for f in [0.8, 1.2] {
        let t = settle_time(thr * f, band);
        let rel = (t - t0) / t0;
        let needs = rel.abs() > 0.03;
        println!("C61: Bond threshold ×{f}: settle time {t:.3} s vs {t0:.3} s ({:+.1} %) needs_source = {needs}", 100.0 * rel);
        cases.push(serde_json::json!({
            "parameter": "sim.settling_bond_threshold", "factor": f, "value": thr * f,
            "relative_change": { "settle_time": rel }, "worst_abs_change": rel.abs(), "needs_source": needs
        }));
        if needs {
            assert!(note.contains("需來源"), "flagged parameter must say 需來源 in vehicle.yaml");
        }
    }
    let report = serde_json::json!({
        "generator": "tests/checkpoints/C61_settling_sensitivity.rs", "accuracy_target": 0.03,
        "nominal": { "settling_bond_threshold": thr, "settle_time_s": t0 }, "cases": cases
    });
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_bond.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_bond.json out of date");
}

/// Settle time of the same ramp, but with the Bond number and the switch-on
/// level supplied by the caller (used for the broken versions below).
/// None if it never settles within the same 10⁴ s horizon as `settle_time`.
fn settle_time_with(bond: impl Fn(f64, f64, f64, f64) -> f64, switch_on: f64) -> Option<f64> {
    let (drho, sigma) = lox();
    let dt = 1e-3;
    (0..10_000_000u64).map(|i| i as f64 * dt).find(|&t| bond(drho, RAMP * t, 0.5, sigma) > switch_on)
}

/// C129 part 2 (external audit 2026-12-05 §4.2 item 2): the ±20 % sweep alone
/// is a tautology for a linear ramp. The settle time itself is now checked
/// against an analytic value computed in this file, independent of core:
///   Bo(t) = Δρ · k t · L² / σ  (Bond number, definition as in
///   core/src/fluid/settling.rs and NASA TN D-2267's radius-based Bo),
///   Settled when Bo > Bo* (1 + band), so t* = Bo* (1 + band) σ / (Δρ k L²),
/// with k = RAMP and L = 0.5 m (test inputs). The simulated time is the
/// first grid time after t*, so t* ≤ t_sim < t* + dt (dt = 1 ms), and each
/// sweep case must match its own t*. Tolerance fixed before running: one dt.
/// Deliberately broken versions (as in C95) must leave that window.
#[test]
fn c61_settle_time_matches_analytic_ramp_crossing() {
    let doc = yaml();
    let thr = doc["sim"]["settling_bond_threshold"]["value"].as_f64().unwrap();
    let band = doc["sim"]["settling_hysteresis_band"]["value"].as_f64().unwrap();
    let (drho, sigma) = lox();
    let (k, l, dt) = (RAMP, 0.5, 1e-3);
    let analytic = |th: f64| th * (1.0 + band) * sigma / (drho * k * l * l);
    let inside = |t: f64, ts: f64| t >= ts && t < ts + dt;
    for f in [0.8, 1.0, 1.2] {
        let ts = analytic(thr * f);
        let t = settle_time(thr * f, band);
        println!("C61: threshold ×{f}: simulated {t:.4} s, analytic crossing {ts:.6} s");
        assert!(inside(t, ts), "×{f}: simulated {t} s outside [{ts}, {ts} + dt)");
    }
    let ts = analytic(thr);
    // Broken 1: Bond number with L instead of L².
    let b1 = settle_time_with(|d, a, l, s| d * a * l / s, thr * (1.0 + band));
    // Broken 2: switch-on at the bare threshold (hysteresis ignored).
    let b2 = settle_time_with(|d, a, l, s| d * a * l * l / s, thr);
    // Broken 3: σ and Δρ swapped.
    let b3 = settle_time_with(|d, a, l, s| s * a * l * l / d, thr * (1.0 + band));
    for (name, t) in [("L instead of L²", b1), ("no hysteresis", b2), ("σ and Δρ swapped", b3)] {
        println!("C61: broken ({name}) settles at {t:?} s vs analytic {ts:.6} s");
        assert!(t.map_or(true, |t| !inside(t, ts)), "broken settling ({name}) was not caught");
    }
}
