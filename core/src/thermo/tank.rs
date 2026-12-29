//! Lumped two-node propellant tank: liquid + ullage gas (spec §3.9 B, C19, C80).
//!
//! States: liquid mass m_l and temperature T_l, ullage gas mass m_g and
//! temperature T_g, in a rigid tank of volume V. Heat Q_l reaches the liquid,
//! Q_g the gas; a fraction of the liquid heat drives evaporation at rate
//! ṁ_ev = f_evap·Q_l / Δ. Liquid leaves through the outlet at ṁ_out and
//! pressurant enters the ullage at ṁ_p with specific enthalpy h_p (C80).
//!
//! First law for each open node (incompressible liquid e_l = c_l (T_l − T_r);
//! ideal-gas ullage e_g = c_v (T_g − T_r) + Δ; pressure p = m_g R T_g / V_g,
//! V_g = V − m_l/ρ_l):
//!   d(m_l e_l)/dt = Q_l − ṁ_ev (e_l + Δ) − ṁ_out (e_l + p/ρ_l) − p dV_l/dt
//!   d(m_g e_g)/dt = Q_g + ṁ_ev (e_l + Δ) + ṁ_p h_p − p dV_g/dt
//! with dV_l/dt = −(ṁ_ev + ṁ_out)/ρ_l = −dV_g/dt (rigid tank). The boundary
//! work terms cancel between the nodes, so the whole tank obeys
//!   dU/dt = Q_l + Q_g − ṁ_out (e_l + p/ρ_l) + ṁ_p h_p
//! exactly — the closure C19 checks. All property values are inputs.

use crate::check as ck;
use crate::check::InputError;

#[derive(Clone, Copy, Debug)]
pub struct TankProps {
    /// Liquid heat capacity [J/kg/K], gas cv [J/kg/K], latent internal energy Δ [J/kg].
    pub c_l: f64,
    pub c_v: f64,
    pub latent: f64,
    /// Fraction of liquid heat that goes into evaporation.
    pub f_evap: f64,
    /// Reference temperature [K].
    pub t_ref: f64,
    /// Liquid density [kg/m³], ullage gas constant [J/kg/K], tank volume [m³].
    pub rho_l: f64,
    pub r_gas: f64,
    pub v_tank: f64,
}

/// Mass flows through the tank boundary (C80).
#[derive(Clone, Copy, Debug, Default)]
pub struct Flows {
    /// Liquid outflow to the engine feed [kg/s].
    pub mdot_out: f64,
    /// Pressurant inflow [kg/s] and its specific enthalpy on the same energy scale as e_g [J/kg].
    pub mdot_press: f64,
    pub h_press: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankState {
    pub m_l: f64,
    pub t_l: f64,
    pub m_g: f64,
    pub t_g: f64,
}

impl TankState {
    pub(crate) fn energy(&self, p: &TankProps) -> f64 {
        self.m_l * p.c_l * (self.t_l - p.t_ref) + self.m_g * (p.c_v * (self.t_g - p.t_ref) + p.latent)
    }
    pub(crate) fn mass(&self) -> f64 {
        self.m_l + self.m_g
    }
    /// Ullage volume [m³].
    pub(crate) fn ullage_volume(&self, p: &TankProps) -> f64 {
        p.v_tank - self.m_l / p.rho_l
    }
    /// Ullage pressure [Pa] (ideal gas).
    pub(crate) fn pressure(&self, p: &TankProps) -> f64 {
        self.m_g * p.r_gas * self.t_g / self.ullage_volume(p)
    }
    /// Specific enthalpy of the liquid leaving through the outlet [J/kg].
    pub(crate) fn outflow_enthalpy(&self, p: &TankProps) -> f64 {
        p.c_l * (self.t_l - p.t_ref) + self.pressure(p) / p.rho_l
    }
}

/// Why a tank step was refused (C91: these inputs used to divide by zero).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TankError {
    /// The liquid fills the tank (no ullage volume).
    NoUllage,
    /// A mass or temperature is negative or not finite.
    InvalidState,
    /// A property, flow, heat input or time step was refused (C113, D-11).
    Input(InputError),
}

impl From<InputError> for TankError {
    fn from(e: InputError) -> Self {
        TankError::Input(e)
    }
}

fn check(s: &TankState, p: &TankProps) -> Result<(), TankError> {
    let finite = s.m_l.is_finite() && s.t_l.is_finite() && s.m_g.is_finite() && s.t_g.is_finite();
    if !finite || s.m_l < 0.0 || s.m_g < 0.0 || s.t_l <= 0.0 || s.t_g <= 0.0 {
        return Err(TankError::InvalidState);
    }
    if !(s.ullage_volume(p) > 0.0) {
        return Err(TankError::NoUllage);
    }
    Ok(())
}

fn deriv(s: &TankState, p: &TankProps, q_l: f64, q_g: f64, f: &Flows) -> [f64; 4] {
    let mdot = if s.m_l > 0.0 { p.f_evap * q_l.max(0.0) / p.latent } else { 0.0 };
    let pr = s.pressure(p);
    let e_l = p.c_l * (s.t_l - p.t_ref);
    let e_g = p.c_v * (s.t_g - p.t_ref) + p.latent;
    let dvl = -(mdot + f.mdot_out) / p.rho_l;
    // m_l c_l dT_l/dt = Q_l − ṁ_ev Δ − ṁ_out p/ρ_l − p dV_l/dt
    // An empty node has no temperature to change (C91: was 0/0).
    let dtl = if s.m_l > 0.0 { (q_l - mdot * p.latent - f.mdot_out * pr / p.rho_l - pr * dvl) / (s.m_l * p.c_l) } else { 0.0 };
    // m_g c_v dT_g/dt = Q_g + ṁ_ev (e_l + Δ − e_g) + ṁ_p (h_p − e_g) − p dV_g/dt
    let dtg = if s.m_g > 0.0 { (q_g + mdot * (e_l + p.latent - e_g) + f.mdot_press * (f.h_press - e_g) + pr * dvl) / (s.m_g * p.c_v) } else { 0.0 };
    [-mdot - f.mdot_out, dtl, mdot + f.mdot_press, dtg]
}

/// RK4 step of `dt` with heat inputs to liquid and gas [W], closed tank.
pub(crate) fn step(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64) -> TankState {
    step_open(s, p, dt, q_l, q_g, &Flows::default())
}

/// As [`step_open`], but refuses a state with no ullage or an invalid
/// mass or temperature instead of producing NaN or infinity (C91), and
/// (C113) properties, flows, heat inputs and time steps outside their domain
/// ([`TankError::Input`]).
pub fn try_step_open(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64, f: &Flows) -> Result<TankState, TankError> {
    check_props(p)?;
    check_flows(f)?;
    ck::positive("dt", dt)?;
    ck::finite("q_l", q_l)?;
    ck::finite("q_g", q_g)?;
    check(s, p)?;
    let n = step_open(s, p, dt, q_l, q_g, f);
    check(&n, p)?;
    Ok(n)
}

/// RK4 step of `dt` with heat inputs and boundary flows (C80).
pub(crate) fn step_open(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64, f: &Flows) -> TankState {
    let add = |s: &TankState, k: &[f64; 4], h: f64| TankState { m_l: s.m_l + h * k[0], t_l: s.t_l + h * k[1], m_g: s.m_g + h * k[2], t_g: s.t_g + h * k[3] };
    let k1 = deriv(s, p, q_l, q_g, f);
    let k2 = deriv(&add(s, &k1, 0.5 * dt), p, q_l, q_g, f);
    let k3 = deriv(&add(s, &k2, 0.5 * dt), p, q_l, q_g, f);
    let k4 = deriv(&add(s, &k3, dt), p, q_l, q_g, f);
    let mut k = [0.0; 4];
    for i in 0..4 {
        k[i] = (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
    add(s, &k, dt)
}

// ---------------------------------------------------------------------------
// C113 (Duet D-11): checked entry points with the error type of D-06. The
// unchecked functions keep their signatures and results; the `try_*`
// versions give their bits for legal inputs. `try_step_open` above keeps its
// C91 error type and reports these argument errors as `TankError::Input`.

/// Properties: c_l, c_v, Δ, ρ_l, R, V > 0 (each is a divisor in the model);
/// 0 ≤ f_evap ≤ 1 (a fraction of the liquid heat); T_r finite.
fn check_props(p: &TankProps) -> Result<(), InputError> {
    for (name, x) in [("c_l", p.c_l), ("c_v", p.c_v), ("latent", p.latent), ("rho_l", p.rho_l), ("r_gas", p.r_gas), ("v_tank", p.v_tank)] {
        ck::positive(name, x)?;
    }
    ck::non_negative("f_evap", p.f_evap)?;
    if p.f_evap > 1.0 {
        return Err(InputError::OutOfDomain("f_evap"));
    }
    ck::finite("t_ref", p.t_ref)
}

/// Masses ≥ 0, temperatures > 0 K (absolute).
fn check_state(s: &TankState) -> Result<(), InputError> {
    ck::non_negative("m_l", s.m_l)?;
    ck::positive("t_l", s.t_l)?;
    ck::non_negative("m_g", s.m_g)?;
    ck::positive("t_g", s.t_g)
}

/// The liquid must leave room for the ullage gas (V_g > 0).
fn check_ullage(s: &TankState, p: &TankProps) -> Result<(), InputError> {
    if s.ullage_volume(p) > 0.0 { Ok(()) } else { Err(InputError::OutOfDomain("ullage")) }
}

/// Flows into and out of the tank are ≥ 0 (their direction is fixed by the
/// model); the pressurant enthalpy is finite.
fn check_flows(f: &Flows) -> Result<(), InputError> {
    ck::non_negative("mdot_out", f.mdot_out)?;
    ck::non_negative("mdot_press", f.mdot_press)?;
    ck::finite("h_press", f.h_press)
}

fn checked_value(name: &'static str, x: f64) -> Result<f64, InputError> {
    ck::finite_result(name, [x].iter())?;
    Ok(x)
}

impl TankState {
    /// Checked [`TankState::energy`].
    pub fn try_energy(&self, p: &TankProps) -> Result<f64, InputError> {
        check_state(self)?;
        check_props(p)?;
        checked_value("energy", self.energy(p))
    }
    /// Checked [`TankState::mass`].
    pub fn try_mass(&self) -> Result<f64, InputError> {
        check_state(self)?;
        checked_value("mass", self.mass())
    }
    /// Checked [`TankState::ullage_volume`]: the volume must come out > 0.
    pub fn try_ullage_volume(&self, p: &TankProps) -> Result<f64, InputError> {
        check_state(self)?;
        check_props(p)?;
        check_ullage(self, p)?;
        checked_value("ullage_volume", self.ullage_volume(p))
    }
    /// Checked [`TankState::pressure`]: needs an ullage volume > 0.
    pub fn try_pressure(&self, p: &TankProps) -> Result<f64, InputError> {
        check_state(self)?;
        check_props(p)?;
        check_ullage(self, p)?;
        checked_value("pressure", self.pressure(p))
    }
    /// Checked [`TankState::outflow_enthalpy`]: needs an ullage volume > 0.
    pub fn try_outflow_enthalpy(&self, p: &TankProps) -> Result<f64, InputError> {
        check_state(self)?;
        check_props(p)?;
        check_ullage(self, p)?;
        checked_value("outflow_enthalpy", self.outflow_enthalpy(p))
    }
}

/// Checked [`step`]: a valid state with ullage, valid properties, dt > 0,
/// finite heat inputs. The new state must again be valid (finite, masses ≥ 0,
/// temperatures > 0 K, ullage > 0); a step too long for that is an error.
pub fn try_step(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64) -> Result<TankState, InputError> {
    check_state(s)?;
    check_props(p)?;
    check_ullage(s, p)?;
    ck::positive("dt", dt)?;
    ck::finite("q_l", q_l)?;
    ck::finite("q_g", q_g)?;
    let n = step(s, p, dt, q_l, q_g);
    let n_ok = check_state(&n).and_then(|_| check_ullage(&n, p));
    n_ok.map_err(|_| InputError::NonFiniteResult("step"))?;
    Ok(n)
}
