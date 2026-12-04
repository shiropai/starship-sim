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
    /// Spectral radius of ∂F/∂p of the preburner-pressure map at the balance
    /// point (supervisor ruling 4): < 1 for a stable balance; it tends to 1
    /// where the balance point and the unstable one merge, i.e. at the edge
    /// of the power-feasible region.
    pub loop_gain: f64,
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

/// Flows fixed by the chamber, the throat and the preburner mixture ratios
/// (everything in the network that does not depend on the preburner pressures).
struct Flows {
    mdot: f64,
    cstar: f64,
    cf_vac: f64,
    thrust_vac: f64,
    thrust: f64,
    t_chamber: f64,
    mdot_ox: f64,
    mdot_fuel: f64,
    mdot_film: f64,
    opb_ox: f64,
    opb_fuel: f64,
    fpb_ox: f64,
    fpb_fuel: f64,
    m_opb: f64,
    m_fpb: f64,
    p_te: f64,
}

fn flows(p: &L1Params, p_amb: f64) -> Result<Flows, L1Error> {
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
    Ok(Flows { mdot, cstar, cf_vac, thrust_vac, thrust, t_chamber, mdot_ox, mdot_fuel, mdot_film, opb_ox, opb_fuel, fpb_ox, fpb_fuel, m_opb: opb_ox + opb_fuel, m_fpb: fpb_ox + fpb_fuel, p_te: p.chamber_pressure * (1.0 + p.k_main_injector) })
}

/// One pass of the preburner-pressure map p → F(p): pump powers at the
/// injector pressure set by the current preburner pressures, and the turbine
/// pressure ratios that deliver exactly those powers.
fn pressure_map(p: &L1Params, fl: &Flows, p_opb: f64, p_fpb: f64) -> Result<(f64, f64), L1Error> {
    let p_inj = (1.0 + p.k_preburner_injector) * p_opb.max(p_fpb);
    let p_f_out = p_inj + p.k_cooling_jacket * p.chamber_pressure;
    let w_ox = fl.mdot_ox * (p_inj - p.pump_inlet_ox) / (t::RHO_LOX * p.eta_pump_ox);
    let w_f = fl.mdot_fuel * (p_f_out - p.pump_inlet_fuel) / (t::RHO_LCH4 * p.eta_pump_fuel);
    let (to, cpo, go) = preburner_gas(true, p.opb_mixture_ratio, p_opb)?;
    let (tf, cpf, gf) = preburner_gas(false, p.fpb_mixture_ratio, p_fpb)?;
    let pr_o = turbine_pr(w_ox, fl.m_opb, p.eta_turbine_ox, cpo, to, go, "LOX turbine")?;
    let pr_f = turbine_pr(w_f, fl.m_fpb, p.eta_turbine_fuel, cpf, tf, gf, "CH4 turbine")?;
    Ok((pr_o * fl.p_te, pr_f * fl.p_te))
}

/// Spectral radius of ∂F/∂p (relative finite differences): the loop gain.
fn spectral_radius(p: &L1Params, fl: &Flows, p_opb: f64, p_fpb: f64) -> Result<f64, L1Error> {
    let (h0, h1) = (1e-7 * p_opb, 1e-7 * p_fpb);
    let (f00, f01) = pressure_map(p, fl, p_opb, p_fpb)?;
    let (fa0, fa1) = pressure_map(p, fl, p_opb + h0, p_fpb)?;
    let (fb0, fb1) = pressure_map(p, fl, p_opb, p_fpb + h1)?;
    let jm = [[(fa0 - f00) / h0, (fb0 - f00) / h1], [(fa1 - f01) / h0, (fb1 - f01) / h1]];
    let (tr, dt) = (jm[0][0] + jm[1][1], jm[0][0] * jm[1][1] - jm[0][1] * jm[1][0]);
    let disc = tr * tr - 4.0 * dt;
    Ok(if disc >= 0.0 { (0.5 * (tr.abs() + disc.sqrt())).max((0.5 * (tr.abs() - disc.sqrt())).abs()) } else { dt.abs().sqrt() })
}

/// Supervisor ruling 5 (E-3): a rising pressure iteration whose increments
/// grow is judged PowerInfeasible only if the loop gain at that iterate is at
/// least 1 − ε. ε = 1e−3: the balanced C45 cases reach at most 0.9966 (O/F
/// 3.4, the balanced case nearest the critical O/F) and the off-design
/// continuation of the power-limited points stops at 0.9997, so 1 − ε = 0.999
/// lies between the two (C45 checks both sides on every run). Anything else
/// that fails to converge, including the pass limit, stays NotConverged.
pub const LOOP_GAIN_EPS: f64 = 1e-3;

/// Balance equations at given preburner pressures, for continuation in all
/// unknowns (ruling 5 E-1): (F(p) − p for both preburners, both turbine flow
/// capacities ṁ√T/p, loop gain).
pub fn balance_equations(p: &L1Params, p_amb: f64, p_opb: f64, p_fpb: f64) -> Result<([f64; 2], [f64; 2], f64), L1Error> {
    let fl = flows(p, p_amb)?;
    let (f0, f1) = pressure_map(p, &fl, p_opb, p_fpb)?;
    let to = preburner_gas(true, p.opb_mixture_ratio, p_opb)?.0;
    let tf = preburner_gas(false, p.fpb_mixture_ratio, p_fpb)?.0;
    Ok(([f0 - p_opb, f1 - p_fpb], [fl.m_opb * to.sqrt() / p_opb, fl.m_fpb * tf.sqrt() / p_fpb], spectral_radius(p, &fl, p_opb, p_fpb)?))
}

/// Solve the steady network at ambient pressure `p_amb`.
pub fn solve(p: &L1Params, p_amb: f64) -> Result<L1Solution, L1Error> {
    solve_with_pass_limit(p, p_amb, 5000)
}

/// [`solve`] with a given limit on fixed-point passes (the E-3 counter-example
/// test cuts a stable case short and expects NotConverged).
pub fn solve_with_pass_limit(p: &L1Params, p_amb: f64, max_passes: usize) -> Result<L1Solution, L1Error> {
    let fl = flows(p, p_amb)?;
    let Flows { mdot, cstar, cf_vac, thrust_vac, thrust, t_chamber, mdot_ox, mdot_fuel, mdot_film, opb_ox, opb_fuel, fpb_ox, fpb_fuel, m_opb, m_fpb, p_te } = fl;
    let (ro, rf) = (p.opb_mixture_ratio, p.fpb_mixture_ratio);
    let rho_ox = t::RHO_LOX;
    let rho_f = t::RHO_LCH4;

    // Fixed-point iteration on the two preburner pressures. Each pass: pump
    // discharge pressures from the current preburner pressures → pump powers →
    // turbine pressure ratios that deliver exactly that power → new preburner
    // pressures. Starting at the turbine exit pressure, the iterates rise
    // monotonically to the lowest (stable) balance point. If the loop gain
    // reaches 1 there is no balance point: the iterates run off the
    // preburner table and the solve fails with OutOfTable / PowerInfeasible.
    let map = |a: f64, b: f64| pressure_map(p, &fl, a, b);
    // The iterates rise monotonically to the lowest balance point. Rising
    // past the top of the preburner tables (2,500 bar, far above any
    // operating preburner) means the loop gain has reached 1 for these
    // preburner mixture ratios: no balance point exists (review 9 R9-1).
    let top = t::PB_P_BAR[t::PB_P_BAR.len() - 1] * 1e5;
    let (mut p_opb, mut p_fpb) = (p_te, p_te);
    let (mut last_inc, mut growing) = ((f64::INFINITY, f64::INFINITY), 0u32);
    for it in 1..=max_passes {
        let (mut n_opb, mut n_fpb) = map(p_opb, p_fpb)?;
        if n_opb > top || n_fpb > top {
            return Err(L1Error::PowerInfeasible("no shaft balance below the preburner table top"));
        }
        // Supervisor ruling 4: near the power limit the loop gain approaches 1
        // and the plain iteration slows down without bound. Every 20 passes a
        // Newton step on G(p) = F(p) − p is tried; it is kept only if G stays
        // non-negative in both components (the point is still at or below the
        // lowest balance point, so the monotone iteration from there converges
        // to the same root), otherwise halved. The convergence test below is
        // unchanged, so the result is the same fixed point.
        if it % 20 == 0 {
            let g = |a: f64, b: f64| -> Result<[f64; 2], L1Error> {
                let (x, y) = map(a, b)?;
                Ok([x - a, y - b])
            };
            let g0 = [n_opb - p_opb, n_fpb - p_fpb];
            let (ho, hf) = (1e-7 * p_opb, 1e-7 * p_fpb);
            if let (Ok(ga), Ok(gb)) = (g(p_opb + ho, p_fpb), g(p_opb, p_fpb + hf)) {
                let j = [[(ga[0] - g0[0]) / ho, (gb[0] - g0[0]) / hf], [(ga[1] - g0[1]) / ho, (gb[1] - g0[1]) / hf]];
                let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
                if det != 0.0 && det.is_finite() {
                    let mut d_o = -(j[1][1] * g0[0] - j[0][1] * g0[1]) / det;
                    let mut d_f = -(-j[1][0] * g0[0] + j[0][0] * g0[1]) / det;
                    for _ in 0..40 {
                        let (qo, qf) = (p_opb + d_o, p_fpb + d_f);
                        if qo > p_te && qf > p_te && qo <= top && qf <= top {
                            if let Ok(gq) = g(qo, qf) {
                                if gq[0] >= 0.0 && gq[1] >= 0.0 && qo >= p_opb && qf >= p_fpb {
                                    p_opb = qo;
                                    p_fpb = qf;
                                    let (a, b) = map(p_opb, p_fpb)?;
                                    n_opb = a;
                                    n_fpb = b;
                                    break;
                                }
                            }
                        }
                        d_o *= 0.5;
                        d_f *= 0.5;
                    }
                }
            }
        }
        let p_inj = (1.0 + p.k_preburner_injector) * p_opb.max(p_fpb);
        let p_ox_out = p_inj;
        let p_f_out = p_inj + p.k_cooling_jacket * p.chamber_pressure;
        let w_ox = mdot_ox * (p_ox_out - p.pump_inlet_ox) / (rho_ox * p.eta_pump_ox);
        let w_f = mdot_fuel * (p_f_out - p.pump_inlet_fuel) / (rho_f * p.eta_pump_fuel);
        let done = (n_opb - p_opb).abs() <= 1e-13 * n_opb && (n_fpb - p_fpb).abs() <= 1e-13 * n_fpb;
        // Supervisor ruling 4: the increments G(p) = F(p) − p of a monotone
        // rising sequence shrink while it approaches a balance point (loop
        // gain < 1). Increments that grow in both components on three
        // consecutive passes mean the loop gain has reached 1 with G > 0: the
        // turbines cannot supply the pumps at any higher pressure either, so
        // there is no balance point (the same conclusion as running off the
        // table top, reached before the table top).
        let inc = (n_opb - p_opb, n_fpb - p_fpb);
        if inc.0 > 0.0 && inc.1 > 0.0 && inc.0 > last_inc.0 && inc.1 > last_inc.1 {
            growing += 1;
            if growing >= 3 {
                return Err(if spectral_radius(p, &fl, n_opb, n_fpb)? >= 1.0 - LOOP_GAIN_EPS {
                    L1Error::PowerInfeasible("loop gain reached 1: no shaft balance")
                } else {
                    L1Error::NotConverged
                });
            }
        } else {
            growing = 0;
        }
        last_inc = inc;
        p_opb = n_opb;
        p_fpb = n_fpb;
        if done {
            let loop_gain = spectral_radius(p, &fl, p_opb, p_fpb)?;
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
                loop_gain,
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

/// Fixed-geometry turbine design (MA-002, supervisor ruling 2026-12-04).
///
/// At the design point (100 % throttle, nominal O/F, `p_amb`) the preburner
/// mixture ratios are chosen so the turbine-inlet temperatures equal the
/// given design temperatures (analog values with sources in vehicle.yaml);
/// the turbine flow capacities Φ = ṁ √T / p_inlet (choked first-stage nozzle,
/// fixed geometry) follow from that balanced state.
#[derive(Clone, Copy, Debug)]
pub struct TurbineDesign {
    pub opb_mixture_ratio: f64,
    pub fpb_mixture_ratio: f64,
    /// Flow capacities ṁ√T/p [kg·K^½/(s·Pa)] of the LOX- and CH4-pump turbines.
    pub cap_ox: f64,
    pub cap_fuel: f64,
    /// Design operating point (engine O/F, chamber pressure) — the start of
    /// the continuation path to any off-design point.
    pub design_mixture_ratio: f64,
    pub design_chamber_pressure: f64,
}

/// Preburner mixture ratio giving turbine-inlet temperature `t` at `p`
/// (bisection on the monotone table: OPB T falls, FPB T rises with O/F).
fn preburner_of_for_temperature(opb: bool, t: f64, p: f64) -> Result<f64, L1Error> {
    let (axis, name): (&[f64], &'static str) = if opb { (&t::OPB_OF, "OPB_T") } else { (&t::FPB_OF, "FPB_T") };
    let (mut lo, mut hi) = (axis[0], axis[axis.len() - 1]);
    let f = |of: f64| -> Result<f64, L1Error> { Ok(preburner_gas(opb, of, p)?.0 - t) };
    let (flo, fhi) = (f(lo)?, f(hi)?);
    if flo * fhi > 0.0 {
        return Err(L1Error::OutOfTable(name, t, p / 1e5));
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        let fm = f(mid)?;
        if (fm < 0.0) == (flo < 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo <= 1e-12 * hi {
            break;
        }
    }
    Ok(0.5 * (lo + hi))
}

fn with_of(p: &L1Params, ro: f64, rf: f64) -> L1Params {
    let mut q = p.clone();
    q.opb_mixture_ratio = ro;
    q.fpb_mixture_ratio = rf;
    q
}

fn capacities(s: &L1Solution) -> (f64, f64) {
    let m_opb = s.opb_ox + s.opb_fuel;
    let m_fpb = s.fpb_ox + s.fpb_fuel;
    (m_opb * s.t_opb.sqrt() / s.p_opb, m_fpb * s.t_fpb.sqrt() / s.p_fpb)
}

/// Design point: preburner O/F that put the turbine inlets at `t_opb`,
/// `t_fpb`, and the resulting turbine flow capacities.
pub fn design_turbines(p: &L1Params, p_amb: f64, t_opb: f64, t_fpb: f64) -> Result<TurbineDesign, L1Error> {
    let (mut ro, mut rf) = (p.opb_mixture_ratio, p.fpb_mixture_ratio);
    for _ in 0..200 {
        let s = solve(&with_of(p, ro, rf), p_amb)?;
        let nro = preburner_of_for_temperature(true, t_opb, s.p_opb)?;
        let nrf = preburner_of_for_temperature(false, t_fpb, s.p_fpb)?;
        let done = (nro - ro).abs() <= 1e-12 * nro && (nrf - rf).abs() <= 1e-12 * nrf;
        ro = nro;
        rf = nrf;
        if done {
            let s = solve(&with_of(p, ro, rf), p_amb)?;
            let (cap_ox, cap_fuel) = capacities(&s);
            return Ok(TurbineDesign { opb_mixture_ratio: ro, fpb_mixture_ratio: rf, cap_ox, cap_fuel, design_mixture_ratio: p.mixture_ratio, design_chamber_pressure: p.chamber_pressure });
        }
    }
    Err(L1Error::NotConverged)
}

/// Newton iteration on (ln r_o, ln r_f) at one operating point, from `start`.
fn newton_capacity(p: &L1Params, p_amb: f64, d: &TurbineDesign, start: (f64, f64)) -> Result<(L1Solution, f64, f64), L1Error> {
    let resid = |lo: f64, lf: f64| -> Result<([f64; 2], L1Solution), L1Error> {
        let s = solve(&with_of(p, crate::math::exp(lo), crate::math::exp(lf)), p_amb)?;
        let (co, cf) = capacities(&s);
        Ok(([co / d.cap_ox - 1.0, cf / d.cap_fuel - 1.0], s))
    };
    let (mut lo, mut lf) = (crate::math::ln(start.0), crate::math::ln(start.1));
    for _ in 0..100 {
        let (r, s) = resid(lo, lf)?;
        if r[0].abs() < 1e-11 && r[1].abs() < 1e-11 {
            return Ok((s, crate::math::exp(lo), crate::math::exp(lf)));
        }
        let h = 1e-6;
        let (ro_, _) = resid(lo + h, lf)?;
        let (rf_, _) = resid(lo, lf + h)?;
        let j = [[(ro_[0] - r[0]) / h, (rf_[0] - r[0]) / h], [(ro_[1] - r[1]) / h, (rf_[1] - r[1]) / h]];
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if det == 0.0 || !det.is_finite() {
            return Err(L1Error::NotConverged);
        }
        let mut dlo = -(j[1][1] * r[0] - j[0][1] * r[1]) / det;
        let mut dlf = -(-j[1][0] * r[0] + j[0][0] * r[1]) / det;
        let m = dlo.abs().max(dlf.abs());
        if m > 0.05 {
            dlo *= 0.05 / m;
            dlf *= 0.05 / m;
        }
        // Backtracking: halve the step while the trial point has no balance
        // or does not reduce the residual (review 9 R9-1: iterates must stay
        // where the network is solvable).
        let norm = |x: [f64; 2]| x[0].abs().max(x[1].abs());
        let mut accepted = false;
        let mut last_trial = L1Error::NotConverged;
        for _ in 0..30 {
            match resid(lo + dlo, lf + dlf) {
                Ok((rt, _)) => {
                    if norm(rt) < norm(r) {
                        accepted = true;
                        break;
                    }
                    last_trial = L1Error::NotConverged;
                }
                Err(e) => last_trial = e,
            }
            dlo *= 0.5;
            dlf *= 0.5;
        }
        if !accepted {
            // Ruling 4: if even the smallest step towards balance has no
            // shaft balance (inner solve PowerInfeasible), the balance point
            // lies beyond the power-feasible region: report that, not a
            // failed iteration.
            return Err(last_trial);
        }
        lo += dlo;
        lf += dlf;
    }
    Err(L1Error::NotConverged)
}

/// Off-design operating point with fixed turbine geometry: the two preburner
/// mixture ratios (valve settings) are the unknowns, chosen so both shafts
/// balance and both turbines pass their flow at the design flow capacity
/// (fixed-geometry off-design closure of 0D cycle models). The operating point
/// is reached by continuation from the design point in small steps of engine
/// O/F and chamber pressure, each solved by Newton iteration on
/// (ln r_o, ln r_f) started from the previous step. Returns the balanced
/// solution and the preburner mixture ratios.
pub fn solve_off_design(p: &L1Params, p_amb: f64, d: &TurbineDesign) -> Result<(L1Solution, f64, f64), L1Error> {
    // Adaptive continuation in the path parameter f ∈ [0, 1] (0 = design
    // point, 1 = target): halve the step when a Newton solve fails, grow it
    // after a success; give up when the step falls below 1e−4.
    let at = |f: f64| {
        let mut q = p.clone();
        q.mixture_ratio = d.design_mixture_ratio + f * (p.mixture_ratio - d.design_mixture_ratio);
        q.chamber_pressure = d.design_chamber_pressure + f * (p.chamber_pressure - d.design_chamber_pressure);
        q
    };
    let (mut f, mut h) = (0.0f64, 0.025f64);
    let mut cur = (d.opb_mixture_ratio, d.fpb_mixture_ratio);
    let mut last: Option<L1Solution> = None;
    let mut last_err = L1Error::NotConverged;
    while f < 1.0 {
        let fn_ = (f + h).min(1.0);
        match newton_capacity(&at(fn_), p_amb, d, cur) {
            Ok((s, ro, rf)) => {
                f = fn_;
                cur = (ro, rf);
                last = Some(s);
                h = (h * 1.5).min(0.1);
            }
            Err(e) => {
                last_err = e;
                h *= 0.5;
                if h < 1e-4 {
                    return Err(last_err);
                }
            }
        }
    }
    let s = last.ok_or(last_err)?;
    Ok((s, cur.0, cur.1))
}

/// Where the continuation path of [`solve_off_design`] ends (supervisor
/// ruling 4: evidence for power-limited points). `reached` is the path
/// parameter of the last balanced point (1 = target reached), `residual` the
/// largest flow-capacity mismatch still left there when the target was not
/// reached, and `loop_gain` the preburner-pressure loop gain of that point.
/// A loop gain near 1 where the path stops means the balance branch has run
/// into the edge of the power-feasible region (beyond it the turbines
/// cannot drive the pumps at any pressure), not that an iteration failed.
#[derive(Clone, Copy, Debug)]
pub struct PathEnd {
    pub reached: f64,
    pub opb_mixture_ratio: f64,
    pub fpb_mixture_ratio: f64,
    pub loop_gain: f64,
    pub p_opb: f64,
    pub p_fpb: f64,
}

/// Follow the same continuation as [`solve_off_design`] and report where it ends.
pub fn off_design_path_end(p: &L1Params, p_amb: f64, d: &TurbineDesign) -> Result<PathEnd, L1Error> {
    let at = |f: f64| {
        let mut q = p.clone();
        q.mixture_ratio = d.design_mixture_ratio + f * (p.mixture_ratio - d.design_mixture_ratio);
        q.chamber_pressure = d.design_chamber_pressure + f * (p.chamber_pressure - d.design_chamber_pressure);
        q
    };
    let (mut f, mut h) = (0.0f64, 0.025f64);
    let mut cur = (d.opb_mixture_ratio, d.fpb_mixture_ratio);
    while f < 1.0 && h >= 1e-4 {
        let fn_ = (f + h).min(1.0);
        match newton_capacity(&at(fn_), p_amb, d, cur) {
            Ok((_, ro, rf)) => {
                f = fn_;
                cur = (ro, rf);
                h = (h * 1.5).min(0.1);
            }
            Err(_) => h *= 0.5,
        }
    }
    let s = solve(&with_of(&at(f), cur.0, cur.1), p_amb)?;
    Ok(PathEnd { reached: f, opb_mixture_ratio: cur.0, fpb_mixture_ratio: cur.1, loop_gain: s.loop_gain, p_opb: s.p_opb, p_fpb: s.p_fpb })
}
