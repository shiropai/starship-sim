//! Wind for the truth atmosphere (spec §16.9 C105 part 2, Duet D-18).
//!
//! Two parts, both pure functions of data passed in by the caller:
//!
//! 1. Mean wind versus altitude from the IGRA station statistics of D-09
//!    (data/atmosphere/starbase/igra_usm00072250_stats.json, USM00072250
//!    Brownsville). Each level stores the mean and sample standard deviation
//!    of u (towards east) and v (towards north) and the mean geopotential
//!    height of the level. The profile is linear in geopotential height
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
//!    lateral components (TM §2.3.13). TM §2.3.15 (p. 2-117): when the
//!    flight path is within 30° of vertical the vertical-flight model
//!    applies and the horizontal-flight spectra here are not the full
//!    criterion【推導】; the caller is responsible for the frame mapping.

use crate::env::us1976;
use crate::gnc::check::{finite, InputError};
use crate::determinism::SplitMix64;
use core::f64::consts::PI;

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
/// top level there is no HWM14 here: 【找不到】).
pub fn mean_wind(levels: &[WindLevel], z: f64) -> Option<MeanWind> {
    let h = us1976::geopotential(z);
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
pub fn try_mean_wind(levels: &[WindLevel], z: f64) -> Result<MeanWind, InputError> {
    check_levels(levels)?;
    finite("z", z)?;
    mean_wind(levels, z).ok_or(InputError::OutOfDomain("z"))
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
pub fn turbulence_at(rows: &[TurbulenceRow], z: f64) -> Option<TurbulenceRow> {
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
    pub fn step(&mut self, p: &TurbulenceRow, airspeed: f64, dt: f64) -> [f64; 3] {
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
