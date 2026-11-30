//! L2 quasi-1D isentropic nozzle (spec §7.1–7.2).
//!
//! Standard ideal-gas relations for a calorically perfect gas with ratio of
//! specific heats γ (see e.g. Sutton & Biblarz, *Rocket Propulsion Elements*,
//! ch. 3). γ itself comes from the combustion table (C23), not from here.

/// Area ratio A/A* for Mach number `m`.
pub fn area_ratio(m: f64, gamma: f64) -> f64 {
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
pub fn mach_from_area_ratio(eps: f64, gamma: f64, supersonic: bool) -> f64 {
    assert!(eps >= 1.0, "area ratio must be ≥ 1");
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
pub fn pressure_ratio(m: f64, gamma: f64) -> f64 {
    crate::math::pow(1.0 + 0.5 * (gamma - 1.0) * m * m, -gamma / (gamma - 1.0))
}

/// Static-to-stagnation temperature ratio T/T₀ at Mach `m`.
pub fn temperature_ratio(m: f64, gamma: f64) -> f64 {
    1.0 / (1.0 + 0.5 * (gamma - 1.0) * m * m)
}

/// Ideal thrust coefficient C_F for area ratio `eps`, chamber pressure `pc`
/// and ambient pressure `pa` (same units as `pc`).
pub fn thrust_coefficient(eps: f64, gamma: f64, pc: f64, pa: f64) -> f64 {
    let me = mach_from_area_ratio(eps, gamma, true);
    let pe_pc = pressure_ratio(me, gamma);
    let gp1 = gamma + 1.0;
    let gm1 = gamma - 1.0;
    let momentum = (2.0 * gamma * gamma / gm1 * crate::math::pow(2.0 / gp1, gp1 / gm1) * (1.0 - crate::math::pow(pe_pc, gm1 / gamma))).sqrt();
    momentum + (pe_pc - pa / pc) * eps
}
