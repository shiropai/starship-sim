//! Wind for the truth atmosphere (spec §16.9 C105 part 2, Duet D-18).
//!
//! Two parts, both pure functions of data passed in by the caller:
//!
//! 1. Mean wind versus altitude from the IGRA station statistics of D-09
//!    (data/atmosphere/starbase/igra_usm00072250_stats.json, USM00072250
//!    Brownsville). Each level stores the mean and sample standard deviation
//!    of u (towards east) and v (towards north) and the mean geopotential
//!    height of the level. The profile is linear in geopotential height
//!    (site gravity, `earth::geopotential_height`, D-112)
//!    between levels【推導】(the statistics give values at the levels only);
//!    outside the stored levels there is no data and the functions return
//!    None. Every value derived from these statistics carries
//!    `IGRA_FLAG` (D-09-review-2: the NCEI cross-check left an unexplained
//!    systematic difference, and C105 must pass the flag on).
//!
//! 2. Continuous turbulence, Dryden form, from NASA/TM—2008–215633,
//!    "Terrestrial Environment (Climatic) Criteria Guidelines for Use in
//!    Aerospace Vehicle Development, 2008 Revision", D. L. Johnson (ed.),
//!    NASA Marshall Space Flight Center, December 2008, NTRS 20090022159,
//!    https://ntrs.nasa.gov/citations/20090022159 (MIL-HDBK-1797 is not
//!    readable from here; this TM is the primary substitute named in the
//!    dispatch):
//!      longitudinal  Φu(ω) = σ² (2L/πV) / [1 + (Lω/V)²]          eq. 2.107
//!      lateral       Φw(ω) = σ² (L/πV) [1 + 3(Lω/V)²] / [1 + (Lω/V)²]²
//!                                                                 eq. 2.108
//!    (report p. 2-107), one-sided in ω with ∫₀^∞ Φ dω = σ² (eq. 2.90 for
//!    the spatial form). The filters of eqs. 2.109–2.112 (p. 2-108),
//!    a = V/L, give the same shapes; `DrydenGenerator` steps them exactly
//!    (zero-order-hold white noise is not used: the discrete process has
//!    the continuous autocorrelation at the sample times), see below.
//!    The von Kármán spectra, eqs. 2.89 and 2.92 (report p. 2-99 – 2-100),
//!    are given for comparison (`von_karman_*`).
//!
//!    σ and L versus altitude come from the TM's tables (Table 2-70,
//!    p. 2-116, boundary layer 10 m – 1 km, severe; Table 2-71, p. 2-117,
//!    1 – 200 km, light / moderate / severe), passed in as `TurbulenceRow`s.
//!    Between rows σ and L are linear in geometric height【推導】. A row
//!    pair at the same height is a step in the table (304.8 m and 762 m in
//!    Table 2-70); the upper row applies at and above that height.
//!
//!    Axes: u is along the relative wind (longitudinal), v and w the two
//!    lateral components (TM §2.3.13). The scales are those of the TM's tables
//!    with the TM's spectra. MIL-HDBK-1797 defines Lu = 2Lv = 2Lw and writes
//!    its spectra to match (NTRS 20190000875, footnote of p. 2, by way of
//!    supervisor ruling 151): its scales must not be put into these
//!    equations, they would be off by a factor of two. TM §2.3.15 (p. 2-118): when the
//!    flight path is within 30° of vertical the vertical-flight model
//!    (discrete gusts, §2.3.7, `classical_gust`, `nasa1997_magnitude`)
//!    applies instead of these horizontal-flight spectra; within 30° of
//!    horizontal the spectra apply; in between, both (`flight_regime`).
//!    The caller is responsible for the frame mapping.
//!
//!    Low-altitude edge: this module does not use the MIL-F-8785C models
//!    (cited, not yet read: data/reference/mil_f_8785c.yaml). σ and L come
//!    from TM Tables 2-70 / 2-71, whose own rows cover the low-altitude band
//!    (Table 2-70 rows at 304.8 m and 762 m, each a step in the table, and
//!    Table 2-71 from 1 km; D-85 review 1 ruling 1). So no interpolation
//!    across an undefined band is made and no model adjustment (§16.1 rule 9)
//!    is needed; the values are linear between the TM's rows【推導】.
//!
//! 3. Flight-day mean wind from ERA5 (Duet D-85, with supervisor round 7
//!    follow-up 2 folded in): the whole column of a flight's mean wind comes
//!    from the flight-day ERA5 profile at the 0.25° grid point next to Pad 1
//!    (data/reference/era5/, see its manifest.yaml: ARCO-ERA5, Hersbach et
//!    al. 2020, doi:10.1002/qj.3803; licence: "Contains modified Copernicus
//!    Climate Change Service information"). The IGRA climatology (`mean_wind`)
//!    is not joined to it: a climatological mean below one height and a
//!    flight-day analysis above it is physically inconsistent (D-85 review 1
//!    ruling 3); the IGRA statistics stay for statistics and Monte Carlo.
//!    `flight_day_mean_wind` interpolates the ERA5 levels linearly in
//!    geopotential height. `try_with_surface_wind` puts the flight-day 10 m
//!    wind (flight_day_surface.csv) under the pressure levels, so the wind
//!    between 10 m and 1000 hPa (about 60 – 210 m') is interpolated too
//!    【推導】; below the lowest point given, that point's wind is held with
//!    `BELOW_ERA5_FLAG`【推導】. Above 1 hPa (about 48 km) the top model
//!    levels of the same analyses follow, up to about 77 km
//!    (`try_with_upper_wind`, flight_day_model_levels.csv; C98, supervisor
//!    ruling 151); how accurate ERA5 is above 50 km has not been verified.
//!    Above the highest point the wind is zero with `NO_DATA_FLAG` (HWM14 is
//!    not used because of its licence). Every output carries the flag of
//!    the data it came from.

use crate::env::earth::geopotential_height;
use crate::gnc::check::{finite, InputError};
use crate::determinism::SplitMix64;
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// Flag carried by every output derived from the IGRA statistics
/// (docs/duet-review/D-09-review-2.md).
pub const IGRA_FLAG: &str = "未解釋的系統差 (D-09-review-2)";

/// One IGRA level: mean geopotential height [m'] and the all-sounding mean
/// and sample standard deviation of u (east) and v (north) [m/s].
#[derive(Clone, Copy, Debug)]
pub struct WindLevel {
    pub gph_m: f64,
    pub u_mean: f64,
    pub v_mean: f64,
    pub u_sd: f64,
    pub v_sd: f64,
}

/// Mean wind (and its one-sigma spread) at one altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanWind {
    pub u: f64,
    pub v: f64,
    pub u_sd: f64,
    pub v_sd: f64,
    /// Always `IGRA_FLAG`.
    pub flag: &'static str,
}

/// Interpolate the IGRA levels at geometric altitude `z` [m]. The levels
/// must be sorted by geopotential height. None outside the levels (above the
/// top level the winds of a flight come from ERA5, see 3. above).
pub(crate) fn mean_wind(levels: &[WindLevel], z: f64, lat: f64) -> Option<MeanWind> {
    let h = geopotential_height(z, lat);
    let first = levels.first()?;
    let last = levels.last()?;
    if !(h >= first.gph_m && h <= last.gph_m) {
        return None;
    }
    let mk = |a: &WindLevel, b: &WindLevel, f: f64| MeanWind {
        u: a.u_mean + f * (b.u_mean - a.u_mean),
        v: a.v_mean + f * (b.v_mean - a.v_mean),
        u_sd: a.u_sd + f * (b.u_sd - a.u_sd),
        v_sd: a.v_sd + f * (b.v_sd - a.v_sd),
        flag: IGRA_FLAG,
    };
    for w in levels.windows(2) {
        if h <= w[1].gph_m {
            return Some(mk(&w[0], &w[1], (h - w[0].gph_m) / (w[1].gph_m - w[0].gph_m)));
        }
    }
    Some(mk(last, last, 0.0))
}

/// Checked `mean_wind`: non-empty, finite, strictly increasing heights,
/// standard deviations ≥ 0, `z` finite and inside the levels.
pub fn try_mean_wind(levels: &[WindLevel], z: f64, lat: f64) -> Result<MeanWind, InputError> {
    check_levels(levels)?;
    finite("z", z)?;
    finite("lat", lat)?;
    mean_wind(levels, z, lat).ok_or(InputError::OutOfDomain("z"))
}

pub(crate) fn check_levels(levels: &[WindLevel]) -> Result<(), InputError> {
    if levels.is_empty() {
        return Err(InputError::OutOfDomain("levels"));
    }
    for l in levels {
        for (n, x) in [("levels.gph_m", l.gph_m), ("levels.u_mean", l.u_mean), ("levels.v_mean", l.v_mean), ("levels.u_sd", l.u_sd), ("levels.v_sd", l.v_sd)] {
            finite(n, x)?;
        }
        if l.u_sd < 0.0 || l.v_sd < 0.0 {
            return Err(InputError::OutOfDomain("levels.sd"));
        }
    }
    if !levels.windows(2).all(|w| w[1].gph_m > w[0].gph_m) {
        return Err(InputError::OutOfDomain("levels"));
    }
    Ok(())
}

// ---- Turbulence intensity and scale versus altitude ------------------------

/// One row of TM-2008-215633 Table 2-70 / 2-71: geometric height [m],
/// σ of the u, v, w components [m/s] and their scale lengths [m].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbulenceRow {
    pub height_m: f64,
    pub sigma: [f64; 3],
    pub scale: [f64; 3],
}

/// σ and L at height `z` [m], or None outside the rows. Rows must be sorted
/// by height; two rows at the same height are a step and the second applies
/// at that height and above.
pub(crate) fn turbulence_at(rows: &[TurbulenceRow], z: f64) -> Option<TurbulenceRow> {
    let first = rows.first()?;
    let last = rows.last()?;
    if !(z >= first.height_m && z <= last.height_m) {
        return None;
    }
    // Last row with height ≤ z (right-continuous at steps).
    let i = rows.iter().rposition(|r| r.height_m <= z)?;
    if i + 1 == rows.len() {
        return Some(*last);
    }
    let (a, b) = (&rows[i], &rows[i + 1]);
    let f = (z - a.height_m) / (b.height_m - a.height_m);
    let mut out = TurbulenceRow { height_m: z, sigma: [0.0; 3], scale: [0.0; 3] };
    for k in 0..3 {
        out.sigma[k] = a.sigma[k] + f * (b.sigma[k] - a.sigma[k]);
        out.scale[k] = a.scale[k] + f * (b.scale[k] - a.scale[k]);
    }
    Some(out)
}

/// Checked `turbulence_at`: non-empty, finite, σ ≥ 0, L > 0, heights
/// non-decreasing with at most two rows at one height, `z` finite and inside.
pub fn try_turbulence_at(rows: &[TurbulenceRow], z: f64) -> Result<TurbulenceRow, InputError> {
    if rows.is_empty() {
        return Err(InputError::OutOfDomain("rows"));
    }
    for r in rows {
        finite("rows.height_m", r.height_m)?;
        for k in 0..3 {
            finite("rows.sigma", r.sigma[k])?;
            finite("rows.scale", r.scale[k])?;
            if r.sigma[k] < 0.0 || r.scale[k] <= 0.0 {
                return Err(InputError::OutOfDomain("rows"));
            }
        }
    }
    if !rows.windows(2).all(|w| w[1].height_m >= w[0].height_m) {
        return Err(InputError::OutOfDomain("rows"));
    }
    if rows.windows(3).any(|w| w[0].height_m == w[1].height_m && w[1].height_m == w[2].height_m) {
        return Err(InputError::OutOfDomain("rows"));
    }
    finite("z", z)?;
    turbulence_at(rows, z).ok_or(InputError::OutOfDomain("z"))
}

// ---- Spectra (one-sided in temporal frequency ω [rad/s]) --------------------

/// Dryden longitudinal PSD, TM-2008-215633 eq. 2.107 [(m/s)²/(rad/s)].
pub fn dryden_longitudinal_psd(sigma: f64, scale: f64, airspeed: f64, omega: f64) -> f64 {
    let x = scale * omega / airspeed;
    sigma * sigma * (2.0 * scale / (PI * airspeed)) / (1.0 + x * x)
}

/// Dryden lateral / vertical PSD, TM-2008-215633 eq. 2.108.
pub fn dryden_lateral_psd(sigma: f64, scale: f64, airspeed: f64, omega: f64) -> f64 {
    let x = scale * omega / airspeed;
    let x2 = x * x;
    sigma * sigma * (scale / (PI * airspeed)) * (1.0 + 3.0 * x2) / ((1.0 + x2) * (1.0 + x2))
}

/// von Kármán longitudinal PSD, TM-2008-215633 eq. 2.89, written in ω with
/// Ω = ω/V (Φ(ω) = Φ(Ω)/V).
pub fn von_karman_longitudinal_psd(sigma: f64, scale: f64, airspeed: f64, omega: f64) -> f64 {
    let r = 1.339 * scale * omega / airspeed;
    let y = r * r;
    sigma * sigma * (2.0 * scale / (PI * airspeed)) / crate::math::pow(1.0 + y, 5.0 / 6.0)
}

/// von Kármán lateral / vertical PSD, TM-2008-215633 eq. 2.92 (in ω).
pub fn von_karman_lateral_psd(sigma: f64, scale: f64, airspeed: f64, omega: f64) -> f64 {
    let r = 1.339 * scale * omega / airspeed;
    let y = r * r;
    sigma * sigma * (scale / (PI * airspeed)) * (1.0 + 8.0 / 3.0 * y) / crate::math::pow(1.0 + y, 11.0 / 6.0)
}

// ---- Dryden time series, exact discretisation --------------------------------
//
// Longitudinal: an Ornstein–Uhlenbeck state x with unit variance,
//   x_{k+1} = e^{−aΔt} x_k + √(1 − e^{−2aΔt}) n_k,   u = σ x,
// has autocorrelation σ² e^{−a|τ|} at every lag; its spectrum is eq. 2.107
// (the inverse transform of eq. 2.107 with a = V/L, eq. 2.111).
//
// Lateral: the filter of eq. 2.110 is ∝ (a/√3 + s)/(s + a)². With
// z₁ = a·x, z₂ = ẋ for ẍ + 2aẋ + a²x = q n, q = 4a, the state is
//   ż = a [[0, 1], [−1, −2]] z + (0, 2√a) n,
// stationary covariance I, transition (A + aI nilpotent)
//   Φ = e^{−h} [[1 + h, h], [−h, 1 − h]],   h = aΔt,
// discrete noise covariance I − ΦΦᵀ, and the output
//   w = σ (z₁ + √3 z₂)/2
// has variance σ² and transfer function ∝ (a + √3 s)/(s + a)², i.e. the
// shape of eq. 2.110; its autocorrelation is σ² e^{−a|τ|}(1 − a|τ|/2),
// whose spectrum is eq. 2.108. σ and L may change between steps (the state
// stays normalised, a = V/L is re-evaluated each step). a = 0 freezes the
// field (V = 0).

/// Dryden turbulence generator for the three components (u, v, w).
#[derive(Clone, Debug)]
pub struct DrydenGenerator {
    rng: SplitMix64,
    x_u: f64,
    z_v: [f64; 2],
    z_w: [f64; 2],
}

impl DrydenGenerator {
    /// Start in the stationary distribution, drawn from `seed`.
    pub fn new(seed: u64) -> Self {
        let mut rng = SplitMix64(seed);
        let x_u = rng.gaussian();
        let z_v = [rng.gaussian(), rng.gaussian()];
        let z_w = [rng.gaussian(), rng.gaussian()];
        Self { rng, x_u, z_v, z_w }
    }

    /// Current gust (u, v, w) [m/s] for the given σ and L.
    pub fn gust(&self, p: &TurbulenceRow) -> [f64; 3] {
        let lat = |z: &[f64; 2], s: f64| s * (z[0] + f64::sqrt(3.0) * z[1]) / 2.0;
        [p.sigma[0] * self.x_u, lat(&self.z_v, p.sigma[1]), lat(&self.z_w, p.sigma[2])]
    }

    /// Advance by `dt` [s] at airspeed `airspeed` [m/s] with scale lengths
    /// from `p`, then return the gust at the new time.
    pub(crate) fn step(&mut self, p: &TurbulenceRow, airspeed: f64, dt: f64) -> [f64; 3] {
        let h_u = airspeed / p.scale[0] * dt;
        let e = crate::math::exp(-h_u);
        let s = (1.0 - e * e).max(0.0).sqrt();
        self.x_u = e * self.x_u + s * self.rng.gaussian();
        let (n1, n2) = (self.rng.gaussian(), self.rng.gaussian());
        lateral_step(&mut self.z_v, airspeed / p.scale[1] * dt, n1, n2);
        let (n1, n2) = (self.rng.gaussian(), self.rng.gaussian());
        lateral_step(&mut self.z_w, airspeed / p.scale[2] * dt, n1, n2);
        self.gust(p)
    }

    /// Checked `step`: σ ≥ 0, L > 0, airspeed ≥ 0, dt > 0, all finite.
    pub fn try_step(&mut self, p: &TurbulenceRow, airspeed: f64, dt: f64) -> Result<[f64; 3], InputError> {
        for k in 0..3 {
            finite("sigma", p.sigma[k])?;
            finite("scale", p.scale[k])?;
            if p.sigma[k] < 0.0 || p.scale[k] <= 0.0 {
                return Err(InputError::OutOfDomain("p"));
            }
        }
        finite("airspeed", airspeed)?;
        finite("dt", dt)?;
        if airspeed < 0.0 {
            return Err(InputError::OutOfDomain("airspeed"));
        }
        if dt <= 0.0 {
            return Err(InputError::OutOfDomain("dt"));
        }
        let g = self.step(p, airspeed, dt);
        if g.iter().all(|x| x.is_finite()) { Ok(g) } else { Err(InputError::NonFiniteResult("gust")) }
    }
}

/// One exact step of the normalised lateral state (see the block comment).
fn lateral_step(z: &mut [f64; 2], h: f64, n1: f64, n2: f64) {
    let e = crate::math::exp(-h);
    let phi = [[e * (1.0 + h), e * h], [-e * h, e * (1.0 - h)]];
    let nz = [phi[0][0] * z[0] + phi[0][1] * z[1], phi[1][0] * z[0] + phi[1][1] * z[1]];
    // Q = I − ΦΦᵀ, Cholesky factor (2×2). Rounding can leave tiny negatives
    // when h → 0; clamp them (Q → 0 there).
    let q11 = (1.0 - (phi[0][0] * phi[0][0] + phi[0][1] * phi[0][1])).max(0.0);
    let q12 = -(phi[0][0] * phi[1][0] + phi[0][1] * phi[1][1]);
    let q22 = (1.0 - (phi[1][0] * phi[1][0] + phi[1][1] * phi[1][1])).max(0.0);
    let l11 = q11.sqrt();
    let l21 = if l11 > 0.0 { q12 / l11 } else { 0.0 };
    let l22 = (q22 - l21 * l21).max(0.0).sqrt();
    z[0] = nz[0] + l11 * n1;
    z[1] = nz[1] + l21 * n1 + l22 * n2;
}

// ---- Vertical-flight discrete gusts (Duet D-85) -----------------------------
//
// NASA/TM-2008-215633 §2.3.15 (p. 2-118 [182]): "the turbulence model in
// section 2.3.6 should be applied to ascending and descending aerospace
// vehicles when the angle between the flight path and the local vertical is
// ≤30º. Similarly, the turbulence model in sections 2.3.12 and 2.3.14 should
// be applied to aerospace vehicles when the angle between the flight path and
// the local horizontal is ≤30º. In the remaining flight path region ... both
// turbulence models should be independently applied and the most adverse
// responses used in the design." The vertical-flight model of §2.3.6 is the
// pair of discrete gusts of §2.3.7 (p. 2-75 – 2-82): the classical NASA
// quasi-square gust (eqs. 2.73, 2.74) and the NASA 1997 1-cos gust (eqs.
// 2.77, 2.82). The 30° limit and every gust constant are passed in from
// data/reference/tm2008_table2_70_71.yaml (`vertical_flight`), so this file
// holds the equations only.

/// Which turbulence model of TM-2008-215633 applies (§2.3.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightRegime {
    /// Flight path within `limit` of the local vertical: discrete gusts of
    /// §2.3.6 – 2.3.7, not the horizontal-flight spectra.
    Vertical,
    /// Flight path within `limit` of the local horizontal: §2.3.12 – 2.3.14.
    Horizontal,
    /// In between: apply both independently and keep the more adverse.
    Both,
}

/// Regime for a flight path at `from_vertical` [rad] from the local vertical
/// (0 straight up, π straight down), with the §2.3.15 limit `limit` [rad].
pub(crate) fn flight_regime(from_vertical: f64, limit: f64) -> FlightRegime {
    let from_horizontal = (FRAC_PI_2 - from_vertical).abs();
    if from_vertical <= limit || PI - from_vertical <= limit {
        FlightRegime::Vertical
    } else if from_horizontal <= limit {
        FlightRegime::Horizontal
    } else {
        FlightRegime::Both
    }
}

/// Checked `flight_regime`: finite, 0 ≤ from_vertical ≤ π, 0 < limit < π/4
/// (above π/4 the two bands would overlap).
pub fn try_flight_regime(from_vertical: f64, limit: f64) -> Result<FlightRegime, InputError> {
    finite("from_vertical", from_vertical)?;
    finite("limit", limit)?;
    if !(0.0..=PI).contains(&from_vertical) {
        return Err(InputError::OutOfDomain("from_vertical"));
    }
    if !(limit > 0.0 && limit < FRAC_PI_4) {
        return Err(InputError::OutOfDomain("limit"));
    }
    Ok(flight_regime(from_vertical, limit))
}

/// Constants of the classical NASA discrete gust, TM-2008-215633 §2.3.7.2
/// (p. 2-77 [141]), eqs. 2.73 – 2.74.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassicalGust {
    /// Height interval of the 1-cos leading and trailing edges [m] (30 m).
    pub edge_m: f64,
    /// Amplitude below `hb_low_m` [m/s] (6 m/s, 1-percent risk).
    pub amplitude_low: f64,
    /// Amplitude above `hb_high_m` [m/s] (9 m/s).
    pub amplitude_high: f64,
    /// Gust base below which the low amplitude applies [m] (300 m).
    pub hb_low_m: f64,
    /// Gust base above which the high amplitude applies [m] (1,000 m).
    pub hb_high_m: f64,
}

/// Eq. 2.74: amplitude A [m/s] for a gust whose base is `hb` [m] above
/// natural grade, linear between the two bases.
pub fn classical_amplitude(g: &ClassicalGust, hb: f64) -> f64 {
    if hb < g.hb_low_m {
        g.amplitude_low
    } else if hb > g.hb_high_m {
        g.amplitude_high
    } else {
        (g.amplitude_high - g.amplitude_low) / (g.hb_high_m - g.hb_low_m) * (hb - g.hb_low_m) + g.amplitude_low
    }
}

/// Eq. 2.73: gust speed [m/s] at height `h` for a gust of amplitude `a`,
/// base `hb` and thickness `lambda` [m]; zero outside [hb, hb + λ].
pub(crate) fn classical_gust(g: &ClassicalGust, a: f64, hb: f64, lambda: f64, h: f64) -> f64 {
    let e = g.edge_m;
    if h < hb || h > hb + lambda {
        0.0
    } else if h <= hb + e {
        a / 2.0 * (1.0 - crate::math::cos(PI / e * (h - hb)))
    } else if h < hb + lambda - e {
        a
    } else {
        a / 2.0 * (1.0 - crate::math::cos(PI / e * (h - hb - lambda)))
    }
}

/// Checked `classical_gust`: all finite, edge > 0, a ≥ 0, λ ≥ 2·edge.
pub fn try_classical_gust(g: &ClassicalGust, a: f64, hb: f64, lambda: f64, h: f64) -> Result<f64, InputError> {
    for (n, x) in [("edge_m", g.edge_m), ("a", a), ("hb", hb), ("lambda", lambda), ("h", h)] {
        finite(n, x)?;
    }
    if g.edge_m <= 0.0 || a < 0.0 {
        return Err(InputError::OutOfDomain("gust"));
    }
    if lambda < 2.0 * g.edge_m {
        return Err(InputError::OutOfDomain("lambda"));
    }
    Ok(classical_gust(g, a, hb, lambda, h))
}

/// Eq. 2.82 (p. 2-80 [144]): NASA 1997 gust magnitude Vm [m/s] for
/// turbulence σ [m/s], scale L [m] and gust half-width dm [m],
///   Vm = k σ √(1 − (2/π) tan⁻¹(1 / (π dm / L))),
/// with k the multiple of the fractional standard deviation (the TM's
/// assumption (1): k = 2.8). The nominal k is that printed 2.8 with
/// `NASA1997_K_FLAG` (D-85 review 1 ruling 2, wording from review D-85-2):
/// the original authors' NASA/CR-1998-208859 §6.2 p. 86 also prints 2.8;
/// Table 2-63 matches k ≈ 2.7, a presumed tabulation slip (no erratum found).
pub const NASA1997_K_FLAG: &str = "主值 k = 2.8；Table 2-63 的 2.7 為推定製表誤代（未見官方勘誤）; k = 2.8 is printed in TM-2008-215633 eq. 2.82 assumption (1) and in NASA/CR-1998-208859 §6.2 p. 86 assumption 1";
pub(crate) fn nasa1997_magnitude(k: f64, sigma: f64, scale: f64, dm: f64) -> f64 {
    // tan⁻¹(1 / (π dm / L)) = atan2(L, π dm) for L, dm > 0.
    k * sigma * (1.0 - 2.0 / PI * crate::math::atan2(scale, PI * dm)).max(0.0).sqrt()
}

/// Eq. 2.77 (p. 2-78 [142]): 1-cos gust of magnitude `vm` and half-width
/// `dm` at distance `d` into the gust; zero outside [0, 2 dm].
pub fn one_minus_cos_gust(vm: f64, dm: f64, d: f64) -> f64 {
    if d < 0.0 || d > 2.0 * dm {
        0.0
    } else {
        vm / 2.0 * (1.0 - crate::math::cos(PI * d / dm))
    }
}

/// Checked NASA 1997 gust: k, σ ≥ 0, L, dm > 0, all finite.
pub fn try_nasa1997_magnitude(k: f64, sigma: f64, scale: f64, dm: f64) -> Result<f64, InputError> {
    for (n, x) in [("k", k), ("sigma", sigma), ("scale", scale), ("dm", dm)] {
        finite(n, x)?;
    }
    if k < 0.0 || sigma < 0.0 || scale <= 0.0 || dm <= 0.0 {
        return Err(InputError::OutOfDomain("gust"));
    }
    Ok(nasa1997_magnitude(k, sigma, scale, dm))
}

// ---- Mean wind above the IGRA top: ERA5 flight-day profile (Duet D-85) --------

/// Flag on wind from a final ERA5 analysis (data/reference/era5/manifest.yaml).
pub const ERA5_FLAG: &str = "ERA5 (Contains modified Copernicus Climate Change Service information)";
/// Flag on wind from an analysis that may still be preliminary ERA5T
/// (manifest `era5t_note`: Flights 12 – 14, read on the extraction date).
pub const ERA5T_FLAG: &str = "【ERA5T 初步】 (Contains modified Copernicus Climate Change Service information)";
/// Flag on a flight with no public liftoff clock time (Flight 15): no
/// flight-day profile, IGRA statistics only.
pub const NO_LIFTOFF_FLAG: &str = "【無升空時刻】";
/// Flag on the zero mean wind above the highest data level.
pub const NO_DATA_FLAG: &str = "模式層頂以上沒有資料: no wind data above the top level; mean wind taken as 0";

/// One ERA5 pressure level: geopotential height [m'] (geopotential /
/// 9.80665) and u (east), v (north) [m/s].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Era5Level {
    pub zh_m: f64,
    pub u: f64,
    pub v: f64,
}

/// Linear in time between two analyses on the same pressure levels
/// (sorted by height), weight `f` in [0, 1] on `b`【推導】.
pub fn era5_time_blend(a: &[Era5Level], b: &[Era5Level], f: f64) -> Vec<Era5Level> {
    a.iter()
        .zip(b)
        .map(|(x, y)| Era5Level { zh_m: x.zh_m + f * (y.zh_m - x.zh_m), u: x.u + f * (y.u - x.u), v: x.v + f * (y.v - x.v) })
        .collect()
}

/// Height above the model surface of the ERA5 10 m wind [m].
const SURFACE_WIND_HEIGHT_M: f64 = 10.0;

/// The ERA5 10 m wind as a profile point; `zsfc_m` is the geopotential
/// height of the model surface (flight_day_surface.csv).
pub fn surface_wind_level(zsfc_m: f64, u10: f64, v10: f64) -> Era5Level {
    Era5Level { zh_m: zsfc_m + SURFACE_WIND_HEIGHT_M, u: u10, v: v10 }
}

/// The pressure levels with the 10 m wind as the lowest point. Err when the
/// surface point is not finite or not below the lowest level (a surface
/// pressure under 1000 hPa puts that level below ground).
pub fn try_with_surface_wind(surface: Era5Level, levels: &[Era5Level]) -> Result<Vec<Era5Level>, InputError> {
    for (n, x) in [("surface.zh_m", surface.zh_m), ("surface.u", surface.u), ("surface.v", surface.v)] {
        finite(n, x)?;
    }
    let first = levels.first().ok_or(InputError::OutOfDomain("levels"))?;
    if !(surface.zh_m < first.zh_m) {
        return Err(InputError::OutOfDomain("surface.zh_m"));
    }
    Ok(std::iter::once(surface).chain(levels.iter().copied()).collect())
}

/// `levels` with those of `upper` (the ERA5 model levels of the same time, both
/// sorted by height) that lie above its highest one. Between the two the wind is
/// linear in geopotential height like everywhere else, so it has no step there.
/// Err when `upper` does not rise, does not reach down to the top of `levels`, or
/// has nothing above it.
pub fn try_with_upper_wind(levels: &[Era5Level], upper: &[Era5Level]) -> Result<Vec<Era5Level>, InputError> {
    for l in upper {
        for (n, x) in [("upper.zh_m", l.zh_m), ("upper.u", l.u), ("upper.v", l.v)] {
            finite(n, x)?;
        }
    }
    let top = levels.last().ok_or(InputError::OutOfDomain("levels"))?.zh_m;
    finite("levels.zh_m", top)?;
    let reaches = upper.first().is_some_and(|l| l.zh_m <= top) && upper.last().is_some_and(|l| l.zh_m > top);
    if !reaches || !upper.windows(2).all(|w| w[1].zh_m > w[0].zh_m) {
        return Err(InputError::OutOfDomain("upper.zh_m"));
    }
    Ok(levels.iter().copied().chain(upper.iter().copied().filter(|l| l.zh_m > top)).collect())
}

/// Flag on the flight-day mean wind below the lowest ERA5 point given (10 m
/// with `try_with_surface_wind`, otherwise 1000 hPa): held to the ground
/// 【推導】.
pub const BELOW_ERA5_FLAG: &str = "【推導】 below the lowest ERA5 point: that point's wind held to the ground";

/// Flight-day mean wind at geometric altitude `z` [m] from one flight's ERA5
/// profile (levels sorted by geopotential height): linear in geopotential
/// height between levels (flag `era5_flag`; spreads 0: one analysis, no
/// spread given【找不到】); below the lowest level that level's wind with
/// `BELOW_ERA5_FLAG`; above the top level zero with `NO_DATA_FLAG`. None for
/// an empty profile.
pub(crate) fn flight_day_mean_wind(era5: &[Era5Level], era5_flag: &'static str, z: f64, lat: f64) -> Option<MeanWind> {
    let (first, last) = (era5.first()?, era5.last()?);
    let h = geopotential_height(z, lat);
    let at = |u: f64, v: f64, flag: &'static str| MeanWind { u, v, u_sd: 0.0, v_sd: 0.0, flag };
    if h > last.zh_m {
        return Some(at(0.0, 0.0, NO_DATA_FLAG));
    }
    if h < first.zh_m {
        return Some(at(first.u, first.v, BELOW_ERA5_FLAG));
    }
    for w in era5.windows(2) {
        if h <= w[1].zh_m {
            let f = (h - w[0].zh_m) / (w[1].zh_m - w[0].zh_m);
            return Some(at(w[0].u + f * (w[1].u - w[0].u), w[0].v + f * (w[1].v - w[0].v), era5_flag));
        }
    }
    Some(at(first.u, first.v, era5_flag)) // a single level, h equal to it
}

/// Checked `flight_day_mean_wind`: at least one level, levels finite with
/// strictly increasing heights; `z` finite.
pub fn try_flight_day_mean_wind(era5: &[Era5Level], era5_flag: &'static str, z: f64, lat: f64) -> Result<MeanWind, InputError> {
    if era5.is_empty() {
        return Err(InputError::OutOfDomain("era5"));
    }
    for l in era5 {
        for (n, x) in [("era5.zh_m", l.zh_m), ("era5.u", l.u), ("era5.v", l.v)] {
            finite(n, x)?;
        }
    }
    if !era5.windows(2).all(|w| w[1].zh_m > w[0].zh_m) {
        return Err(InputError::OutOfDomain("era5"));
    }
    finite("z", z)?;
    finite("lat", lat)?;
    flight_day_mean_wind(era5, era5_flag, z, lat).ok_or(InputError::OutOfDomain("era5"))
}
