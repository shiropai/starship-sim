//! C139 part 1 (Duet D-118): out-of-specification sensor faults layered on
//! the output of a sensor: stuck, outlier (wild point), drift and dropout.
//!
//! Fault behaviours follow the categories of E. Balaban, A. Saxena, P. Bansal,
//! K. F. Goebel, S. Curran, "Modeling, Detection, and Disambiguation of Sensor
//! Faults for Aerospace Applications", NASA Ames Research Center, preprint for
//! IEEE Sensors Journal, 2009 (NTRS 20090033812), PDF p. 2:
//! - drift: "a time varying offset", Y_f = X + δ(t) (+ noise), "generally,
//!   only linear drifts have been modeled"; here δ = r (t − t_on);
//! - stuck: a hard fault where "sensor output is stuck at a constant value",
//!   Y_f = C (+ noise); here C is the last delivered reading before onset, or
//!   a value the caller gives;
//! - outlier: an intermittent, "deviations from normal readings appear and
//!   disappear several times ... the frequency of such signatures is
//!   generally random"; here each sample in the window deviates by ± A with
//!   probability p;
//! - dropout: samples that never arrive (the paper's Table 1 "dropout");
//!   here a sample in the window is lost with probability p (p = 1: all lost).
//!
//! Drift here is the out-of-spec failure. It is separate from the in-spec
//! bias and bias random walk of `sensors::BiasedSensor` (D-83) and is never
//! added to them: it acts on the reading the sensor already produced.
//!
//! The windows, rates, probabilities and amplitudes are scenario inputs: the
//! Starship anomaly catalog (data/reference/anomalies, D-44) gives no sensor
//! fault rates.
//!
//! Random draws come from the fault layer's own SplitMix64 (the core's PRNG,
//! `determinism::SplitMix64`), so injecting faults never consumes a draw from
//! a sensor's noise or bias generator. `fault_stream_seed` derives that
//! generator's seed from a sensor's seed. With no fault active the layer
//! returns the input reading unchanged, bit for bit.

use crate::check::{finite, non_negative, InputError};
use crate::determinism::SplitMix64;

/// Tag mixed into a sensor seed to give the fault stream ("FAULTS" + 1).
pub const FAULT_STREAM: u64 = 0x4641_554C_5453_0001;

/// Seed of the fault generator for a sensor seeded with `sensor_seed`: one
/// SplitMix64 output of `sensor_seed ^ FAULT_STREAM`, so the two streams
/// start from different states.
pub fn fault_stream_seed(sensor_seed: u64) -> u64 {
    SplitMix64(sensor_seed ^ FAULT_STREAM).next_u64()
}

/// What a fault does to a reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FaultKind {
    /// Output frozen at `value`, or at the last delivered reading before
    /// onset when `value` is None.
    Stuck { value: Option<f64> },
    /// Each sample deviates by ± `amplitude` (random sign) with probability
    /// `probability`.
    Outlier { probability: f64, amplitude: f64 },
    /// Linear drift `rate` [unit/s] since the fault's start.
    Drift { rate: f64 },
    /// Each sample is lost with probability `probability`.
    Dropout { probability: f64 },
}

/// One fault active on [start, end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fault {
    pub kind: FaultKind,
    /// Onset time [s] (finite).
    pub start: f64,
    /// End time [s] (> start; `f64::INFINITY` = never clears).
    pub end: f64,
}

impl Fault {
    fn check(&self) -> Result<(), InputError> {
        finite("fault start", self.start)?;
        if !(self.end > self.start) {
            return Err(InputError::OutOfDomain("fault end must be after its start"));
        }
        let prob = |p: f64| -> Result<(), InputError> {
            non_negative("probability", p)?;
            if p > 1.0 {
                return Err(InputError::OutOfDomain("probability > 1"));
            }
            Ok(())
        };
        match self.kind {
            FaultKind::Stuck { value } => {
                if let Some(v) = value {
                    finite("stuck value", v)?;
                }
            }
            FaultKind::Outlier { probability, amplitude } => {
                prob(probability)?;
                non_negative("outlier amplitude", amplitude)?;
            }
            FaultKind::Drift { rate } => finite("drift rate", rate)?,
            FaultKind::Dropout { probability } => prob(probability)?,
        }
        Ok(())
    }

    fn active(&self, t: f64) -> bool {
        t >= self.start && t < self.end
    }
}

/// The fault layer of one sensor.
#[derive(Clone, Debug)]
pub struct SensorFaults {
    faults: Vec<Fault>,
    rng: SplitMix64,
    /// Last reading delivered (None before the first).
    last_out: Option<f64>,
    /// Frozen value of each stuck fault once it has started.
    frozen: Vec<Option<f64>>,
}

/// Uniform in [0, 1) from the top 53 bits.
fn unit(u: u64) -> f64 {
    (u >> 11) as f64 / (1u64 << 53) as f64
}

impl SensorFaults {
    /// Checked layer: every fault valid. `seed` is the fault stream's seed
    /// (see [`fault_stream_seed`]).
    pub fn try_new(faults: Vec<Fault>, seed: u64) -> Result<Self, InputError> {
        for f in &faults {
            f.check()?;
        }
        let n = faults.len();
        Ok(Self { faults, rng: SplitMix64(seed), last_out: None, frozen: vec![None; n] })
    }

    /// Applies the faults active at sample time `t` to `reading`. Returns
    /// None for a lost sample. Order: drift and outliers add to the reading,
    /// a stuck fault replaces it, a dropout removes it. Each active outlier or
    /// dropout fault takes exactly one draw per sample.
    /// On error the layer (generator, frozen values) is unchanged.
    pub fn try_apply(&mut self, t: f64, reading: f64) -> Result<Option<f64>, InputError> {
        finite("sample time", t)?;
        finite("reading", reading)?;
        let mut next = self.clone();
        let out = next.apply(t, reading)?;
        *self = next;
        Ok(out)
    }

    fn apply(&mut self, t: f64, reading: f64) -> Result<Option<f64>, InputError> {
        if !self.faults.iter().any(|f| f.active(t)) {
            self.last_out = Some(reading);
            return Ok(Some(reading));
        }
        let mut v = reading;
        let mut stuck = None;
        let mut lost = false;
        for (i, f) in self.faults.iter().enumerate() {
            if !f.active(t) {
                continue;
            }
            match f.kind {
                FaultKind::Drift { rate } => v += rate * (t - f.start),
                FaultKind::Outlier { probability, amplitude } => {
                    let u = self.rng.next_u64();
                    if unit(u) < probability {
                        v += if u & 1 == 0 { amplitude } else { -amplitude };
                    }
                }
                FaultKind::Stuck { value } => {
                    if self.frozen[i].is_none() {
                        self.frozen[i] = Some(value.or(self.last_out).unwrap_or(reading));
                    }
                    if stuck.is_none() {
                        stuck = self.frozen[i];
                    }
                }
                FaultKind::Dropout { probability } => {
                    if unit(self.rng.next_u64()) < probability {
                        lost = true;
                    }
                }
            }
        }
        if let Some(c) = stuck {
            v = c;
        }
        finite("faulted reading", v).map_err(|_| InputError::NonFiniteResult("faulted reading"))?;
        if lost {
            return Ok(None);
        }
        self.last_out = Some(v);
        Ok(Some(v))
    }
}
