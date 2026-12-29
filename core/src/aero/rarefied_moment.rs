//! C131 part 1 (Duet D-119): pitching moment through the rarefied regime.
//!
//! Free molecular: each panel's pressure and shear from `rarefied::fm_panel`
//! (Schaaf & Chambré, fully diffuse walls), summed with the moment of each
//! panel's force about its centroid lever. Continuum: modified Newtonian
//! pressure on the same panels (`newtonian::panel_cp`), no shear. Neither
//! limit accounts for one panel shading another; the bodies used here are
//! convex, so none does.
//!
//! Bridging, two forms:
//! - sine-squared (R. G. Wilmoth, R. A. Mitcheltree, J. N. Moss, "Low-Density
//!   Aerodynamics of the Stardust Sample Return Capsule", AIAA 97-2510, NASA
//!   Langley, 1997, NTRS 20040105522, PDF p. 3, eqs. (1)-(2)):
//!   C = C_cont + (C_fm − C_cont) sin²φ, φ = π (a₁ + a₂ log₁₀ Kn), applied by
//!   the paper to axial force, normal force and pitching moment, with the
//!   continuum limit Kn = 0.001 and the free-molecular limit Kn = 10 (PDF
//!   p. 4). a₁ and a₂ follow from sin²φ = 0 and 1 at the two limits
//!   (【推導】, data/reference/c131/sources.yaml: 3/8 and 1/8);
//! - erf-log (`rarefied::bridge`, Wilmoth, Blanchard & Moss 1998, C15/C81),
//!   the form the simulator uses for forces.
//!
//! Stardust geometry (`SphereCone`): Wilmoth et al. 1997, PDF p. 2: 60-deg
//! half-angle spherically blunted cone forebody, 30-deg half-angle conical
//! afterbody, nose radius 0.2286 m, shoulder radius 0.01905 m, overall
//! diameter 0.8128 m, afterbody base radius 0.2116 m. The profile is built
//! from those six numbers: spherical nose, straight cone tangent to it, a
//! shoulder torus tangent to the cone and to the afterbody cone, a flat base.

use super::flapped_body::Revolution;
use super::newtonian::{cp_max, panel_cp, Panel};
use super::rarefied::fm_panel;
use crate::check::{finite, finite_result, non_negative, positive, InputError};
use crate::math::{cos, log10, sin};
use nalgebra::Vector3;

type V3 = Vector3<f64>;

/// Blunted cone with a shoulder torus and a conical afterbody, axis along +x
/// from the nose at x = 0. Angles in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereCone {
    pub nose_radius: f64,
    pub shoulder_radius: f64,
    /// Maximum body radius (half the overall diameter).
    pub max_radius: f64,
    /// Forebody cone half-angle.
    pub fore_half_angle: f64,
    /// Afterbody cone half-angle (the afterbody narrows aft).
    pub aft_half_angle: f64,
    /// Radius of the flat base.
    pub base_radius: f64,
}

impl SphereCone {
    /// Meridian points (x, r) from the nose to the base edge, `n_arc` steps
    /// on each curved part. Errors if the parts do not fit together (cone or
    /// afterbody of non-positive length).
    pub fn try_profile(&self, n_arc: usize) -> Result<Vec<(f64, f64)>, InputError> {
        for (n, v) in [("nose radius", self.nose_radius), ("shoulder radius", self.shoulder_radius), ("max radius", self.max_radius), ("base radius", self.base_radius)] {
            positive(n, v)?;
        }
        let half_pi = 0.5 * core::f64::consts::PI;
        for (n, v) in [("fore half-angle", self.fore_half_angle), ("aft half-angle", self.aft_half_angle)] {
            positive(n, v)?;
            if !(v < half_pi) {
                return Err(InputError::OutOfDomain("half-angle must be below 90 deg"));
            }
        }
        if n_arc == 0 {
            return Err(InputError::OutOfDomain("n_arc = 0"));
        }
        let (rn, rs, rb) = (self.nose_radius, self.shoulder_radius, self.max_radius);
        // Surface-normal angle ψ from the −x axis: nose 0, forebody cone
        // π/2 − θf, maximum radius π/2, afterbody cone π/2 + θa.
        let psi1 = half_pi - self.fore_half_angle;
        let psi2 = half_pi + self.aft_half_angle;
        let mut pts = Vec::new();
        for i in 0..=n_arc {
            let psi = psi1 * i as f64 / n_arc as f64;
            pts.push((rn * (1.0 - cos(psi)), rn * sin(psi)));
        }
        let cap_end = pts[n_arc];
        // Torus centre (xc, rb − rs): its point at ψ1 lies on the cone line.
        let xc = ((rb - rs) * sin(psi1) - rn * (1.0 - cos(psi1)) + rs) / cos(psi1);
        let torus = |psi: f64| (xc - rs * cos(psi), rb - rs + rs * sin(psi));
        if !(torus(psi1).0 > cap_end.0) {
            return Err(InputError::OutOfDomain("forebody cone has no length"));
        }
        for i in 0..=n_arc {
            pts.push(torus(psi1 + (psi2 - psi1) * i as f64 / n_arc as f64));
        }
        let p2 = torus(psi2);
        if !(p2.1 > self.base_radius) {
            return Err(InputError::OutOfDomain("base radius not below the shoulder"));
        }
        let lam = (p2.1 - self.base_radius) / sin(self.aft_half_angle);
        pts.push((p2.0 + lam * cos(self.aft_half_angle), self.base_radius));
        Ok(pts)
    }

    /// Panels of the closed body (`n_len` rings per profile segment,
    /// `n_circ` around).
    pub fn try_panels(&self, n_arc: usize, n_len: usize, n_circ: usize) -> Result<Vec<Panel>, InputError> {
        let pts = self.try_profile(n_arc)?;
        if n_len == 0 || n_circ < 3 {
            return Err(InputError::OutOfDomain("panel counts"));
        }
        let body = Revolution::try_new(&pts).ok_or(InputError::OutOfDomain("profile not convex"))?;
        Ok(body.panels(n_len, n_circ))
    }
}

/// Force / q [m²] and moment / q about `about` [m³] in both limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimitLoads {
    pub force_fm: V3,
    pub moment_fm: V3,
    pub force_cont: V3,
    pub moment_cont: V3,
}

/// Loads of `panels` for flow direction `v_hat` (unit): free molecular with
/// speed ratio `s` and wall/free-stream temperature ratio `tau`; modified
/// Newtonian with Cp_max of `mach`, `gamma`.
pub fn try_limit_loads(panels: &[Panel], v_hat: &V3, about: &V3, s: f64, tau: f64, mach: f64, gamma: f64) -> Result<LimitLoads, InputError> {
    positive("speed ratio", s)?;
    positive("temperature ratio", tau)?;
    positive("mach", mach)?;
    positive("gamma", gamma)?;
    if !((v_hat.norm() - 1.0).abs() < 1.0e-9) || panels.is_empty() {
        return Err(InputError::OutOfDomain("v_hat must be a unit vector and panels non-empty"));
    }
    panels.iter().try_for_each(|p| non_negative("panel area", p.area))?;
    let cpm = cp_max(mach, gamma);
    let mut l = LimitLoads { force_fm: V3::zeros(), moment_fm: V3::zeros(), force_cont: V3::zeros(), moment_cont: V3::zeros() };
    for p in panels {
        let sin_t = -p.normal.dot(v_hat);
        let tang = v_hat + sin_t * p.normal;
        let cos_t = tang.norm();
        let t_hat = if cos_t > 0.0 { tang / cos_t } else { V3::zeros() };
        let (cp, ct) = fm_panel(sin_t, cos_t, s, tau);
        let lever = p.centroid - about;
        let f_fm = p.area * (-cp * p.normal + ct * t_hat);
        let f_c = -panel_cp(p, v_hat, cpm) * p.area * p.normal;
        l.force_fm += f_fm;
        l.moment_fm += lever.cross(&f_fm);
        l.force_cont += f_c;
        l.moment_cont += lever.cross(&f_c);
    }
    for v in [l.force_fm, l.moment_fm, l.force_cont, l.moment_cont] {
        if !v.iter().all(|x| x.is_finite()) {
            return Err(InputError::NonFiniteResult("limit loads"));
        }
    }
    Ok(l)
}

/// Sine-squared bridging weight (0 continuum, 1 free molecular) with the
/// continuum limit `kn_cont` and the free-molecular limit `kn_fm`: 0 below
/// `kn_cont`, 1 above `kn_fm`, sin²(π (a₁ + a₂ log₁₀ Kn)) between, with
/// a₂ = 1/(2 log₁₀(kn_fm/kn_cont)) and a₁ = −a₂ log₁₀ kn_cont.
pub fn try_sine_squared_weight(kn: f64, kn_cont: f64, kn_fm: f64) -> Result<f64, InputError> {
    positive("knudsen number", kn)?;
    positive("continuum limit", kn_cont)?;
    positive("free-molecular limit", kn_fm)?;
    if !(kn_fm > kn_cont) {
        return Err(InputError::OutOfDomain("free-molecular limit must exceed the continuum limit"));
    }
    if kn <= kn_cont {
        return Ok(0.0);
    }
    if kn >= kn_fm {
        return Ok(1.0);
    }
    let a2 = 0.5 / log10(kn_fm / kn_cont);
    let a1 = -a2 * log10(kn_cont);
    let sp = sin(core::f64::consts::PI * (a1 + a2 * log10(kn)));
    let w = sp * sp;
    finite("bridging weight", w)?;
    Ok(w)
}

/// C_cont + (C_fm − C_cont) w for weight `w` in [0, 1].
pub fn try_bridged(c_cont: f64, c_fm: f64, w: f64) -> Result<f64, InputError> {
    finite("continuum coefficient", c_cont)?;
    finite("free-molecular coefficient", c_fm)?;
    if !(0.0..=1.0).contains(&w) {
        return Err(InputError::OutOfDomain("bridging weight outside [0, 1]"));
    }
    let c = c_cont + (c_fm - c_cont) * w;
    finite_result("bridged coefficient", [&c])?;
    Ok(c)
}
