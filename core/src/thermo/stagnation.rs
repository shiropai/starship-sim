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

/// Tauber (NASA TP-2914, 1989) eq. (41) constant for the stagnation line of a
/// swept infinite cylinder [SI: W/m² with ρ in kg/m³, r in m, V in m/s].
/// Mirrored in data/vehicle.yaml aerothermo.tauber_swept_cylinder_c (C76).
pub const TAUBER_SWEPT_CYL_C: f64 = 1.29e-4;
/// Sweep factor coefficient in eq. (41) and in h_aw (the same 0.18).
pub const TAUBER_SWEEP_FACTOR: f64 = 0.18;

/// Convective heat flux [W/m²] on the stagnation line of a swept infinite
/// cylinder, Tauber TP-2914 eq. (41) (p. 7):
///   q = C (ρ∞/r)^0.5 (1 − 0.18 sin²Λ) V³ (1 − h_w/h_aw) cos Λ,
///   h_aw = h∞ + 0.5 V² (1 − 0.18 sin²Λ),
/// for free-stream density `rho` [kg/m³], speed `v` [m/s], cylinder radius
/// `r` [m], sweep angle `sweep` [rad] (0 = flow normal to the axis), and
/// free-stream and wall enthalpies [J/kg]. Error band: the report shows the
/// stagnation correlations inside the ±25 % shock-tube data spread up to
/// 14 km/s (Fig. 3); the decision record 0009 carries it to this model.
pub fn tauber_swept_cylinder(rho: f64, v: f64, r: f64, sweep: f64, h_inf: f64, h_w: f64) -> f64 {
    let s = crate::math::sin(sweep);
    let f = 1.0 - TAUBER_SWEEP_FACTOR * s * s;
    let h_aw = h_inf + 0.5 * v * v * f;
    // C91 (external audit #11): no recovery enthalpy (h∞ = 0 and V = 0)
    // means no convective heating, not 0/0.
    if h_aw <= 0.0 {
        return 0.0;
    }
    TAUBER_SWEPT_CYL_C * (rho / r).sqrt() * f * v * v * v * (1.0 - h_w / h_aw) * crate::math::cos(sweep)
}

/// Radiative-equilibrium heat flux [W/m²] that holds a surface of total
/// emissivity `eps` at temperature `t` [K]: q = ε σ T⁴ (conduction into the
/// tile neglected, which makes the limit conservative).
pub fn radiative_equilibrium_flux(eps: f64, t: f64) -> f64 {
    eps * crate::env::constants::STEFAN_BOLTZMANN * t * t * t * t
}
