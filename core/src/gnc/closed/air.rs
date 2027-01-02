//! The air of an entry in tables, for the predictions that ask for it millions of times
//! (C136_entry_given_angle_method.md, sections 2, 3 and 9).

use crate::aero::body_table::try_real_gas_cp_max;
use crate::check::{self, InputError};
use crate::env::dispersion::Faired;
use crate::env::us1976;
use crate::gnc::entry_range::{AirState, EntryAir};
use crate::math::{exp, ln};
use crate::thermo::attachment_line::EquilibriumAir;

/// Top of the table [m]: an entry with its lift up can climb far above its beginning.
pub const TABLE_TOP_M: usize = 400_000;
/// Heights [m] and speeds [m/s] at which C_p,max is tabulated: step and number; first,
/// step and number.
const CP_HEIGHTS: (f64, usize) = (1_000.0, 150);
const CP_SPEEDS: (f64, f64, usize) = (1_300.0, 50.0, 135);
/// Enthalpy of cold air [J/(kg K)], calorically perfect, γ = 1.4: the free stream
/// is colder and thinner than the table of hot air reaches.
const COLD_AIR_CP: f64 = 1_004.7;

/// The air at a height [m].
pub type AirAt<'a> = &'a dyn Fn(f64) -> Result<Faired, InputError>;

/// Air every metre, linear in between (density: in its logarithm), and C_p,max
/// on a grid. A grid point outside the air data is NaN and an error when used, but
/// for the thin air at the top (`thin_air_filled`).
pub struct TabledAir {
    /// Logarithm of the density, speed of sound, viscosity.
    rows: Vec<[f64; 3]>,
    cp: Vec<f64>,
}

/// The air data begin at 0.1 Pa behind the shock. From 108 km up a slow Ship, and from
/// 141 km up every Ship, has less than that: there the value of the last height that has
/// one at the same speed is used (method of the given angle, section 9), as the force is
/// next to nothing. Only the top of a column is filled: where the pressure is too HIGH
/// for the data a value stays missing and is an error.
fn thin_air_filled(cp: &[f64]) -> Vec<f64> {
    let last = |j: usize| (0..CP_HEIGHTS.1).rev().find(|i| cp[i * CP_SPEEDS.2 + j].is_finite());
    let tops: Vec<Option<usize>> = (0..CP_SPEEDS.2).map(last).collect();
    cp.iter().enumerate().map(|(k, own)| match tops[k % CP_SPEEDS.2] {
        Some(top) if k / CP_SPEEDS.2 > top => cp[top * CP_SPEEDS.2 + k % CP_SPEEDS.2],
        _ => *own,
    }).collect()
}

/// C_p,max of a Ship at `speed` [m/s] in the air `a`.
pub fn try_cp_max_of(gas: &EquilibriumAir, a: &Faired, speed: f64) -> Result<f64, InputError> {
    let pressure = a.density * us1976::R_STAR * a.temperature / us1976::m0();
    try_real_gas_cp_max(gas, a.density, pressure, COLD_AIR_CP * a.temperature, speed)
}

impl TabledAir {
    /// An error of the air itself is an error; a C_p,max without data is only one when used.
    pub fn try_new(gas: &EquilibriumAir, at: AirAt) -> Result<Self, InputError> {
        let row = |h: usize| {
            let a = at(h as f64)?;
            let row = [ln(a.density), us1976::speed_of_sound(a.temperature), us1976::try_viscosity(a.temperature)?];
            check::finite_all("air", &row)?;
            Ok(row)
        };
        let rows = (0..=TABLE_TOP_M).map(row).collect::<Result<_, InputError>>()?;
        let mut cp = Vec::with_capacity(CP_HEIGHTS.1 * CP_SPEEDS.2);
        for i in 0..CP_HEIGHTS.1 {
            let a = at(i as f64 * CP_HEIGHTS.0)?;
            cp.extend((0..CP_SPEEDS.2).map(|j| try_cp_max_of(gas, &a, CP_SPEEDS.0 + j as f64 * CP_SPEEDS.1).unwrap_or(f64::NAN)));
        }
        Ok(Self { rows, cp: thin_air_filled(&cp) })
    }
}

impl EntryAir for TabledAir {
    fn try_air(&self, h: f64) -> Result<AirState, InputError> {
        if !(h >= 0.0 && h < TABLE_TOP_M as f64) {
            return Err(InputError::OutOfDomain("h"));
        }
        let (i, f) = (h as usize, h.fract());
        let [d, c, v]: [f64; 3] = std::array::from_fn(|k| self.rows[i][k] + f * (self.rows[i + 1][k] - self.rows[i][k]));
        Ok(AirState { density: exp(d), speed_of_sound: c, viscosity: v })
    }

    /// Above the grid the last height is used: there the air carries nothing.
    fn try_cp_max(&self, h: f64, speed: f64) -> Result<f64, InputError> {
        let (x, y) = ((h / CP_HEIGHTS.0).min((CP_HEIGHTS.1 - 1) as f64), (speed - CP_SPEEDS.0) / CP_SPEEDS.1);
        if !(x >= 0.0 && y >= 0.0 && y <= (CP_SPEEDS.2 - 1) as f64) {
            return Err(InputError::OutOfDomain("speed"));
        }
        let (i, j) = ((x as usize).min(CP_HEIGHTS.1 - 2), (y as usize).min(CP_SPEEDS.2 - 2));
        let (u, v) = (x - i as f64, y - j as f64);
        let at = |a: usize, b: usize| self.cp[(i + a) * CP_SPEEDS.2 + j + b];
        let cp = (1.0 - u) * ((1.0 - v) * at(0, 0) + v * at(0, 1)) + u * ((1.0 - v) * at(1, 0) + v * at(1, 1));
        if cp.is_finite() { Ok(cp) } else { Err(InputError::NonFiniteResult("cp_max")) }
    }
}
