//! Raptor calibration (spec §13.5, C46).
//!
//! Only parameters that the public data determine uniquely are fitted.
//! Identifiability is checked from the log-sensitivities of each sourced
//! target to each candidate parameter: a parameter with zero sensitivity, or
//! one whose sensitivity column is proportional to an already-fitted one,
//! cannot be calibrated from these targets and stays a design value.

use super::l1::{thrust_chamber, L1Error, L1Params};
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
    Ok((ln(fp) - ln(fm)) / (ln(1.0 + h) - ln(1.0 - h)))
}

/// Ideal vacuum CF of the RVac nozzle at chamber pressure `pc` [Pa] and area
/// ratio `eps`; bilinear in Pc and ln ε on the CEA table. `None` outside it.
pub fn rvac_cf_vac(pc: f64, eps: f64) -> Option<f64> {
    let pcb = pc / 1e5;
    let find = |g: &[f64], x: f64| -> Option<(usize, f64)> {
        if x < g[0] || x > g[g.len() - 1] {
            return None;
        }
        let mut i = 0;
        while i + 2 < g.len() && x > g[i + 1] {
            i += 1;
        }
        Some((i, x))
    };
    let (i, _) = find(&rt::PC_BAR, pcb)?;
    let (j, _) = find(&rt::EPS, eps)?;
    let u = (pcb - rt::PC_BAR[i]) / (rt::PC_BAR[i + 1] - rt::PC_BAR[i]);
    let v = (ln(eps) - ln(rt::EPS[j])) / (ln(rt::EPS[j + 1]) - ln(rt::EPS[j]));
    let c = |a: usize, b: usize| rt::CF_VAC[a][b];
    Some((1.0 - u) * (1.0 - v) * c(i, j) + u * (1.0 - v) * c(i + 1, j) + (1.0 - u) * v * c(i, j + 1) + u * v * c(i + 1, j + 1))
}

/// RVac vacuum thrust [N] for a chamber shared with the sea-level engine.
pub fn rvac_thrust_vac(pc: f64, throat_area: f64, cf_efficiency: f64, eps: f64) -> Option<f64> {
    Some(cf_efficiency * rvac_cf_vac(pc, eps)? * pc * throat_area)
}

/// Area ratio at which the RVac reaches `target` vacuum thrust (bisection
/// over the CEA table range; vacuum thrust rises monotonically with ε).
pub fn fit_rvac_area_ratio(pc: f64, throat_area: f64, cf_efficiency: f64, target: f64) -> Option<f64> {
    let f = |e: f64| rvac_thrust_vac(pc, throat_area, cf_efficiency, e).map(|x| x - target);
    let (mut lo, mut hi) = (rt::EPS[0], rt::EPS[rt::EPS.len() - 1]);
    if f(lo)? > 0.0 || f(hi)? < 0.0 {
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
