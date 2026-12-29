//! Atmospheric density dispersion (spec §16.3 C76).
//!
//! One-sigma relative density dispersion σ(ρ)/ρ versus altitude, taken
//! directly from NASA/TM-2008-215633 Table 3-15 (KSC, annual; report
//! pp. 3-18 – 3-19, PDF pp. 242 – 243; transcribed in
//! data/reference/tm2008_table3_15.yaml), linear in altitude between table
//! rows (Duet D-82, D-30 review 1 problem 2: this replaces the earlier
//! max(|max|, |min|)/3 conversion of the Table 3-14 extremes). Outside the
//! table there is no data: the function returns None rather than
//! extrapolating.

/// One row of Table 3-15: geometric altitude [km] and the coefficient of
/// variation of density σ(ρ)/ρ [%].
#[derive(Clone, Copy, Debug)]
pub struct CvRow {
    pub altitude_km: f64,
    pub cv_percent: f64,
}

/// Relative one-sigma density dispersion at altitude `h_km`, or None outside
/// the table. Rows must be sorted by altitude.
pub(crate) fn sigma_rel(rows: &[CvRow], h_km: f64) -> Option<f64> {
    let s = |r: &CvRow| r.cv_percent / 100.0;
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
use crate::check::{finite, InputError};

/// Checked `sigma_rel`. The table must be non-empty, every entry finite,
/// every σ(ρ)/ρ non-negative and the altitudes strictly increasing (the
/// interpolation divides by the gap between rows); `h_km` must be finite and
/// inside the table, which is the extent of the source data
/// (NASA/TM-2008-215633 Table 3-15, pp. 3-18 – 3-19: 0–90 km for KSC,
/// data/reference/tm2008_table3_15.yaml).
pub fn try_sigma_rel(rows: &[CvRow], h_km: f64) -> Result<f64, InputError> {
    if rows.is_empty() {
        return Err(InputError::OutOfDomain("rows"));
    }
    for r in rows {
        finite("rows.altitude_km", r.altitude_km)?;
        finite("rows.cv_percent", r.cv_percent)?;
        if r.cv_percent < 0.0 {
            return Err(InputError::OutOfDomain("rows.cv_percent"));
        }
    }
    if !rows.windows(2).all(|w| w[1].altitude_km > w[0].altitude_km) {
        return Err(InputError::OutOfDomain("rows"));
    }
    finite("h_km", h_km)?;
    let s = sigma_rel(rows, h_km).ok_or(InputError::OutOfDomain("h_km"))?;
    if s.is_finite() { Ok(s) } else { Err(InputError::NonFiniteResult("sigma_rel")) }
}


// ---- C105 part 1 (Duet D-16): 86 km transition, truth and nominal ----------
//
// US1976 (`env::us1976`) is defined up to 86 km geometric; above, the
// simulation uses NRLMSISE-00. A hard switch at 86 km jumps in density (audit
// 2026-12-05 §3, "86 km 與 NRLMSISE-00 硬切換跳變"). Here the two are faired
// with the Earth-GRAM method (Earth-GRAM 2024 User Guide, NASA/TM-20240008432,
// NTRS 20240008432, § 2.11.4, report p. 27–28 = PDF p. 39–40, PDF SHA-256
// 129953eb…13ac, read 2026-12-12):
//   C(z) = f(z) A(z) + [1 − f(z)] B(z)                                eq. (30)
//   f(z) = cos²[(π/2)(z − z1)/(z2 − z1)]                              eq. (32)
// "with variables for which continuity of vertical derivatives is important";
// f(z1) = 1, f(z2) = 0 and f′ = 0 at both ends, so C and dC/dz are
// continuous at z1 and z2. A = US1976, B = NRLMSISE-00, applied to density
// and to temperature.
//
// Band【推導】: z2 = 86 km is the top of US1976 (report Table 5, p. 4); z1 =
// 80 km is where the NRLMSISE-00 Fortran says solar and magnetic activity
// stop mattering ("F107, F107A, and AP effects are neither large nor well
// established below 80 km", GTD7 header lines 76–78) and where US1976 itself
// stops treating air as well mixed (M ≠ M₀ above 80 km, report p. 9). The
// User Guide uses bands of 4 to 30 km between its own data sets (p. 28); it
// gives no band for US1976, which it does not use.

use crate::env::nrlmsise00::{gtd7, Input, SpaceWeather, Switches};
use crate::env::us1976;
use crate::math::cos;

/// Lower end z1 of the fairing band [m] (see the band note above).
pub const FAIR_LOWER_M: f64 = 80_000.0;
/// Upper end z2 of the fairing band [m]: top of US1976.
pub const FAIR_UPPER_M: f64 = 86_000.0;

/// Earth-GRAM fairing weight f(z) of eq. (32): 1 at and below z1, 0 above z2.
pub fn fairing_weight(z: f64) -> f64 {
    if z <= FAIR_LOWER_M {
        1.0
    } else if z > FAIR_UPPER_M {
        0.0
    } else {
        let c = cos(core::f64::consts::FRAC_PI_2 * (z - FAIR_LOWER_M) / (FAIR_UPPER_M - FAIR_LOWER_M));
        c * c
    }
}

/// Settings that the atmosphere reads from the run's configuration instead of
/// hard-coding them (C105): day inputs and the site the MSIS terms refer to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtmosphereConfig {
    pub space_weather: SpaceWeather,
    /// Geodetic latitude [deg].
    pub glat_deg: f64,
    /// Geodetic longitude [deg], east positive.
    pub glong_deg: f64,
}

/// Temperature [K] and density [kg/m³] of the faired atmosphere, and the
/// US1976 weight f used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Faired {
    pub temperature: f64,
    pub density: f64,
    pub weight: f64,
}

/// US1976 below z1, NRLMSISE-00 above z2, eq. (30)/(32) in between.
/// `None` below −5 km (the bottom of US1976).
pub(crate) fn faired(cfg: &AtmosphereConfig, z: f64) -> Option<Faired> {
    let f = fairing_weight(z);
    let lower = if f > 0.0 { Some(us1976::at_geometric(z)?) } else { None };
    let upper = if f < 1.0 {
        let o = gtd7(&Input::from_space_weather(&cfg.space_weather, z / 1000.0, cfg.glat_deg, cfg.glong_deg), &Switches::default());
        Some((o.temperature(), o.density_si()))
    } else {
        None
    };
    Some(match (lower, upper) {
        (Some(a), None) => Faired { temperature: a.temperature, density: a.density, weight: 1.0 },
        (None, Some((t, rho))) => Faired { temperature: t, density: rho, weight: 0.0 },
        (Some(a), Some((t, rho))) => Faired { temperature: f * a.temperature + (1.0 - f) * t, density: f * a.density + (1.0 - f) * rho, weight: f },
        (None, None) => return None,
    })
}

/// Flight-computer ("nominal") atmosphere, the model guidance uses: the
/// faired atmosphere for the nominal day inputs, no dispersion (review 14
/// R14-2: truth and flight computer separate).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NominalAtmosphere {
    pub cfg: AtmosphereConfig,
}

/// Simulation ("truth") atmosphere: the faired atmosphere for the actual day
/// inputs, density scaled by 1 + k σ(h) with σ(h) from `sigma_rel` on
/// Table 3-15 and k the drawn number of standard deviations. Wind is
/// added in C105 part 2 (D-18).
#[derive(Clone, Debug)]
pub struct TrueAtmosphere {
    pub cfg: AtmosphereConfig,
    pub density_sigmas: f64,
    pub rows: Vec<CvRow>,
}

impl NominalAtmosphere {
    pub fn try_at(&self, z: f64) -> Result<Faired, InputError> {
        try_faired(&self.cfg, z)
    }
}

impl TrueAtmosphere {
    /// Outside the dispersion table there is no data (TM-2008-215633 Table
    /// 3-15 stops at 90 km): with k ≠ 0 that is an error, not an
    /// extrapolation; with k = 0 the truth is the faired atmosphere.
    pub fn try_at(&self, z: f64) -> Result<Faired, InputError> {
        finite("density_sigmas", self.density_sigmas)?;
        let mut a = try_faired(&self.cfg, z)?;
        if self.density_sigmas != 0.0 {
            let s = try_sigma_rel(&self.rows, z / 1000.0)?;
            a.density *= 1.0 + self.density_sigmas * s;
            if !(a.density > 0.0 && a.density.is_finite()) {
                return Err(InputError::OutOfDomain("density_sigmas"));
            }
        }
        Ok(a)
    }
}

/// Checked `faired`: every configuration value finite, |latitude| ≤ 90°,
/// day of year 1 … 366 (as `nrlmsise00::try_gtd7`), z finite and ≥ −5 km;
/// a non-finite result is an error.
pub fn try_faired(cfg: &AtmosphereConfig, z: f64) -> Result<Faired, InputError> {
    finite("z", z)?;
    let sw = &cfg.space_weather;
    if !(1..=366).contains(&(sw.iyd % 1000)) {
        return Err(InputError::OutOfDomain("iyd"));
    }
    for (n, x) in [("sec", sw.sec), ("f107a", sw.f107a), ("f107", sw.f107), ("glat", cfg.glat_deg), ("glong", cfg.glong_deg)] {
        finite(n, x)?;
    }
    for x in &sw.ap {
        finite("ap", *x)?;
    }
    if !(cfg.glat_deg.abs() <= 90.0) {
        return Err(InputError::OutOfDomain("glat"));
    }
    let a = faired(cfg, z).ok_or(InputError::OutOfDomain("z"))?;
    if a.temperature.is_finite() && a.density.is_finite() { Ok(a) } else { Err(InputError::NonFiniteResult("faired")) }
}

// ---- C105 part 2 (Duet D-18): wind dispersion ---------------------------------
//
// The truth atmosphere's mean wind is the IGRA mean plus k standard
// deviations per component, u = ū + k_u σ_u, v = v̄ + k_v σ_v, with σ the
// sample standard deviation stored with each level (env::wind). The flight
// computer's nominal atmosphere has no wind. The stored statistics carry no
// u–v covariance and no correlation between levels, so one (k_u, k_v) is
// applied at every height (fully correlated in height, u and v drawn
// independently)【推導】. Values carry wind::IGRA_FLAG.
use crate::env::wind::{self, MeanWind, WindLevel};

/// Number of standard deviations drawn for each wind component.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindDispersion {
    pub k_u: f64,
    pub k_v: f64,
}

/// Dispersed mean wind (u east, v north) at geometric altitude `z`, or None
/// outside the IGRA levels.
pub(crate) fn dispersed_wind(levels: &[WindLevel], d: &WindDispersion, z: f64, lat: f64) -> Option<MeanWind> {
    let m = wind::mean_wind(levels, z, lat)?;
    Some(MeanWind { u: m.u + d.k_u * m.u_sd, v: m.v + d.k_v * m.v_sd, ..m })
}

/// Checked `dispersed_wind`: valid levels (see `wind::try_mean_wind`),
/// finite k, `z` finite and inside the levels.
pub fn try_dispersed_wind(levels: &[WindLevel], d: &WindDispersion, z: f64, lat: f64) -> Result<MeanWind, InputError> {
    finite("k_u", d.k_u)?;
    finite("k_v", d.k_v)?;
    wind::try_mean_wind(levels, z, lat)?;
    dispersed_wind(levels, d, z, lat).ok_or(InputError::OutOfDomain("z"))
}
