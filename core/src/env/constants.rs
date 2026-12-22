//! Physical constants that do not belong to the Earth model. Everything about
//! the Earth (GM, radii, J2, rotation rate) is in `env::earth` (C104).

/// Standard gravity g₀ [m/s²]; exact by definition (3rd CGPM, 1901).
/// Used for Isp ↔ exhaust velocity conversion.
pub const G0: f64 = 9.80665;
/// Stefan–Boltzmann constant [W/(m²·K⁴)], CODATA 2018 exact value
/// (derived from the exact h, k and c of the 2019 SI).
pub const STEFAN_BOLTZMANN: f64 = 5.670374419e-8;
