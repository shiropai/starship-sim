//! Stagnation-point convective heating (spec §3.9 B, C17).
//!
//! Sutton & Graves, NASA TR R-376 (1971), eq. (33):
//!   K = q_w √(R/p_s) / (h_s − h_w)   ⇒   q_w = K √(p_s/R) (h_s − h_w)
//! with p_s in atm, R in m, h in J/kg, q in W/m². K for air (0.2320 O2 –
//! 0.7680 N2 by mass) = 0.1113 kg/(s·m^1.5·atm^0.5), Table II (computer
//! result). The value is mirrored in data/vehicle.yaml (C17 checks the sync).

/// Sutton–Graves heat-transfer coefficient of air [kg/(s·m^1.5·atm^0.5)].
pub const SUTTON_GRAVES_K_AIR: f64 = 0.1113;
/// One standard atmosphere [Pa] (definition used by the report's units).
pub const ATM: f64 = 101_325.0;

/// Stagnation-point heat flux [W/m²] for stagnation pressure `p_s` [Pa],
/// nose radius `r_n` [m], stagnation and wall enthalpies [J/kg].
pub fn sutton_graves(k: f64, p_s: f64, r_n: f64, h_s: f64, h_w: f64) -> f64 {
    k * (p_s / ATM / r_n).sqrt() * (h_s - h_w)
}
