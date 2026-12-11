//! Atmospheric density dispersion (spec §16.3 C76).
//!
//! One-sigma relative density dispersion from a table of ±3σ density extremes
//! versus altitude (NASA/TM-2008-215633 Table 3-14, KSC; transcribed in
//! data/reference/tm2008_ksc_density_extremes.yaml):
//!   σ(h)/ρ = max(|max %|, |min %|) / 3 / 100,
//! linear in altitude between table rows. Outside the table there is no data:
//! the function returns None rather than extrapolating.

/// One row: geometric altitude [km], maximum and minimum density deviation [%].
#[derive(Clone, Copy, Debug)]
pub struct ExtremeRow {
    pub altitude_km: f64,
    pub max_percent: f64,
    pub min_percent: f64,
}

/// Relative one-sigma density dispersion at altitude `h_km`, or None outside
/// the table. Rows must be sorted by altitude.
pub fn sigma_rel(rows: &[ExtremeRow], h_km: f64) -> Option<f64> {
    let s = |r: &ExtremeRow| r.max_percent.abs().max(r.min_percent.abs()) / 300.0;
    let first = rows.first()?;
    let last = rows.last()?;
    // Written so that a NaN altitude is outside the table too (C113: before
    // D-08 a NaN fell through the loop and returned the last row's value).
    if !(h_km >= first.altitude_km && h_km <= last.altitude_km) {
        return None;
    }
    for w in rows.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if h_km <= b.altitude_km {
            let f = (h_km - a.altitude_km) / (b.altitude_km - a.altitude_km);
            return Some(s(a) + f * (s(b) - s(a)));
        }
    }
    Some(s(last))
}

// ---- C113 part 2 (Duet D-08): checked entry point ---------------------------
use crate::gnc::check::{finite, InputError};

/// Checked `sigma_rel`. The table must be non-empty, every entry finite and
/// the altitudes strictly increasing (the interpolation divides by the gap
/// between rows); `h_km` must be finite and inside the table, which is the
/// extent of the source data (NASA/TM-2008-215633 Table 3-14, p. 3-15:
/// 0–90 km for KSC, data/reference/tm2008_ksc_density_extremes.yaml).
pub fn try_sigma_rel(rows: &[ExtremeRow], h_km: f64) -> Result<f64, InputError> {
    if rows.is_empty() {
        return Err(InputError::OutOfDomain("rows"));
    }
    for r in rows {
        finite("rows.altitude_km", r.altitude_km)?;
        finite("rows.max_percent", r.max_percent)?;
        finite("rows.min_percent", r.min_percent)?;
    }
    if !rows.windows(2).all(|w| w[1].altitude_km > w[0].altitude_km) {
        return Err(InputError::OutOfDomain("rows"));
    }
    finite("h_km", h_km)?;
    let s = sigma_rel(rows, h_km).ok_or(InputError::OutOfDomain("h_km"))?;
    if s.is_finite() { Ok(s) } else { Err(InputError::NonFiniteResult("sigma_rel")) }
}

