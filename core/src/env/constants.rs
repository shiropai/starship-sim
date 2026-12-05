//! Physical constants. Values must match `data/vehicle.yaml` (`earth.*`),
//! which carries the source for each (WGS84, NGA TR8350.2).

/// Earth gravitational parameter μ [m³/s²] (WGS84).
pub const MU_EARTH: f64 = 3.986004418e14;
/// Earth equatorial radius [m] (WGS84).
pub const R_EARTH_EQ: f64 = 6_378_137.0;
/// Unnormalised second zonal harmonic J2 (WGS84 / EGM96, spec §3.3).
pub const J2: f64 = 1.08263e-3;
/// Earth rotation rate [rad/s] (WGS84).
pub const OMEGA_EARTH: f64 = 7.292115e-5;
/// Standard gravity g₀ [m/s²]; exact by definition (3rd CGPM, 1901).
/// Used for Isp ↔ exhaust velocity conversion.
pub const G0: f64 = 9.80665;
/// Stefan–Boltzmann constant [W/(m²·K⁴)], CODATA 2018 exact value
/// (derived from the exact h, k and c of the 2019 SI).
pub const STEFAN_BOLTZMANN: f64 = 5.670374419e-8;
