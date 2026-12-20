//! Exhaust plume shock structure (D-36, C127).
//!
//! Two quantities, both driven by simulator output (chamber pressure,
//! ambient pressure, nozzle exit Mach number):
//!
//! * [`mach_disk_distance`]: distance from the nozzle exit plane to the Mach
//!   disk of an underexpanded jet, from the correlation
//!   L_MD / D = sqrt(eta0 / 2.4), eta0 = p0 / p_a
//!   as restated in J. Fluid Mech. vol. 1000, A60, 2024, eq. (5.2)
//!   (arXiv 2404.07329), which attributes it to Crist, Sherman & Glass 1966.
//!   【二手重述】: the 1966 paper was not read ([`CRIST_1966_STATUS`]), so the
//!   divisor is the JFM one (1/sqrt(2.4) = 0.645), not the 0.67 often quoted
//!   (supervisor D-36 review 1). The paper notes the form is less valid for
//!   eta0 < 5. C127 compares it with the sonic-nozzle measurements of NASA
//!   TR R-6 (Love et al. 1959) Fig. 8(a), eta0 up to about 201 for an air jet
//!   (gamma_j = 1.400), as a report only: neither source gives a tolerance,
//!   so the Mach disk is unverified ([`MACH_DISK_VALIDATION`]). Inputs outside
//!   that tested range (supersonic exit, other gamma, eta0 < 5 or > 201)
//!   return [`PlumeError::OutsideCorrelation`]; nothing is extrapolated. Every
//!   Raptor 3 exit is supersonic, so it is always outside: a Mach disk drawn
//!   for it is art direction and carries [`MACH_DISK_ART_FLAG`].
//! * [`initial_boundary_angle`]: inclination of the jet boundary at the
//!   nozzle lip, from the Prandtl–Meyer expansion of the exit flow to ambient
//!   pressure (NACA Report 1135 eqs. (44) and (171c); the method of TR R-6
//!   Figs. 11 and 13). Inviscid ideal-gas theory; only the underexpanded case
//!   (exit pressure ≥ ambient) is modelled. An overexpanded exit has a lip
//!   shock instead and returns [`PlumeError::OutsideCorrelation`].
//!
//! Plasma (afterburning) brightness and frost height have no usable
//! correlation driven by these outputs: 【找不到】, see
//! data/reference/c127/capture.md for the search log.

use crate::gnc::check::{self, InputError};
use crate::math;

/// Divisor in L_MD/D = sqrt(eta0/2.4): JFM 1000 A60 (2024) eq. (5.2).
pub const MACH_DISK_DIVISOR: f64 = 2.4;
/// Lowest nozzle pressure ratio p0/p_a accepted: JFM 1000 A60 (2024), text
/// after eq. (5.2), says the form is less valid below 5.
pub const ETA0_MIN: f64 = 5.0;
/// Highest p0/p_a accepted: the largest sonic-nozzle point of NASA TR R-6
/// Fig. 8(a) is p_j/p_inf ≈ 106, i.e. p0/p_a ≈ 200.6, rounded up to 201 so
/// that point is inside (data/reference/c127).
pub const ETA0_MAX: f64 = 201.0;
/// Ratio of specific heats of the TR R-6 jets (air, gamma_j = 1.400).
pub const GAMMA_TESTED: f64 = 1.4;
/// Source status of the Mach disk divisor (supervisor D-36 review 1).
pub const MACH_DISK_SOURCE_FLAG: &str =
    "【二手重述】 J. Fluid Mech. 1000 A60 (2024) eq. (5.2), attributed there to Crist, Sherman & Glass 1966";
/// The 1966 primary paper (AIAA J. 4(1), 68–71) is cited but was not read.
pub const CRIST_1966_STATUS: &str = "primary_cited_not_yet_read";
/// No tolerance is published with the correlation or with TR R-6, so the
/// C127 comparison is a report and the Mach disk is not validated.
pub const MACH_DISK_VALIDATION: &str = "unverified: TR R-6 Fig. 8(a) comparison is report-only (no published tolerance)";
/// Flag for a Mach disk shown where the correlation does not apply (every
/// Raptor 3 exit: supersonic, gamma not 1.4): art direction, not physics.
pub const MACH_DISK_ART_FLAG: &str = "【美術設定】 Mach disk outside the correlation's range (supersonic exit / gamma ≠ 1.4); not a model result";
/// Slack when comparing gamma and the exit Mach number with the tested
/// values (numerical, not physics).
pub const MATCH_TOL: f64 = 1e-6;
/// Upper bound of gamma for an ideal gas (monatomic, 5/3).
const GAMMA_MAX: f64 = 5.0 / 3.0;

/// Why a plume quantity could not be returned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlumeError {
    /// An argument is NaN, infinite or outside its physical domain.
    Input(InputError),
    /// The arguments are valid but outside the range the model was checked
    /// over; no value is extrapolated.
    OutsideCorrelation { quantity: &'static str, value: f64, min: f64, max: f64 },
}

impl From<InputError> for PlumeError {
    fn from(e: InputError) -> Self { PlumeError::Input(e) }
}

fn within(quantity: &'static str, value: f64, min: f64, max: f64) -> Result<(), PlumeError> {
    if value >= min && value <= max {
        Ok(())
    } else {
        Err(PlumeError::OutsideCorrelation { quantity, value, min, max })
    }
}

/// Distance [m] from the nozzle exit plane to the Mach disk.
///
/// * `throat_diameter` [m] (> 0); for the sonic nozzles of the validation
///   data the exit and throat diameters are equal.
/// * `exit_mach` must be 1 (sonic exit): the only nozzle checked in C127.
/// * `p0` chamber (stagnation) pressure [Pa], `p_ambient` [Pa], both > 0.
/// * `gamma` must be 1.400 (air), the only value checked in C127.
pub fn mach_disk_distance(
    throat_diameter: f64,
    exit_mach: f64,
    p0: f64,
    p_ambient: f64,
    gamma: f64,
) -> Result<f64, PlumeError> {
    check::positive("throat_diameter", throat_diameter)?;
    check::positive("exit_mach", exit_mach)?;
    check::positive("p0", p0)?;
    check::positive("p_ambient", p_ambient)?;
    check::positive("gamma", gamma)?;
    if gamma <= 1.0 {
        return Err(InputError::OutOfDomain("gamma").into());
    }
    within("exit_mach", exit_mach, 1.0 - MATCH_TOL, 1.0 + MATCH_TOL)?;
    within("gamma", gamma, GAMMA_TESTED - MATCH_TOL, GAMMA_TESTED + MATCH_TOL)?;
    let eta0 = p0 / p_ambient;
    check::finite_result("eta0", [eta0].iter())?;
    within("p0/p_ambient", eta0, ETA0_MIN, ETA0_MAX)?;
    let l = throat_diameter * (eta0 / MACH_DISK_DIVISOR).sqrt();
    check::finite_result("mach_disk_distance", [l].iter())?;
    Ok(l)
}

/// Prandtl–Meyer angle nu(M) [rad], NACA Report 1135 eq. (171c).
pub fn prandtl_meyer(mach: f64, gamma: f64) -> Result<f64, PlumeError> {
    check::finite("mach", mach)?;
    check::finite("gamma", gamma)?;
    if mach < 1.0 {
        return Err(InputError::OutOfDomain("mach").into());
    }
    if gamma <= 1.0 || gamma > GAMMA_MAX {
        return Err(InputError::OutOfDomain("gamma").into());
    }
    let b = mach * mach - 1.0;
    let k = (gamma + 1.0) / (gamma - 1.0);
    let nu = k.sqrt() * math::atan2((b / k).sqrt(), 1.0) - math::atan2(b.sqrt(), 1.0);
    check::finite_result("prandtl_meyer", [nu].iter())?;
    Ok(nu)
}

/// Mach number at which the isentropic static-to-stagnation pressure ratio
/// equals `p_over_p0` (NACA Report 1135 eq. (44) solved for M).
pub fn mach_from_pressure_ratio(p_over_p0: f64, gamma: f64) -> Result<f64, PlumeError> {
    check::positive("p_over_p0", p_over_p0)?;
    check::finite("gamma", gamma)?;
    if p_over_p0 > 1.0 {
        return Err(InputError::OutOfDomain("p_over_p0").into());
    }
    if gamma <= 1.0 || gamma > GAMMA_MAX {
        return Err(InputError::OutOfDomain("gamma").into());
    }
    let e = (gamma - 1.0) / gamma;
    let m2 = 2.0 / (gamma - 1.0) * (math::pow(p_over_p0, -e) - 1.0);
    let m = m2.sqrt();
    check::finite_result("mach", [m].iter())?;
    Ok(m)
}

/// Inclination [rad] of the jet boundary at the nozzle lip, measured from
/// the nozzle axis: nu(M_b) - nu(M_e) + theta_N, where M_b is the Mach
/// number at which the isentropic exit flow reaches ambient pressure.
///
/// * `exit_mach` ≥ 1, `nozzle_half_angle` [rad] in [0, pi/2).
/// * `p0`, `p_ambient` [Pa] > 0; `gamma` in (1, 5/3].
/// * Overexpanded exits (p_exit < p_ambient) return
///   [`PlumeError::OutsideCorrelation`]: the lip then turns the flow through
///   an oblique shock, which this function does not model.
pub fn initial_boundary_angle(
    exit_mach: f64,
    nozzle_half_angle: f64,
    p0: f64,
    p_ambient: f64,
    gamma: f64,
) -> Result<f64, PlumeError> {
    check::non_negative("nozzle_half_angle", nozzle_half_angle)?;
    if nozzle_half_angle >= std::f64::consts::FRAC_PI_2 {
        return Err(InputError::OutOfDomain("nozzle_half_angle").into());
    }
    check::positive("p0", p0)?;
    check::positive("p_ambient", p_ambient)?;
    let nu_e = prandtl_meyer(exit_mach, gamma)?;
    let ratio = p_ambient / p0;
    check::finite_result("p_ambient/p0", [ratio].iter())?;
    let p_exit_over_p0 = math::pow(1.0 + (gamma - 1.0) / 2.0 * exit_mach * exit_mach, -gamma / (gamma - 1.0));
    within("p_ambient/p0", ratio, 0.0, p_exit_over_p0)?;
    let m_b = mach_from_pressure_ratio(ratio, gamma)?.max(exit_mach);
    let delta = prandtl_meyer(m_b, gamma)? - nu_e + nozzle_half_angle;
    check::finite_result("initial_boundary_angle", [delta].iter())?;
    Ok(delta)
}
