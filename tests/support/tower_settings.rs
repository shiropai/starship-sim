// Tower supervisor settings from data/tower.yaml (C32, C90). Unverified
// values are read from `placeholder` only because C32 is 待補依據 (spec §16.2).
use starship_core::tower::supervisor::Settings;

pub fn settings() -> Settings {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/tower.yaml")).unwrap();
    let d: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let v = |a: &str, b: &str| {
        assert_eq!(d[a][b]["status"].as_str(), Some("unverified"), "{a}.{b}");
        d[a][b]["placeholder"].as_f64().unwrap()
    };
    let m = |b: &str| {
        assert_eq!(d["measured"][b]["status"].as_str(), Some("sourced"));
        d["measured"][b]["value"].as_f64().unwrap()
    };
    Settings {
        open_angle: v("arms", "open_angle"),
        max_yaw_rate: v("arms", "max_yaw_rate"),
        actuator_lag: v("arms", "actuator_lag"),
        closed_tolerance: v("arms", "closed_tolerance"),
        damper_min_healthy: v("arms", "damper_min_healthy"),
        tracking_error_limit: v("supervisor", "tracking_error_limit"),
        sensor_timeout: v("supervisor", "sensor_timeout"),
        comm_timeout: v("supervisor", "comm_timeout"),
        commit_margin: v("supervisor", "commit_margin"),
        approach_time: v("scenario", "approach_time"),
        final_decel: m("flight7_decel_final"),
        arrival_speed: m("flight7_final_approach_speed"),
    }
}
