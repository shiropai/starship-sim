//! C140 — catalog bias terms read by the sensor model (Duet D-83).
//!
//! data/sensors.yaml gives each IMU sensor `bias_turn_on`, `bias_instability`,
//! `bias_allan_600s` and `bias_random_walk` (STIM377H TS1673 rev.6, Tables 5-3
//! and 5-5), and each tank pressure sensor `bias_turn_on` (Taber 2911 total
//! error band). `BiasedSensor::from_bias_spec` reads them. Pass (fixed before
//! the run):
//!  (1) bias0 is turn_on_sigma times a standard normal: over 4000 seeds the
//!      sample σ of bias0 is within 5 % of the catalog value (standard error
//!      1/√8000 = 1.1 %), the mean within 4 standard errors of 0, and σ_rw is
//!      the catalog `bias_random_walk`;
//!  (2) the random-walk bound reproduces the data sheet: the bias process
//!      simulated with K = bias_random_walk (1 s steps, 2000 clusters of 600 s)
//!      has a non-overlapping Allan deviation at τ = 600 s within 6 % of
//!      `bias_allan_600s` (σ(τ) = K√(τ/3), IEEE Std 952-1997 Annex C; standard
//!      error about 1.6 %). Counterexample: K from the bias instability (the
//!      Allan minimum), which review D-83-1 rules out, gives σ(600 s) 40 % low
//!      (gyro) and 17 % low (accelerometer) and is rejected by the same test;
//!  (3) the pressure bias is the whole ±1 % FSO band as a uniform bound,
//!      0.01 · range_max / √3 (relative 1e-5), recomputed here, and the
//!      pressure white noise is the 2003 Model 2911 output-noise bound
//!      (15 mV p-p over the 5 V full scale output, a = 7.5 mV, σ = a/√3;
//!      review D-83-2 R1, 【舊版規格書】【推導】), relative 1e-3; the static
//!      error band (±0.25 % FSO), a quasi-static envelope, is rejected as noise;
//!  (4) try_from_bias_spec rejects a negative or non-finite term and accepts
//!      the catalog terms.

use starship_core::sensors::{BiasSpec, BiasedSensor, Sensor, SensorSpec};

fn root(p: &str) -> String {
    format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), p)
}
fn catalog() -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(root("data/sensors.yaml")).unwrap()).unwrap()
}
fn sensor<'a>(doc: &'a serde_yaml::Value, id: &str) -> &'a serde_yaml::Value {
    doc["sensors"].as_sequence().unwrap().iter().find(|s| s["id"].as_str() == Some(id)).unwrap()
}
fn val(s: &serde_yaml::Value, k: &str) -> f64 {
    s[k]["value"].as_f64().unwrap_or_else(|| panic!("{}.{} has no value", s["id"].as_str().unwrap(), k))
}
const IMU: [&str; 4] = ["sh_imu_accel_axial", "sh_imu_rate_pitch", "ss_imu_accel_axial", "ss_imu_rate_roll"];
const PRESSURE: [&str; 4] = ["sh_lox_ullage_pressure", "sh_ch4_ullage_pressure", "ss_lox_ullage_pressure", "ss_ch4_ullage_pressure"];

fn inner(s: &serde_yaml::Value, seed: u64) -> Sensor {
    let spec = SensorSpec {
        sample_rate: val(s, "sample_rate"),
        noise_sigma: val(s, "noise_sigma"),
        latency: 0.0,
        quantum: 0.0,
        range_min: val(s, "range_min"),
        range_max: val(s, "range_max"),
    };
    Sensor::try_new(spec, seed).unwrap()
}
fn bias_spec(s: &serde_yaml::Value) -> BiasSpec {
    BiasSpec { turn_on_sigma: val(s, "bias_turn_on"), instability: val(s, "bias_instability"), random_walk: val(s, "bias_random_walk") }
}

/// Non-overlapping Allan deviation at τ = m·dt of the bias of `b`, stepped
/// `clusters · m` times by dt.
fn allan_of_bias(mut b: BiasedSensor, dt: f64, m: usize, clusters: usize) -> f64 {
    let mut means = Vec::with_capacity(clusters);
    for _ in 0..clusters {
        let mut acc = 0.0;
        for _ in 0..m {
            b.try_measure(0.0, dt).unwrap();
            acc += b.bias;
        }
        means.push(acc / m as f64);
    }
    let s: f64 = means.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
    (0.5 * s / (means.len() - 1) as f64).sqrt()
}

#[test]
fn c140_turn_on_bias_is_drawn_with_the_catalog_sigma() {
    let doc = catalog();
    for id in IMU {
        let s = sensor(&doc, id);
        let b = bias_spec(s);
        let n = 4000;
        let draws: Vec<f64> = (0..n).map(|k| BiasedSensor::try_from_bias_spec(inner(s, k), b, 1000 + k).unwrap()).map(|x| {
            assert_eq!(x.bias_rw, b.random_walk, "{id}: bias_rw");
            x.bias
        }).collect();
        let mean = draws.iter().sum::<f64>() / n as f64;
        let sd = (draws.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt();
        println!("C140 {id}: bias0 σ {sd:.6e} vs catalog {:.6e} ({:+.2} %), mean {mean:.2e}", b.turn_on_sigma, 100.0 * (sd / b.turn_on_sigma - 1.0));
        assert!((sd / b.turn_on_sigma - 1.0).abs() < 0.05, "{id}: σ {sd} vs {}", b.turn_on_sigma);
        assert!(mean.abs() < 4.0 * b.turn_on_sigma / (n as f64).sqrt(), "{id}: mean {mean}");
    }
}

#[test]
fn c140_random_walk_bound_reproduces_the_600_s_allan_deviation() {
    let doc = catalog();
    for id in ["ss_imu_rate_roll", "ss_imu_accel_axial"] {
        let s = sensor(&doc, id);
        let b = bias_spec(s);
        let target = val(s, "bias_allan_600s");
        let run = |k: f64| {
            let spec = BiasSpec { turn_on_sigma: 0.0, instability: b.instability, random_walk: k };
            allan_of_bias(BiasedSensor::try_from_bias_spec(inner(s, 7), spec, 11).unwrap(), 1.0, 600, 2000)
        };
        let got = run(b.random_walk);
        println!("C140 {id}: σ_A(600 s) {got:.6e} vs data sheet {target:.6e} ({:+.2} %)", 100.0 * (got / target - 1.0));
        assert!((got / target - 1.0).abs() < 0.06, "{id}: {got} vs {target}");
        // Counterexample (review D-83-1): K from the Allan minimum.
        let wrong = run(b.instability / (600.0f64 / 3.0).sqrt());
        println!("C140 {id}: counterexample K from bias instability: σ_A(600 s) {wrong:.6e} ({:+.2} %)", 100.0 * (wrong / target - 1.0));
        assert!((wrong / target - 1.0).abs() > 0.06, "{id}: the Allan-minimum K was not rejected");
    }
}

#[test]
fn c140_pressure_bias_is_the_whole_total_band() {
    let doc = catalog();
    for id in PRESSURE {
        let s = sensor(&doc, id);
        let want = 0.01 * val(s, "range_max") / 3f64.sqrt();
        let got = val(s, "bias_turn_on");
        assert!((got / want - 1.0).abs() < 1e-5, "{id}: {got} vs {want}");
        // Review D-83-2 R1: the white noise is the 2003 Model 2911 output-noise
        // bound, 15 mV peak to peak over the 5 V full scale output, taken as a
        // uniform bound a = 7.5 mV (sigma = a/sqrt 3), not the static error
        // band (a quasi-static envelope, Gemini G-18).
        let (noise_pp_v, fso_v) = (15e-3, 5.0);
        let want_noise = 0.5 * noise_pp_v / fso_v * val(s, "range_max") / 3f64.sqrt();
        let noise = val(s, "noise_sigma");
        assert!((noise / want_noise - 1.0).abs() < 1e-3, "{id}: noise {noise} vs {want_noise}");
        // Counterexample: the static error band (±0.25 % FSO) taken as noise.
        let static_band = 0.0025 * val(s, "range_max") / 3f64.sqrt();
        assert!((static_band / want_noise - 1.0).abs() > 1e-3, "{id}: the static band would pass");
        assert!((noise / static_band - 1.0).abs() > 1e-3, "{id}: noise is still the static band");
    }
}

#[test]
fn c140_try_from_bias_spec_rejects_bad_terms() {
    let doc = catalog();
    let s = sensor(&doc, "ss_imu_rate_roll");
    let ok = bias_spec(s);
    assert!(BiasedSensor::try_from_bias_spec(inner(s, 1), ok, 2).is_ok());
    for bad in [
        BiasSpec { turn_on_sigma: -1e-3, ..ok },
        BiasSpec { random_walk: -1e-9, ..ok },
        BiasSpec { instability: f64::NAN, ..ok },
        BiasSpec { random_walk: f64::INFINITY, ..ok },
    ] {
        assert!(BiasedSensor::try_from_bias_spec(inner(s, 1), bad, 2).is_err(), "{bad:?} accepted");
    }
}
