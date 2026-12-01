//! Simulated sensor model (spec §13.7, C54).
//!
//! reading(t) = clamp( quantize( truth(t − latency) + noise ), range )
//! Noise is zero-mean Gaussian (Box–Muller on SplitMix64), fully determined by
//! the seed. Sampling happens at the sensor's own rate; between samples the
//! last reading is held. All parameters come from data/sensors.yaml (design).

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
    next_sample_t: f64,
    last: Option<f64>,
}

impl Sensor {
    pub fn new(spec: SensorSpec, seed: u64) -> Self {
        assert!(spec.sample_rate > 0.0 && spec.noise_sigma >= 0.0 && spec.range_min < spec.range_max);
        Self { spec, rng: SplitMix64(seed), spare: None, delay: VecDeque::new(), next_sample_t: 0.0, last: None }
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
    pub fn measure(&mut self, truth: f64) -> f64 {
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
    /// before the first sample).
    pub fn update(&mut self, t: f64, truth: f64) -> Option<f64> {
        if t + 1e-12 >= self.next_sample_t {
            self.last = Some(self.measure(truth));
            self.next_sample_t += 1.0 / self.spec.sample_rate;
        }
        self.last
    }
}
