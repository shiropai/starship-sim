//! C133 part 0 (D-52): flow-separation criteria for over-expanded rocket
//! nozzles. Every correlation is applied only inside the range its source
//! gives; outside it the functions return `InputError::OutOfDomain` with
//! 「超出關聯式範圍」 and never extrapolate.
//!
//! Sources
//! - [S1] R. H. Schmucker, "Flow Processes in Overexpanded Chemical Rocket
//!   Nozzles. Part 1: Flow Separation", NASA TM-77396, January 1984
//!   (translation of TUM-LRT-TB-7 / NASA-CR-143044, 1973), NTRS 19840011402.
//!   - p. 37 eq. (7), Summerfield: p_i/p_a = 0.4, "a guideline value for low
//!     pressure conditions (pc/pa 15 to 20)"; "At higher pressure conditions,
//!     this value decreases."
//!   - p. 38 eq. (11), Schmucker: p_i/p_a = (1.88 M_i − 1)^−0.64, with M_i the
//!     Mach number at the start of the separation zone (first recompression
//!     point), fitted to averaged separation data of chemical engines (Fig. 25).
//!   - p. 39: "For Mi the value '5' should not be exceeded since test values
//!     above this range are not available."
//!   - p. 24 and p. 31: p_i is known only "within an accuracy of 5 to 10%".
//! - [S2] R. H. Schmucker, "Status of Flow Separation Prediction in Liquid
//!   Propellant Rocket Nozzles", NASA TM X-64890, MSFC, November 1974,
//!   NTRS 19750003989. Tables A-1 to A-6 (printed p. 46–50): hot-fire data.
//!   The lowest M_i of that compilation is 2.79 (Table A-1, p. 46); eq. (11)
//!   has no stated lower limit, so the lower edge used here is that data edge
//!   【推導】 (no test point below it, so no claim is made below it).
//!
//! Isentropic relations of a calorically perfect gas (wall pressure along the
//! nozzle and the area–Mach relation): Ames Research Staff, "Equations,
//! Tables, and Charts for Compressible Flow", NACA Report 1135 (1953),
//! NTRS 19930091059, eq. (44) p. 616 (p/p_t) and eq. (80) p. 618 (A*/A,
//! inverted here).
//!
//! Schilling's eq. (9) and Kalt–Bendall's eq. (10) of [S1] are not offered:
//! [S1] p. 37 says (9) "provides far too small separation pressures" and
//! "should therefore not be taken as a separation criterion for chemical
//! engines", and (10) "deviates from the experimental data" at higher Mach.
//! The C133 test uses (9) only as a counterexample.

use crate::gnc::InputError;
use crate::math::pow;

/// [S1] p. 37 eq. (7): Summerfield criterion p_i/p_a.
pub const SUMMERFIELD_PI_OVER_PA: f64 = 0.4;
/// [S1] p. 37: Summerfield applies for p_c/p_a from 15 …
pub const SUMMERFIELD_PC_OVER_PA_MIN: f64 = 15.0;
/// … to 20.
pub const SUMMERFIELD_PC_OVER_PA_MAX: f64 = 20.0;
/// [S1] p. 38 eq. (11): coefficient of M_i.
pub const SCHMUCKER_MACH_COEFF: f64 = 1.88;
/// [S1] p. 38 eq. (11): exponent (applied as −0.64).
pub const SCHMUCKER_EXPONENT: f64 = 0.64;
/// Lowest M_i in the hot-fire compilation [S2] Table A-1 【推導】.
pub const SCHMUCKER_MACH_MIN: f64 = 2.79;
/// [S1] p. 39: M_i should not exceed 5.
pub const SCHMUCKER_MACH_MAX: f64 = 5.0;
/// Largest isentropic exponent accepted (monatomic ideal gas, 5/3).
const GAMMA_MAX: f64 = 1.0 + 2.0 / 3.0;
/// Upper end of the supersonic area–Mach search (numerical bracket only).
const MACH_BRACKET_MAX: f64 = 50.0;
/// Bisection halvings; 200 is far past f64 resolution of the brackets used.
const BISECTION_STEPS: usize = 200;

/// Separation check at the nozzle exit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExitCheck {
    /// Exit Mach number used for the criterion.
    pub exit_mach: f64,
    /// p_e / p_a.
    pub exit_over_ambient: f64,
    /// Criterion p_i/p_a from [S1] eq. (11) at the exit Mach number.
    pub criterion: f64,
    /// True when p_e/p_a is below the criterion: the flow would separate
    /// inside the nozzle.
    pub separated: bool,
}

fn finite(name: &'static str, x: f64) -> Result<(), InputError> {
    if x.is_finite() { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

fn positive(name: &'static str, x: f64) -> Result<(), InputError> {
    finite(name, x)?;
    if x > 0.0 { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

fn check_gamma(gamma: f64) -> Result<(), InputError> {
    finite("gamma", gamma)?;
    if gamma > 1.0 && gamma <= GAMMA_MAX { Ok(()) } else { Err(InputError::OutOfDomain("gamma")) }
}

fn result(name: &'static str, x: f64) -> Result<f64, InputError> {
    if x.is_finite() { Ok(x) } else { Err(InputError::NonFiniteResult(name)) }
}

/// Summerfield criterion [S1] eq. (7): p_i/p_a = 0.4, only for
/// 15 ≤ p_c/p_a ≤ 20.
pub fn try_summerfield(pc_over_pa: f64) -> Result<f64, InputError> {
    positive("pc_over_pa", pc_over_pa)?;
    if (SUMMERFIELD_PC_OVER_PA_MIN..=SUMMERFIELD_PC_OVER_PA_MAX).contains(&pc_over_pa) {
        Ok(SUMMERFIELD_PI_OVER_PA)
    } else {
        Err(InputError::OutOfDomain("pc_over_pa 超出關聯式範圍（Summerfield 式 (7)：15 ≤ pc/pa ≤ 20）"))
    }
}

/// Schmucker criterion [S1] eq. (11): p_i/p_a = (1.88 M_i − 1)^−0.64, only
/// for 2.79 ≤ M_i ≤ 5.
pub fn try_schmucker(mach_i: f64) -> Result<f64, InputError> {
    finite("mach_i", mach_i)?;
    if !(SCHMUCKER_MACH_MIN..=SCHMUCKER_MACH_MAX).contains(&mach_i) {
        return Err(InputError::OutOfDomain("mach_i 超出關聯式範圍（Schmucker 式 (11)：2.79 ≤ Mi ≤ 5）"));
    }
    result("schmucker", pow(SCHMUCKER_MACH_COEFF * mach_i - 1.0, -SCHMUCKER_EXPONENT))
}

fn wall_pressure_ratio(mach: f64, gamma: f64) -> f64 {
    pow(1.0 + (gamma - 1.0) * 0.5 * mach * mach, -gamma / (gamma - 1.0))
}

fn area_ratio(mach: f64, gamma: f64) -> f64 {
    let base = 2.0 / (gamma + 1.0) * (1.0 + (gamma - 1.0) * 0.5 * mach * mach);
    pow(base, (gamma + 1.0) / (2.0 * (gamma - 1.0))) / mach
}

/// Isentropic static-to-chamber pressure ratio p/p_c at Mach `mach`.
pub fn try_wall_pressure_ratio(mach: f64, gamma: f64) -> Result<f64, InputError> {
    finite("mach", mach)?;
    if mach < 0.0 {
        return Err(InputError::OutOfDomain("mach"));
    }
    check_gamma(gamma)?;
    result("wall_pressure_ratio", wall_pressure_ratio(mach, gamma))
}

/// Isentropic area ratio A/A* at Mach `mach` (> 0).
pub fn try_area_ratio(mach: f64, gamma: f64) -> Result<f64, InputError> {
    positive("mach", mach)?;
    check_gamma(gamma)?;
    result("area_ratio", area_ratio(mach, gamma))
}

fn bisect<F: Fn(f64) -> f64>(f: F, mut lo: f64, mut hi: f64) -> f64 {
    // f(lo) and f(hi) have opposite signs (checked by the caller).
    let f_lo_positive = f(lo) > 0.0;
    for _ in 0..BISECTION_STEPS {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if (f(mid) > 0.0) == f_lo_positive { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// Supersonic Mach number for the area ratio A_e/A* (≥ 1) of the nozzle.
pub fn try_supersonic_mach(area_ratio_exit: f64, gamma: f64) -> Result<f64, InputError> {
    finite("area_ratio", area_ratio_exit)?;
    if area_ratio_exit < 1.0 {
        return Err(InputError::OutOfDomain("area_ratio"));
    }
    check_gamma(gamma)?;
    if area_ratio_exit == 1.0 {
        return Ok(1.0);
    }
    // A/A* rises monotonically with M above M = 1.
    let f = |m: f64| area_ratio(m, gamma) - area_ratio_exit;
    if !(f(MACH_BRACKET_MAX) > 0.0) {
        return Err(InputError::OutOfDomain("area_ratio（出口馬赫數超過搜尋上限 50）"));
    }
    result("supersonic_mach", bisect(f, 1.0, MACH_BRACKET_MAX))
}

/// Mach number M_i at which the Schmucker criterion predicts the start of
/// separation in a full-flowing isentropic nozzle: the root of
/// (p_c/p_a)·p(M)/p_c = (1.88 M − 1)^−0.64 in 2.79 ≤ M ≤ 5.
///
/// The root is unique there: d ln(p/p_c)/dM = −γM/(1 + (γ−1)M²/2) falls
/// with γ and with M (for M > √2), so on γ ∈ (1, 5/3], M ∈ [2.79, 5] it is at
/// most its value at γ = 5/3, M = 5, about −0.89; d ln(criterion)/dM =
/// −0.64·1.88/(1.88M − 1) is at least its value at M = 2.79, about −0.29.
/// The difference of the logarithms therefore falls strictly. If the root lies outside
/// [2.79, 5] the function returns 「超出關聯式範圍」.
pub fn try_separation_mach(pc_over_pa: f64, gamma: f64) -> Result<f64, InputError> {
    positive("pc_over_pa", pc_over_pa)?;
    check_gamma(gamma)?;
    let f = |m: f64| {
        let p = pc_over_pa * wall_pressure_ratio(m, gamma);
        let c = pow(SCHMUCKER_MACH_COEFF * m - 1.0, -SCHMUCKER_EXPONENT);
        p - c
    };
    if !(f(SCHMUCKER_MACH_MIN) > 0.0) {
        return Err(InputError::OutOfDomain("pc_over_pa 超出關聯式範圍（預測分離點 Mi < 2.79）"));
    }
    if f(SCHMUCKER_MACH_MAX) > 0.0 {
        return Err(InputError::OutOfDomain("pc_over_pa 超出關聯式範圍（到 Mi = 5 仍未分離）"));
    }
    result("separation_mach", bisect(f, SCHMUCKER_MACH_MIN, SCHMUCKER_MACH_MAX))
}

/// Separation check from the exit pressure, the ambient pressure and the
/// exit Mach number (any consistent pressure unit).
pub fn try_check_exit(p_exit: f64, p_ambient: f64, exit_mach: f64) -> Result<ExitCheck, InputError> {
    positive("p_exit", p_exit)?;
    positive("p_ambient", p_ambient)?;
    let criterion = try_schmucker(exit_mach)?;
    let exit_over_ambient = result("exit_over_ambient", p_exit / p_ambient)?;
    Ok(ExitCheck { exit_mach, exit_over_ambient, criterion, separated: exit_over_ambient < criterion })
}

/// Separation check from p_c/p_a, the exit area ratio A_e/A* and γ, with an
/// isentropic full-flowing nozzle up to the exit.
pub fn try_check_nozzle(pc_over_pa: f64, area_ratio_exit: f64, gamma: f64) -> Result<ExitCheck, InputError> {
    positive("pc_over_pa", pc_over_pa)?;
    let exit_mach = try_supersonic_mach(area_ratio_exit, gamma)?;
    let pe_over_pa = result("exit_over_ambient", pc_over_pa * wall_pressure_ratio(exit_mach, gamma))?;
    try_check_exit(pe_over_pa, 1.0, exit_mach)
}

// ---------------------------------------------------------------------------
// C133 (D-103): NASA TP-1207 eq. (10), contoured (bell) nozzles.
//
// [S3] E. L. Morrisette, T. J. Goldberg, "Turbulent-Flow Separation Criteria
//   for Overexpanded Supersonic Nozzles", NASA TP-1207, NASA Langley, August
//   1978, NTRS 19780022611 (GOV_PUBLIC_USE_PERMITTED). Printed p. 9 (PDF
//   p. 13), on Fig. 10 (axisymmetric contoured nozzles), checked on the page
//   image (D-91, data/reference/nozzle_separation_tp1207/capture.md):
//     p_s/p_a = 1.082 − 0.363 M_s + 0.0386 M_s²     (10)
//   "a second-order curve fit to the data (other than ref. 33) between
//   M_s = 2.4 and M_s = 4.5". M_s is the Mach number just upstream of
//   separation and p_s the wall pressure there (TP-1207 symbol list). The fit
//   is used only on 2.4 ≤ M_s ≤ 4.5; outside that the functions return
//   「超出關聯式範圍」 and never extrapolate. D-91 showed that Schmucker's
//   eq. (11) lies 7.2 % to 22.0 % above eq. (10) on bell-nozzle data; both
//   stay available, and Summerfield, for cross-checks.
// ---------------------------------------------------------------------------

/// [S3] eq. (10): constant term.
pub const TP1207_EQ10_A0: f64 = 1.082;
/// [S3] eq. (10): coefficient of M_s (applied as −0.363 M_s).
pub const TP1207_EQ10_A1: f64 = 0.363;
/// [S3] eq. (10): coefficient of M_s².
pub const TP1207_EQ10_A2: f64 = 0.0386;
/// [S3] p. 9: lower end of the fitted M_s range.
pub const TP1207_MACH_MIN: f64 = 2.4;
/// [S3] p. 9: upper end of the fitted M_s range.
pub const TP1207_MACH_MAX: f64 = 4.5;

fn tp1207_eq10(mach_s: f64) -> f64 {
    TP1207_EQ10_A0 - TP1207_EQ10_A1 * mach_s + TP1207_EQ10_A2 * mach_s * mach_s
}

/// TP-1207 criterion [S3] eq. (10) for contoured nozzles: p_s/p_a at the
/// separation Mach number M_s, only for 2.4 ≤ M_s ≤ 4.5.
pub fn try_tp1207_contoured(mach_s: f64) -> Result<f64, InputError> {
    finite("mach_s", mach_s)?;
    if !(TP1207_MACH_MIN..=TP1207_MACH_MAX).contains(&mach_s) {
        return Err(InputError::OutOfDomain("mach_s 超出關聯式範圍（TP-1207 式 (10)：2.4 ≤ Ms ≤ 4.5）"));
    }
    result("tp1207_contoured", tp1207_eq10(mach_s))
}

/// Mach number M_s at which eq. (10) predicts separation in a full-flowing
/// isentropic nozzle: the root of (p_c/p_a)·p(M)/p_c = eq. (10) in
/// 2.4 ≤ M ≤ 4.5.
///
/// The root is unique there. Eq. (10) has its minimum at
/// M = 0.363/(2·0.0386) ≈ 4.70, so on [2.4, 4.5] it falls, and
/// d ln(eq. 10)/dM = (−0.363 + 0.0772 M)/eq. (10) lies between about −0.42
/// (M = 2.4) and −0.07 (M = 4.5). d ln(p/p_c)/dM = −γM/(1 + (γ−1)M²/2) is
/// at most its value at γ = 5/3, M = 4.5, about −0.97. The difference of the
/// logarithms therefore falls strictly. A root outside [2.4, 4.5] returns
/// 「超出關聯式範圍」.
pub fn try_tp1207_separation_mach(pc_over_pa: f64, gamma: f64) -> Result<f64, InputError> {
    positive("pc_over_pa", pc_over_pa)?;
    check_gamma(gamma)?;
    let f = |m: f64| pc_over_pa * wall_pressure_ratio(m, gamma) - tp1207_eq10(m);
    if !(f(TP1207_MACH_MIN) > 0.0) {
        return Err(InputError::OutOfDomain("pc_over_pa 超出關聯式範圍（TP-1207 式 (10) 預測分離點 Ms < 2.4）"));
    }
    if f(TP1207_MACH_MAX) > 0.0 {
        return Err(InputError::OutOfDomain("pc_over_pa 超出關聯式範圍（TP-1207 式 (10) 到 Ms = 4.5 仍未分離）"));
    }
    result("tp1207_separation_mach", bisect(f, TP1207_MACH_MIN, TP1207_MACH_MAX))
}

/// Separation check at the exit with eq. (10): p_e/p_a against eq. (10) at
/// the exit Mach number, which must lie in 2.4 ≤ M ≤ 4.5.
pub fn try_check_exit_tp1207(p_exit: f64, p_ambient: f64, exit_mach: f64) -> Result<ExitCheck, InputError> {
    positive("p_exit", p_exit)?;
    positive("p_ambient", p_ambient)?;
    let criterion = try_tp1207_contoured(exit_mach)?;
    let exit_over_ambient = result("exit_over_ambient", p_exit / p_ambient)?;
    Ok(ExitCheck { exit_mach, exit_over_ambient, criterion, separated: exit_over_ambient < criterion })
}

/// [`try_check_nozzle`] with eq. (10) in place of Schmucker's eq. (11).
pub fn try_check_nozzle_tp1207(pc_over_pa: f64, area_ratio_exit: f64, gamma: f64) -> Result<ExitCheck, InputError> {
    positive("pc_over_pa", pc_over_pa)?;
    let exit_mach = try_supersonic_mach(area_ratio_exit, gamma)?;
    let pe_over_pa = result("exit_over_ambient", pc_over_pa * wall_pressure_ratio(exit_mach, gamma))?;
    try_check_exit_tp1207(pe_over_pa, 1.0, exit_mach)
}
