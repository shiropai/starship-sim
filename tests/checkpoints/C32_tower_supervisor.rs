//! C32 — Tower arm state machine: five tower-end faults (spec §13.3, §6.5).
//! Pass: for each injected fault — close delay (0.5, 1, 2 s), single arm
//! stuck, damper failure, tower sensor failure, communication loss — the
//! supervisor aborts (wave-off) at least `commit_margin` before arrival
//! (review 16 R16-2: "no contact after the abort" and the damper's physical
//! effect need a divert and contact model and move to C128 / C36); with no
//! fault the vehicle is captured and the contact speed is reported next to
//! the Flight 7 observed lower bound of the hard-impact limit (ruling 20). All settings are
//! values from data/tower.yaml (C90: the supervisor no longer sees the fault
//! or its time; contact speed comes from the measured Flight 7 final
//! descent).
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::supervisor::{closing_time, run, Fault, Injection, Phase};

#[path = "../support/tower_settings.rs"]
mod tower_settings;
use tower_settings::settings;

#[test]
fn c32_nominal_catch() {
    let s = settings();
    let o = run(&s, Injection { fault: Fault::None, time: f64::INFINITY });
    // Ruling 20: no hard-impact limit has a source; the contact speed is
    // reported next to the Flight 7 observed lower bound of that limit.
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/tower.yaml")).unwrap()).unwrap();
    let bound = d["measured"]["observed_successful_contact_speed"]["value"].as_f64().unwrap();
    println!("C32: nominal → {:?}, contact {:.3} m/s; Flight 7 successful contact {bound:.2} m/s (lower bound of the hard-impact limit), difference {:+.3} m/s", o.phase, o.contact_speed, o.contact_speed - bound);
    assert_eq!(o.phase, Phase::Captured);
}

#[test]
fn c32_every_tower_fault_aborts_safely() {
    let s = settings();
    let commit = s.approach_time - closing_time(&s);
    // Damper at 20 % of nominal: test input (the failure case), not a model value.
    let cases: Vec<(&str, Fault, f64)> = vec![
        ("close delay 0.5 s", Fault::CloseDelay(0.5), commit),
        ("close delay 1 s", Fault::CloseDelay(1.0), commit),
        ("close delay 2 s", Fault::CloseDelay(2.0), commit),
        ("single arm stuck", Fault::SingleArmStuck, commit),
        ("single arm stuck early", Fault::SingleArmStuck, 1.0),
        ("runaway arm", Fault::RunawayArm, commit),
        ("damper failure", Fault::DamperFailure(0.2), 0.0),
        ("tower sensor failure", Fault::TowerSensorFailure, 3.0),
        ("tower sensor failure late", Fault::TowerSensorFailure, commit + 0.5),
        ("communication loss", Fault::CommLoss, 3.0),
        ("communication loss while closing", Fault::CommLoss, commit + 0.5),
    ];
    for (name, f, at) in cases {
        let o = run(&s, Injection { fault: f, time: at });
        let lead = s.approach_time - o.abort_time.unwrap_or(f64::NAN);
        println!("C32: {name:<34} → {:?} at {:?} s ({lead:.2} s before arrival): {}", o.phase, o.abort_time, o.reason.unwrap_or("-"));
        assert_eq!(o.phase, Phase::Abort, "{name} did not abort");
        assert!(lead >= s.commit_margin, "{name}: abort only {lead:.2} s before arrival");
    }
}
