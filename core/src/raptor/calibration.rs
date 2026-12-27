//! Raptor calibration (spec §13.5, C46).
//!
//! Only parameters that the public data determine uniquely are fitted.
//! Identifiability is checked from the log-sensitivities of each sourced
//! target to each candidate parameter: a parameter with zero sensitivity, or
//! one whose sensitivity column is proportional to an already-fitted one,
//! cannot be calibrated from these targets and stays a design value.

use super::l1::{need, thrust_chamber, L1Error, L1Params};
use super::rvac_tables as rt;
use crate::math::ln;

/// Candidate calibration parameters of the thrust chamber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    ChamberPressure,
    CfEfficiency,
    CstarEfficiency,
}

fn with(p: &L1Params, k: Knob, scale: f64) -> L1Params {
    let mut q = p.clone();
    match k {
        Knob::ChamberPressure => q.chamber_pressure *= scale,
        Knob::CfEfficiency => q.cf_efficiency *= scale,
        Knob::CstarEfficiency => q.cstar_efficiency *= scale,
    }
    q
}

/// d ln F / d ln θ of thrust at `p_amb` (central difference, ±1e−4).
pub fn thrust_log_sensitivity(p: &L1Params, k: Knob, p_amb: f64) -> Result<f64, L1Error> {
    let h = 1e-4;
    let fp = thrust_chamber(&with(p, k, 1.0 + h), p_amb)?.4;
    let fm = thrust_chamber(&with(p, k, 1.0 - h), p_amb)?.4;
    let x = (ln(fp) - ln(fm)) / (ln(1.0 + h) - ln(1.0 - h));
    need("thrust ≤ 0", x.is_finite())?;
    Ok(x)
}

/// Ideal vacuum CF of the RVac nozzle at chamber pressure `pc` [Pa] and area
/// ratio `eps`, at the family O/F 3.6 (S3). C89: the same table and
/// interpolation as the L1 thrust chamber (`l1::cf_vac_ideal`). `None`
/// outside the table or for non-finite input.
pub fn rvac_cf_vac(pc: f64, eps: f64) -> Option<f64> {
    super::l1::cf_vac_ideal(3.6, pc / 1e5, eps).ok()
}

/// RVac vacuum thrust [N] at chamber pressure `pc` [Pa], throat area and area ratio.
pub fn rvac_thrust_vac(pc: f64, throat_area: f64, cf_efficiency: f64, eps: f64) -> Option<f64> {
    let usable = |x: f64| x.is_finite() && x > 0.0;
    if !(usable(throat_area) && usable(cf_efficiency)) {
        return None;
    }
    Some(cf_efficiency * rvac_cf_vac(pc, eps)? * pc * throat_area).filter(|x| x.is_finite())
}

/// Chamber pressure [Pa] at which a vacuum engine of throat area
/// `throat_area` and area ratio `eps` reaches `target` vacuum thrust
/// (supervisor ruling 27, 2026-12-22, MA-005: the RVac 3 area ratio comes from
/// the official exit diameter, the pressure from the official thrust).
/// Bisection over the CEA table's pressure range; vacuum thrust rises
/// monotonically with Pc. `None` if the target is not reached in the table.
pub fn fit_rvac_chamber_pressure(throat_area: f64, cf_efficiency: f64, eps: f64, target: f64) -> Option<f64> {
    let f = |pc: f64| rvac_thrust_vac(pc, throat_area, cf_efficiency, eps).map(|x| x - target);
    let (mut lo, mut hi) = (rt::PC_BAR[0] * 1e5, rt::PC_BAR[rt::PC_BAR.len() - 1] * 1e5);
    if !(f(lo)? <= 0.0 && f(hi)? >= 0.0) {
        return None;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid)? < 0.0 { lo = mid } else { hi = mid }
        if hi - lo <= 1e-12 * hi {
            break;
        }
    }
    Some(0.5 * (lo + hi))
}

/// Area ratio at which the RVac reaches `target` vacuum thrust (bisection
/// over the CEA table range; vacuum thrust rises monotonically with ε).
pub fn fit_rvac_area_ratio(pc: f64, throat_area: f64, cf_efficiency: f64, target: f64) -> Option<f64> {
    let f = |e: f64| rvac_thrust_vac(pc, throat_area, cf_efficiency, e).map(|x| x - target);
    let (mut lo, mut hi) = (rt::EPS[0], rt::EPS[rt::EPS.len() - 1]);
    if !(f(lo)? <= 0.0 && f(hi)? >= 0.0) {
        return None;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid)? < 0.0 { lo = mid } else { hi = mid }
        if hi - lo <= 1e-12 * hi {
            break;
        }
    }
    Some(0.5 * (lo + hi))
}
