//! Tower-side catch supervisor (spec §6.5, C32; rewritten for C90).
//!
//! The run is split into a truth plant and the supervisor (external audit
//! §1, supervisor verification #6). The plant holds the arms, the damper,
//! the sensors, the vehicle broadcast, the vehicle's final descent and any
//! injected fault. The supervisor only sees what a tower computer would see
//! every 10 ms: the time stamps of the latest tower-sensor sample and
//! vehicle broadcast, both arm angles, the vehicle descent speed (from the
//! tower sensors, or from the broadcast when they fail) and the result of a
//! damper self-test run once at tracking start. It never reads the fault or
//! its time.
//!
//! Phases: Tracking → Closing → Captured, or → Abort (arms commanded open and
//! a wave-off sent to the vehicle, which then diverts — no contact). A
//! fault detected later than `commit_margin` before arrival can no longer be
//! waved off; the outcome is then `LateFault`.
//!
//! Contact speed: the vehicle descends with the constant deceleration of the
//! measured Flight 7 final approach (tower.yaml measured.flight7_decel_final)
//! and reaches the catch point at `approach_time` with the measured final
//! approach speed (measured.flight7_final_approach_speed). The start speed
//! is chosen so that the integration returns exactly that measured value at
//! arrival: the contact speed equals the Flight 7 measurement BY
//! CONSTRUCTION (review 16 R16-2), it is not a prediction, and it is only
//! reported: the
//! hard-impact limit has no source, so there is no abort on predicted
//! contact speed (supervisor ruling 20). Every threshold comes from
//! data/tower.yaml.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Tracking,
    Closing,
    Captured,
    Abort,
    /// A fault was detected after the last time a wave-off was possible.
    LateFault,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    None,
    /// Both arms start responding late by the given delay [s].
    CloseDelay(f64),
    /// The right arm cannot move.
    SingleArmStuck,
    /// The damper has the given fraction of its nominal damping.
    DamperFailure(f64),
    /// Tower radar/lidar gives no data; only the vehicle broadcast remains.
    TowerSensorFailure,
    /// Vehicle broadcast lost; arms freeze at their last command.
    CommLoss,
    /// The right arm ignores its rate limit and moves twice as fast (runs
    /// ahead of the command profile).
    RunawayArm,
}

/// A fault and the time it starts (plant only).
#[derive(Clone, Copy, Debug)]
pub struct Injection {
    pub fault: Fault,
    pub time: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub open_angle: f64,
    pub max_yaw_rate: f64,
    pub actuator_lag: f64,
    /// Arms count as closed below this angle [deg].
    pub closed_tolerance: f64,
    pub damper_min_healthy: f64,
    pub tracking_error_limit: f64,
    pub sensor_timeout: f64,
    pub comm_timeout: f64,
    pub commit_margin: f64,
    pub approach_time: f64,
    /// Vehicle deceleration during the final descent [m/s²].
    pub final_decel: f64,
    /// Vehicle speed at the catch point [m/s].
    pub arrival_speed: f64,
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

const DT: f64 = 0.01;
/// Guard on simulated time [s]: closing-time search stops here (arms that
/// never close are a configuration error), and a checked run refuses an
/// approach longer than this (C113, Duet D-08: the step count would not fit).
const MAX_T: f64 = 1e4;

/// One actuator step: first-order lag with a rate limit.
fn actuator(ang: f64, cmd: f64, s: &Settings) -> f64 {
    ang + ((cmd - ang) / s.actuator_lag).clamp(-s.max_yaw_rate, s.max_yaw_rate) * DT
}

/// Time the healthy arms need to go from fully open to `closed_tolerance`,
/// found by running the actuator model (no settling rule of thumb).
pub(crate) fn closing_time(s: &Settings) -> f64 {
    closing_time_within_guard(s).expect("arms never close")
}

/// The closing-time search; None when the arms are not closed by `MAX_T`.
fn closing_time_within_guard(s: &Settings) -> Option<f64> {
    let mut ang = s.open_angle;
    let mut t = 0.0;
    while ang >= s.closed_tolerance {
        ang = actuator(ang, 0.0, s);
        t += DT;
        if !(t < MAX_T) {
            return None;
        }
    }
    Some(t)
}

/// Supervisor view of one 10 ms sample.
struct Measurement {
    t: f64,
    last_sensor: f64,
    last_comm: f64,
    ang_l: f64,
    ang_r: f64,
    /// Result of the damper self-test run at tracking start (review 16 R16-2:
    /// the supervisor sees the test result, not the damper's true state).
    damper_self_test_ok: bool,
}

struct Supervisor {
    phase: Phase,
    commit: f64,
    closing_started: Option<f64>,
    /// Healthy-arm reference driven by the same command (model following).
    reference: f64,
}

impl Supervisor {
    /// Returns a failure reason, if any monitor trips.
    fn monitor(&mut self, s: &Settings, m: &Measurement) -> Option<&'static str> {
        if !m.damper_self_test_ok {
            return Some("damper self-test failed");
        }
        if m.t - m.last_sensor > s.sensor_timeout {
            return Some("tower sensor data timeout");
        }
        if m.t - m.last_comm > s.comm_timeout {
            return Some("vehicle broadcast lost");
        }
        if self.closing_started.is_some() {
            // Two-sided: an arm lagging or running ahead of the reference.
            if (m.ang_l - self.reference).abs() > s.tracking_error_limit || (m.ang_r - self.reference).abs() > s.tracking_error_limit {
                return Some("arm not following the closing command");
            }
        }
        None
    }
}

/// Run one approach with an injected plant fault.
pub(crate) fn run(s: &Settings, inj: Injection) -> Outcome {
    let commit = s.approach_time - closing_time(s);
    let damper = match inj.fault {
        Fault::DamperFailure(f) => f,
        _ => 1.0,
    };
    let mut sup = Supervisor { phase: Phase::Tracking, commit, closing_started: None, reference: s.open_angle };
    // Plant state.
    let (mut ang_l, mut ang_r) = (s.open_angle, s.open_angle);
    let (mut cmd_l, mut cmd_r) = (s.open_angle, s.open_angle);
    let (mut last_sensor, mut last_comm) = (0.0f64, 0.0f64);
    // Vehicle speed: chosen at tracking start so that constant deceleration
    // brings it to the measured arrival speed at approach_time.
    let mut v = s.arrival_speed + s.final_decel * s.approach_time;
    let steps = (s.approach_time / DT).round() as usize;
    // Damper self-test at tracking start: the plant measures the damping
    // fraction once; a fault starting later is not seen (its physics belongs
    // to the contact model, C128 / C36).
    let damper_self_test_ok = !(inj.time <= 0.0 && damper < s.damper_min_healthy);
    for k in 1..=steps {
        let t = k as f64 * DT;
        let active = t >= inj.time;
        // Plant: sensors, broadcast, vehicle, arms.
        if !(active && inj.fault == Fault::TowerSensorFailure) {
            last_sensor = t;
        }
        if !(active && inj.fault == Fault::CommLoss) {
            last_comm = t;
        }
        v -= s.final_decel * DT;
        // Supervisor: phase logic and command (sent unless the link is down).
        if sup.phase == Phase::Tracking && t >= sup.commit {
            sup.phase = Phase::Closing;
            sup.closing_started = Some(t);
        }
        let target = if sup.phase == Phase::Closing { 0.0 } else { s.open_angle };
        sup.reference = actuator(sup.reference, target, s);
        if !(active && inj.fault == Fault::CommLoss) {
            cmd_l = target;
            cmd_r = target;
        }
        let delayed = matches!(inj.fault, Fault::CloseDelay(d) if active && t < inj.time + d);
        if !delayed {
            ang_l = actuator(ang_l, cmd_l, s);
            if active && inj.fault == Fault::RunawayArm {
                let fast = Settings { max_yaw_rate: 2.0 * s.max_yaw_rate, ..*s };
                ang_r = actuator(ang_r, cmd_r, &fast);
            } else if !(active && inj.fault == Fault::SingleArmStuck) {
                ang_r = actuator(ang_r, cmd_r, s);
            }
        }
        let m = Measurement { t, last_sensor, last_comm, ang_l, ang_r, damper_self_test_ok };
        if let Some(reason) = sup.monitor(s, &m) {
            let phase = if s.approach_time - t >= s.commit_margin { Phase::Abort } else { Phase::LateFault };
            // A late fault cannot be waved off: the vehicle arrives anyway, so
            // report the speed at arrival (review 16 R16-2), with the arms not
            // fully closed. After an abort the vehicle diverts; there is no
            // divert model yet, so 0 means "no contact modelled" (C128 / C36).
            let contact = if phase == Phase::Abort { 0.0 } else { v - s.final_decel * (s.approach_time - t) };
            return Outcome { phase, abort_time: Some(t), commit_time: commit, contact_speed: contact, reason: Some(reason) };
        }
    }
    let closed = ang_l < s.closed_tolerance && ang_r < s.closed_tolerance;
    Outcome {
        phase: if closed { Phase::Captured } else { sup.phase },
        abort_time: None,
        commit_time: commit,
        contact_speed: v,
        reason: if closed { None } else { Some("vehicle arrived with arms not closed") },
    }
}

// ---- C113 part 2 (Duet D-08): checked entry points --------------------------
// Same `try_*` pattern as D-06; the error type is the crate's existing
// `InputError` (crate::check). Every domain below follows from the
// formulas in this file or from the meaning given in the field's own doc:
// * actuator: (cmd − ang) / actuator_lag, clamped to ±max_yaw_rate
//   → actuator_lag > 0, max_yaw_rate > 0;
// * the lag approaches the command only asymptotically, so "closed" needs
//   closed_tolerance > 0, and the arms start open: open_angle > closed_tolerance;
// * monitors compare elapsed times and errors with limits
//   → tracking_error_limit, sensor_timeout, comm_timeout > 0, commit_margin ≥ 0;
// * damper_min_healthy is a fraction of nominal damping → ≥ 0;
// * approach_time > 0, and ≤ MAX_T so that the step count is bounded;
// * arrival_speed is a speed → ≥ 0; final_decel only has to be finite;
// * a fault's delay ≥ 0 and damping fraction ≥ 0; its start time not NaN.
use crate::check::{finite, non_negative, positive, InputError};

impl Settings {
    /// Check every field (see the list above).
    pub fn check(&self) -> Result<(), InputError> {
        finite("open_angle", self.open_angle)?;
        positive("max_yaw_rate", self.max_yaw_rate)?;
        positive("actuator_lag", self.actuator_lag)?;
        positive("closed_tolerance", self.closed_tolerance)?;
        if !(self.open_angle > self.closed_tolerance) {
            return Err(InputError::OutOfDomain("open_angle"));
        }
        non_negative("damper_min_healthy", self.damper_min_healthy)?;
        positive("tracking_error_limit", self.tracking_error_limit)?;
        positive("sensor_timeout", self.sensor_timeout)?;
        positive("comm_timeout", self.comm_timeout)?;
        non_negative("commit_margin", self.commit_margin)?;
        positive("approach_time", self.approach_time)?;
        if !(self.approach_time <= MAX_T) {
            return Err(InputError::OutOfDomain("approach_time"));
        }
        finite("final_decel", self.final_decel)?;
        non_negative("arrival_speed", self.arrival_speed)?;
        Ok(())
    }
}

impl Injection {
    /// Check the fault's start time and parameter (see the list above).
    pub fn check(&self) -> Result<(), InputError> {
        // ±∞ is a legal start time: +∞ means "no fault" (C32, C90 pass it),
        // −∞ "from the start". Only NaN, which no comparison accepts, is refused.
        if self.time.is_nan() {
            return Err(InputError::NotFinite("time"));
        }
        match self.fault {
            Fault::CloseDelay(d) => non_negative("fault.delay", d),
            Fault::DamperFailure(f) => non_negative("fault.damping_fraction", f),
            _ => Ok(()),
        }
    }
}

/// Checked `closing_time`: valid settings, and arms that close within the
/// `MAX_T` guard (where `closing_time` panics).
pub fn try_closing_time(s: &Settings) -> Result<f64, InputError> {
    s.check()?;
    closing_time_within_guard(s).ok_or(InputError::NonFiniteResult("closing_time"))
}

/// Checked `run`: valid settings and injection, arms that can close; the
/// outcome's times and speed must be finite. Legal results are those of `run`.
pub fn try_run(s: &Settings, inj: Injection) -> Result<Outcome, InputError> {
    try_closing_time(s)?;
    inj.check()?;
    let o = run(s, inj);
    let times = [o.commit_time, o.contact_speed, o.abort_time.unwrap_or(0.0)];
    if times.iter().all(|x| x.is_finite()) { Ok(o) } else { Err(InputError::NonFiniteResult("run")) }
}

