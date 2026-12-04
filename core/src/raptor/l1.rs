//! L1 0D thermodynamic network: generic full-flow staged-combustion engine
//! (spec §7.1–7.2, checkpoint C25).
//!
//! One node per component: pumps, ox-rich preburner (OPB) + LOX turbine,
//! fuel-rich preburner (FPB) + CH4 turbine, regenerative cooling jacket, main
//! chamber, nozzle. The steady state is the point where every shaft's turbine
//! power equals its pump power and every node conserves mass.
//!
//! What is public and what is not (spec §7.1, §14.1): Raptor's pump maps,
//! turbine efficiencies, preburner mixture ratios and internal pressures are
//! NOT public. They enter as [`L1Params`] fields that vehicle.yaml marks
//! `design`; the chamber pressure at 100 % throttle is `calibrated` against the
//! published sea-level thrust (spec §13.5). Every internal pressure,
//! temperature and power this module returns is a model-derived value.
//!
//! Gas properties come only from the generated tables in [`super::l1_tables`]
//! (NASA CEA for the main chamber, Cantera for the preburners).
//!
//! Steady-state only: shaft speed needs pump head–flow maps, which belong to
//! the transient model (C37/C45). Here each pump is characterised by its
//! hydraulic efficiency alone, P_shaft = ṁ Δp / (ρ η_p).

use super::l1_tables as t;

/// Engine parameters. Every field maps to one entry in data/vehicle.yaml.
#[derive(Clone, Debug)]
pub struct L1Params {
    /// Throat area [m²].
    pub throat_area: f64,
    /// Nozzle exit/throat area ratio.
    pub area_ratio: f64,
    /// Main chamber pressure at the injector face [Pa].
    pub chamber_pressure: f64,
    /// Engine mixture ratio ṁ_ox/ṁ_fuel (whole engine, film included).
    pub mixture_ratio: f64,
    /// c* efficiency (actual/ideal).
    pub cstar_efficiency: f64,
    /// Thrust-coefficient efficiency (actual/ideal shifting equilibrium).
    pub cf_efficiency: f64,
    /// Fuel film-cooling flow as a fraction of total engine flow.
    pub film_fraction: f64,
    /// Ox-rich preburner mixture ratio.
    pub opb_mixture_ratio: f64,
    /// Fuel-rich preburner mixture ratio.
    pub fpb_mixture_ratio: f64,
    /// Pump hydraulic efficiencies.
    pub eta_pump_ox: f64,
    pub eta_pump_fuel: f64,
    /// Turbine isentropic efficiencies.
    pub eta_turbine_ox: f64,
    pub eta_turbine_fuel: f64,
    /// Hot-gas main-injector pressure drop as a fraction of chamber pressure
    /// (turbine exit pressure = Pc (1 + k)).
    pub k_main_injector: f64,
    /// Preburner injector pressure drop as a fraction of preburner pressure.
    pub k_preburner_injector: f64,
    /// Regenerative cooling-jacket pressure drop as a fraction of Pc.
    pub k_cooling_jacket: f64,
    /// Pump inlet pressures [Pa].
    pub pump_inlet_ox: f64,
    pub pump_inlet_fuel: f64,
}

/// Steady operating point. All internal values are model-derived.
#[derive(Clone, Debug)]
pub struct L1Solution {
    pub mdot_total: f64,
    pub mdot_ox: f64,
    pub mdot_fuel: f64,
    pub mdot_film: f64,
    /// Ox and fuel flow into the OPB, and into the FPB [kg/s].
    pub opb_ox: f64,
    pub opb_fuel: f64,
    pub fpb_ox: f64,
    pub fpb_fuel: f64,
    pub p_opb: f64,
    pub p_fpb: f64,
    pub t_opb: f64,
    pub t_fpb: f64,
    pub t_chamber: f64,
    pub p_turbine_exit: f64,
    pub p_pump_ox_out: f64,
    pub p_pump_fuel_out: f64,
    pub pr_turbine_ox: f64,
    pub pr_turbine_fuel: f64,
    pub power_pump_ox: f64,
    pub power_pump_fuel: f64,
    pub power_turbine_ox: f64,
    pub power_turbine_fuel: f64,
    pub cstar: f64,
    pub cf_vac: f64,
    pub thrust_vac: f64,
    /// Thrust at the requested ambient pressure [N].
    pub thrust: f64,
    pub iterations: usize,
}

#[derive(Debug, PartialEq)]
pub enum L1Error {
    /// A table lookup fell outside the generated grid.
    OutOfTable(&'static str, f64, f64),
    /// The turbine cannot supply the pump power at any pressure ratio.
    PowerInfeasible(&'static str),
    /// Flow split gives a negative flow (preburner mixture ratios inconsistent
    /// with the engine mixture ratio).
    NegativeFlow,
    NotConverged,
}

fn bracket(axis: &[f64], x: f64) -> Option<(usize, f64)> {
    let n = axis.len();
    if !(x >= axis[0] && x <= axis[n - 1]) {
        return None;
    }
    let mut i = 0;
    while i + 2 < n && x > axis[i + 1] {
        i += 1;
    }
    Some((i, (x - axis[i]) / (axis[i + 1] - axis[i])))
}

/// Fritsch–Carlson monotone cubic (PCHIP) slope at node k of (xs, ys).
fn pchip_slope(xs: &[f64], ys: &[f64], k: usize) -> f64 {
    let n = xs.len();
    let d = |i: usize| (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]);
    if n < 2 {
        return 0.0;
    }
    if k == 0 {
        return d(0);
    }
    if k == n - 1 {
        return d(n - 2);
    }
    let (d0, d1) = (d(k - 1), d(k));
    if d0 * d1 <= 0.0 {
        return 0.0;
    }
    // Weighted harmonic mean (Fritsch & Butland 1984), keeps the interpolant monotone.
    let (h0, h1) = (xs[k] - xs[k - 1], xs[k + 1] - xs[k]);
    let (w1, w2) = (2.0 * h1 + h0, h1 + 2.0 * h0);
    (w1 + w2) / (w1 / d0 + w2 / d1)
}

/// 1-D PCHIP evaluation in interval i at fraction t.
fn pchip1(xs: &[f64], ys: &[f64], i: usize, t: f64) -> f64 {
    let h = xs[i + 1] - xs[i];
    let (m0, m1) = (pchip_slope(xs, ys, i), pchip_slope(xs, ys, i + 1));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * ys[i] + (t3 - 2.0 * t2 + t) * h * m0 + (-2.0 * t3 + 3.0 * t2) * ys[i + 1] + (t3 - t2) * h * m1
}

/// Table interpolation in a table indexed [row][col]: tensor-product monotone
/// cubic (PCHIP) — C¹-smooth, no overshoot between tabulated CEA/Cantera
/// points. Replaced bilinear interpolation on 2026-12-04 (decision 0007): the
/// kinks of bilinear interpolation at every table node set a floor on the L0
/// table error (C82); the tabulated values themselves are unchanged.
fn lerp2<const R: usize, const C: usize>(
    name: &'static str,
    rows: &[f64; R],
    cols: &[f64; C],
    z: &[[f64; C]; R],
    r: f64,
    c: f64,
) -> Result<f64, L1Error> {
    let (i, u) = bracket(rows, r).ok_or(L1Error::OutOfTable(name, r, c))?;
    let (j, v) = bracket(cols, c).ok_or(L1Error::OutOfTable(name, r, c))?;
    let mut col_vals = [0.0; R];
    for k in 0..R {
        col_vals[k] = pchip1(cols, &z[k], j, v);
    }
    Ok(pchip1(rows, &col_vals, i, u))
}

/// Turbine-inlet gas state of a preburner: (T, cp, γ).
fn preburner_gas(opb: bool, of: f64, p: f64) -> Result<(f64, f64, f64), L1Error> {
    let pb = p / 1e5;
    if opb {
        Ok((
            lerp2("OPB_T", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_T, of, pb)?,
            lerp2("OPB_CP", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_CP, of, pb)?,
            lerp2("OPB_GAMMA", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_GAMMA, of, pb)?,
        ))
    } else {
        Ok((
            lerp2("FPB_T", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_T, of, pb)?,
            lerp2("FPB_CP", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_CP, of, pb)?,
            lerp2("FPB_GAMMA", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_GAMMA, of, pb)?,
        ))
    }
}

/// Specific isentropic turbine work available per unit flow per unit
/// efficiency: cp T (1 − PR^{−(γ−1)/γ}).
fn turbine_work(cp: f64, temp: f64, gamma: f64, pr: f64) -> f64 {
    cp * temp * (1.0 - crate::math::pow(pr, -(gamma - 1.0) / gamma))
}

/// Pressure ratio at which a turbine delivers `power`.
fn turbine_pr(power: f64, mdot: f64, eta: f64, cp: f64, temp: f64, gamma: f64, name: &'static str) -> Result<f64, L1Error> {
    let x = power / (eta * mdot * cp * temp);
    if !(x < 1.0) {
        return Err(L1Error::PowerInfeasible(name));
    }
    Ok(crate::math::pow(1.0 - x, -gamma / (gamma - 1.0)))
}

/// Solve the steady network at ambient pressure `p_amb`.
pub fn solve(p: &L1Params, p_amb: f64) -> Result<L1Solution, L1Error> {
    let of = p.mixture_ratio;
    let t_chamber = lerp2("MAIN_T", &t::MAIN_OF, &t::MAIN_PC_BAR, &t::MAIN_T, of, p.chamber_pressure / 1e5)?;
    // Throat: ṁ = Pc At / c*; thrust from CF.
    let (mdot, cstar, cf_vac, thrust_vac, thrust) = thrust_chamber(p, p_amb)?;
    let mdot_ox = mdot * of / (1.0 + of);
    let mdot_fuel = mdot - mdot_ox;
    let mdot_film = p.film_fraction * mdot;

    // Flow split (full flow: all ox through the turbines, all non-film fuel too):
    //   r_o a + r_f b = ṁ_ox,  a + b = ṁ_fuel − ṁ_film,  a = OPB fuel, b = FPB fuel.
    let (ro, rf) = (p.opb_mixture_ratio, p.fpb_mixture_ratio);
    let fuel_pb = mdot_fuel - mdot_film;
    let a = (mdot_ox - rf * fuel_pb) / (ro - rf);
    let b = fuel_pb - a;
    if !(a > 0.0 && b > 0.0) {
        return Err(L1Error::NegativeFlow);
    }
    let (opb_fuel, fpb_fuel, opb_ox, fpb_ox) = (a, b, ro * a, rf * b);
    let m_opb = opb_ox + opb_fuel;
    let m_fpb = fpb_ox + fpb_fuel;

    let rho_ox = t::RHO_LOX;
    let rho_f = t::RHO_LCH4;
    let p_te = p.chamber_pressure * (1.0 + p.k_main_injector);

    // Fixed-point iteration on the two preburner pressures. Each pass: pump
    // discharge pressures from the current preburner pressures → pump powers →
    // turbine pressure ratios that deliver exactly that power → new preburner
    // pressures. Starting at the turbine exit pressure, the iterates rise
    // monotonically to the lowest (stable) balance point. If the loop gain
    // reaches 1 there is no balance point: the iterates run off the
    // preburner table and the solve fails with OutOfTable / PowerInfeasible.
    let (mut p_opb, mut p_fpb) = (p_te, p_te);
    for it in 1..=5000 {
        let p_inj = (1.0 + p.k_preburner_injector) * p_opb.max(p_fpb);
        let p_ox_out = p_inj;
        let p_f_out = p_inj + p.k_cooling_jacket * p.chamber_pressure;
        let w_ox = mdot_ox * (p_ox_out - p.pump_inlet_ox) / (rho_ox * p.eta_pump_ox);
        let w_f = mdot_fuel * (p_f_out - p.pump_inlet_fuel) / (rho_f * p.eta_pump_fuel);
        let (to, cpo, go) = preburner_gas(true, ro, p_opb)?;
        let (tf, cpf, gf) = preburner_gas(false, rf, p_fpb)?;
        let pr_o = turbine_pr(w_ox, m_opb, p.eta_turbine_ox, cpo, to, go, "LOX turbine")?;
        let pr_f = turbine_pr(w_f, m_fpb, p.eta_turbine_fuel, cpf, tf, gf, "CH4 turbine")?;
        let (n_opb, n_fpb) = (pr_o * p_te, pr_f * p_te);
        let done = (n_opb - p_opb).abs() <= 1e-13 * n_opb && (n_fpb - p_fpb).abs() <= 1e-13 * n_fpb;
        p_opb = n_opb;
        p_fpb = n_fpb;
        if done {
            let (to, cpo, go) = preburner_gas(true, ro, p_opb)?;
            let (tf, cpf, gf) = preburner_gas(false, rf, p_fpb)?;
            let pr_turbine_ox = p_opb / p_te;
            let pr_turbine_fuel = p_fpb / p_te;
            return Ok(L1Solution {
                mdot_total: mdot,
                mdot_ox,
                mdot_fuel,
                mdot_film,
                opb_ox,
                opb_fuel,
                fpb_ox,
                fpb_fuel,
                p_opb,
                p_fpb,
                t_opb: to,
                t_fpb: tf,
                t_chamber,
                p_turbine_exit: p_te,
                p_pump_ox_out: p_ox_out,
                p_pump_fuel_out: p_f_out,
                pr_turbine_ox,
                pr_turbine_fuel,
                power_pump_ox: w_ox,
                power_pump_fuel: w_f,
                power_turbine_ox: p.eta_turbine_ox * m_opb * turbine_work(cpo, to, go, pr_turbine_ox),
                power_turbine_fuel: p.eta_turbine_fuel * m_fpb * turbine_work(cpf, tf, gf, pr_turbine_fuel),
                cstar,
                cf_vac,
                thrust_vac,
                thrust,
                iterations: it,
            });
        }
    }
    Err(L1Error::NotConverged)
}

/// Thrust-chamber performance alone (no turbomachinery): (ṁ, c*, CF_vac,
/// F_vac, F at `p_amb`). In steady state thrust is fixed by Pc, the throat
/// and the nozzle; the network decides whether that Pc can be sustained.
pub fn thrust_chamber(p: &L1Params, p_amb: f64) -> Result<(f64, f64, f64, f64, f64), L1Error> {
    let pc_bar = p.chamber_pressure / 1e5;
    let of = p.mixture_ratio;
    let cstar_ideal = lerp2("MAIN_CSTAR", &t::MAIN_OF, &t::MAIN_PC_BAR, &t::MAIN_CSTAR, of, pc_bar)?;
    let cf_vac_ideal = lerp2("MAIN_CF_VAC", &t::MAIN_OF, &t::MAIN_PC_BAR, &t::MAIN_CF_VAC, of, pc_bar)?;
    let cstar = p.cstar_efficiency * cstar_ideal;
    let cf_vac = p.cf_efficiency * cf_vac_ideal;
    let mdot = p.chamber_pressure * p.throat_area / cstar;
    let thrust_vac = cf_vac * p.chamber_pressure * p.throat_area;
    Ok((mdot, cstar, cf_vac, thrust_vac, thrust_vac - p_amb * p.area_ratio * p.throat_area))
}

/// Chamber pressure at which the thrust chamber gives `target_thrust` at
/// ambient pressure `p_amb` (bisection over the main-chamber table range).
/// This is the spec §13.5 calibration of the one parameter C25 needs; call
/// [`solve`] at the result to check the turbomachinery can sustain it.
pub fn calibrate_chamber_pressure(base: &L1Params, target_thrust: f64, p_amb: f64) -> Result<f64, L1Error> {
    let thrust_at = |pc: f64| -> Result<f64, L1Error> {
        let mut q = base.clone();
        q.chamber_pressure = pc;
        Ok(thrust_chamber(&q, p_amb)?.4 - target_thrust)
    };
    let mut lo = t::MAIN_PC_BAR[0] * 1e5;
    let mut hi = t::MAIN_PC_BAR[t::MAIN_PC_BAR.len() - 1] * 1e5;
    let mut flo = thrust_at(lo)?;
    if flo * thrust_at(hi)? > 0.0 {
        return Err(L1Error::NotConverged);
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        let fm = thrust_at(mid)?;
        if (fm < 0.0) == (flo < 0.0) {
            lo = mid;
            flo = fm;
        } else {
            hi = mid;
        }
        if hi - lo <= 1e-12 * hi {
            break;
        }
    }
    Ok(0.5 * (lo + hi))
}
