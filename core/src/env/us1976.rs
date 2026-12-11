//! U.S. Standard Atmosphere, 1976 (NOAA-S/T 76-1562, NASA-TM-X-74335),
//! geometric altitude −5 km to 86 km (spec §3.4).
//!
//! Every constant below is copied from the report's "Defining constants and
//! equations" section (report pages 2–3, PDF pages 18–19):
//!   Table 2: R*, g₀′, r₀, T₀, P₀
//!   Table 3: sea-level dry-air composition → M₀ = Σ Fᵢ Mᵢ
//!   Table 4: geopotential layer bases H_b and gradients L_M,b
//! Between 80 and 86 km the report's kinetic temperature T differs from the
//! molecular-scale temperature T_M by the factor M/M₀ (≥ 0.99958); this
//! implementation returns T = T_M, which the printed Table I reproduces to
//! within its 6 significant digits up to 85.5 km (checked in C09).

/// Gas constant R* [N·m/(kmol·K)] (Table 2).
pub const R_STAR: f64 = 8.31432e3;
/// g₀′ [m²/(s²·m′)] (Table 2).
pub const G0_PRIME: f64 = 9.80665;
/// Effective Earth radius for geopotential [m] (Table 2).
pub const R0: f64 = 6.356766e6;
/// Sea-level temperature [K] (Table 2).
pub const T0: f64 = 288.15;
/// Sea-level pressure [Pa] (Table 2).
pub const P0: f64 = 1.013250e5;

/// Table 3: (molecular weight kg/kmol, fractional volume) of sea-level dry air.
pub const COMPOSITION: [(f64, f64); 10] = [
    (28.0134, 0.78084),     // N2
    (31.9988, 0.209476),    // O2
    (39.948, 0.00934),      // Ar
    (44.00995, 0.000314),   // CO2
    (20.183, 0.00001818),   // Ne
    (4.0026, 0.00000524),   // He
    (83.80, 0.00000114),    // Kr
    (131.30, 0.000000087),  // Xe
    (16.04303, 0.000002),   // CH4
    (2.01594, 0.0000005),   // H2
];

/// Sea-level mean molecular weight M₀ = Σ Fᵢ Mᵢ [kg/kmol].
pub fn m0() -> f64 {
    COMPOSITION.iter().map(|(m, f)| m * f).sum()
}

/// Table 4: geopotential layer bases H_b [m′] and gradients L_M,b [K/m′].
pub const LAYERS: [(f64, f64); 8] = [
    (0.0, -6.5e-3),
    (11_000.0, 0.0),
    (20_000.0, 1.0e-3),
    (32_000.0, 2.8e-3),
    (47_000.0, 0.0),
    (51_000.0, -2.8e-3),
    (71_000.0, -2.0e-3),
    (84_852.0, f64::NAN), // top of the lower atmosphere (86 km geometric)
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atmos {
    /// Kinetic temperature [K].
    pub temperature: f64,
    /// Pressure [Pa].
    pub pressure: f64,
    /// Density [kg/m³].
    pub density: f64,
    /// Speed of sound [m/s] (γ = 1.40, Table 2).
    pub speed_of_sound: f64,
}

/// Geopotential altitude H [m′] from geometric altitude Z [m].
pub fn geopotential(z: f64) -> f64 {
    R0 * z / (R0 + z)
}

/// Atmosphere at geometric altitude `z` [m]; `None` outside −5 km … 86 km.
pub fn at_geometric(z: f64) -> Option<Atmos> {
    if !(-5_000.0..=86_000.0).contains(&z) {
        return None;
    }
    let h = geopotential(z);
    let m0 = m0();
    let k = G0_PRIME * m0 / R_STAR;
    let (mut tb, mut pb) = (T0, P0);
    let mut idx = 0;
    // Walk layer bases up to the one containing h (h < 0 uses layer 0).
    while idx + 1 < LAYERS.len() - 1 && h >= LAYERS[idx + 1].0 {
        let (hb, l) = LAYERS[idx];
        let dh = LAYERS[idx + 1].0 - hb;
        let (t1, p1) = layer(tb, pb, l, dh, k);
        tb = t1;
        pb = p1;
        idx += 1;
    }
    let (hb, l) = LAYERS[idx];
    let (t, p) = layer(tb, pb, l, h - hb, k);
    let rho = p * m0 / (R_STAR * t);
    Some(Atmos { temperature: t, pressure: p, density: rho, speed_of_sound: (1.40 * R_STAR * t / m0).sqrt() })
}

/// Temperature and pressure `dh` above a layer base (equations 23a/33a–b of the report).
fn layer(tb: f64, pb: f64, l: f64, dh: f64, k: f64) -> (f64, f64) {
    if l == 0.0 {
        (tb, pb * crate::math::exp(-k * dh / tb))
    } else {
        let t = tb + l * dh;
        (t, pb * crate::math::pow(tb / t, k / l))
    }
}

// ---- C113 part 2 (Duet D-08): checked entry points --------------------------
// Same `try_*` pattern as D-06 (accepted in docs/duet-review/D-06-review-1.md).
// The error type is the crate's existing `InputError` (crate::gnc::check);
// D-06 review asks for one crate-level type later (with D-10), so this module
// adds no new one.
use crate::gnc::check::{finite, InputError};

/// Checked `geopotential`: `z` must be finite and above −r₀, where the
/// formula H = r₀ Z / (r₀ + Z) has its pole (report equation for H, the
/// formula itself); a non-finite result is an error.
pub fn try_geopotential(z: f64) -> Result<f64, InputError> {
    finite("z", z)?;
    if !(R0 + z > 0.0) {
        return Err(InputError::OutOfDomain("z"));
    }
    let h = geopotential(z);
    if h.is_finite() { Ok(h) } else { Err(InputError::NonFiniteResult("geopotential")) }
}

/// Checked `at_geometric`: `z` must be finite and inside the model's
/// −5 km … 86 km, the same range `at_geometric` already enforces. Source
/// (NTRS 19770009539, read 2026-12-11): the lower end is the first row of
/// Table I, "Geometric Altitude, Metric Units", Z = −5000 m (report p. 51,
/// PDF p. 66); the upper end is the top of the defined temperature profile,
/// H₇ = 84.8520 km′ in Table 4 (report p. 3, PDF p. 19), which Table 5
/// (report p. 4, PDF p. 20) gives as Z₇ = 86 km. Legal results are those of
/// `at_geometric`.
pub fn try_at_geometric(z: f64) -> Result<Atmos, InputError> {
    finite("z", z)?;
    let a = at_geometric(z).ok_or(InputError::OutOfDomain("z"))?;
    let all = [a.temperature, a.pressure, a.density, a.speed_of_sound];
    if all.iter().all(|x| x.is_finite()) { Ok(a) } else { Err(InputError::NonFiniteResult("at_geometric")) }
}

