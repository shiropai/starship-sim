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
    if h_km < first.altitude_km || h_km > last.altitude_km {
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
