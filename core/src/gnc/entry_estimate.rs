//! What the guidance learns from the measured acceleration (C136 closed loop;
//! docs/findings/C136_closed_loop_method.md, section 2; ruling 116).
//!
//! Normal force: the ratio measured ÷ model with the first-order filter of
//! Briden et al. (NTRS 20250010732, eqs. 2 to 4). Axial force: the difference on
//! the size of the normal force of the model, a derivation from the definition of
//! the coefficients, NOT a formula of that paper: C_A may be 0 or have the other
//! sign. Both models are the guidance's own coefficients without any correction.

use crate::check::{self, InputError};
use crate::math::exp;

/// Normal and axial acceleration on the axes of the body [m/s²].
pub type BodyLoad = [f64; 2];

/// C_N → κ·C_N, C_A → C_A + δ·|C_N|.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Correction {
    pub normal: f64,
    pub axial: f64,
}

impl Correction {
    pub const NONE: Self = Self { normal: 1.0, axial: 0.0 };

    pub fn apply(&self, [cn, ca]: [f64; 2]) -> [f64; 2] {
        [cn * self.normal, ca + self.axial * cn.abs()]
    }
}

/// What is learned with the table above Mach 5 and with the one below: the errors
/// of the two tables have no reason to be the same (ruling 127, section 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Learned {
    pub above: Correction,
    pub below: Correction,
}

impl Learned {
    pub const NONE: Self = Self { above: Correction::NONE, below: Correction::NONE };

    pub fn of(&self, above: bool) -> Correction {
        if above { self.above } else { self.below }
    }

    /// The same with another correction for one of the tables.
    pub fn with(self, above: bool, c: Correction) -> Self {
        if above { Self { above: c, ..self } } else { Self { below: c, ..self } }
    }
}

/// How the accelerometers read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reader {
    /// Step of the reading, 0 for none, and the largest reading [m/s²].
    pub quantum: f64,
    pub full_scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub load: BodyLoad,
    /// The reading of either axis stands at full scale.
    pub full: bool,
}

impl Reader {
    /// `error`: bias and noise of the two axes [m/s²].
    pub fn try_read(&self, real: BodyLoad, error: BodyLoad) -> Result<Reading, InputError> {
        check::finite_all("load", real.iter().chain(&error))?;
        check::non_negative("quantum", self.quantum)?;
        if !(self.full_scale > 0.0) {
            return Err(InputError::OutOfDomain("full scale"));
        }
        let step = |x: f64| if self.quantum > 0.0 { (x / self.quantum).round() * self.quantum } else { x };
        let load: BodyLoad = core::array::from_fn(|i| step(real[i] + error[i]).clamp(-self.full_scale, self.full_scale));
        Ok(Reading { load, full: load.iter().any(|x| x.abs() >= self.full_scale) })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filter {
    /// Time constant [s] and the acceleration above which it learns [m/s²].
    pub time_constant: f64,
    pub threshold: f64,
}

impl Filter {
    /// The correction after one more reading `period` [s] later, None when the
    /// reading is not used.
    pub fn try_learn(&self, old: Correction, period: f64, reading: &Reading, model: BodyLoad) -> Result<Option<Correction>, InputError> {
        check::positive("time constant", self.time_constant)?;
        check::non_negative("threshold", self.threshold)?;
        check::positive("period", period)?;
        check::finite_all("load", reading.load.iter().chain(&model))?;
        if reading.full || (reading.load[0] * reading.load[0] + reading.load[1] * reading.load[1]).sqrt() <= self.threshold {
            return Ok(None);
        }
        let size = model[0].abs();
        check::positive("normal acceleration of the model", size)?;
        let keep = exp(-period / self.time_constant);
        let mix = |old: f64, new: f64| keep * old + (1.0 - keep) * new;
        let new = Correction { normal: mix(old.normal, reading.load[0].abs() / size), axial: mix(old.axial, (reading.load[1] - model[1]) / size) };
        check::finite_result("correction", [&new.normal, &new.axial])?;
        Ok(Some(new))
    }
}
