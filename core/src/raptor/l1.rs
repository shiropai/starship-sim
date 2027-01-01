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
    /// Below the dew point of water: inlet and outlet of the LOX turbine, inlet and
    /// outlet of the CH4 turbine. The tables hold gas only, so a solution with one of
    /// them is outside the model's range (`dew::WATER_CONDENSES`, ruling 141).
    pub below_dew_point: [bool; 4],
}

#[derive(Debug, PartialEq)]
pub enum L1Error {
    /// The named argument is not finite, or outside what the model means (C113).
    BadInput(&'static str),
    /// A table lookup fell outside the generated grid.
    OutOfTable(&'static str, f64, f64),
    /// The turbine cannot supply the pump power at any pressure ratio.
    PowerInfeasible(&'static str),
    /// Flow split gives a negative flow (preburner mixture ratios inconsistent
    /// with the engine mixture ratio).
    NegativeFlow,
    NotConverged,
}

pub(super) fn need(name: &'static str, ok: bool) -> Result<(), L1Error> {
    if ok { Ok(()) } else { Err(L1Error::BadInput(name)) }
}

/// C113: the numbers [`thrust_chamber`] uses that no table checks. The tables
/// refuse a chamber pressure, mixture ratio or area ratio that is not a number
/// or outside them. The turbomachinery numbers are not used there (C26 leaves
/// them NaN on purpose), so they are not checked here but in [`check_params`].
fn check_chamber(p: &L1Params, p_amb: f64) -> Result<(), L1Error> {
    for (name, x) in [("throat_area", p.throat_area), ("cstar_efficiency", p.cstar_efficiency), ("cf_efficiency", p.cf_efficiency)] {
        need(name, x.is_finite() && x > 0.0)?;
    }
    need("p_amb", p_amb.is_finite() && p_amb >= 0.0)
}

/// C113: every parameter finite and with its meaning (areas, pressures, mixture
/// ratios and efficiencies > 0, pressure-drop fractions and inlets ≥ 0), for
/// the functions that solve the whole network.
pub(super) fn check_params(p: &L1Params, p_amb: f64) -> Result<(), L1Error> {
    let positive = [
        ("throat_area", p.throat_area),
        ("chamber_pressure", p.chamber_pressure),
        ("mixture_ratio", p.mixture_ratio),
        ("cstar_efficiency", p.cstar_efficiency),
        ("cf_efficiency", p.cf_efficiency),
        ("opb_mixture_ratio", p.opb_mixture_ratio),
        ("fpb_mixture_ratio", p.fpb_mixture_ratio),
        ("eta_pump_ox", p.eta_pump_ox),
        ("eta_pump_fuel", p.eta_pump_fuel),
        ("eta_turbine_ox", p.eta_turbine_ox),
        ("eta_turbine_fuel", p.eta_turbine_fuel),
    ];
    let non_negative = [
        ("film_fraction", p.film_fraction),
        ("k_main_injector", p.k_main_injector),
        ("k_preburner_injector", p.k_preburner_injector),
        ("k_cooling_jacket", p.k_cooling_jacket),
        ("pump_inlet_ox", p.pump_inlet_ox),
        ("pump_inlet_fuel", p.pump_inlet_fuel),
        ("p_amb", p_amb),
    ];
    positive.iter().try_for_each(|&(name, x)| need(name, x.is_finite() && x > 0.0))?;
    non_negative.iter().try_for_each(|&(name, x)| need(name, x.is_finite() && x >= 0.0))?;
    need("area_ratio", p.area_ratio.is_finite() && p.area_ratio >= 1.0)?;
    need("film_fraction", p.film_fraction < 1.0)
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

/// Fuel-rich preburner property tables (T, cp, γ) on the FPB_OF × PB_P_BAR grid.
pub type FpbTables = [[[f64; 8]; 12]; 3];

/// Oxygen-rich preburner property tables (T, cp, γ) on axes of their own.
pub struct OpbTables {
    pub of: [f64; 25],
    pub p_bar: [f64; 12],
    pub values: [[[f64; 12]; 25]; 3],
}

std::thread_local! {
    static OPB_OVERRIDE: core::cell::RefCell<Option<Box<OpbTables>>> = const { core::cell::RefCell::new(None) };
    static FPB_OVERRIDE: core::cell::RefCell<Option<Box<FpbTables>>> = const { core::cell::RefCell::new(None) };
}

/// Report-only uncertainty propagation (supervisor rulings 10 K-3, 11 L-1):
/// run `f` with the fuel-rich preburner tables replaced by `tables` (T, cp, γ
/// of a partially reacted gas), on this thread only. The nominal model always
/// uses the equilibrium tables.
pub fn with_fpb_tables<R>(tables: &FpbTables, f: impl FnOnce() -> R) -> R {
    let old = FPB_OVERRIDE.with(|c| c.replace(Some(Box::new(*tables))));
    let r = f();
    FPB_OVERRIDE.with(|c| *c.borrow_mut() = old);
    r
}

/// Report only (ruling 141, section 3): run `f` with the oxygen-rich preburner
/// tables replaced, on this thread only. The steady model keeps its own tables,
/// which hold gas without condensed water.
pub fn with_opb_tables<R>(tables: OpbTables, f: impl FnOnce() -> R) -> R {
    let old = OPB_OVERRIDE.with(|c| c.replace(Some(Box::new(tables))));
    let r = f();
    OPB_OVERRIDE.with(|c| *c.borrow_mut() = old);
    r
}

/// Turbine-inlet gas state of a preburner: (T, cp, γ).
pub(crate) fn preburner_gas(opb: bool, of: f64, p: f64) -> Result<(f64, f64, f64), L1Error> {
    let pb = p / 1e5;
    if opb {
        OPB_OVERRIDE.with(|c| match c.borrow().as_deref() {
            Some(tb) => Ok((
                lerp2("OPB_T", &tb.of, &tb.p_bar, &tb.values[0], of, pb)?,
                lerp2("OPB_CP", &tb.of, &tb.p_bar, &tb.values[1], of, pb)?,
                lerp2("OPB_GAMMA", &tb.of, &tb.p_bar, &tb.values[2], of, pb)?,
            )),
            None => Ok((
                lerp2("OPB_T", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_T, of, pb)?,
                lerp2("OPB_CP", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_CP, of, pb)?,
                lerp2("OPB_GAMMA", &t::OPB_OF, &t::PB_P_BAR, &t::OPB_GAMMA, of, pb)?,
            )),
        })
    } else {
        FPB_OVERRIDE.with(|c| match c.borrow().as_deref() {
            Some(tb) => Ok((
                lerp2("FPB_T", &t::FPB_OF, &t::PB_P_BAR, &tb[0], of, pb)?,
                lerp2("FPB_CP", &t::FPB_OF, &t::PB_P_BAR, &tb[1], of, pb)?,
                lerp2("FPB_GAMMA", &t::FPB_OF, &t::PB_P_BAR, &tb[2], of, pb)?,
            )),
            None => Ok((
                lerp2("FPB_T", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_T, of, pb)?,
                lerp2("FPB_CP", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_CP, of, pb)?,
                lerp2("FPB_GAMMA", &t::FPB_OF, &t::PB_P_BAR, &t::FPB_GAMMA, of, pb)?,
            )),
        })
    }
}

/// Specific isentropic turbine work available per unit flow per unit
/// efficiency: cp T (1 − PR^{−(γ−1)/γ}).
pub(crate) fn turbine_work(cp: f64, temp: f64, gamma: f64, pr: f64) -> f64 {
    cp * temp * (1.0 - crate::math::pow(pr, -(gamma - 1.0) / gamma))
}

/// Inlet and outlet of a turbine below the dew point of water; `gas` is (T, cp, γ).
fn turbine_below_dew(of: f64, (temp, _, gamma): (f64, f64, f64), eta: f64, p_in: f64, p_out: f64) -> [bool; 2] {
    let out = temp * (1.0 - eta * turbine_work(1.0, 1.0, gamma, p_in / p_out));
    [super::dew::below(of, p_in, temp), super::dew::below(of, p_out, out)]
}

/// The four places of `L1Solution::below_dew_point`.
fn below_dew_point(p: &L1Params, ox: (f64, f64, f64), fuel: (f64, f64, f64), p_opb: f64, p_fpb: f64, p_te: f64) -> [bool; 4] {
    let [a, b] = turbine_below_dew(p.opb_mixture_ratio, ox, p.eta_turbine_ox, p_opb, p_te);
    let [c, d] = turbine_below_dew(p.fpb_mixture_ratio, fuel, p.eta_turbine_fuel, p_fpb, p_te);
    [a, b, c, d]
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
    check_params(p, p_amb)?;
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

/// Balance equations at given preburner pressures (rulings 5 and 6):
/// F(p) − p for both preburners, both turbine flow capacities ṁ√T/p, both
/// turbine-inlet temperatures and the loop gain.
#[derive(Clone, Copy, Debug)]
pub struct Balance {
    pub g: [f64; 2],
    pub cap: [f64; 2],
    pub t: [f64; 2],
    pub loop_gain: f64,
}

pub fn balance_equations(p: &L1Params, p_amb: f64, p_opb: f64, p_fpb: f64) -> Result<Balance, L1Error> {
    let fl = flows(p, p_amb)?;
    let (f0, f1) = pressure_map(p, &fl, p_opb, p_fpb)?;
    let to = preburner_gas(true, p.opb_mixture_ratio, p_opb)?.0;
    let tf = preburner_gas(false, p.fpb_mixture_ratio, p_fpb)?.0;
    let b = Balance { g: [f0 - p_opb, f1 - p_fpb], cap: [fl.m_opb * to.sqrt() / p_opb, fl.m_fpb * tf.sqrt() / p_fpb], t: [to, tf], loop_gain: spectral_radius(p, &fl, p_opb, p_fpb)? };
    need("result", b.g.iter().chain(&b.cap).all(|x| x.is_finite()) && b.loop_gain.is_finite())?;
    Ok(b)
}

/// Full solution at preburner pressures that satisfy the pressure balance
/// (found by continuation, possibly on the high-pressure branch with loop
/// gain > 1, which the fixed-point iteration of [`solve`] cannot reach).
pub fn solution_at(p: &L1Params, p_amb: f64, p_opb: f64, p_fpb: f64) -> Result<L1Solution, L1Error> {
    need("preburner pressure", p_opb.is_finite() && p_opb > 0.0 && p_fpb.is_finite() && p_fpb > 0.0)?;
    let fl = flows(p, p_amb)?;
    let p_inj = (1.0 + p.k_preburner_injector) * p_opb.max(p_fpb);
    let p_f_out = p_inj + p.k_cooling_jacket * p.chamber_pressure;
    let w_ox = fl.mdot_ox * (p_inj - p.pump_inlet_ox) / (t::RHO_LOX * p.eta_pump_ox);
    let w_f = fl.mdot_fuel * (p_f_out - p.pump_inlet_fuel) / (t::RHO_LCH4 * p.eta_pump_fuel);
    let (to, cpo, go) = preburner_gas(true, p.opb_mixture_ratio, p_opb)?;
    let (tf, cpf, gf) = preburner_gas(false, p.fpb_mixture_ratio, p_fpb)?;
    let (pr_turbine_ox, pr_turbine_fuel) = (p_opb / fl.p_te, p_fpb / fl.p_te);
    let s = L1Solution {
        mdot_total: fl.mdot,
        mdot_ox: fl.mdot_ox,
        mdot_fuel: fl.mdot_fuel,
        mdot_film: fl.mdot_film,
        opb_ox: fl.opb_ox,
        opb_fuel: fl.opb_fuel,
        fpb_ox: fl.fpb_ox,
        fpb_fuel: fl.fpb_fuel,
        p_opb,
        p_fpb,
        t_opb: to,
        t_fpb: tf,
        t_chamber: fl.t_chamber,
        p_turbine_exit: fl.p_te,
        p_pump_ox_out: p_inj,
        p_pump_fuel_out: p_f_out,
        pr_turbine_ox,
        pr_turbine_fuel,
        power_pump_ox: w_ox,
        power_pump_fuel: w_f,
        power_turbine_ox: p.eta_turbine_ox * fl.m_opb * turbine_work(cpo, to, go, pr_turbine_ox),
        power_turbine_fuel: p.eta_turbine_fuel * fl.m_fpb * turbine_work(cpf, tf, gf, pr_turbine_fuel),
        cstar: fl.cstar,
        cf_vac: fl.cf_vac,
        thrust_vac: fl.thrust_vac,
        thrust: fl.thrust,
        iterations: 0,
        loop_gain: spectral_radius(p, &fl, p_opb, p_fpb)?,
        below_dew_point: below_dew_point(p, (to, cpo, go), (tf, cpf, gf), p_opb, p_fpb, fl.p_te),
    };
    need("result", [s.power_pump_ox, s.power_pump_fuel, s.power_turbine_ox, s.power_turbine_fuel, s.loop_gain].iter().all(|x| x.is_finite()))?;
    Ok(s)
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
        const ABOVE_TOP: L1Error = L1Error::PowerInfeasible("no shaft balance below the preburner table top");
        if n_opb > top || n_fpb > top {
            return Err(ABOVE_TOP);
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
                                    // Same check as before the step (ruling
                                    // 26 E-1): without it the next lookup
                                    // left the table and was reported as
                                    // OutOfTable, although the lowest
                                    // balance point lies above the table top.
                                    if n_opb > top || n_fpb > top {
                                        return Err(ABOVE_TOP);
                                    }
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
                below_dew_point: below_dew_point(p, (to, cpo, go), (tf, cpf, gf), p_opb, p_fpb, p_te),
            });
        }
    }
    Err(L1Error::NotConverged)
}

/// Ideal (CEA, shifting equilibrium) vacuum thrust coefficient at mixture
/// ratio `of`, chamber pressure `pc_bar` [bar] and nozzle area ratio `eps`
/// (C89): monotone cubic in O/F and Pc on each area-ratio slice of the CEA
/// table (as MAIN_CF_VAC), then monotone cubic in ln ε across the slices.
/// Errors outside the table and for non-finite input (bracket refuses NaN).
pub fn cf_vac_ideal(of: f64, pc_bar: f64, eps: f64) -> Result<f64, L1Error> {
    use super::rvac_tables as rt;
    let (j, v) = bracket(&rt::EPS, eps).ok_or(L1Error::OutOfTable("CF_VAC area ratio", eps, pc_bar))?;
    let mut by_eps = [0.0; 11];
    for (k, out) in by_eps.iter_mut().enumerate() {
        let mut z = [[0.0; 17]; 7];
        for (o, row) in z.iter_mut().enumerate() {
            for (q, cell) in row.iter_mut().enumerate() {
                *cell = rt::CF_VAC[o][q][k];
            }
        }
        *out = lerp2("CF_VAC", &rt::OF, &rt::PC_BAR, &z, of, pc_bar)?;
    }
    let mut ln_eps = [0.0; 11];
    for (k, e) in rt::EPS.iter().enumerate() {
        ln_eps[k] = crate::math::ln(*e);
    }
    let u = (crate::math::ln(eps) - ln_eps[j]) / (ln_eps[j + 1] - ln_eps[j]);
    let _ = v;
    Ok(pchip1(&ln_eps, &by_eps, j, u))
}

/// Thrust-chamber performance alone (no turbomachinery): (ṁ, c*, CF_vac,
/// F_vac, F at `p_amb`). In steady state thrust is fixed by Pc, the throat
/// and the nozzle; the network decides whether that Pc can be sustained.
pub fn thrust_chamber(p: &L1Params, p_amb: f64) -> Result<(f64, f64, f64, f64, f64), L1Error> {
    check_chamber(p, p_amb)?;
    let pc_bar = p.chamber_pressure / 1e5;
    let of = p.mixture_ratio;
    let cstar_ideal = lerp2("MAIN_CSTAR", &t::MAIN_OF, &t::MAIN_PC_BAR, &t::MAIN_CSTAR, of, pc_bar)?;
    // C89 (external audit #3): CF_vac at the engine's own area ratio, so the
    // vacuum thrust and the back-pressure term p_amb·ε·A_t use the same ε.
    let cf_vac_ideal = cf_vac_ideal(of, pc_bar, p.area_ratio)?;
    let cstar = p.cstar_efficiency * cstar_ideal;
    let cf_vac = p.cf_efficiency * cf_vac_ideal;
    let mdot = p.chamber_pressure * p.throat_area / cstar;
    let thrust_vac = cf_vac * p.chamber_pressure * p.throat_area;
    Ok((mdot, cstar, cf_vac, thrust_vac, thrust_vac - p_amb * p.area_ratio * p.throat_area))
}

/// Chamber pressure at which the thrust chamber gives `target_thrust` at
/// ambient pressure `p_amb` (bisection over the main-chamber table range).
/// `base.chamber_pressure` is what is sought, so it is neither read nor checked.
/// This is the spec §13.5 calibration of the one parameter C25 needs; call
/// [`solve`] at the result to check the turbomachinery can sustain it.
pub fn calibrate_chamber_pressure(base: &L1Params, target_thrust: f64, p_amb: f64) -> Result<f64, L1Error> {
    need("target_thrust", target_thrust.is_finite() && target_thrust > 0.0)?;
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
    if opb {
        OPB_OVERRIDE.with(|c| if let Some(tb) = c.borrow().as_deref() { (lo, hi) = (tb.of[0], tb.of[24]) });
    }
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
    need("t_opb", t_opb.is_finite() && t_opb > 0.0)?;
    need("t_fpb", t_fpb.is_finite() && t_fpb > 0.0)?;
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

/// Off-design operating point with fixed turbine geometry: the two preburner
/// mixture ratios (valve settings) and the two preburner pressures are the
/// unknowns, chosen so both pressure balances hold (each turbine delivers its
/// pump's power) and both turbines pass their flow at the design flow
/// capacity (fixed-geometry off-design closure of 0D cycle models).
///
/// Supervisor ruling 6 (F-2): the operating point is reached by
/// pseudo-arclength continuation in all four unknowns and the path parameter
/// s (s = 0 design point, s = 1 target; engine O/F and chamber pressure are
/// interpolated). This follows the balance branch through loop gain 1 onto
/// the high-pressure branch when that is where the branch goes; which branch
/// is physically stable is open (ruling 6 F-4) and is reported through
/// `loop_gain`. PowerInfeasible is returned only when the branch turns back
/// (a fold in s) before the target: then no balance point exists there.
/// Returns the balanced solution and the preburner mixture ratios.
pub fn solve_off_design(p: &L1Params, p_amb: f64, d: &TurbineDesign) -> Result<(L1Solution, f64, f64), L1Error> {
    check_params(p, p_amb)?;
    let design = [d.opb_mixture_ratio, d.fpb_mixture_ratio, d.cap_ox, d.cap_fuel, d.design_mixture_ratio, d.design_chamber_pressure];
    need("turbine design", design.iter().all(|x| x.is_finite() && *x > 0.0))?;
    let at = |sp: f64| {
        let mut q = p.clone();
        q.mixture_ratio = d.design_mixture_ratio + sp * (p.mixture_ratio - d.design_mixture_ratio);
        q.chamber_pressure = d.design_chamber_pressure + sp * (p.chamber_pressure - d.design_chamber_pressure);
        q
    };
    let q0 = at(0.0);
    let s0 = solve(&with_of(&q0, d.opb_mixture_ratio, d.fpb_mixture_ratio), p_amb)?;
    let p_ref = s0.p_turbine_exit;
    let eqs = |y: &[f64]| -> Result<Vec<f64>, L1Error> {
        let q = with_of(&at(y[4]), crate::math::exp(y[0]), crate::math::exp(y[1]));
        let b = balance_equations(&q, p_amb, y[2] * p_ref, y[3] * p_ref)?;
        Ok(vec![b.g[0] / p_ref, b.g[1] / p_ref, b.cap[0] / d.cap_ox - 1.0, b.cap[1] / d.cap_fuel - 1.0])
    };
    let y0 = [crate::math::ln(d.opb_mixture_ratio), crate::math::ln(d.fpb_mixture_ratio), s0.p_opb / p_ref, s0.p_fpb / p_ref, 0.0];
    let mut end: Option<Vec<f64>> = None;
    let mut folded = false;
    super::arclength::follow(&eqs, &y0, &[0.0, 0.0, 0.0, 0.0, 1.0], 0.02, |_| 0.05, 2000, |prev, next, t| {
        if t[4] <= 0.0 {
            folded = true;
            return false;
        }
        if next[4] >= 1.0 {
            let w = (1.0 - prev[4]) / (next[4] - prev[4]);
            let y_ref: Vec<f64> = prev.iter().zip(next).map(|(a, b)| a + w * (b - a)).collect();
            end = super::arclength::correct(&eqs, &y_ref, &[0.0, 0.0, 0.0, 0.0, 1.0]);
            return false;
        }
        true
    });
    if folded {
        return Err(L1Error::PowerInfeasible("the balance branch turns back before this operating point"));
    }
    let y = end.ok_or(L1Error::NotConverged)?;
    let (ro, rf) = (crate::math::exp(y[0]), crate::math::exp(y[1]));
    let q = with_of(p, ro, rf);
    Ok((solution_at(&q, p_amb, y[2] * p_ref, y[3] * p_ref)?, ro, rf))
}

#[cfg(test)]
mod audit_tests {
    use super::*;

    /// External audit #3 / C89: an area ratio outside the CF table must be
    /// refused (any ratio inside it now gets its own CF).
    #[test]
    fn thrust_chamber_refuses_other_area_ratios() {
        let p = L1Params {
            throat_area: 0.04, area_ratio: 300.0, chamber_pressure: 3.0e7, mixture_ratio: 3.6, cstar_efficiency: 0.98, cf_efficiency: 0.97,
            film_fraction: 0.01, opb_mixture_ratio: 40.0, fpb_mixture_ratio: 0.4, eta_pump_ox: 0.75, eta_pump_fuel: 0.75, eta_turbine_ox: 0.75,
            eta_turbine_fuel: 0.75, k_main_injector: 0.15, k_preburner_injector: 0.15, k_cooling_jacket: 0.9, pump_inlet_ox: 1.5e5, pump_inlet_fuel: 1.3e5,
        };
        assert!(matches!(thrust_chamber(&p, 0.0), Err(L1Error::OutOfTable(_, _, _))));
        let ok = L1Params { area_ratio: t::EPS_2019, ..p };
        assert!(thrust_chamber(&ok, 0.0).is_ok());
        // Re-audit #16: NaN must be refused too.
        let nan = L1Params { area_ratio: f64::NAN, ..p };
        assert!(matches!(thrust_chamber(&nan, 0.0), Err(L1Error::OutOfTable(_, _, _))));
    }
}
