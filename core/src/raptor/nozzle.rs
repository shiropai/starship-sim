//! L2 quasi-1D isentropic nozzle (spec §7.1–7.2).
//!
//! Standard ideal-gas relations for a calorically perfect gas with ratio of
//! specific heats γ (see e.g. Sutton & Biblarz, *Rocket Propulsion Elements*,
//! ch. 3). γ itself comes from the combustion table (C23), not from here.

use crate::check::{finite, finite_result, non_negative, positive, InputError};

fn check_gamma(gamma: f64) -> Result<(), InputError> {
    finite("gamma", gamma)?;
    if gamma > 1.0 { Ok(()) } else { Err(InputError::OutOfDomain("gamma")) }
}

fn check_area_ratio(eps: f64) -> Result<(), InputError> {
    finite("eps", eps)?;
    if eps >= 1.0 { Ok(()) } else { Err(InputError::OutOfDomain("eps")) }
}

fn finite_value(name: &'static str, x: f64) -> Result<f64, InputError> {
    finite_result(name, [&x])?;
    Ok(x)
}

/// Checked [`area_ratio`]: `m` > 0, γ > 1.
pub fn try_area_ratio(m: f64, gamma: f64) -> Result<f64, InputError> {
    positive("m", m)?;
    check_gamma(gamma)?;
    finite_value("area ratio", area_ratio(m, gamma))
}

/// Checked [`mach_from_area_ratio`]: `eps` ≥ 1, γ > 1.
pub fn try_mach_from_area_ratio(eps: f64, gamma: f64, supersonic: bool) -> Result<f64, InputError> {
    check_area_ratio(eps)?;
    check_gamma(gamma)?;
    finite_value("Mach number", mach_from_area_ratio(eps, gamma, supersonic))
}

/// Checked [`pressure_ratio`]: `m` ≥ 0, γ > 1.
pub fn try_pressure_ratio(m: f64, gamma: f64) -> Result<f64, InputError> {
    non_negative("m", m)?;
    check_gamma(gamma)?;
    finite_value("pressure ratio", pressure_ratio(m, gamma))
}

/// Checked [`temperature_ratio`]: `m` ≥ 0, γ > 1.
pub fn try_temperature_ratio(m: f64, gamma: f64) -> Result<f64, InputError> {
    non_negative("m", m)?;
    check_gamma(gamma)?;
    finite_value("temperature ratio", temperature_ratio(m, gamma))
}

/// Checked [`thrust_coefficient`]: `eps` ≥ 1, γ > 1, `pc` > 0, `pa` ≥ 0.
pub fn try_thrust_coefficient(eps: f64, gamma: f64, pc: f64, pa: f64) -> Result<f64, InputError> {
    check_area_ratio(eps)?;
    check_gamma(gamma)?;
    positive("pc", pc)?;
    non_negative("pa", pa)?;
    finite_value("thrust coefficient", thrust_coefficient(eps, gamma, pc, pa))
}

/// Area ratio A/A* for Mach number `m`.
fn area_ratio(m: f64, gamma: f64) -> f64 {
    let gp1 = gamma + 1.0;
    let gm1 = gamma - 1.0;
    let base = (2.0 / gp1) * (1.0 + 0.5 * gm1 * m * m);
    crate::math::pow(base, gp1 / (2.0 * gm1)) / m
}

/// d(A/A*)/dM, used by the Newton iteration.
fn d_area_ratio(m: f64, gamma: f64) -> f64 {
    let gm1 = gamma - 1.0;
    let ar = area_ratio(m, gamma);
    // d ln(A/A*) / dM = -1/M + M / (1 + (γ-1)/2 M²)
    ar * (-1.0 / m + m / (1.0 + 0.5 * gm1 * m * m))
}

/// Mach number for area ratio `eps` ≥ 1 on the supersonic (`supersonic = true`)
/// or subsonic branch. Bracketed Newton iteration to machine precision.
fn mach_from_area_ratio(eps: f64, gamma: f64, supersonic: bool) -> f64 {
    if eps == 1.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = if supersonic { (1.0, 2.0) } else { (1e-12, 1.0) };
    if supersonic {
        while area_ratio(hi, gamma) < eps {
            lo = hi;
            hi *= 2.0;
        }
    }
    let mut m = 0.5 * (lo + hi);
    for _ in 0..200 {
        let f = area_ratio(m, gamma) - eps;
        // Keep the bracket: on the supersonic branch A/A* rises with M, on the
        // subsonic branch it falls.
        if (f > 0.0) == supersonic { hi = m } else { lo = m }
        let step = f / d_area_ratio(m, gamma);
        let mut next = m - step;
        if !(next > lo && next < hi) {
            next = 0.5 * (lo + hi);
        }
        if (next - m).abs() <= 1e-15 * m {
            return next;
        }
        m = next;
    }
    m
}

/// Static-to-stagnation pressure ratio p/p₀ at Mach `m`.
fn pressure_ratio(m: f64, gamma: f64) -> f64 {
    crate::math::pow(1.0 + 0.5 * (gamma - 1.0) * m * m, -gamma / (gamma - 1.0))
}

/// Static-to-stagnation temperature ratio T/T₀ at Mach `m`.
fn temperature_ratio(m: f64, gamma: f64) -> f64 {
    1.0 / (1.0 + 0.5 * (gamma - 1.0) * m * m)
}

/// Ideal thrust coefficient C_F for area ratio `eps`, chamber pressure `pc`
/// and ambient pressure `pa` (same units as `pc`).
fn thrust_coefficient(eps: f64, gamma: f64, pc: f64, pa: f64) -> f64 {
    let me = mach_from_area_ratio(eps, gamma, true);
    let pe_pc = pressure_ratio(me, gamma);
    let gp1 = gamma + 1.0;
    let gm1 = gamma - 1.0;
    let momentum = (2.0 * gamma * gamma / gm1 * crate::math::pow(2.0 / gp1, gp1 / gm1) * (1.0 - crate::math::pow(pe_pc, gm1 / gamma))).sqrt();
    momentum + (pe_pc - pa / pc) * eps
}

/// Chamber γ_s at (O/F, Pc [bar]) from the C23 table (`chamber_gamma.rs`),
/// bilinear between grid points; `None` outside the tabulated range.
/// Using the chamber γ_s as a constant through the nozzle is the
/// calorically-perfect approximation of this L2 model (spec §7.1).
pub fn chamber_gamma(of: f64, pc_bar: f64) -> Option<f64> {
    use super::chamber_gamma::{GAMMA_S, OF, PC_BAR};
    let idx = |grid: &[f64], x: f64| -> Option<(usize, f64)> {
        if !(x >= grid[0] && x <= grid[grid.len() - 1]) {
            return None;
        }
        let mut i = 0;
        while i + 2 < grid.len() && x > grid[i + 1] {
            i += 1;
        }
        Some((i, (x - grid[i]) / (grid[i + 1] - grid[i])))
    };
    let (i, u) = idx(&OF, of)?;
    let (j, v) = idx(&PC_BAR, pc_bar)?;
    let g = |a: usize, b: usize| GAMMA_S[a][b];
    Some((1.0 - u) * (1.0 - v) * g(i, j) + u * (1.0 - v) * g(i + 1, j) + (1.0 - u) * v * g(i, j + 1) + u * v * g(i + 1, j + 1))
}
