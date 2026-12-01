//! C32 — Tower arm state machine: five tower-end faults (spec §13.3, §6.5).
//! Pass: for each injected fault — close delay (0.5, 1, 2 s), single arm
//! stuck, damper failure, tower sensor failure, communication loss — the
//! supervisor aborts (wave-off) at least `commit_margin` before arrival, so
//! there is no arm–vehicle contact at all; with no fault the vehicle is
//! captured with a contact speed below `hard_impact_speed`. All settings are
//! design values from data/tower.yaml.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use starship_core::tower::supervisor::{run, Fault, Phase, Settings};

fn settings() -> Settings {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/tower.yaml")).unwrap();
    let d: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let v = |a: &str, b: &str| {
        assert_eq!(d[a][b]["status"].as_str(), Some("unverified"));
        d[a][b]["value"].as_f64().or(d[a][b]["placeholder"].as_f64()).unwrap()
    };
    Settings {
        open_angle: v("arms", "open_angle"),
        max_yaw_rate: v("arms", "max_yaw_rate"),
        actuator_lag: v("arms", "actuator_lag"),
        damper_min_healthy: v("arms", "damper_min_healthy"),
        tracking_error_limit: v("supervisor", "tracking_error_limit"),
        sensor_timeout: v("supervisor", "sensor_timeout"),
        comm_timeout: v("supervisor", "comm_timeout"),
        commit_margin: v("supervisor", "commit_margin"),
        hard_impact_speed: v("supervisor", "hard_impact_speed"),
        approach_time: v("scenario", "approach_time"),
    }
}

#[test]
fn c32_nominal_catch() {
    let s = settings();
    let o = run(&s, Fault::None, f64::INFINITY, 0.0);
    println!("C32: nominal → {:?}, contact {:.2} m/s (limit {})", o.phase, o.contact_speed, s.hard_impact_speed);
    assert_eq!(o.phase, Phase::Captured);
    assert!(o.contact_speed <= s.hard_impact_speed);
}

#[test]
fn c32_every_tower_fault_aborts_safely() {
    let s = settings();
    let commit = s.approach_time - starship_core::tower::supervisor::closing_time(&s);
    let cases: Vec<(&str, Fault, f64, f64)> = vec![
        ("close delay 0.5 s", Fault::CloseDelay, commit, 0.5),
        ("close delay 1 s", Fault::CloseDelay, commit, 1.0),
        ("close delay 2 s", Fault::CloseDelay, commit, 2.0),
        ("single arm stuck", Fault::SingleArmStuck, commit, 0.0),
        ("single arm stuck early", Fault::SingleArmStuck, 1.0, 0.0),
        ("damper failure", Fault::DamperFailure, 0.0, 0.0),
        ("tower sensor failure", Fault::TowerSensorFailure, 3.0, 0.0),
        ("tower sensor failure late", Fault::TowerSensorFailure, commit + 0.5, 0.0),
        ("communication loss", Fault::CommLoss, 3.0, 0.0),
        ("communication loss while closing", Fault::CommLoss, commit + 0.5, 0.0),
    ];
    for (name, f, at, delay) in cases {
        let o = run(&s, f, at, delay);
        let lead = s.approach_time - o.abort_time.unwrap_or(f64::NAN);
        println!("C32: {name:<34} → {:?} at {:?} s ({lead:.2} s before arrival): {}", o.phase, o.abort_time, o.reason.unwrap_or("-"));
        assert_eq!(o.phase, Phase::Abort, "{name} did not abort");
        assert!(lead >= s.commit_margin, "{name}: abort only {lead:.2} s before arrival");
        assert_eq!(o.contact_speed, 0.0, "{name}: contact happened");
    }
}
