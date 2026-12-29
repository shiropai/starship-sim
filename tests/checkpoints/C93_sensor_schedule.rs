//! C93 — Sensor sampling schedule without time drift (spec §16.9 C93;
//! external audit 2026-12-05 #13: `Sensor::update` added 1/rate to a running
//! time, drifted, and burst-sampled after a skipped interval).
//! Pass (exact, fixed before running): for every sample rate in
//! data/sensors.yaml, over 10⁶ steps of 1 ms the reading held after step n is
//! the truth of the step at which the latest due sample came due,
//! k = ⌊n·rate/1000⌋ at step ⌈k·1000/rate⌉ (integer arithmetic), with zero
//! mismatches, both through the integer API (`update_step`) and through the
//! time API (`update`, t = n·PHYSICS_DT as the simulator builds it); a sensor
//! faster than the step keeps its latency in samples; after a gap the next
//! call inside the same sample interval does not sample again. On the old
//! schedule the time API fails: a 100 Hz sensor holds a sample one step late
//! from 24.32 s on, a 1200 Hz sensor with a 10 ms latency shows the truth of
//! 12 steps ago instead of 10.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::sensors::{Readings, Sensor, SensorSpec};
use starship_core::PHYSICS_DT;

const STEPS: u64 = 1_000_000;
const STEP_HZ: u64 = 1000;

fn rates() -> Vec<u64> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/sensors.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let mut out = Vec::new();
    collect(&doc, &mut out);
    out.sort();
    out.dedup();
    assert!(out.len() >= 3, "sample rates found: {out:?}");
    out
}

fn collect(v: &serde_yaml::Value, out: &mut Vec<u64>) {
    if let Some(m) = v.as_mapping() {
        for (k, x) in m {
            if k.as_str() == Some("sample_rate") {
                if let Some(r) = x["value"].as_f64() {
                    assert_eq!(r.fract(), 0.0, "non-integer rate {r}: the exact schedule needs whole hertz");
                    out.push(r as u64);
                }
            }
            collect(x, out);
        }
    } else if let Some(s) = v.as_sequence() {
        for x in s {
            collect(x, out);
        }
    }
}

fn sensor(rate: u64, latency: f64) -> Sensor {
    Sensor::new(SensorSpec { sample_rate: rate as f64, noise_sigma: 0.0, latency, quantum: 0.0, range_min: -1e18, range_max: 1e18 }, 1)
}

/// Step at which sample k comes due: ⌈k·1000/rate⌉.
fn due_step(k: u64, rate: u64) -> u64 {
    (k * STEP_HZ).div_ceil(rate)
}

/// Expected held reading after step n with a latency of `lag` samples and truth = step index.
fn expected(n: u64, rate: u64, lag: u64) -> f64 {
    let k = n * rate / STEP_HZ;
    due_step(k.saturating_sub(lag), rate) as f64
}

fn mismatches(rate: u64, latency: f64, time_api: bool) -> (u64, Option<(u64, f64, f64)>) {
    let mut s = sensor(rate, latency);
    let lag = (latency * rate as f64).round() as u64;
    let (mut bad, mut first) = (0, None);
    for n in 0..STEPS {
        let r = if time_api { s.update(n as f64 * PHYSICS_DT, n as f64) } else { s.update_step(n, STEP_HZ, n as f64) }.unwrap();
        let e = expected(n, rate, lag);
        if r != e {
            bad += 1;
            first.get_or_insert((n, r, e));
        }
    }
    assert_eq!(s.samples_due(), (STEPS - 1) * rate / STEP_HZ + 1, "rate {rate}: samples counted");
    (bad, first)
}

#[test]
fn c93_integer_schedule_has_zero_error_after_a_million_steps() {
    for rate in rates() {
        for time_api in [false, true] {
            let (bad, first) = mismatches(rate, 0.0, time_api);
            println!("C93: {rate} Hz, {} API: {bad} of {STEPS} steps hold the wrong sample (first {first:?})", if time_api { "time" } else { "step" });
            assert_eq!(bad, 0, "{rate} Hz: first mismatch (step, held, expected) {first:?}");
        }
    }
}

#[test]
fn c93_fast_sensor_keeps_latency_in_samples() {
    // 1200 Hz (data/sensors.yaml) is faster than the 1 kHz step; a 10 ms latency is 12 samples.
    for time_api in [false, true] {
        let (bad, first) = mismatches(1200, 0.01, time_api);
        assert_eq!(bad, 0, "first mismatch (step, held, expected) {first:?}");
    }
}

#[test]
fn c93_no_burst_after_a_gap() {
    let mut s = sensor(100, 0.0);
    assert_eq!(s.update(0.0, 1.0), Some(1.0));
    // 5 s without calls (a paused tab), then two calls inside one 10 ms sample interval.
    assert_eq!(s.update(5.0, 2.0), Some(2.0));
    assert_eq!(s.update(5.001, 3.0), Some(2.0), "sampled again before the next sample was due");
    assert_eq!(s.update(5.01, 4.0), Some(4.0));
    assert_eq!(s.samples_due(), 502);
}

#[test]
fn c93_old_running_sum_schedule_is_caught() {
    // The schedule this checkpoint replaced, kept here as the broken reference:
    // add 1/rate to the next sample time at each sample.
    let rate = 100u64;
    let mut next_t = 0.0f64;
    let mut held = None;
    let mut bad = 0u64;
    for n in 0..STEPS {
        let t = n as f64 * PHYSICS_DT;
        if t + 1e-12 >= next_t {
            held = Some(n as f64);
            next_t += 1.0 / rate as f64;
        }
        if held.unwrap() != expected(n, rate, 0) {
            bad += 1;
        }
    }
    println!("C93: old running-sum schedule at {rate} Hz: {bad} of {STEPS} steps hold the wrong sample");
    assert!(bad > 0, "the drift check would not catch the old schedule");
}

/// C93 S-2: a negative or non-finite latency is an error. The old code
/// rounded it to 0 samples (`as usize` saturates) and measured silently.
#[test]
fn c93_negative_or_nan_latency_is_rejected() {
    for bad in [-0.010, -1e-9, f64::NAN, f64::INFINITY] {
        let r = std::panic::catch_unwind(|| {
            let mut s = sensor(50, bad);
            s.measure(1.0)
        });
        assert!(r.is_err(), "latency {bad} was accepted");
    }
    // A valid latency still measures.
    let mut s = sensor(50, 0.020);
    assert!(s.measure(1.0).is_finite());
}
