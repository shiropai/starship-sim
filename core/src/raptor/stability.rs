//! Shaft-speed stability of an L1 balance point (supervisor ruling 6 F-4,
//! spec C75).
//!
//! Minimal physical dynamic model around a balance point found by the steady
//! L1 network:
//! * two shafts, I·ω·dω/dt = P_t − P_p (I·dω/dt = (P_t − P_p)/ω);
//! * pump pressure rise by the similarity law at a fixed head coefficient,
//!   Δp = Δp_d (ω/ω_d)² (NASA SP-8109 eq. (7), ψ = gH/u_t2², u_t2 ∝ ω; the
//!   head-coefficient change with flow coefficient is neglected, and SP-8109
//!   p.95 cautions that affinity holds only over a limited speed range, which
//!   is all a linearisation needs);
//! * preburner and film-coolant feed paths are fixed orifices (valves fixed):
//!   ṁ = K √Δp, K set at the balance point; cooling-jacket Δp ∝ ṁ²;
//! * turbine nozzles choked with fixed geometry: ṁ = Φ p/√T (Φ from the
//!   balance point), preburner temperature from the preburner tables at the
//!   resulting preburner mixture ratio and pressure;
//! * chamber continuity through the throat, ṁ = Pc A_t / c*, turbine exit at
//!   Pc (1 + k_main) as in L1.
//! Pressures and flows are quasi-steady (algebraic) for given shaft speeds;
//! only the two speeds are dynamic. Linearising gives
//!   τ_i dδω̃_i/dt = Σ_j Ã_ij δω̃_j,  Ã_ij = (ω_j/P_i) ∂(P_t − P_p)_i/∂ω_j,
//! with τ_i = I_i ω_i² / P_i. The inertias are not public; the verdict uses
//! D-stability of Ã, which holds for every pair of positive inertias, so no
//! inertia value enters.

use super::arclength::{jacobian, lin_solve};
use super::l1::{check_params, preburner_gas, thrust_chamber, turbine_work, L1Error, L1Params, L1Solution};
use super::l1_tables as t;

/// Result for one balance point.
#[derive(Clone, Copy, Debug)]
pub struct ShaftStability {
    /// Ã = (ω_j / P_i) ∂(P_t − P_p)_i/∂ω_j (row 0: LOX shaft, row 1: CH4 shaft).
    pub a: [[f64; 2]; 2],
    /// Stable for every pair of positive inertias (a11 ≤ 0, a22 ≤ 0, det > 0).
    pub stable_any_inertia: bool,
    /// Unstable for every pair of positive inertias (det < 0, or both diagonal terms > 0).
    pub unstable_any_inertia: bool,
    /// Largest real part of the eigenvalues of diag(1, 1/r)·Ã for the time-constant
    /// ratios r = τ_f/τ_o = 0.1, 1, 10 (in units of 1/τ_o).
    pub max_real_part: [f64; 3],
    /// Largest relative residual of the dynamic model at the balance point
    /// (consistency with the L1 solution).
    pub equilibrium_residual: f64,
}

struct Model {
    p: L1Params,
    p_amb: f64,
    k: [f64; 5], // orifice coefficients: ox→OPB, ox→FPB, fuel→OPB, fuel→FPB, film
    cap: [f64; 2],
    dp_pump: [f64; 2],
    dp_cj0: f64,
    mf0: f64,
    scale: [f64; 4], // p_opb, p_fpb, Pc, ṁ_fuel at the balance point
}

impl Model {
    /// Residuals of the algebraic network and the two shaft power surpluses
    /// at shaft speeds `w` (relative to the balance point) and unknowns `x`
    /// (relative to their balance-point values).
    fn eval(&self, w: [f64; 2], x: &[f64]) -> Result<([f64; 4], [f64; 2]), L1Error> {
        let p = &self.p;
        let (p_opb, p_fpb, pc, mf) = (x[0] * self.scale[0], x[1] * self.scale[1], x[2] * self.scale[2], x[3] * self.scale[3]);
        let p_po = p.pump_inlet_ox + self.dp_pump[0] * w[0] * w[0];
        let p_pf = p.pump_inlet_fuel + self.dp_pump[1] * w[1] * w[1];
        let p_after = p_pf - self.dp_cj0 * (mf / self.mf0) * (mf / self.mf0);
        let flow = |k: f64, dp: f64| -> Result<f64, L1Error> {
            if dp > 0.0 {
                Ok(k * dp.sqrt())
            } else {
                Err(L1Error::NegativeFlow)
            }
        };
        let m_oo = flow(self.k[0], p_po - p_opb)?;
        let m_of = flow(self.k[1], p_po - p_fpb)?;
        let m_fo = flow(self.k[2], p_after - p_opb)?;
        let m_ff = flow(self.k[3], p_after - p_fpb)?;
        let m_film = flow(self.k[4], p_after - pc)?;
        let (to, cpo, go) = preburner_gas(true, m_oo / m_fo, p_opb)?;
        let (tf, cpf, gf) = preburner_gas(false, m_of / m_ff, p_fpb)?;
        let (m_opb, m_fpb) = (m_oo + m_fo, m_of + m_ff);
        let (mo, mft) = (m_oo + m_of, m_fo + m_ff + m_film);
        let mut q = p.clone();
        q.chamber_pressure = pc;
        q.mixture_ratio = mo / mft;
        let m_throat = thrust_chamber(&q, self.p_amb)?.0;
        let r = [
            (m_opb - self.cap[0] * p_opb / to.sqrt()) / m_opb,
            (m_fpb - self.cap[1] * p_fpb / tf.sqrt()) / m_fpb,
            (mo + mft - m_throat) / m_throat,
            (mf - mft) / mft,
        ];
        let p_te = pc * (1.0 + p.k_main_injector);
        let pt_o = p.eta_turbine_ox * m_opb * turbine_work(cpo, to, go, p_opb / p_te);
        let pt_f = p.eta_turbine_fuel * m_fpb * turbine_work(cpf, tf, gf, p_fpb / p_te);
        let pp_o = mo * (p_po - p.pump_inlet_ox) / (t::RHO_LOX * p.eta_pump_ox);
        let pp_f = mf * (p_pf - p.pump_inlet_fuel) / (t::RHO_LCH4 * p.eta_pump_fuel);
        Ok((r, [pt_o - pp_o, pt_f - pp_f]))
    }

    /// Quasi-steady network at shaft speeds `w` (Newton from the balance point).
    fn surplus(&self, w: [f64; 2]) -> Result<[f64; 2], L1Error> {
        let f = |x: &[f64]| -> Result<Vec<f64>, L1Error> { Ok(self.eval(w, x)?.0.to_vec()) };
        let mut x = vec![1.0; 4];
        for _ in 0..50 {
            let r = f(&x)?;
            if r.iter().fold(0.0f64, |m, v| m.max(v.abs())) < 1e-13 {
                return Ok(self.eval(w, &x)?.1);
            }
            let j = jacobian(&f, &x)?;
            let dx = lin_solve(j, r.iter().map(|v| -v).collect()).ok_or(L1Error::NotConverged)?;
            x.iter_mut().zip(&dx).for_each(|(a, b)| *a += b);
        }
        Err(L1Error::NotConverged)
    }
}

fn build(p: &L1Params, p_amb: f64, s: &L1Solution) -> Model {
    let pc = p.chamber_pressure;
    let dp_cj0 = p.k_cooling_jacket * pc;
    let p_after = s.p_pump_fuel_out - dp_cj0;
    let k = |m: f64, dp: f64| m / dp.sqrt();
    Model {
        p: p.clone(),
        p_amb,
        k: [
            k(s.opb_ox, s.p_pump_ox_out - s.p_opb),
            k(s.fpb_ox, s.p_pump_ox_out - s.p_fpb),
            k(s.opb_fuel, p_after - s.p_opb),
            k(s.fpb_fuel, p_after - s.p_fpb),
            k(s.mdot_film, p_after - pc),
        ],
        cap: [(s.opb_ox + s.opb_fuel) * s.t_opb.sqrt() / s.p_opb, (s.fpb_ox + s.fpb_fuel) * s.t_fpb.sqrt() / s.p_fpb],
        dp_pump: [s.p_pump_ox_out - p.pump_inlet_ox, s.p_pump_fuel_out - p.pump_inlet_fuel],
        dp_cj0,
        mf0: s.mdot_fuel,
        scale: [s.p_opb, s.p_fpb, pc, s.mdot_fuel],
    }
}

/// Linearised surplus Ã at shaft speeds `w` (relative to the balance point
/// the model was built on) and its classification.
fn classify(m: &Model, w: [f64; 2], pw: [f64; 2], equilibrium_residual: f64) -> Result<ShaftStability, L1Error> {
    let h = 1e-4;
    let mut a = [[0.0; 2]; 2];
    for j in 0..2 {
        let (mut wp, mut wm) = (w, w);
        wp[j] += h;
        wm[j] -= h;
        let (gp, gm) = (m.surplus(wp)?, m.surplus(wm)?);
        for i in 0..2 {
            a[i][j] = (gp[i] - gm[i]) / (2.0 * h) * w[j] / pw[i];
        }
    }
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let stable_any_inertia = a[0][0] <= 0.0 && a[1][1] <= 0.0 && det > 0.0 && (a[0][0] < 0.0 || a[1][1] < 0.0);
    let unstable_any_inertia = det < 0.0 || (a[0][0] > 0.0 && a[1][1] > 0.0);
    let mut max_real_part = [0.0; 3];
    for (n, r) in [0.1, 1.0, 10.0].into_iter().enumerate() {
        let (b11, b12, b21, b22) = (a[0][0], a[0][1], a[1][0] / r, a[1][1] / r);
        let (tr, dt) = (b11 + b22, b11 * b22 - b12 * b21);
        let disc = tr * tr - 4.0 * dt;
        max_real_part[n] = if disc >= 0.0 { 0.5 * (tr + disc.sqrt()) } else { 0.5 * tr };
    }
    Ok(ShaftStability { a, stable_any_inertia, unstable_any_inertia, max_real_part, equilibrium_residual })
}

/// Shaft stability of the balance point `s` of the network `p` (preburner
/// mixture ratios, Pc and O/F of that point) at ambient pressure `p_amb`.
/// The orifice coefficients are those of this balance point.
pub fn shaft_stability(p: &L1Params, p_amb: f64, s: &L1Solution) -> Result<ShaftStability, L1Error> {
    check_params(p, p_amb)?;
    let m = build(p, p_amb, s);
    let (r0, g0) = m.eval([1.0, 1.0], &[1.0; 4])?;
    let equilibrium_residual = r0.iter().fold(0.0f64, |a, v| a.max(v.abs())).max((g0[0] / s.power_pump_ox).abs()).max((g0[1] / s.power_pump_fuel).abs());
    classify(&m, [1.0, 1.0], [s.power_pump_ox, s.power_pump_fuel], equilibrium_residual)
}

/// One shaft-speed equilibrium with the valves (orifice coefficients) fixed.
#[derive(Clone, Copy, Debug)]
pub struct SpeedEquilibrium {
    /// Shaft speeds relative to the balance point the valves were set on.
    pub w: [f64; 2],
    pub stability: ShaftStability,
}

/// Supervisor ruling 9 G-1 (report-only): with the valves fixed at the
/// balance point `s`, all shaft-speed equilibria P_t = P_p on both shafts
/// found by Newton iteration from every start of the grid `starts` (relative
/// speeds), de-duplicated, each classified. Two stable equilibria would be
/// separated by a saddle (det Ã < 0), which a start-up transient (C37) must cross.
/// None are found for parameters the network refuses.
pub fn equilibria_fixed_valves(p: &L1Params, p_amb: f64, s: &L1Solution, starts: &[[f64; 2]]) -> Vec<SpeedEquilibrium> {
    if check_params(p, p_amb).is_err() {
        return Vec::new();
    }
    let m = build(p, p_amb, s);
    let pw = [s.power_pump_ox, s.power_pump_fuel];
    let g = |w: &[f64]| -> Result<Vec<f64>, L1Error> {
        let r = m.surplus([w[0], w[1]])?;
        Ok(vec![r[0] / pw[0], r[1] / pw[1]])
    };
    let mut found: Vec<SpeedEquilibrium> = Vec::new();
    for st in starts {
        let mut w = st.to_vec();
        let mut ok = false;
        for _ in 0..60 {
            let Ok(r) = g(&w) else { break };
            if r.iter().all(|v| v.abs() < 1e-12) {
                ok = true;
                break;
            }
            let Ok(j) = jacobian(&g, &w) else { break };
            let Some(dx) = lin_solve(j, r.iter().map(|v| -v).collect()) else { break };
            w.iter_mut().zip(&dx).for_each(|(a, b)| *a += b);
            if w.iter().any(|x| !(*x > 0.0) || !x.is_finite()) {
                break;
            }
        }
        if !ok || found.iter().any(|e| (e.w[0] - w[0]).abs() < 1e-6 && (e.w[1] - w[1]).abs() < 1e-6) {
            continue;
        }
        if let Ok(stability) = classify(&m, [w[0], w[1]], pw, 0.0) {
            found.push(SpeedEquilibrium { w: [w[0], w[1]], stability });
        }
    }
    found.sort_by(|a, b| a.w[0].partial_cmp(&b.w[0]).unwrap_or(core::cmp::Ordering::Equal));
    found
}

