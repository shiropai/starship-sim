//! Hypersonic panel method: modified Newtonian theory (spec §3.9 A, C14).
//!
//! Each surface panel facing the flow gets Cp = Cp_max · sin²θ, where θ is the
//! angle between the flow and the panel surface (sin θ = −n̂·v̂ for outward
//! normal n̂ and flow direction v̂); leeward panels get Cp = 0 (shadow).
//! Cp_max is the stagnation-point value behind a normal shock (Rayleigh
//! pitot formula). Valid at high Mach (spec: Mach > 5); a calorically perfect
//! gas with constant γ is assumed.

use crate::math::{cos, pow, sin};
use crate::check::{finite, finite_all, finite_result, non_negative, positive, InputError};
use nalgebra::Vector3;

/// Stagnation pressure coefficient: behind a normal shock (Rayleigh pitot)
/// for M ≥ 1; isentropic compression for M < 1 (no shock; C91, external
/// audit #10: the pitot formula has a negative base below M ≈ 0.378 and gave
/// NaN). The two agree at M = 1; M = 0 gives the incompressible limit 1.
pub(crate) fn cp_max(mach: f64, gamma: f64) -> f64 {
    let mach = mach.abs();
    let g = gamma;
    if mach < 1.0 {
        if mach == 0.0 {
            return 1.0;
        }
        let m2 = mach * mach;
        return (pow(1.0 + 0.5 * (g - 1.0) * m2, g / (g - 1.0)) - 1.0) / (0.5 * g * m2);
    }
    let m2 = mach * mach;
    let a = pow((g + 1.0) * (g + 1.0) * m2 / (4.0 * g * m2 - 2.0 * (g - 1.0)), g / (g - 1.0));
    let b = (1.0 - g + 2.0 * g * m2) / (g + 1.0);
    (a * b - 1.0) / (0.5 * g * m2)
}

/// A flat surface panel.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub centroid: Vector3<f64>,
    /// Outward unit normal.
    pub normal: Vector3<f64>,
    pub area: f64,
}

/// Pressure coefficient of one panel for flow direction `v_hat` (unit).
pub(crate) fn panel_cp(p: &Panel, v_hat: &Vector3<f64>, cpm: f64) -> f64 {
    let s = -p.normal.dot(v_hat);
    if s > 0.0 { cpm * s * s } else { 0.0 }
}

/// Aerodynamic force divided by dynamic pressure, ∑ −Cp n̂ A [m²], and the
/// moment about the origin divided by dynamic pressure [m³].
pub(crate) fn force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64) -> (Vector3<f64>, Vector3<f64>) {
    let cpm = cp_max(mach, gamma);
    let mut f = Vector3::zeros();
    let mut m = Vector3::zeros();
    for p in panels {
        let df = -panel_cp(p, v_hat, cpm) * p.area * p.normal;
        f += df;
        m += p.centroid.cross(&df);
    }
    (f, m)
}

/// Sphere of radius `r` as quadrilateral panels (n_lat × n_lon), each panel
/// planar-approximated by its true spherical-patch area and centroid normal.
pub(crate) fn sphere(r: f64, n_lat: usize, n_lon: usize) -> Vec<Panel> {
    let mut v = Vec::with_capacity(n_lat * n_lon);
    let pi = core::f64::consts::PI;
    for i in 0..n_lat {
        let t0 = pi * i as f64 / n_lat as f64;
        let t1 = pi * (i + 1) as f64 / n_lat as f64;
        let tc = 0.5 * (t0 + t1);
        for j in 0..n_lon {
            let p0 = 2.0 * pi * j as f64 / n_lon as f64;
            let p1 = 2.0 * pi * (j + 1) as f64 / n_lon as f64;
            let pc = 0.5 * (p0 + p1);
            let n = Vector3::new(sin(tc) * cos(pc), sin(tc) * sin(pc), cos(tc));
            let area = r * r * (cos(t0) - cos(t1)) * (p1 - p0);
            v.push(Panel { centroid: r * n, normal: n, area });
        }
    }
    v
}

/// Closed circular cylinder (axis along +x, from x = 0 to x = `len`) with flat
/// end caps, as panels: `n_len` × `n_circ` side panels plus two fan-shaped caps.
pub(crate) fn cylinder(r: f64, len: f64, n_len: usize, n_circ: usize) -> Vec<Panel> {
    let mut v = Vec::new();
    let pi = core::f64::consts::PI;
    let dphi = 2.0 * pi / n_circ as f64;
    let dx = len / n_len as f64;
    for i in 0..n_len {
        let x = (i as f64 + 0.5) * dx;
        for j in 0..n_circ {
            let phi = (j as f64 + 0.5) * dphi;
            let n = Vector3::new(0.0, cos(phi), sin(phi));
            // chord-corrected panel area of the polygonal approximation
            let w = 2.0 * r * sin(0.5 * dphi);
            v.push(Panel { centroid: Vector3::new(x, r * cos(phi), r * sin(phi)), normal: n, area: w * dx });
        }
    }
    let cap = pi * r * r;
    v.push(Panel { centroid: Vector3::new(0.0, 0.0, 0.0), normal: Vector3::new(-1.0, 0.0, 0.0), area: cap });
    v.push(Panel { centroid: Vector3::new(len, 0.0, 0.0), normal: Vector3::new(1.0, 0.0, 0.0), area: cap });
    v
}

// ---- Checked entry points (C113) --------------------------------------------

/// How far a direction's length may be from 1 (round-off of a normalised vector).
fn check_unit(name: &'static str, v: &Vector3<f64>) -> Result<(), InputError> {
    finite_all(name, v.iter())?;
    if (v.norm() - 1.0).abs() <= f64::EPSILON.sqrt() { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

pub(crate) fn check_flow(mach: f64, gamma: f64) -> Result<(), InputError> {
    non_negative("mach", mach)?;
    finite("gamma", gamma)?;
    if gamma > 1.0 { Ok(()) } else { Err(InputError::OutOfDomain("gamma")) }
}

pub(crate) fn check_panels(panels: &[Panel], v_hat: &Vector3<f64>) -> Result<(), InputError> {
    check_unit("v_hat", v_hat)?;
    panels.iter().try_for_each(|p| {
        finite_all("centroid", p.centroid.iter())?;
        check_unit("normal", &p.normal)?;
        non_negative("area", p.area)
    })
}

/// Checked [`cp_max`]: `mach` ≥ 0, γ > 1.
pub fn try_cp_max(mach: f64, gamma: f64) -> Result<f64, InputError> {
    check_flow(mach, gamma)?;
    let x = cp_max(mach, gamma);
    finite_result("cp_max", [&x])?;
    Ok(x)
}

/// Checked [`panel_cp`]: unit vectors, `cpm` ≥ 0.
pub fn try_panel_cp(p: &Panel, v_hat: &Vector3<f64>, cpm: f64) -> Result<f64, InputError> {
    check_panels(core::slice::from_ref(p), v_hat)?;
    non_negative("cpm", cpm)?;
    let x = panel_cp(p, v_hat, cpm);
    finite_result("panel_cp", [&x])?;
    Ok(x)
}

/// Checked [`force_over_q`].
pub fn try_force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64) -> Result<(Vector3<f64>, Vector3<f64>), InputError> {
    check_flow(mach, gamma)?;
    check_panels(panels, v_hat)?;
    let (f, m) = force_over_q(panels, v_hat, mach, gamma);
    finite_result("force", f.iter().chain(m.iter()))?;
    Ok((f, m))
}

/// Checked [`sphere`]: `r` > 0 and at least one panel each way.
pub fn try_sphere(r: f64, n_lat: usize, n_lon: usize) -> Result<Vec<Panel>, InputError> {
    positive("r", r)?;
    if n_lat == 0 || n_lon == 0 {
        return Err(InputError::OutOfDomain("panel count"));
    }
    finite_panels(sphere(r, n_lat, n_lon))
}

/// Checked [`cylinder`]: `r`, `len` > 0, one length and three sides or more.
pub fn try_cylinder(r: f64, len: f64, n_len: usize, n_circ: usize) -> Result<Vec<Panel>, InputError> {
    positive("r", r)?;
    positive("len", len)?;
    if n_len == 0 || n_circ < 3 {
        return Err(InputError::OutOfDomain("panel count"));
    }
    finite_panels(cylinder(r, len, n_len, n_circ))
}

fn finite_panels(v: Vec<Panel>) -> Result<Vec<Panel>, InputError> {
    finite_result("panels", v.iter().flat_map(|p| p.centroid.iter().chain([&p.area])))?;
    Ok(v)
}
