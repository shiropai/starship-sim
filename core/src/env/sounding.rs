//! Flight-day truth atmosphere (spec §16.9 C105 / C98, Duet D-86).
//!
//! Supervisor D-72 review 1: the Brownsville troposphere is 9 – 14 K warmer
//! than US1976 and the 100 hPa level 16 K colder, so the truth atmosphere of
//! the ascent cannot be US1976 below 30 km. Here the truth atmosphere of a
//! flight is built from a flight-day profile of pressure levels:
//!
//! * Flights 7 – 14: ERA5 at the 0.25° grid point next to Pad 1
//!   (data/reference/era5/, manifest.yaml: ARCO-ERA5, Hersbach et al. 2020,
//!   doi:10.1002/qj.3803; "Contains modified Copernicus Climate Change
//!   Service information"), the two analyses that bracket liftoff blended
//!   linearly in time by the caller【推導】. Flights 12 – 14 carry
//!   `ERA5T_FLAG` (manifest `era5t_note`).
//! * Flight 15: no liftoff clock time, so no ERA5 extract; one of the two IGRA
//!   radiosondes inside the launch day (data/reference/flight_day_soundings/,
//!   tools/c105_flight_soundings.py) with `NO_LIFTOFF_FLAG`; the caller picks
//!   which.
//!
//! Between levels, temperature is linear and ln p is linear in geopotential
//! height (the usual log-pressure interpolation【推導】; both reproduce the
//! stored level values exactly). Density is dry-air ρ = p M₀ / (R* T) with
//! M₀ and R* of US1976 (Table 2, section 1.2.4); the profiles carry no
//! humidity in this form, so water vapour is neglected【推導】(the same
//! choice as the D-09 IGRA statistics).
//!
//! Below the lowest level, T and ln p continue the line of the two lowest
//! levels for at most `below_lowest_m`【推導】(ERA5's lowest level, 1000 hPa,
//! is 100 – 250 m above the pad); further down there is no data.
//!
//! Above the profile, NRLMSISE-00 for the day (D-16's model and inputs),
//! faired to the profile with the Earth-GRAM method used by D-16
//! (Earth-GRAM 2024 User Guide, NASA/TM-20240008432, § 2.11.4, eqs. 30, 32):
//! f(z) = cos²[(π/2)(z − z1)/(z2 − z1)] on the profile, 1 − f on NRLMSISE-00,
//! with z2 the geometric height of the top level and z1 = z2 − `band_m`
//! 【推導】. f and its derivative are continuous at both ends, so temperature,
//! density and their slopes are continuous across the junction. US1976 is not
//! used by the truth atmosphere at any height; it stays the flight computer's
//! nominal atmosphere (`NominalAtmosphere`, unchanged).

use crate::check::{finite, InputError};
use crate::env::dispersion::{try_faired, try_sigma_rel, TrueAtmosphere};
use crate::env::nrlmsise00::{gtd7, Input, Switches};
use crate::env::us1976;
use crate::math::{cos, exp, ln};
use core::f64::consts::FRAC_PI_2;

/// Flag on a profile from a final ERA5 analysis.
pub const ERA5_FLAG: &str = "ERA5 (Contains modified Copernicus Climate Change Service information)";
/// Flag on a profile that may still be preliminary ERA5T (Flights 12 – 14).
pub const ERA5T_FLAG: &str = "【ERA5T 初步】 (Contains modified Copernicus Climate Change Service information)";
/// Flag on Flight 15: no liftoff clock time, IGRA radiosonde chosen by the caller.
pub const NO_LIFTOFF_FLAG: &str = "【無升空時刻】 IGRA radiosonde (NOAA NCEI, doi:10.7289/V5X63K0Q)";
/// Flag for a flight whose NRLMSISE-00 day inputs (F10.7, F10.7 81-day mean,
/// Ap) above the profile top are another flight's, because data/entry.yaml
/// has none for it yet (D-86 review 1 R2; the flight's own values are a later
/// dispatch). Only heights above the profile top depend on them.
pub const OTHER_DAY_SPACE_WEATHER_FLAG: &str = "【他日太空天氣輸入】 NRLMSISE-00 day inputs of another flight";

/// Metres per kilometre (NRLMSISE-00 takes altitude in km).
const M_PER_KM: u16 = 1000;

/// One pressure level: pressure [Pa], geopotential height [m'], temperature [K].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileLevel {
    pub p_pa: f64,
    pub zh_m: f64,
    pub t_k: f64,
}

/// A flight-day profile and how it joins the rest of the atmosphere.
#[derive(Clone, Debug, PartialEq)]
pub struct FlightProfile {
    /// Sorted by strictly increasing geopotential height.
    pub levels: Vec<ProfileLevel>,
    /// Width of the fairing band below the top level [m].
    pub band_m: f64,
    /// How far below the lowest level the profile may be continued [m].
    pub below_lowest_m: f64,
    pub flag: &'static str,
}

/// Truth temperature and density, the profile weight f (1 inside the profile,
/// 0 above the band) and the flag of the data used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TruthPoint {
    pub temperature: f64,
    pub density: f64,
    pub weight: f64,
    pub flag: &'static str,
}

/// Dry-air density [kg/m³] of pressure p [Pa] and temperature t [K].
pub fn dry_density(p: f64, t: f64) -> f64 {
    p * us1976::m0() / (us1976::R_STAR * t)
}

fn segment(a: &ProfileLevel, b: &ProfileLevel, h: f64) -> (f64, f64) {
    let f = (h - a.zh_m) / (b.zh_m - a.zh_m);
    let t = a.t_k + f * (b.t_k - a.t_k);
    let p = exp(ln(a.p_pa) + f * (ln(b.p_pa) - ln(a.p_pa)));
    (t, dry_density(p, t))
}

/// Temperature and density of the profile alone at geometric altitude `z`:
/// None above the top level or more than `below_lowest_m` below the lowest.
pub fn profile_at(p: &FlightProfile, z: f64) -> Option<(f64, f64)> {
    let h = us1976::geopotential(z);
    let lv = &p.levels;
    if lv.len() < 2 || !(h <= lv[lv.len() - 1].zh_m) {
        return None;
    }
    if h < lv[0].zh_m {
        return if lv[0].zh_m - h <= p.below_lowest_m { Some(segment(&lv[0], &lv[1], h)) } else { None };
    }
    for w in lv.windows(2) {
        if h <= w[1].zh_m {
            return Some(segment(&w[0], &w[1], h));
        }
    }
    None
}

/// Linear blend in time of two analyses on the same pressure levels
/// (`w` = 0 gives `a`, 1 gives `b`): height and temperature of each level
/// interpolated, pressure kept【推導】. None if the levels differ or w is
/// outside [0, 1].
pub fn time_blend(a: &[ProfileLevel], b: &[ProfileLevel], w: f64) -> Option<Vec<ProfileLevel>> {
    if a.len() != b.len() || !(0.0..=1.0).contains(&w) || a.iter().zip(b).any(|(x, y)| x.p_pa != y.p_pa) {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| ProfileLevel { p_pa: x.p_pa, zh_m: x.zh_m + w * (y.zh_m - x.zh_m), t_k: x.t_k + w * (y.t_k - x.t_k) }).collect())
}

/// Checked profile: at least two levels, all values finite, p and T > 0,
/// heights strictly increasing, band > 0 and narrower than the profile,
/// below_lowest ≥ 0.
pub fn check_profile(p: &FlightProfile) -> Result<(), InputError> {
    if p.levels.len() < 2 {
        return Err(InputError::OutOfDomain("levels"));
    }
    for l in &p.levels {
        for (n, x) in [("levels.p_pa", l.p_pa), ("levels.zh_m", l.zh_m), ("levels.t_k", l.t_k)] {
            finite(n, x)?;
        }
        if !(l.p_pa > 0.0 && l.t_k > 0.0) {
            return Err(InputError::OutOfDomain("levels"));
        }
    }
    if !p.levels.windows(2).all(|w| w[1].zh_m > w[0].zh_m) {
        return Err(InputError::OutOfDomain("levels"));
    }
    finite("band_m", p.band_m)?;
    finite("below_lowest_m", p.below_lowest_m)?;
    let span = p.levels[p.levels.len() - 1].zh_m - p.levels[0].zh_m;
    if !(p.band_m > 0.0 && p.band_m < span && p.below_lowest_m >= 0.0) {
        return Err(InputError::OutOfDomain("band_m"));
    }
    Ok(())
}

/// Geometric height [m] of geopotential height `h` [m'] (US1976 eq. 18 inverted).
fn geometric(h: f64) -> f64 {
    us1976::R0 * h / (us1976::R0 - h)
}

impl TrueAtmosphere {
    /// Truth atmosphere of a flight: the flight-day profile, faired into
    /// NRLMSISE-00 for the day above it (module notes), density scaled by
    /// 1 + k σ(h) exactly as `try_at`. `try_at` (no profile) is unchanged.
    pub fn try_at_profile(&self, prof: &FlightProfile, z: f64) -> Result<TruthPoint, InputError> {
        check_profile(prof)?;
        finite("density_sigmas", self.density_sigmas)?;
        // try_faired validates the day inputs and z the same way as try_at.
        try_faired(&self.cfg, z)?;
        let top = prof.levels[prof.levels.len() - 1].zh_m;
        let z2 = geometric(top);
        let z1 = geometric(top - prof.band_m);
        let f = if z <= z1 {
            1.0
        } else if z >= z2 {
            0.0
        } else {
            let c = cos(FRAC_PI_2 * (z - z1) / (z2 - z1));
            c * c
        };
        let lower = if f > 0.0 { Some(profile_at(prof, z).ok_or(InputError::OutOfDomain("z"))?) } else { None };
        let upper = if f < 1.0 {
            let o = gtd7(&Input::from_space_weather(&self.cfg.space_weather, z / f64::from(M_PER_KM), self.cfg.glat_deg, self.cfg.glong_deg), &Switches::default());
            Some((o.temperature(), o.density_si()))
        } else {
            None
        };
        let (t, rho) = match (lower, upper) {
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (Some(a), Some(b)) => (f * a.0 + (1.0 - f) * b.0, f * a.1 + (1.0 - f) * b.1),
            (None, None) => return Err(InputError::OutOfDomain("z")),
        };
        let mut rho = rho;
        if self.density_sigmas != 0.0 {
            let s = try_sigma_rel(&self.rows, z / f64::from(M_PER_KM))?;
            rho *= 1.0 + self.density_sigmas * s;
        }
        if !t.is_finite() {
            return Err(InputError::NonFiniteResult("try_at_profile"));
        }
        if !(rho > 0.0 && rho.is_finite()) {
            return Err(InputError::OutOfDomain("density_sigmas"));
        }
        let flag = if f > 0.0 { prof.flag } else { "NRLMSISE-00" };
        Ok(TruthPoint { temperature: t, density: rho, weight: f, flag })
    }
}
