//! Tower-side catch supervisor (spec §6.5, C32).
//!
//! Phases: Tracking → Closing → Captured, or → Abort (arms commanded open and
//! a wave-off sent to the vehicle, which then diverts — no contact). Every
//! 10 ms the supervisor runs its health monitors while the catch can still be
//! called off:
//!   * tower radar/lidar data age      (tower sensor failure)
//!   * vehicle broadcast age            (communication loss)
//!   * pre-arrival damper self-test     (damper failure)
//!   * arm angle vs the expected closing profile (stuck arm, delayed close)
//! The commit time is the latest moment the arms must start closing
//! (arrival − closing time). All thresholds are design values (data/tower.yaml).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Tracking,
    Closing,
    Captured,
    Abort,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    /// Arms respond late by the given delay.
    CloseDelay,
    /// One arm cannot move.
    SingleArmStuck,
    /// Damper at 20 % of nominal damping.
    DamperFailure,
    /// Tower radar/lidar gives no data; only the vehicle broadcast remains.
    TowerSensorFailure,
    /// Vehicle broadcast lost; arms freeze at their last command.
    CommLoss,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub open_angle: f64,
    pub max_yaw_rate: f64,
    pub actuator_lag: f64,
    pub damper_min_healthy: f64,
    pub tracking_error_limit: f64,
    pub sensor_timeout: f64,
    pub comm_timeout: f64,
    pub commit_margin: f64,
    pub hard_impact_speed: f64,
    pub approach_time: f64,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub phase: Phase,
    pub abort_time: Option<f64>,
    pub commit_time: f64,
    /// Arm–vehicle contact speed [m/s] (0 when the vehicle waved off).
    pub contact_speed: f64,
    pub reason: Option<&'static str>,
}

/// Time the arms need to close from fully open (rate limit + lag settling).
pub fn closing_time(s: &Settings) -> f64 {
    s.open_angle / s.max_yaw_rate + 3.0 * s.actuator_lag
}

/// Run one approach with `fault` injected at `fault_time` (`close_delay` is
/// used by `CloseDelay`).
pub fn run(s: &Settings, fault: Fault, fault_time: f64, close_delay: f64) -> Outcome {
    let dt = 0.01;
    let commit = s.approach_time - closing_time(s);
    let damper = if fault == Fault::DamperFailure { 0.2 } else { 1.0 };
    let (mut ang_l, mut ang_r) = (s.open_angle, s.open_angle);
    let (mut cmd_l, mut cmd_r) = (s.open_angle, s.open_angle);
    let mut phase = Phase::Tracking;
    let mut last_sensor = 0.0f64;
    let mut last_comm = 0.0f64;
    let mut damper_checked = false;
    let mut closing_started: Option<f64> = None;
    let steps = ((s.approach_time + 3.0) / dt) as usize;
    for k in 0..=steps {
        let t = k as f64 * dt;
        let active = t >= fault_time;
        if !(active && fault == Fault::TowerSensorFailure) {
            last_sensor = t;
        }
        if !(active && fault == Fault::CommLoss) {
            last_comm = t;
        }
        if phase == Phase::Tracking && t >= commit {
            phase = Phase::Closing;
            closing_started = Some(t);
        }
        let target = if phase == Phase::Closing { 0.0 } else { s.open_angle };
        if !(active && fault == Fault::CommLoss) {
            cmd_l = target;
            cmd_r = target;
        }
        // Actuators: first-order lag with a rate limit, plus the arm faults.
        let step = |ang: f64, cmd: f64| ang + ((cmd - ang) / s.actuator_lag).clamp(-s.max_yaw_rate, s.max_yaw_rate) * dt;
        let delayed = active && fault == Fault::CloseDelay && t < fault_time + close_delay;
        if !delayed {
            ang_l = step(ang_l, cmd_l);
            if !(active && fault == Fault::SingleArmStuck) {
                ang_r = step(ang_r, cmd_r);
            }
        }
        // Health monitors.
        let mut fail: Option<&'static str> = None;
        if t - last_sensor > s.sensor_timeout {
            fail = Some("tower sensor data timeout");
        }
        if t - last_comm > s.comm_timeout {
            fail = Some("vehicle broadcast lost");
        }
        if !damper_checked && t >= fault_time.max(0.0) {
            damper_checked = true;
            if damper < s.damper_min_healthy {
                fail = Some("damper self-test failed");
            }
        }
        if let Some(t0) = closing_started {
            // Expected angle if the arms follow the rate-limited command.
            let expected = (s.open_angle - s.max_yaw_rate * (t - t0 - s.actuator_lag).max(0.0)).max(0.0);
            if ang_l - expected > s.tracking_error_limit || ang_r - expected > s.tracking_error_limit {
                fail = Some("arm not following the closing command");
            }
        }
        if let Some(reason) = fail {
            return Outcome { phase: Phase::Abort, abort_time: Some(t), commit_time: commit, contact_speed: 0.0, reason: Some(reason) };
        }
        if t >= s.approach_time {
            let closed = ang_l < 1.0 && ang_r < 1.0;
            let speed = if closed { 0.2 / damper } else { 3.0 };
            return Outcome {
                phase: if closed { Phase::Captured } else { phase },
                abort_time: None,
                commit_time: commit,
                contact_speed: speed,
                reason: if closed { None } else { Some("vehicle arrived with arms not closed") },
            };
        }
    }
    unreachable!()
}
