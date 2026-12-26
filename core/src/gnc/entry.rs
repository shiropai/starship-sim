//! Ship entry guidance (spec §5.1, C50): planar entry over a spherical Earth
//! at constant angle of attack, steered with the bank angle σ. The Earth's
//! rotation enters through its component normal to the flight plane
//! (`EntryModel::omega_normal`; exact along the equator, C76 compares it with
//! the three-dimensional model). Every guidance cycle a numerical predictor integrates to the flip
//! altitude and bisects cos σ ∈ [0, 1] so that the predicted ground range at
//! the flip equals the target range (predictor–corrector entry guidance).
//! Density: from the caller through [`DensityModel`] (C105 part 3, Duet D-39;
//! supervisor D-39 review 1): guidance passes the onboard `NominalAtmosphere`,
//! the simulation the `TrueAtmosphere`, each built from its own
//! `AtmosphereConfig` (the flight day's `SpaceWeather` and the entry
//! location). Nothing in this file fixes F10.7, Ap, the day or the site.

use crate::check::{self, InputError};
use crate::env::earth::{EGM2008_GM, WGS84_A};
use crate::env::dispersion::{NominalAtmosphere, TrueAtmosphere};
use crate::math::{acos, cos, sin};
use crate::thermo::stagnation::{sutton_graves, SUTTON_GRAVES_K_AIR};

#[derive(Clone, Copy, Debug)]
pub struct EntryState {
    pub h: f64,
    pub range: f64,
    pub v: f64,
    pub gamma: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct EntryModel {
    pub mass: f64,
    pub sref: f64,
    pub cl: f64,
    pub cd: f64,
    pub nose_radius: f64,
    pub wall_enthalpy: f64,
    pub density_scale: f64,
    pub aero_scale_l: f64,
    pub aero_scale_d: f64,
    /// Earth rotation rate along the normal of the flight plane [rad/s]:
    /// Ω cos i for an orbit plane of inclination i, positive flying east.
    /// 0 = non-rotating. The speeds of `EntryState` are Earth-relative.
    pub omega_normal: f64,
}

/// Density source of the integrator: altitude [m] → density [kg/m³] before
/// the model's `density_scale`, from the caller's [`DensityModel`].
type Rho<'a> = &'a dyn Fn(f64) -> Result<f64, InputError>;

fn deriv_with(s: &EntryState, sigma: f64, m: &EntryModel, rho_at: Rho) -> Result<[f64; 4], InputError> {
    let r = WGS84_A + s.h;
    let rho = rho_at(s.h)? * m.density_scale;
    let q = 0.5 * rho * s.v * s.v;
    let lift = q * m.sref * m.cl * m.aero_scale_l;
    let drag = q * m.sref * m.cd * m.aero_scale_d;
    let g = EGM2008_GM / (r * r);
    let w = m.omega_normal;
    let centrifugal = w * w * r;
    Ok([
        s.v * sin(s.gamma),
        s.v * cos(s.gamma) * WGS84_A / r,
        -drag / m.mass - g * sin(s.gamma) + centrifugal * sin(s.gamma),
        lift * cos(sigma) / (m.mass * s.v) - (g / s.v - s.v / r) * cos(s.gamma) + 2.0 * w + centrifugal * cos(s.gamma) / s.v,
    ])
}

fn step_with(s: &EntryState, sigma: f64, m: &EntryModel, dt: f64, rho_at: Rho) -> Result<EntryState, InputError> {
    let add = |s: &EntryState, k: &[f64; 4], h: f64| EntryState { h: s.h + h * k[0], range: s.range + h * k[1], v: s.v + h * k[2], gamma: s.gamma + h * k[3] };
    let k1 = deriv_with(s, sigma, m, rho_at)?;
    let k2 = deriv_with(&add(s, &k1, 0.5 * dt), sigma, m, rho_at)?;
    let k3 = deriv_with(&add(s, &k2, 0.5 * dt), sigma, m, rho_at)?;
    let k4 = deriv_with(&add(s, &k3, dt), sigma, m, rho_at)?;
    let mut k = [0.0; 4];
    for i in 0..4 {
        k[i] = (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
    Ok(add(s, &k, dt))
}

fn loads_with(s: &EntryState, m: &EntryModel, rho_at: Rho) -> Result<(f64, f64), InputError> {
    let rho = rho_at(s.h)? * m.density_scale;
    let q = 0.5 * rho * s.v * s.v;
    // Newtonian stagnation pressure ≈ ρ v² (hypersonic limit); total enthalpy ≈ v²/2.
    let heat = sutton_graves(SUTTON_GRAVES_K_AIR, rho * s.v * s.v, m.nose_radius, 0.5 * s.v * s.v, m.wall_enthalpy).max(0.0);
    Ok((heat, q))
}

/// Unchecked density for the unchecked functions below: an atmosphere error
/// becomes NaN, as the old fixed-input density could not fail (C113 compares
/// the checked functions with these, bit for bit, on legal inputs).
fn unchecked_rho(atm: &dyn DensityModel) -> impl Fn(f64) -> Result<f64, InputError> + '_ {
    move |h: f64| Ok(atm.try_density(h).unwrap_or(f64::NAN))
}

// The unchecked functions are kept only for the in-crate C113 bit-for-bit
// check (D-10).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn step(s: &EntryState, sigma: f64, m: &EntryModel, dt: f64, atm: &dyn DensityModel) -> EntryState {
    match step_with(s, sigma, m, dt, &unchecked_rho(atm)) {
        Ok(n) => n,
        Err(_) => unreachable!("unchecked density cannot fail"),
    }
}

/// Stagnation heat flux [W/m²] and dynamic pressure [Pa] at a state.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn loads(s: &EntryState, m: &EntryModel, atm: &dyn DensityModel) -> (f64, f64) {
    match loads_with(s, m, &unchecked_rho(atm)) {
        Ok(l) => l,
        Err(_) => unreachable!("unchecked density cannot fail"),
    }
}

/// Integrate with fixed bank to `h_flip`; returns the state there (range interpolated).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn predict(s0: &EntryState, sigma: f64, m: &EntryModel, h_flip: f64, dt: f64, atm: &dyn DensityModel) -> EntryState {
    let mut s = *s0;
    for _ in 0..200_000 {
        let n = step(&s, sigma, m, dt, atm);
        if n.v < 1.0 && n.h > h_flip {
            // C91 (external audit #11): stopped above the flip altitude;
            // return the state as it is instead of extrapolating to h_flip.
            return n;
        }
        if n.h <= h_flip {
            // s.h > h_flip >= n.h, so the denominator is positive.
            let f = (s.h - h_flip) / (s.h - n.h);
            return EntryState { h: h_flip, range: s.range + f * (n.range - s.range), v: s.v + f * (n.v - s.v), gamma: s.gamma + f * (n.gamma - s.gamma) };
        }
        s = n;
    }
    s
}

/// Bank angle that makes the predicted range at the flip equal `target`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn guidance(s: &EntryState, m: &EntryModel, target: f64, h_flip: f64, atm: &dyn DensityModel) -> f64 {
    let range_at = |c: f64| predict(s, acos(c.clamp(-1.0, 1.0)), m, h_flip, 1.0, atm).range;
    let (mut lo, mut hi) = (0.0f64, 1.0f64); // cos σ
    if range_at(hi) < target {
        return 0.0; // full lift up
    }
    if range_at(lo) > target {
        return core::f64::consts::FRAC_PI_2;
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if range_at(mid) < target { lo = mid } else { hi = mid }
    }
    acos(0.5 * (lo + hi))
}

// ---------------------------------------------------------------------------
// C113: checked entry points. Each validates its arguments, calls the
// unchecked function above unchanged (legal inputs give bit-identical
// results) and refuses a non-finite result instead of returning it.

fn check_state(s: &EntryState) -> Result<(), InputError> {
    check::finite("state.h", s.h)?;
    check::finite("state.range", s.range)?;
    check::positive("state.v", s.v)?;
    check::finite("state.gamma", s.gamma)?;
    // The radius R + h must be positive.
    if !(WGS84_A + s.h > 0.0) {
        return Err(InputError::OutOfDomain("state.h"));
    }
    Ok(())
}

fn check_model(m: &EntryModel) -> Result<(), InputError> {
    check::positive("model.mass", m.mass)?;
    check::non_negative("model.sref", m.sref)?;
    check::finite("model.cl", m.cl)?;
    check::non_negative("model.cd", m.cd)?;
    check::positive("model.nose_radius", m.nose_radius)?;
    check::finite("model.wall_enthalpy", m.wall_enthalpy)?;
    check::non_negative("model.density_scale", m.density_scale)?;
    check::finite("model.aero_scale_l", m.aero_scale_l)?;
    check::non_negative("model.aero_scale_d", m.aero_scale_d)?;
    check::finite("model.omega_normal", m.omega_normal)
}

fn finite_state(name: &'static str, s: &EntryState) -> Result<(), InputError> {
    check::finite_result(name, [s.h, s.range, s.v, s.gamma].iter())
}

fn predict_finite_with(s0: &EntryState, sigma: f64, m: &EntryModel, h_flip: f64, dt: f64, rho_at: Rho) -> Result<EntryState, InputError> {
    let mut s = *s0;
    for _ in 0..200_000 {
        let n = step_with(&s, sigma, m, dt, rho_at)?;
        finite_state("predict", &n)?;
        if n.v < 1.0 && n.h > h_flip {
            return Ok(n);
        }
        if n.h <= h_flip {
            let f = (s.h - h_flip) / (s.h - n.h);
            let out = EntryState { h: h_flip, range: s.range + f * (n.range - s.range), v: s.v + f * (n.v - s.v), gamma: s.gamma + f * (n.gamma - s.gamma) };
            finite_state("predict", &out)?;
            return Ok(out);
        }
        s = n;
    }
    Ok(s)
}

fn guidance_with(s: &EntryState, m: &EntryModel, target: f64, h_flip: f64, rho_at: Rho) -> Result<f64, InputError> {
    check_state(s)?;
    check_model(m)?;
    check::finite("target", target)?;
    check::finite("h_flip", h_flip)?;
    let range_at = |c: f64| predict_finite_with(s, acos(c.clamp(-1.0, 1.0)), m, h_flip, 1.0, rho_at).map(|p| p.range);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    if range_at(hi)? < target {
        return Ok(0.0);
    }
    if range_at(lo)? > target {
        return Ok(core::f64::consts::FRAC_PI_2);
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if range_at(mid)? < target { lo = mid } else { hi = mid }
    }
    let b = acos(0.5 * (lo + hi));
    check::finite_result("guidance", [b].iter())?;
    Ok(b)
}

// ---------------------------------------------------------------------------
// C105 part 3 (Duet D-39): the atmosphere is an input. Every checked entry
// point takes it from the caller: guidance passes the onboard
// `NominalAtmosphere`, the simulation passes the `TrueAtmosphere`, each built
// from its own `AtmosphereConfig` (`SpaceWeather` with the flight day's
// observed indices, data/entry.yaml `space_weather`, and the entry
// location). The old path with fixed NRLMSISE day inputs is removed
// (supervisor D-39 review 1).

/// A density source for the planar entry model: geometric altitude [m] →
/// density [kg/m³].
pub trait DensityModel {
    fn try_density(&self, h: f64) -> Result<f64, InputError>;
}

impl DensityModel for NominalAtmosphere {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        self.try_at(h).map(|a| a.density)
    }
}

impl DensityModel for TrueAtmosphere {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        self.try_at(h).map(|a| a.density)
    }
}

fn rho_of(atm: &dyn DensityModel) -> impl Fn(f64) -> Result<f64, InputError> + '_ {
    move |h: f64| {
        let rho = atm.try_density(h)?;
        if rho.is_finite() && rho >= 0.0 { Ok(rho) } else { Err(InputError::NonFiniteResult("density")) }
    }
}

/// Density from `atm` at altitude `h` [m]: finite altitude, finite density ≥ 0.
pub fn try_density(h: f64, atm: &dyn DensityModel) -> Result<f64, InputError> {
    check::finite("h", h)?;
    rho_of(atm)(h)
}

/// Checked [`step`]: speed > 0 (the γ equation divides by v), mass > 0,
/// dt > 0; density from `atm` (the simulation's atmosphere).
pub fn try_step(s: &EntryState, sigma: f64, m: &EntryModel, dt: f64, atm: &dyn DensityModel) -> Result<EntryState, InputError> {
    check_state(s)?;
    check::finite("sigma", sigma)?;
    check_model(m)?;
    check::positive("dt", dt)?;
    let n = step_with(s, sigma, m, dt, &rho_of(atm))?;
    finite_state("step", &n)?;
    Ok(n)
}

/// Checked [`loads`] with the density from `atm`.
pub fn try_loads(s: &EntryState, m: &EntryModel, atm: &dyn DensityModel) -> Result<(f64, f64), InputError> {
    check_state(s)?;
    check_model(m)?;
    let l = loads_with(s, m, &rho_of(atm))?;
    check::finite_result("loads", [l.0, l.1].iter())?;
    Ok(l)
}

/// Checked [`predict`]: stops with an error as soon as a step leaves the
/// finite numbers; density from `atm` (guidance's onboard model).
pub fn try_predict(s0: &EntryState, sigma: f64, m: &EntryModel, h_flip: f64, dt: f64, atm: &dyn DensityModel) -> Result<EntryState, InputError> {
    check_state(s0)?;
    check::finite("sigma", sigma)?;
    check_model(m)?;
    check::finite("h_flip", h_flip)?;
    check::positive("dt", dt)?;
    predict_finite_with(s0, sigma, m, h_flip, dt, &rho_of(atm))
}

/// Checked [`guidance`]: the same bisection, each prediction checked; the
/// predictor's density from `atm` (normally a `NominalAtmosphere`).
pub fn try_guidance(s: &EntryState, m: &EntryModel, target: f64, h_flip: f64, atm: &dyn DensityModel) -> Result<f64, InputError> {
    guidance_with(s, m, target, h_flip, &rho_of(atm))
}
