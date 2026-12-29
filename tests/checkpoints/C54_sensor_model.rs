//! C54 — Sensor model: truth + noise, latency, quantisation (spec §13.7).
//! Pass: with noise, latency and quantisation off the reading equals the truth
//! (error < 1e−12); with noise on, the Monte Carlo mean error and standard
//! deviation fall inside their 95 % confidence intervals for the configured σ;
//! latency delays by exactly the configured samples; the same seed reproduces
//! the readings bit for bit and a different seed does not. Every sensor in
//! data/sensors.yaml builds a valid model.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use starship_core::determinism::SplitMix64;
use unwrapped::sensors::{Readings, Sensor, SensorSpec};

fn spec(sigma: f64, latency: f64, quantum: f64) -> SensorSpec {
    SensorSpec { sample_rate: 100.0, noise_sigma: sigma, latency, quantum, range_min: -1e9, range_max: 1e9 }
}

#[test]
fn c54_ideal_sensor_returns_truth() {
    let mut s = Sensor::new(spec(0.0, 0.0, 0.0), 1);
    let mut rng = SplitMix64(7);
    let mut worst = 0.0f64;
    for _ in 0..10_000 {
        let truth = 1e5 * rng.next_signed();
        worst = worst.max((s.measure(truth) - truth).abs());
    }
    assert!(worst < 1e-12, "ideal sensor error {worst}");
}

#[test]
fn c54_noise_statistics_in_95_percent_ci() {
    let sigma = 2.5;
    let n = 200_000;
    let mut s = Sensor::new(spec(sigma, 0.0, 0.0), 42);
    let (mut sum, mut sum2) = (0.0f64, 0.0f64);
    for i in 0..n {
        let truth = 300.0 + (i % 17) as f64;
        let e = s.measure(truth) - truth;
        sum += e;
        sum2 += e * e;
    }
    let nf = n as f64;
    let mean = sum / nf;
    let std = ((sum2 - nf * mean * mean) / (nf - 1.0)).sqrt();
    let ci_mean = 1.96 * sigma / nf.sqrt();
    let ci_std = 1.96 / (2.0 * (nf - 1.0)).sqrt(); // relative, large-N approximation
    println!("C54: mean error {mean:+.4e} (95 % CI ±{ci_mean:.3e}); std {std:.5} vs σ {sigma} (rel {:+.2e}, CI ±{ci_std:.2e})", std / sigma - 1.0);
    assert!(mean.abs() < ci_mean);
    assert!((std / sigma - 1.0).abs() < ci_std);
}

#[test]
fn c54_latency_quantisation_and_saturation() {
    let mut s = Sensor::new(SensorSpec { sample_rate: 100.0, noise_sigma: 0.0, latency: 0.03, quantum: 0.5, range_min: 0.0, range_max: 10.0 }, 3);
    let truths = [1.1, 2.2, 3.3, 4.4, 5.6, 20.0, -3.0];
    let out: Vec<f64> = truths.iter().map(|&t| s.measure(t)).collect();
    // 3-sample latency (first readings hold the oldest available), 0.5 quanta, clamp to [0, 10].
    assert_eq!(out, vec![1.0, 1.0, 1.0, 1.0, 2.0, 3.5, 4.5]);
    let mut s2 = Sensor::new(SensorSpec { sample_rate: 100.0, noise_sigma: 0.0, latency: 0.0, quantum: 0.0, range_min: 0.0, range_max: 10.0 }, 3);
    assert_eq!((s2.measure(20.0), s2.measure(-3.0)), (10.0, 0.0));
}

#[test]
fn c54_sample_and_hold_at_sensor_rate() {
    let mut s = Sensor::new(spec(0.0, 0.0, 0.0), 1);
    let mut changes = 0;
    let mut last = None;
    for i in 0..1000 {
        let t = i as f64 * 1e-3; // 1 kHz simulation, 100 Hz sensor
        let r = s.update(t, t);
        if r != last {
            changes += 1;
            last = r;
        }
    }
    assert_eq!(changes, 100);
}

#[test]
fn c54_seed_reproducibility() {
    let run = |seed| {
        let mut s = Sensor::new(spec(1.0, 0.01, 0.0), seed);
        (0..1000).map(|i| s.measure(i as f64).to_bits()).collect::<Vec<u64>>()
    };
    assert_eq!(run(9), run(9));
    assert_ne!(run(9), run(10));
}

#[test]
fn c54_every_catalog_sensor_builds() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/sensors.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let list = doc["sensors"].as_sequence().unwrap();
    for (i, s) in list.iter().enumerate() {
        let v = |k: &str| s[k]["value"].as_f64().or(s[k]["placeholder"].as_f64()).unwrap();
        let mut m = Sensor::new(
            SensorSpec { sample_rate: v("sample_rate"), noise_sigma: v("noise_sigma"), latency: 0.0, quantum: 0.0, range_min: v("range_min"), range_max: v("range_max") },
            i as u64,
        );
        let mid = 0.5 * (v("range_min") + v("range_max"));
        let r = m.measure(mid);
        assert!(r >= v("range_min") && r <= v("range_max"));
    }
    println!("C54: {} catalog sensors instantiated", list.len());
}
