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
/// acceleration ramp a(t) = 1e−3 t m/s² (ramp and the radius L = 0.5 m are
/// test inputs; Δρ and σ are liquid oxygen, C80).
fn settle_time(threshold: f64, band: f64) -> f64 {
    let (drho, sigma) = lox();
    let mut m = SettlingMonitor::try_new(threshold, band, Settling::Unsettled).unwrap();
    let dt = 1e-3;
    for i in 0..10_000_000u64 {
        let t = i as f64 * dt;
        if m.try_update(try_bond_number(drho, 1e-3 * t, 0.5, sigma).unwrap()).unwrap() == Settling::Settled {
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
