//! L0 engine table (spec §7.1): the fast lookup used by the mission simulator
//! for every engine at 1 kHz. It is generated from L1 at start-up, never
//! hand-filled, so the two modes always agree (C27).
//!
//! Table axis: throttle fraction τ = Pc / Pc₁₀₀ on a uniform grid over the
//! design throttle domain. Stored per node: vacuum thrust and total mass flow
//! from a full L1 network solve. Ambient pressure enters exactly:
//! F = F_vac − p_amb·A_e, with A_e = ε·A*.

use super::l1::{solve, solve_off_design, L1Error, L1Params, TurbineDesign};
use crate::check::{finite, finite_result, non_negative, InputError};

#[derive(Clone, Debug)]
pub struct L0Table {
    pub throttle: Vec<f64>,
    pub thrust_vac: Vec<f64>,
    pub mdot: Vec<f64>,
    pub exit_area: f64,
}

fn check_nodes(throttle_min: f64, nodes: usize) -> Result<(), L1Error> {
    if nodes < 2 {
        return Err(L1Error::BadInput("nodes"));
    }
    if throttle_min > 0.0 && throttle_min < 1.0 { Ok(()) } else { Err(L1Error::BadInput("throttle_min")) }
}

impl L0Table {
    /// Build from L1 at `nodes` evenly spaced throttle settings in
    /// [`throttle_min`, 1]. `base` must carry the 100 % chamber pressure.
    pub fn from_l1(base: &L1Params, throttle_min: f64, nodes: usize) -> Result<Self, L1Error> {
        check_nodes(throttle_min, nodes)?;
        let pc100 = base.chamber_pressure;
        let mut t = Self { throttle: Vec::with_capacity(nodes), thrust_vac: Vec::new(), mdot: Vec::new(), exit_area: base.area_ratio * base.throat_area };
        for i in 0..nodes {
            let tau = throttle_min + (1.0 - throttle_min) * i as f64 / (nodes - 1) as f64;
            let mut p = base.clone();
            p.chamber_pressure = tau * pc100;
            let s = solve(&p, 0.0)?;
            t.throttle.push(tau);
            t.thrust_vac.push(s.thrust_vac);
            t.mdot.push(s.mdot_total);
        }
        Ok(t)
    }

    /// Build from L1 with fixed turbine geometry (MA-002): every node is an
    /// off-design solve from `design`, the preburner mixture ratios found
    /// per throttle setting.
    pub fn from_l1_design(base: &L1Params, design: &TurbineDesign, throttle_min: f64, nodes: usize) -> Result<Self, L1Error> {
        check_nodes(throttle_min, nodes)?;
        let pc100 = base.chamber_pressure;
        let mut t = Self { throttle: Vec::with_capacity(nodes), thrust_vac: Vec::new(), mdot: Vec::new(), exit_area: base.area_ratio * base.throat_area };
        for i in 0..nodes {
            let tau = throttle_min + (1.0 - throttle_min) * i as f64 / (nodes - 1) as f64;
            let mut p = base.clone();
            p.chamber_pressure = tau * pc100;
            let (s, _, _) = solve_off_design(&p, 0.0, design)?;
            t.throttle.push(tau);
            t.thrust_vac.push(s.thrust_vac);
            t.mdot.push(s.mdot_total);
        }
        Ok(t)
    }

    /// (thrust [N], mass flow [kg/s]) at throttle `tau` and ambient pressure
    /// `p_amb` [Pa]; `None` outside the table (no extrapolation) and for a
    /// negative ambient pressure, which would give more thrust than in vacuum.
    #[inline(always)]
    pub fn eval(&self, tau: f64, p_amb: f64) -> Option<(f64, f64)> {
        let n = self.throttle.len();
        if !(tau >= self.throttle[0] && tau <= self.throttle[n - 1] && p_amb.is_finite() && p_amb >= 0.0) {
            return None;
        }
        // The nodes are evenly spaced, so start at the estimated interval; the
        // two loops then end at the first i with tau ≤ throttle[i + 1], the
        // interval a search from 0 finds, whatever the estimate was (C48).
        let estimate = (tau - self.throttle[0]) / (self.throttle[n - 1] - self.throttle[0]) * (n - 1) as f64;
        let mut i = (estimate as usize).min(n - 2);
        while i > 0 && !(tau > self.throttle[i]) {
            i -= 1;
        }
        while i + 2 < n && tau > self.throttle[i + 1] {
            i += 1;
        }
        let u = (tau - self.throttle[i]) / (self.throttle[i + 1] - self.throttle[i]);
        let lerp = |v: &[f64]| v[i] + u * (v[i + 1] - v[i]);
        Some((lerp(&self.thrust_vac) - p_amb * self.exit_area, lerp(&self.mdot)))
    }

    /// Throttle that gives `thrust` [N] per engine at back pressure `p_amb`
    /// [Pa], held at the ends of the table when the thrust is outside it.
    /// The vacuum thrust increases with throttle (checked by C112).
    /// A thrust or pressure that is not a number is an error, never a throttle.
    pub fn try_throttle_for(&self, thrust: f64, p_amb: f64) -> Result<f64, InputError> {
        finite("thrust", thrust)?;
        non_negative("p_amb", p_amb)?;
        let vac = thrust + p_amb * self.exit_area;
        finite_result("vacuum thrust", [&vac])?;
        let n = self.throttle.len();
        if vac <= self.thrust_vac[0] {
            return Ok(self.throttle[0]);
        }
        for i in 1..n {
            if vac <= self.thrust_vac[i] {
                let u = (vac - self.thrust_vac[i - 1]) / (self.thrust_vac[i] - self.thrust_vac[i - 1]);
                return Ok(self.throttle[i - 1] + u * (self.throttle[i] - self.throttle[i - 1]));
            }
        }
        Ok(self.throttle[n - 1])
    }
}
