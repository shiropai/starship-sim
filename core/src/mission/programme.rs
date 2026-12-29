//! C112: what the booster stage is told to do (supervisor ruling 28).
//!
//! Direction of the thrust: an angle above the local horizontal against the
//! Earth-relative speed, in the vertical plane of the launch azimuth. The
//! table is Flight 7's flight-path angle (analog, V2 calibration flight,
//! tools/c112_flight7_commands.py). It is a command; the trajectory follows
//! from the forces. Below the table's first speed the webcast cannot be read
//! well enough, so one of two laws fills the gap; above its last speed the
//! last angle is held.
//!
//! Throttle: full, or full until (F − A)/m reaches a set value that is then
//! held (Flight 7 holds about 18 m/s² from T+83 s on, analog), never below the
//! engine table's lowest throttle.

use crate::aero::table::CoeffTable;
use crate::check::{finite, non_negative, positive, InputError};
use core::f64::consts::FRAC_PI_2;

/// Between tower clearance and the first speed of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowSpeed {
    /// From 90° at the speed of tower clearance linearly to the first entry.
    Linear,
    /// 90° up to the first entry.
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThrottleLaw {
    Full,
    /// Hold (F − A)/m [m/s²] once full thrust would exceed it.
    HoldAcceleration(f64),
}

#[derive(Clone, Debug)]
pub struct Programme {
    /// Angle above the horizontal [rad] against Earth-relative speed [m/s].
    pub pitch: CoeffTable,
    pub low_speed: LowSpeed,
    /// Launch azimuth [rad] from north, east positive.
    pub azimuth: f64,
    pub throttle: ThrottleLaw,
    /// The thrust stays vertical until the vehicle has risen this far [m].
    pub tower_clear_height: f64,
    /// Main engine cutoff at this Earth-relative speed [m/s].
    pub meco_speed: f64,
    /// Engines running between cutoff and hot staging, and for how long [s].
    pub engines_after_meco: u32,
    pub meco_to_staging: f64,
}

impl Programme {
    pub(crate) fn check(&self) -> Result<(), InputError> {
        finite("azimuth", self.azimuth)?;
        if let ThrottleLaw::HoldAcceleration(a) = self.throttle {
            positive("held acceleration", a)?;
        }
        non_negative("tower_clear_height", self.tower_clear_height)?;
        positive("meco_speed", self.meco_speed)?;
        non_negative("meco_to_staging", self.meco_to_staging)
    }

    /// Commanded angle above the horizontal [rad] at Earth-relative `speed`
    /// [m/s]. `clear_speed` is the speed at tower clearance, None before it.
    pub fn try_pitch(&self, speed: f64, clear_speed: Option<f64>) -> Result<f64, InputError> {
        finite("speed", speed)?;
        finite("clear_speed", clear_speed.unwrap_or(0.0))?;
        let speeds = &self.pitch.axes[0];
        let (first, last) = (speeds[0], speeds[speeds.len() - 1]);
        let Some(clear) = clear_speed else { return Ok(FRAC_PI_2) };
        if speed < first {
            if self.low_speed == LowSpeed::Vertical || speed <= clear {
                return Ok(FRAC_PI_2);
            }
            let done = (speed - clear) / (first - clear);
            return Ok(FRAC_PI_2 + done * (self.pitch.values[0] - FRAC_PI_2));
        }
        self.pitch.try_eval(&[speed.min(last)])?.ok_or(InputError::OutOfDomain("speed"))
    }
}
