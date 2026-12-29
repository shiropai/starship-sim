//! C90 (P0 part) — tower supervisor without fake physics (spec §16.9 C90;
//! external audit, supervisor verification #6). Each test reproduces one
//! reported defect of the old supervisor and fails on it.
//! Pass: (1) the supervisor cannot see the fault time: the same fault
//! injected at two times before closing is detected after the same delay
//! (to one 10 ms step); (2) the contact speed is the integrated vehicle
//! descent; its start speed is chosen so that it returns the measured
//! Flight 7 final approach speed at arrival, so equality with that value
//! (to 1e−9 m/s) holds BY CONSTRUCTION and is only a check of the
//! integration, not a prediction (review 16 R16-2); it is not a written-in
//! 0.2 m/s; a LateFault reports the arrival speed; (3) the tracking monitor is two-sided: an arm running
//! ahead of the command aborts; (4) commit_margin is used by the supervisor:
//! a fault after the last wave-off time gives LateFault; there is no abort
//! on predicted contact speed (ruling 20: the limit has no source), so a
//! fast approach is still captured and its speed reported; (5) the closed
//! tolerance is a setting, not a literal 1.0. Supervisor settings here are
//! test inputs (C90 may not read stand-in numbers of unverified values).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::supervisor::{closing_time, run, Fault, Injection, Phase, Settings};

/// Test inputs for the supervisor logic (C90 is in progress and may not read
/// unverified stand-in numbers, spec §16.2); the vehicle descent uses the
/// sourced Flight 7 measurements from tower.yaml.
fn settings() -> Settings {
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/tower.yaml")).unwrap()).unwrap();
    let m = |b: &str| {
        assert_eq!(d["measured"][b]["status"].as_str(), Some("sourced"));
        d["measured"][b]["value"].as_f64().unwrap()
    };
    Settings {
        open_angle: 40.0,
        max_yaw_rate: 10.0,
        actuator_lag: 0.3,
        closed_tolerance: 2.0,
        damper_min_healthy: 0.5,
        tracking_error_limit: 4.0,
        sensor_timeout: 0.4,
        comm_timeout: 0.4,
        commit_margin: 1.5,
        approach_time: 15.0,
        final_decel: m("flight7_decel_final"),
        arrival_speed: m("flight7_final_approach_speed"),
    }
}

#[test]
fn c90_supervisor_does_not_read_the_fault_time() {
    let s = settings();
    for f in [Fault::TowerSensorFailure, Fault::CommLoss] {
        let d: Vec<f64> = [2.0, 4.0].iter().map(|&t0| run(&s, Injection { fault: f, time: t0 }).abort_time.unwrap() - t0).collect();
        println!("C90: {f:?}: detection delay {:.3} s / {:.3} s", d[0], d[1]);
        assert!((d[0] - d[1]).abs() <= 0.0101);
    }
}

#[test]
fn c90_contact_speed_comes_from_the_descent() {
    let s = settings();
    let o = run(&s, Injection { fault: Fault::None, time: f64::INFINITY });
    assert_eq!(o.phase, Phase::Captured);
    assert!((o.contact_speed - s.arrival_speed).abs() < 1e-9, "{}", o.contact_speed);
    assert_ne!(o.contact_speed, 0.2);
    // A different (test) arrival speed changes the contact speed.
    let s2 = Settings { arrival_speed: 0.4, ..s };
    let o2 = run(&s2, Injection { fault: Fault::None, time: f64::INFINITY });
    assert!((o2.contact_speed - 0.4).abs() < 1e-9);
    println!("C90: contact speed {:.3} m/s (Flight 7 final approach {:.3} m/s)", o.contact_speed, s.arrival_speed);
}

#[test]
fn c90_arm_running_ahead_aborts() {
    let s = settings();
    let commit = s.approach_time - closing_time(&s);
    let o = run(&s, Injection { fault: Fault::RunawayArm, time: commit });
    println!("C90: runaway arm → {:?}: {:?}", o.phase, o.reason);
    assert_eq!(o.phase, Phase::Abort);
    assert_eq!(o.reason, Some("arm not following the closing command"));
}

#[test]
fn c90_commit_margin_used_and_no_speed_abort() {
    let s = settings();
    let late = run(&s, Injection { fault: Fault::CommLoss, time: s.approach_time - 0.5 * s.commit_margin });
    println!("C90: comm loss {:.2} s before arrival → {:?}", 0.5 * s.commit_margin, late.phase);
    assert_eq!(late.phase, Phase::LateFault);
    // Review 16 R16-2: the vehicle still arrives; the contact speed is the arrival speed.
    assert!((late.contact_speed - s.arrival_speed).abs() < 1e-9, "{}", late.contact_speed);
    let fast = Settings { arrival_speed: 3.0, ..s };
    let o = run(&fast, Injection { fault: Fault::None, time: f64::INFINITY });
    assert_eq!(o.phase, Phase::Captured);
    assert!((o.contact_speed - 3.0).abs() < 1e-9);
}

#[test]
fn c90_closed_tolerance_from_data() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/tower/supervisor.rs")).unwrap();
    assert!(!src.contains("< 1.0"), "literal closed threshold back in the supervisor");
    let s = settings();
    let tight = Settings { closed_tolerance: 0.5 * s.closed_tolerance, ..s };
    assert!(closing_time(&tight) > closing_time(&s));
}
