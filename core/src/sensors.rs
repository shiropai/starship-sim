//! Simulated sensor model (spec §13.7, C54).
//!
//! reading(t) = clamp( quantize( truth(t − latency) + noise ), range )
//! Noise is zero-mean Gaussian (Box–Muller on SplitMix64), fully determined by
//! the seed. Sampling happens at the sensor's own rate; between samples the
//! last reading is held. All parameters come from data/sensors.yaml (design).
//!
//! Model limit (C93 S-1, zero-order hold of the truth): the simulator hands
//! the sensor one truth value per physics step. When the sensor is faster than
//! the physics step (e.g. 1200 Hz against 1 ms steps), every sample taken in
//! the same step sees that same truth and differs only by its noise. The error
//! this adds to a sample is bounded by how much the signal changes within one
//! step: |e| ≤ max|d truth/dt| · Δt_physics (for 1 ms steps, 10⁻³ s times the
//! signal's largest rate of change). This is a limit of the 1 ms physics step,
//! not of the sampling schedule.

use crate::determinism::SplitMix64;
use crate::math::{cos, ln};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
pub struct SensorSpec {
    pub sample_rate: f64,
    pub noise_sigma: f64,
    /// Measurement latency [s], realised as a whole number of samples.
    pub latency: f64,
    /// Quantisation step (0 = none).
    pub quantum: f64,
    pub range_min: f64,
    pub range_max: f64,
}

#[derive(Clone, Debug)]
pub struct Sensor {
    pub spec: SensorSpec,
    rng: SplitMix64,
    spare: Option<f64>,
    delay: VecDeque<f64>,
    /// Index of the next sample to take.
    next_k: u64,
    last: Option<f64>,
}

impl Sensor {
    pub fn new(spec: SensorSpec, seed: u64) -> Self {
        assert!(spec.sample_rate > 0.0 && spec.noise_sigma >= 0.0 && spec.range_min < spec.range_max);
        Self { spec, rng: SplitMix64(seed), spare: None, delay: VecDeque::new(), next_k: 0, last: None }
    }

    fn gaussian(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        // Box–Muller; u1 in (0, 1].
        let u1 = 1.0 - (self.rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        let u2 = (self.rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        let r = (-2.0 * ln(u1)).sqrt();
        let a = 2.0 * core::f64::consts::PI * u2;
        self.spare = Some(r * crate::math::sin(a));
        r * cos(a)
    }

    /// One measurement of `truth` (no sampling-rate logic), used per sample.
    ///
    /// Panics on a negative or non-finite latency (C93 S-2): it used to be
    /// rounded to 0 samples and accepted silently.
    pub fn measure(&mut self, truth: f64) -> f64 {
        assert!(
            self.spec.latency >= 0.0 && self.spec.latency.is_finite(),
            "sensor latency must be finite and ≥ 0 s, got {}",
            self.spec.latency
        );
        let lag = (self.spec.latency * self.spec.sample_rate).round() as usize;
        self.delay.push_back(truth);
        let delayed = if self.delay.len() > lag { self.delay.pop_front().unwrap() } else { *self.delay.front().unwrap() };
        let mut v = delayed;
        if self.spec.noise_sigma > 0.0 {
            v += self.spec.noise_sigma * self.gaussian();
        }
        if self.spec.quantum > 0.0 {
            v = (v / self.spec.quantum).round() * self.spec.quantum;
        }
        v.clamp(self.spec.range_min, self.spec.range_max)
    }

    /// Feed the simulator truth at time `t`; returns the held reading (None
    /// before the first sample). The tolerance absorbs the rounding of a `t`
    /// built as steps × dt.
    pub fn update(&mut self, t: f64, truth: f64) -> Option<f64> {
        let k_due = ((t + 1e-12) * self.spec.sample_rate).floor();
        if k_due >= 0.0 {
            self.take_due(k_due as u64, truth);
        }
        self.last
    }

    /// Integer schedule: feed the truth at physics step `step` of a fixed-step
    /// simulation running `steps_per_second` steps per second. Sample k is due
    /// at the first step n with n ≥ k · steps_per_second / sample_rate. Exact
    /// (no tolerance) while step · sample_rate is an integer below 2^53, which
    /// holds for every rate in data/sensors.yaml (whole hertz).
    pub fn update_step(&mut self, step: u64, steps_per_second: u64, truth: f64) -> Option<f64> {
        assert!(steps_per_second > 0);
        let k_due = (step as f64 * self.spec.sample_rate / steps_per_second as f64).floor() as u64;
        self.take_due(k_due, truth);
        self.last
    }

    /// Take every sample from `next_k` through `k_due` with the current truth.
    fn take_due(&mut self, k_due: u64, truth: f64) {
        if k_due < self.next_k {
            return;
        }
        let lag = (self.spec.latency * self.spec.sample_rate).round() as u64;
        let n = (k_due - self.next_k + 1).min(lag + 1);
        for _ in 0..n {
            self.last = Some(self.measure(truth));
        }
        self.next_k = k_due + 1;
    }

    /// Number of samples the schedule has passed (taken or skipped after a gap).
    pub fn samples_due(&self) -> u64 {
        self.next_k
    }
}
