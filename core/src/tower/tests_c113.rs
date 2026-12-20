// C113 part 9 (Duet D-69): crate-internal tests for tower::supervisor.
//
// The first item carries #[cfg(test)] on purpose: the C73 literal audit
// (tests/checkpoints/C73_first_principle.test.ts) reads only the text before
// the first "#[cfg(test)]" of a file, and this file is only compiled for
// tests (it is included from mod.rs with `#[cfg(test)] mod tests_c113;`).
//
// Every phase transition of the supervisor gets at least one case:
//   Tracking → Closing → Captured            (no fault)
//   Tracking → Abort                         (damper self-test, tower sensor
//                                             timeout, broadcast timeout)
//   Closing  → Abort                         (close delay, stuck arm,
//                                             runaway arm: two-sided monitor)
//   any      → LateFault                     (fault seen after commit_margin)
//   Closing at arrival, arms not closed      (approach shorter than closing)
// plus the Abort / LateFault boundary at commit_margin from both sides, and
// the closing time against the closed form of a rate-limited first-order lag.
//
// Settings: the arm and supervisor numbers are synthetic test inputs for
// the state machine, 【非正規】. data/tower.yaml has no value for any of them
// (all `value: null`, status unverified), so these copy the stand-in numbers
// listed there only to keep the test in the same range; no physical claim
// rests on them. final_decel and arrival_speed are the sourced Flight 7
// values of the same file (measured.flight7_decel_final = 1.223 m/s²,
// measured.flight7_final_approach_speed = 0.53 m/s, official webcast overlay).
#[cfg(test)]
use super::supervisor::*;
use crate::math::ln;

const DT: f64 = 0.01;

fn settings() -> Settings {
    Settings {
        open_angle: 60.0,
        max_yaw_rate: 15.0,
        actuator_lag: 0.2,
        closed_tolerance: 1.0,
        damper_min_healthy: 0.6,
        tracking_error_limit: 3.0,
        sensor_timeout: 0.5,
        comm_timeout: 0.3,
        commit_margin: 1.0,
        approach_time: 12.0,
        final_decel: 1.223,
        arrival_speed: 0.53,
    }
}

fn at(fault: Fault, time: f64) -> Injection {
    Injection { fault, time }
}

fn none() -> Injection {
    at(Fault::None, f64::INFINITY)
}

/// Closing time of θ' = clamp(−θ/τ, −ω_max, ω_max) from θ0 down to θ_c,
/// continuous time: the rate limit holds while θ/τ > ω_max, i.e. down to
/// θ* = ω_max τ, taking (θ0 − θ*)/ω_max; then θ decays as e^{−t/τ},
/// taking τ ln(θ*/θ_c). (Needs θ_c < θ* < θ0, true here: 1 < 3 < 60.)
fn closing_time_closed_form(s: &Settings) -> f64 {
    let knee = s.max_yaw_rate * s.actuator_lag;
    assert!(s.closed_tolerance < knee && knee < s.open_angle);
    (s.open_angle - knee) / s.max_yaw_rate + s.actuator_lag * ln(knee / s.closed_tolerance)
}

/// Bound on |discrete − continuous| closing time, fixed before running:
/// the search stops on the 10 ms grid (≤ DT late), and explicit Euler on the
/// exponential tail multiplies θ by (1 − h/τ) per step instead of e^{−h/τ},
/// so the tail takes τ ln(θ*/θ_c) · (h/τ)/(−ln(1 − h/τ)) instead of
/// τ ln(θ*/θ_c): the difference is the second term below (≈ 5.5 ms here).
fn closing_time_bound(s: &Settings) -> f64 {
    let knee = s.max_yaw_rate * s.actuator_lag;
    let tail = s.actuator_lag * ln(knee / s.closed_tolerance);
    let r = DT / s.actuator_lag;
    DT + tail * (1.0 - r / -ln(1.0 - r)).abs()
}

#[test]
fn closing_time_matches_rate_limited_lag_closed_form() {
    let s = settings();
    let got = closing_time(&s);
    let want = closing_time_closed_form(&s); // 3.8 + 0.2 ln 3 = 4.0197 s
    let bound = closing_time_bound(&s);
    assert!((got - want).abs() <= bound, "closing {got} vs {want} ± {bound}");
    assert_eq!(try_closing_time(&s).unwrap(), got);
    // Counterexamples: rate limit only (θ0/ω_max = 4.0 s) and lag only
    // (τ ln(θ0/θ_c) = 0.82 s) are both outside the bound.
    let rate_only = s.open_angle / s.max_yaw_rate;
    let lag_only = s.actuator_lag * ln(s.open_angle / s.closed_tolerance);
    assert!((rate_only - want).abs() > bound, "rate-only {rate_only} not rejected");
    assert!((lag_only - want).abs() > bound);
}

#[test]
fn tracking_closing_captured_without_fault() {
    let s = settings();
    let o = run(&s, none());
    assert_eq!(o.phase, Phase::Captured);
    assert_eq!((o.abort_time, o.reason), (None, None));
    assert_eq!(o.commit_time, s.approach_time - closing_time(&s));
    // Contact speed equals the Flight 7 arrival speed by construction (only
    // the rounding of 1200 subtractions of decel·DT).
    assert!((o.contact_speed - s.arrival_speed).abs() <= 1e-12, "{}", o.contact_speed);
    // A fault that starts after arrival changes nothing.
    let late = run(&s, at(Fault::CommLoss, s.approach_time + 1.0));
    assert_eq!(late.phase, Phase::Captured);
}

/// Detection time: the last good sample is one step before the fault, so the
/// monitor trips between fault − DT + timeout and fault + timeout + DT.
fn assert_detected(o: &Outcome, start: f64, timeout: f64, reason: &str, phase: Phase) {
    let t = o.abort_time.expect("no abort");
    assert_eq!((o.phase, o.reason), (phase, Some(reason)), "{o:?}");
    assert!(t >= start + timeout - DT - 1e-9 && t <= start + timeout + DT + 1e-9, "{t} vs {start}+{timeout}");
}

#[test]
fn tracking_to_abort_on_each_monitor() {
    let s = settings();
    // Damper self-test at tracking start: below damper_min_healthy → abort on
    // the first sample.
    let o = run(&s, at(Fault::DamperFailure(0.3), 0.0));
    assert_eq!((o.phase, o.abort_time, o.reason), (Phase::Abort, Some(DT), Some("damper self-test failed")));
    assert_eq!(o.contact_speed, 0.0);
    // Healthy enough (≥ 0.6) or failing after the test: the self-test passes
    // (the supervisor only sees the test result).
    assert_eq!(run(&s, at(Fault::DamperFailure(0.8), 0.0)).phase, Phase::Captured);
    assert_eq!(run(&s, at(Fault::DamperFailure(0.3), 0.5)).phase, Phase::Captured);
    // Tower sensors stop at t = 2 s: abort once the data is older than 0.5 s.
    let o = run(&s, at(Fault::TowerSensorFailure, 2.0));
    assert_detected(&o, 2.0, s.sensor_timeout, "tower sensor data timeout", Phase::Abort);
    // Vehicle broadcast lost at t = 2 s: abort after 0.3 s.
    let o = run(&s, at(Fault::CommLoss, 2.0));
    assert_detected(&o, 2.0, s.comm_timeout, "vehicle broadcast lost", Phase::Abort);
    // All of these are before the commit time: still tracking.
    assert!(o.abort_time.unwrap() < o.commit_time);
}

#[test]
fn closing_to_abort_when_an_arm_does_not_follow() {
    let s = settings();
    let commit = s.approach_time - closing_time(&s);
    // The reference moves at ω_max from the commit on; an arm that does not
    // move falls behind by more than the 3° limit after 3/15 = 0.2 s, and a
    // runaway arm (2 ω_max) runs 3° ahead after the same 0.2 s.
    for fault in [Fault::CloseDelay(1.0), Fault::SingleArmStuck, Fault::RunawayArm] {
        let o = run(&s, at(fault, commit - 0.5));
        let t = o.abort_time.expect("no abort");
        assert_eq!((o.phase, o.reason), (Phase::Abort, Some("arm not following the closing command")), "{fault:?}");
        let lag = s.tracking_error_limit / s.max_yaw_rate;
        assert!(t > commit && (t - commit - lag).abs() <= 3.0 * DT, "{fault:?}: {t} vs {}", commit + lag);
    }
    // A close delay shorter than the tracking margin (0.1 s × 15°/s = 1.5° <
    // 3°) is tolerated by the monitor, but the commit time leaves no slack,
    // so the arms are still closing at arrival: Closing → arrival not closed.
    let o = run(&s, at(Fault::CloseDelay(0.1), commit));
    assert_eq!((o.phase, o.abort_time), (Phase::Closing, None), "{o:?}");
    assert_eq!(o.reason, Some("vehicle arrived with arms not closed"));
    // Before closing starts the arms hold at open: a stuck arm is not seen.
    let o = run(&s, at(Fault::SingleArmStuck, 1.0));
    assert!(o.abort_time.unwrap() >= commit);
}

#[test]
fn late_fault_after_commit_margin() {
    let s = settings();
    // Broadcast lost 0.5 s before arrival: detected 0.2 s before arrival,
    // inside the 1 s commit margin → LateFault, and the vehicle arrives at
    // the measured speed (the speed at the detection time, decelerated over
    // the remaining time).
    let o = run(&s, at(Fault::CommLoss, s.approach_time - 0.5));
    assert_detected(&o, s.approach_time - 0.5, s.comm_timeout, "vehicle broadcast lost", Phase::LateFault);
    assert!((o.contact_speed - s.arrival_speed).abs() <= 1e-9, "{}", o.contact_speed);
}

#[test]
fn abort_late_fault_boundary_at_commit_margin() {
    let s = settings();
    // Detection at approach − margin ± 0.1 s, from the broadcast timeout.
    let edge = s.approach_time - s.commit_margin - s.comm_timeout;
    let early = run(&s, at(Fault::CommLoss, edge - 0.1));
    let late = run(&s, at(Fault::CommLoss, edge + 0.1));
    assert_eq!(early.phase, Phase::Abort, "{early:?}");
    assert_eq!(late.phase, Phase::LateFault, "{late:?}");
    for o in [&early, &late] {
        let t = o.abort_time.unwrap();
        let want = if s.approach_time - t >= s.commit_margin { Phase::Abort } else { Phase::LateFault };
        assert_eq!(o.phase, want);
    }
    assert_eq!(early.contact_speed, 0.0);
    assert!(late.contact_speed > 0.0);
    // Scan the whole edge region step by step: the phase switches exactly
    // once, from Abort to LateFault, and always agrees with the rule.
    let mut switches = 0;
    let mut prev = Phase::Abort;
    for k in 0..=40 {
        let t0 = edge - 0.2 + k as f64 * DT;
        let o = run(&s, at(Fault::CommLoss, t0));
        let t = o.abort_time.unwrap();
        let want = if s.approach_time - t >= s.commit_margin { Phase::Abort } else { Phase::LateFault };
        assert_eq!(o.phase, want, "fault at {t0}, detected {t}");
        if o.phase != prev {
            switches += 1;
            prev = o.phase;
        }
    }
    assert_eq!((switches, prev), (1, Phase::LateFault));
}

#[test]
fn arrival_while_still_closing() {
    // Approach shorter than the closing time: the commit time is negative, the
    // arms close from the first sample and are still open at arrival. No
    // monitor trips (the healthy arms follow the reference exactly).
    let s = Settings { approach_time: 3.0, ..settings() };
    let o = run(&s, none());
    assert_eq!(o.phase, Phase::Closing);
    assert_eq!(o.reason, Some("vehicle arrived with arms not closed"));
    assert!(o.commit_time < 0.0 && o.abort_time.is_none());
    // Counterexample: one step more than the closing time is enough.
    let s2 = Settings { approach_time: closing_time(&settings()) + DT, ..settings() };
    assert_eq!(run(&s2, none()).phase, Phase::Captured);
}

#[test]
fn checked_entry_points() {
    let s = settings();
    for inj in [none(), at(Fault::CommLoss, 2.0), at(Fault::RunawayArm, 7.5)] {
        let a = try_run(&s, inj).unwrap();
        let b = run(&s, inj);
        assert_eq!((a.phase, a.abort_time, a.reason), (b.phase, b.abort_time, b.reason));
        assert_eq!((a.commit_time, a.contact_speed), (b.commit_time, b.contact_speed));
    }
    assert!(try_run(&Settings { actuator_lag: 0.0, ..s }, none()).is_err());
    assert!(try_run(&Settings { open_angle: 0.5, ..s }, none()).is_err());
    assert!(try_run(&s, at(Fault::CloseDelay(-1.0), 1.0)).is_err());
    assert!(try_run(&s, at(Fault::None, f64::NAN)).is_err());
}
