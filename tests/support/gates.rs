//! C82 part 3 — regression gates (review 1 P3-2).
//! A spec threshold that is far above the measured value cannot catch a
//! regression. Next to it each test also checks a regression gate of about
//! ten times the measured value, kept in data/regression_gates.yaml (one entry
//! per metric: spec threshold, value measured when the gate was set, gate).
//! Include with `#[path = "../support/gates.rs"] mod gates;`.
#![allow(dead_code)]

fn registry() -> serde_yaml::Value {
    let p = format!("{}/../data/regression_gates.yaml", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).expect("data/regression_gates.yaml")).unwrap()
}

/// Check |value| against the regression gate `name`; panics with the gate,
/// the spec threshold and the value measured when the gate was set.
pub fn gate(name: &str, value: f64) {
    let r = registry();
    let g = &r["gates"][name];
    let limit = g["gate"].as_f64().unwrap_or_else(|| panic!("regression gate {name} missing in data/regression_gates.yaml"));
    let spec = g["spec"].as_f64().unwrap();
    let was = g["actual"].as_f64().unwrap();
    println!("GATE {name}: {value:.3e} (gate {limit:.1e}, spec {spec:.1e}, set at {was:.3e})");
    assert!(value.abs() <= limit, "regression gate {name}: {value:e} > {limit:e} (spec {spec:e}; was {was:e} when the gate was set)");
}
