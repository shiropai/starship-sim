//! Ship entry guidance (spec §5.1, C50): planar entry over a spherical,
//! non-rotating Earth at constant angle of attack, steered with the bank angle
//! σ. Every guidance cycle a numerical predictor integrates to the flip
//! altitude and bisects cos σ ∈ [0, 1] so that the predicted ground range at
//! the flip equals the target range (predictor–corrector entry guidance).
//! Density: US1976 below 86 km, NRLMSISE-00 above (daily inputs fixed).

use crate::env::constants::{MU_EARTH, R_EARTH_EQ};
use crate::env::nrlmsise00::{gtd7, Input, Switches};
use crate::env::us1976;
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
}

pub fn density(h: f64) -> f64 {
    if h <= 86_000.0 {
        us1976::at_geometric(h.max(-5_000.0)).map(|a| a.density).unwrap_or(0.0)
    } else {
        let o = gtd7(&Input { iyd: 172, sec: 29000.0, alt: h / 1000.0, glat: 26.0, glong: -97.0, stl: 12.0, f107a: 150.0, f107: 150.0, ap: [4.0; 7] }, &Switches::default());
        o.density_si()
    }
}

fn deriv(s: &EntryState, sigma: f64, m: &EntryModel) -> [f64; 4] {
    let r = R_EARTH_EQ + s.h;
    let rho = density(s.h) * m.density_scale;
    let q = 0.5 * rho * s.v * s.v;
    let lift = q * m.sref * m.cl * m.aero_scale_l;
    let drag = q * m.sref * m.cd * m.aero_scale_d;
    let g = MU_EARTH / (r * r);
    [
        s.v * sin(s.gamma),
        s.v * cos(s.gamma) * R_EARTH_EQ / r,
        -drag / m.mass - g * sin(s.gamma),
        lift * cos(sigma) / (m.mass * s.v) - (g / s.v - s.v / r) * cos(s.gamma),
    ]
}

pub fn step(s: &EntryState, sigma: f64, m: &EntryModel, dt: f64) -> EntryState {
    let add = |s: &EntryState, k: &[f64; 4], h: f64| EntryState { h: s.h + h * k[0], range: s.range + h * k[1], v: s.v + h * k[2], gamma: s.gamma + h * k[3] };
    let k1 = deriv(s, sigma, m);
    let k2 = deriv(&add(s, &k1, 0.5 * dt), sigma, m);
    let k3 = deriv(&add(s, &k2, 0.5 * dt), sigma, m);
    let k4 = deriv(&add(s, &k3, dt), sigma, m);
    let mut k = [0.0; 4];
    for i in 0..4 {
        k[i] = (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
    add(s, &k, dt)
}

/// Stagnation heat flux [W/m²] and dynamic pressure [Pa] at a state.
pub fn loads(s: &EntryState, m: &EntryModel) -> (f64, f64) {
    let rho = density(s.h) * m.density_scale;
    let q = 0.5 * rho * s.v * s.v;
    // Newtonian stagnation pressure ≈ ρ v² (hypersonic limit); total enthalpy ≈ v²/2.
    let heat = sutton_graves(SUTTON_GRAVES_K_AIR, rho * s.v * s.v, m.nose_radius, 0.5 * s.v * s.v, m.wall_enthalpy).max(0.0);
    (heat, q)
}

/// Integrate with fixed bank to `h_flip`; returns the state there (range interpolated).
pub fn predict(s0: &EntryState, sigma: f64, m: &EntryModel, h_flip: f64, dt: f64) -> EntryState {
    let mut s = *s0;
    for _ in 0..200_000 {
        let n = step(&s, sigma, m, dt);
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
pub fn guidance(s: &EntryState, m: &EntryModel, target: f64, h_flip: f64) -> f64 {
    let range_at = |c: f64| predict(s, acos(c.clamp(-1.0, 1.0)), m, h_flip, 1.0).range;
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
