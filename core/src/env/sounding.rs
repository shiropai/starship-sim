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
//! M₀ and R* of US1976 (Table 2, section 1.2.4) in `try_at_profile`.
//!
//! D-112: heights above mean sea level are turned into the geopotential height
//! of these files with the WGS84 normal gravity of the site
//! (`earth::geopotential_height`). The US1976 conversion, made for its own
//! gravity, reads 20 m too high at 12 km and 77 m at 46 km at Starbase. US1976
//! keeps its own. The undulation is handled once, in `env::flight`.
//!
//! D-105 (review D-86-2): `try_at_moist_profile` uses the virtual
//! temperature instead, ρ = p M₀ / (R* T_v), w the mixing ratio of water
//! vapour to dry air (g/g). Definition: NASA/TM-2008-215633 (D. L. Johnson
//! ed., Terrestrial Environment (Climatic) Criteria Guidelines, 2008, NTRS
//! 20090022159) § 3.3.1.1, eq. (3.1), p. 3-4 (PDF p. 228), "the temperature at
//! which dry air of the same total pressure would have the same density as
//! the sample of moist air". That equation is the approximation
//! T_v ≅ T (1 + 0.61 w); D-105 review 1 found it 2.9e-4 off at w = 0.0205,
//! above this module's own 1e-4 threshold, so the code uses the exact form of
//! the same definition: with Dalton's law, the vapour pressure
//! e = p w / (ε + w) and the ideal-gas law for each part,
//! ρ = (p − e) M₀ / (R* T) + e M_w / (R* T) = p M₀ (1 + w) / (R* T (1 + w/ε)),
//! so T_v = T (1 + w/ε) / (1 + w)【推導】. ε = M_w / M₀ = 0.62197 is the
//! coefficient 621.97 g/kg of TM-2008 eq. (6.5), p. 6-4, w = 621.97 e / (p − e).
//! ERA5 gives specific humidity q (kg vapour per
//! kg moist air), so w = q / (1 − q) (from the definitions of the two,
//! TM-2008 § 6.2 Definitions, p. 6-3: specific humidity is vapour mass over the total
//! mass, mixing ratio vapour mass over the dry-air mass)【推導】; the Flight 15 radiosonde gives the dewpoint, turned
//! into w by tools/c105_virtual_temperature.py with TM-2008 eqs. (6.3) and
//! (6.5), p. 6-4 (PDF p. 340). w is linear in geopotential height between levels like T,
//! and constant below the lowest level【推導】. Where the profile has no
//! humidity (w = 0, above the highest level with a measured humidity, and in
//! NRLMSISE-00 above the profile) the air is dry: the virtual-temperature
//! correction there is 1 − (1 + w)/(1 + w/ε), and data/reports/c105_virtual_temperature.json
//! lists it at each such edge. Threshold【推導】: humidity is negligible where
//! the left-out correction is below 1e-4 of the density, the change a 0.03 K
//! temperature error makes at 290 K, well under the percent-level density
//! dispersion of the truth atmosphere (TM-2008 Table 3-14, p. 3-15, KSC
//! density extremes of a few percent below 10 km, C105);
//! the C105 moist test checks every edge against it (ERA5 1 hPa top about
//! 2.4e-6, Flight 15 radiosonde top about 5e-5).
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
use crate::env::earth::{geometric_height, geopotential_height};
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

/// ε = M_w / M₀, the ratio of the molar masses of water vapour and dry air:
/// the coefficient 621.97 g/kg of NASA/TM-2008-215633 eq. (6.5), p. 6-4.
pub const EPSILON_WATER: f64 = 0.62197;

/// Virtual temperature [K] of air at temperature t [K] with mixing ratio
/// w [g/g]: T_v = T (1 + w/ε) / (1 + w), the exact form of the definition of
/// TM-2008-215633 eq. (3.1) (module notes)【推導】.
pub fn virtual_temperature(t: f64, w: f64) -> f64 {
    t * (1.0 + w / EPSILON_WATER) / (1.0 + w)
}

/// Mixing ratio w [g/g] of a specific humidity q [kg/kg]: w = q / (1 − q).
pub fn mixing_ratio_from_specific_humidity(q: f64) -> f64 {
    q / (1.0 - q)
}

/// Moist-air density [kg/m³]: the dry-air law with the virtual temperature.
/// With w = 0 it is `dry_density` exactly.
pub fn moist_density(p: f64, t: f64, w: f64) -> f64 {
    dry_density(p, virtual_temperature(t, w))
}

/// A flight-day profile with the mixing ratio w [g/g] of each level
/// (0 where the source has no humidity).
#[derive(Clone, Debug, PartialEq)]
pub struct MoistProfile {
    pub profile: FlightProfile,
    pub mixing_ratio: Vec<f64>,
}

/// (T, p, fraction along a → b) of the segment at geopotential height h.
fn segment_tp(a: &ProfileLevel, b: &ProfileLevel, h: f64) -> (f64, f64, f64) {
    let f = (h - a.zh_m) / (b.zh_m - a.zh_m);
    let t = a.t_k + f * (b.t_k - a.t_k);
    let p = exp(ln(a.p_pa) + f * (ln(b.p_pa) - ln(a.p_pa)));
    (t, p, f)
}

/// Index i of the segment (levels i, i + 1) holding geopotential height h,
/// and whether h is below the lowest level; None outside the profile.
fn locate(p: &FlightProfile, h: f64) -> Option<(usize, bool)> {
    let lv = &p.levels;
    if lv.len() < 2 || !(h <= lv[lv.len() - 1].zh_m) {
        return None;
    }
    if h < lv[0].zh_m {
        return if lv[0].zh_m - h <= p.below_lowest_m { Some((0, true)) } else { None };
    }
    (0..lv.len() - 1).find(|&i| h <= lv[i + 1].zh_m).map(|i| (i, false))
}

/// Temperature and density of the profile alone at geometric altitude `z`:
/// None above the top level or more than `below_lowest_m` below the lowest.
/// `z` is above mean sea level, `lat` [rad] the site of the profile.
pub fn profile_at(p: &FlightProfile, z: f64, lat: f64) -> Option<(f64, f64)> {
    let h = geopotential_height(z, lat);
    let (i, _) = locate(p, h)?;
    let (t, pr, _) = segment_tp(&p.levels[i], &p.levels[i + 1], h);
    Some((t, dry_density(pr, t)))
}

/// Temperature, virtual-temperature density and mixing ratio of the moist
/// profile alone at geometric altitude `z` (module notes, D-105).
pub fn moist_profile_at(m: &MoistProfile, z: f64, lat: f64) -> Option<(f64, f64, f64)> {
    let p = &m.profile;
    if m.mixing_ratio.len() != p.levels.len() {
        return None;
    }
    let h = geopotential_height(z, lat);
    let (i, below) = locate(p, h)?;
    let (t, pr, f) = segment_tp(&p.levels[i], &p.levels[i + 1], h);
    let w = if below { m.mixing_ratio[0] } else { m.mixing_ratio[i] + f * (m.mixing_ratio[i + 1] - m.mixing_ratio[i]) };
    Some((t, moist_density(pr, t, w), w))
}

/// Checked moist profile: the profile checks of `check_profile`, one
/// mixing ratio per level, each finite and in [0, 1).
pub(crate) fn check_moist_profile(m: &MoistProfile) -> Result<(), InputError> {
    check_profile(&m.profile)?;
    if m.mixing_ratio.len() != m.profile.levels.len() {
        return Err(InputError::OutOfDomain("mixing_ratio"));
    }
    for w in &m.mixing_ratio {
        finite("mixing_ratio", *w)?;
        if !(0.0..1.0).contains(w) {
            return Err(InputError::OutOfDomain("mixing_ratio"));
        }
    }
    Ok(())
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

impl TrueAtmosphere {
    /// Truth atmosphere of a flight: the flight-day profile, faired into
    /// NRLMSISE-00 for the day above it (module notes), density scaled by
    /// 1 + k σ(h) exactly as `try_at`. `try_at` (no profile) is unchanged.
    pub fn try_at_profile(&self, prof: &FlightProfile, z: f64) -> Result<TruthPoint, InputError> {
        check_profile(prof)?;
        self.at_profile_with(prof, z, |z| profile_at(prof, z, self.latitude()))
    }

    /// `try_at_profile` with the virtual-temperature density of the moist
    /// profile below the top (D-105, module notes). With every mixing ratio
    /// 0 it gives exactly `try_at_profile`.
    pub fn try_at_moist_profile(&self, m: &MoistProfile, z: f64) -> Result<TruthPoint, InputError> {
        check_moist_profile(m)?;
        self.at_profile_with(&m.profile, z, |z| moist_profile_at(m, z, self.latitude()).map(|(t, rho, _)| (t, rho)))
    }

    /// Geodetic latitude of the site [rad]; it converts the heights of a profile.
    pub fn latitude(&self) -> f64 {
        self.cfg.glat_deg.to_radians()
    }

    fn at_profile_with<F: Fn(f64) -> Option<(f64, f64)>>(&self, prof: &FlightProfile, z: f64, inside: F) -> Result<TruthPoint, InputError> {
        finite("density_sigmas", self.density_sigmas)?;
        // try_faired validates the day inputs and z the same way as try_at.
        try_faired(&self.cfg, z)?;
        let top = prof.levels[prof.levels.len() - 1].zh_m;
        let z2 = geometric_height(top, self.latitude());
        let z1 = geometric_height(top - prof.band_m, self.latitude());
        let f = if z <= z1 {
            1.0
        } else if z >= z2 {
            0.0
        } else {
            let c = cos(FRAC_PI_2 * (z - z1) / (z2 - z1));
            c * c
        };
        let lower = if f > 0.0 { Some(inside(z).ok_or(InputError::OutOfDomain("z"))?) } else { None };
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
