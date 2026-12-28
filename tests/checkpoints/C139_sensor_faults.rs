//! C139 part 1 — sensor faults: stuck, outlier, drift, dropout (spec §16.9;
//! Duet D-118). This part alone does not make C139 pass.
//!
//! Pass (this part only; it does not tick C139; dispatch pass conditions):
//! - the fault layer draws from its own stream: injecting faults on one
//!   sensor leaves every sensor's own readings (noise, bias) bit-identical;
//! - same seed, same inputs: bit-identical outputs;
//! - no active fault: output bit-identical to input (−0.0 included);
//! - each fault has a counterexample (the same run without it differs, and
//!   the fault's own signature is exact: drift r(t − t_on), stuck = the last
//!   reading before onset, outliers exactly ± A at rate p, dropouts at rate
//!   p, p = 0 a no-op);
//! - drift is separate from the D-83 in-spec bias: a BiasedSensor's output
//!   plus drift, not drift added to the bias;
//! - fault types against the D-44 anomaly catalog: only dropout has a related
//!   catalog type (loss_of_signal, data stops arriving); no catalog type is a
//!   stuck, outlier or drift sensor fault, and the catalog has no rates.

use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use starship_core::faults::sensor::{fault_stream_seed, Fault, FaultKind, SensorFaults};
use starship_core::sensors::{BiasedSensor, Sensor, SensorSpec};

const RATE: f64 = 100.0;

fn spec() -> SensorSpec {
    // Test sensor (not a catalog entry): 100 Hz, σ 0.01, no latency.
    SensorSpec { sample_rate: RATE, noise_sigma: 0.01, latency: 0.0, quantum: 0.0, range_min: -1.0e6, range_max: 1.0e6 }
}

fn truth(t: f64) -> f64 {
    10.0 + (0.7 * t).sin()
}

/// Readings of `sensor` at k/RATE for k < n, through `faults` if given.
fn run(sensor: &mut Sensor, faults: Option<&mut SensorFaults>, n: usize) -> (Vec<f64>, Vec<Option<f64>>) {
    let mut raw = Vec::with_capacity(n);
    let mut out = Vec::with_capacity(n);
    let mut faults = faults;
    for k in 0..n {
        let t = k as f64 / RATE;
        let r = sensor.try_measure(truth(t)).unwrap();
        raw.push(r);
        out.push(match faults.as_deref_mut() {
            Some(f) => f.try_apply(t, r).unwrap(),
            None => Some(r),
        });
    }
    (raw, out)
}

fn bits(v: &[Option<f64>]) -> Vec<Option<u64>> {
    v.iter().map(|x| x.map(f64::to_bits)).collect()
}

fn all_faults() -> Vec<Fault> {
    vec![
        Fault { kind: FaultKind::Drift { rate: 0.05 }, start: 2.0, end: 6.0 },
        Fault { kind: FaultKind::Outlier { probability: 0.2, amplitude: 3.0 }, start: 1.0, end: 4.0 },
        Fault { kind: FaultKind::Stuck { value: None }, start: 7.0, end: 8.0 },
        Fault { kind: FaultKind::Dropout { probability: 0.3 }, start: 5.0, end: 9.0 },
    ]
}

#[test]
fn c139_faults_do_not_touch_other_streams() {
    let (sa, sb) = (11u64, 12u64);
    // Run 1: no faults anywhere.
    let (raw_a0, _) = run(&mut Sensor::try_new(spec(), sa).unwrap(), None, 1000);
    let (raw_b0, _) = run(&mut Sensor::try_new(spec(), sb).unwrap(), None, 1000);
    // Run 2: all four faults on sensor A, interleaved with sensor B per sample.
    let mut a = Sensor::try_new(spec(), sa).unwrap();
    let mut b = Sensor::try_new(spec(), sb).unwrap();
    let mut fa = SensorFaults::try_new(all_faults(), fault_stream_seed(sa)).unwrap();
    let (mut raw_a1, mut raw_b1, mut out_a1) = (vec![], vec![], vec![]);
    for k in 0..1000 {
        let t = k as f64 / RATE;
        let ra = a.try_measure(truth(t)).unwrap();
        raw_a1.push(ra);
        out_a1.push(fa.try_apply(t, ra).unwrap());
        raw_b1.push(b.try_measure(truth(t)).unwrap());
    }
    let same = |x: &[f64], y: &[f64]| x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits());
    assert!(same(&raw_a0, &raw_a1), "sensor A's own readings must not change");
    assert!(same(&raw_b0, &raw_b1), "sensor B must not change");
    let changed = out_a1.iter().zip(&raw_a1).filter(|(o, r)| o.map(f64::to_bits) != Some(r.to_bits())).count();
    println!("C139: faults changed {changed} of 1000 samples of A; A raw and B bit-identical to the fault-free run");
    assert!(changed > 300);
    // The fault stream differs from the sensor's own stream.
    let (mut s, mut f) = (SplitMix64(sa), SplitMix64(fault_stream_seed(sa)));
    assert!((0..64).all(|_| s.next_u64() != f.next_u64()));
}

#[test]
fn c139_same_seed_is_bitwise_reproducible() {
    let go = || {
        let mut s = Sensor::try_new(spec(), 5).unwrap();
        let mut f = SensorFaults::try_new(all_faults(), fault_stream_seed(5)).unwrap();
        bits(&run(&mut s, Some(&mut f), 1000).1)
    };
    assert_eq!(go(), go());
    // Another fault seed gives another outlier and dropout pattern.
    let mut s = Sensor::try_new(spec(), 5).unwrap();
    let mut f = SensorFaults::try_new(all_faults(), fault_stream_seed(6)).unwrap();
    assert_ne!(bits(&run(&mut s, Some(&mut f), 1000).1), go());
}

#[test]
fn c139_no_active_fault_is_identity() {
    // Faults scheduled outside the run and an empty list: bit-identical,
    // including −0.0 and subnormals.
    let inputs = [0.0, -0.0, 1.0e-310, -3.5, 1.0e300, 7.25];
    for faults in [vec![], all_faults().into_iter().map(|f| Fault { start: f.start + 100.0, end: f.end + 100.0, ..f }).collect::<Vec<_>>()] {
        let mut l = SensorFaults::try_new(faults, 1).unwrap();
        for (k, &x) in inputs.iter().enumerate() {
            let y = l.try_apply(k as f64 * 0.01, x).unwrap().unwrap();
            assert_eq!(y.to_bits(), x.to_bits());
        }
    }
    // p = 0 outliers and dropouts are also a no-op.
    let mut l = SensorFaults::try_new(vec![Fault { kind: FaultKind::Outlier { probability: 0.0, amplitude: 5.0 }, start: 0.0, end: 10.0 }, Fault { kind: FaultKind::Dropout { probability: 0.0 }, start: 0.0, end: 10.0 }], 1).unwrap();
    for (k, &x) in inputs.iter().enumerate() {
        assert_eq!(l.try_apply(k as f64 * 0.01, x).unwrap().map(f64::to_bits), Some(x.to_bits()));
    }
}

fn single(kind: FaultKind, start: f64, end: f64) -> (Vec<f64>, Vec<Option<f64>>) {
    let mut s = Sensor::try_new(spec(), 3).unwrap();
    let mut f = SensorFaults::try_new(vec![Fault { kind, start, end }], fault_stream_seed(3)).unwrap();
    run(&mut s, Some(&mut f), 1000)
}

#[test]
fn c139_drift_exact_and_separate_from_bias() {
    let (raw, out) = single(FaultKind::Drift { rate: 0.05 }, 2.0, 6.0);
    for k in 0..1000 {
        let t = k as f64 / RATE;
        let d = out[k].unwrap() - raw[k];
        let expect = if (2.0..6.0).contains(&t) { 0.05 * (t - 2.0) } else { 0.0 };
        assert!((d - expect).abs() < 1e-12, "k {k}");
        if !(2.0..6.0).contains(&t) {
            assert_eq!(out[k].unwrap().to_bits(), raw[k].to_bits());
        }
    }
    // Counterexample: the drifted run is not the sensor's run.
    assert!(out.iter().zip(&raw).any(|(o, r)| (o.unwrap() - r).abs() > 0.1));
    // D-83 bias: the layer acts on the BiasedSensor's output; the bias
    // generator and bias value are the same with and without the drift.
    let mk = || BiasedSensor::try_new(Sensor::try_new(spec(), 9).unwrap(), 0.2, 0.001, 19).unwrap();
    let (mut b0, mut b1) = (mk(), mk());
    let mut f = SensorFaults::try_new(vec![Fault { kind: FaultKind::Drift { rate: 0.05 }, start: 2.0, end: 6.0 }], fault_stream_seed(9)).unwrap();
    for k in 0..1000 {
        let t = k as f64 / RATE;
        let r0 = b0.try_measure(truth(t), 1.0 / RATE).unwrap();
        let r1 = b1.try_measure(truth(t), 1.0 / RATE).unwrap();
        let o = f.try_apply(t, r1).unwrap().unwrap();
        assert_eq!(r0.to_bits(), r1.to_bits());
        assert_eq!(b0.bias.to_bits(), b1.bias.to_bits());
        let expect = if (2.0..6.0).contains(&t) { 0.05 * (t - 2.0) } else { 0.0 };
        assert!((o - r1 - expect).abs() < 1e-12);
    }
    println!("C139: drift = 0.05 (t − 2) exactly on [2, 6) s; BiasedSensor bias unchanged by the drift layer");
}

#[test]
fn c139_stuck_holds_the_last_reading() {
    let (raw, out) = single(FaultKind::Stuck { value: None }, 7.0, 8.0);
    let k0 = 700;
    let held = raw[k0 - 1];
    for k in k0..800 {
        assert_eq!(out[k].unwrap().to_bits(), held.to_bits());
    }
    // Counterexample: the sensor itself moves over the window.
    let span = raw[k0..800].iter().fold(f64::MIN, |m, &x| m.max(x)) - raw[k0..800].iter().fold(f64::MAX, |m, &x| m.min(x));
    assert!(span > 0.05);
    for k in 800..1000 {
        assert_eq!(out[k].unwrap().to_bits(), raw[k].to_bits());
    }
    // A given stuck value (Balaban et al.: loss of signal is C = 0).
    let (_, out0) = single(FaultKind::Stuck { value: Some(0.0) }, 7.0, 8.0);
    assert!(out0[k0..800].iter().all(|x| *x == Some(0.0)));
    println!("C139: stuck holds {held:.6} for 100 samples while the sensor spans {span:.4}");
}

#[test]
fn c139_outlier_rate_and_size() {
    let p = 0.2;
    let mut s = Sensor::try_new(spec(), 4).unwrap();
    let mut f = SensorFaults::try_new(vec![Fault { kind: FaultKind::Outlier { probability: p, amplitude: 3.0 }, start: 0.0, end: f64::INFINITY }], fault_stream_seed(4)).unwrap();
    let n = 200_000;
    let mut hits = 0usize;
    let mut pos = 0usize;
    for k in 0..n {
        let t = k as f64 / RATE;
        let r = s.try_measure(truth(t)).unwrap();
        let o = f.try_apply(t, r).unwrap().unwrap();
        if o.to_bits() != r.to_bits() {
            let d = o - r;
            assert!((d.abs() - 3.0).abs() < 1e-12, "outlier must be exactly ±A");
            hits += 1;
            if d > 0.0 {
                pos += 1;
            }
        }
    }
    let mean = p * n as f64;
    let sd = (n as f64 * p * (1.0 - p)).sqrt();
    println!("C139: outliers {hits} of {n} (expected {mean} ± {sd:.1}), positive {pos}");
    assert!((hits as f64 - mean).abs() < 5.0 * sd);
    let half = hits as f64 / 2.0;
    assert!((pos as f64 - half).abs() < 5.0 * (hits as f64 * 0.25).sqrt());
}

#[test]
fn c139_dropout_rate() {
    let (_, out) = single(FaultKind::Dropout { probability: 1.0 }, 5.0, 9.0);
    assert!(out[500..900].iter().all(|x| x.is_none()));
    assert!(out[..500].iter().chain(&out[900..]).all(|x| x.is_some()));
    let p = 0.3;
    let mut s = Sensor::try_new(spec(), 8).unwrap();
    let mut f = SensorFaults::try_new(vec![Fault { kind: FaultKind::Dropout { probability: p }, start: 0.0, end: f64::INFINITY }], fault_stream_seed(8)).unwrap();
    let n = 200_000;
    let lost = (0..n).filter(|&k| {
        let t = k as f64 / RATE;
        let r = s.try_measure(truth(t)).unwrap();
        f.try_apply(t, r).unwrap().is_none()
    }).count();
    let mean = p * n as f64;
    let sd = (n as f64 * p * (1.0 - p)).sqrt();
    println!("C139: dropouts {lost} of {n} (expected {mean} ± {sd:.1})");
    assert!((lost as f64 - mean).abs() < 5.0 * sd);
}

#[test]
fn c139_catalog_has_no_sensor_fault_rates() {
    let p = format!("{}/../data/reference/anomalies/catalog.yaml", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&p).unwrap();
    let cat: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let recs: Vec<&serde_yaml::Value> = cat["flights"].as_sequence().expect("flights").iter().flat_map(|f| f["anomalies"].as_sequence().into_iter().flatten()).collect();
    let types = |r: &serde_yaml::Value| -> Vec<String> { r["types"].as_sequence().into_iter().flatten().filter_map(|t| t.as_str().map(str::to_string)).collect() };
    // Dropout's nearest catalog type is loss_of_signal (data stops arriving).
    let lost: Vec<&str> = recs.iter().filter(|r| types(r).iter().any(|t| t == "loss_of_signal")).filter_map(|r| r["id"].as_str()).collect();
    assert!(!lost.is_empty());
    // No catalog type is a stuck, outlier or drift sensor fault.
    let all: std::collections::BTreeSet<String> = recs.iter().flat_map(|r| types(r)).collect();
    for w in ["stuck", "drift", "outlier", "spike", "sensor"] {
        assert!(all.iter().all(|t| !t.contains(w)), "catalog type mentions {w}: map it in D-118");
    }
    // And no record carries a fault rate.
    let low = text.to_lowercase();
    for w in ["failure rate", "fault rate", "per flight hour", "mtbf"] {
        assert!(!low.contains(w), "catalog mentions {w}: update D-118's scenario-only note");
    }
    println!("C139: catalog: {} records, {} with loss_of_signal; types {:?}", recs.len(), lost.len(), all);
}

#[test]
fn c139_illegal_inputs() {
    let bad = |k: FaultKind, s: f64, e: f64| SensorFaults::try_new(vec![Fault { kind: k, start: s, end: e }], 1).err();
    assert!(matches!(bad(FaultKind::Dropout { probability: 1.5 }, 0.0, 1.0), Some(InputError::OutOfDomain(_))));
    assert!(matches!(bad(FaultKind::Outlier { probability: -0.1, amplitude: 1.0 }, 0.0, 1.0), Some(InputError::OutOfDomain(_))));
    assert!(matches!(bad(FaultKind::Outlier { probability: 0.1, amplitude: -1.0 }, 0.0, 1.0), Some(InputError::OutOfDomain(_))));
    assert!(matches!(bad(FaultKind::Drift { rate: f64::NAN }, 0.0, 1.0), Some(InputError::NotFinite(_))));
    assert!(matches!(bad(FaultKind::Drift { rate: 1.0 }, 1.0, 1.0), Some(InputError::OutOfDomain(_))));
    assert!(matches!(bad(FaultKind::Stuck { value: Some(f64::INFINITY) }, 0.0, 1.0), Some(InputError::NotFinite(_))));
    assert!(matches!(bad(FaultKind::Stuck { value: None }, f64::NEG_INFINITY, 1.0), Some(InputError::NotFinite(_))));
    // A failed apply leaves the layer unchanged.
    let mut l = SensorFaults::try_new(vec![Fault { kind: FaultKind::Drift { rate: 1.0e308 }, start: 0.0, end: 10.0 }, Fault { kind: FaultKind::Dropout { probability: 0.5 }, start: 0.0, end: 10.0 }], 2).unwrap();
    let before = l.clone();
    assert!(matches!(l.try_apply(5.0, 1.0e308), Err(InputError::NonFiniteResult(_))));
    assert_eq!(format!("{l:?}"), format!("{before:?}"));
    assert!(matches!(l.try_apply(f64::NAN, 1.0), Err(InputError::NotFinite(_))));
}
