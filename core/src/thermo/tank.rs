//! Lumped two-node propellant tank: liquid + ullage gas (spec §3.9 B, C19).
//!
//! States: liquid mass m_l and temperature T_l, ullage gas mass m_g and
//! temperature T_g. Heat Q_l reaches the liquid, Q_g the gas; a fraction of the
//! liquid heat drives evaporation at rate ṁ = f_evap·Q_l / Δ. Energy is kept in
//! conservative form so that, for a closed tank,
//!   U = m_l c_l (T_l − T_r) + m_g [c_v (T_g − T_r) + Δ],   dU/dt = Q_l + Q_g
//! holds exactly in the equations; the evaporated mass carries its sensible
//! energy c_l (T_l − T_r) plus the latent energy Δ from liquid to gas.
//! Simplifications (v1): no outflow/pressurant here, no pressure-volume work
//! exchange between ullage and liquid. All property values are inputs.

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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankState {
    pub m_l: f64,
    pub t_l: f64,
    pub m_g: f64,
    pub t_g: f64,
}

impl TankState {
    pub fn energy(&self, p: &TankProps) -> f64 {
        self.m_l * p.c_l * (self.t_l - p.t_ref) + self.m_g * (p.c_v * (self.t_g - p.t_ref) + p.latent)
    }
    pub fn mass(&self) -> f64 {
        self.m_l + self.m_g
    }
}

fn deriv(s: &TankState, p: &TankProps, q_l: f64, q_g: f64) -> [f64; 4] {
    let mdot = if s.m_l > 0.0 { p.f_evap * q_l.max(0.0) / p.latent } else { 0.0 };
    let e_l = p.c_l * (s.t_l - p.t_ref);
    // d(m_l e_l)/dt = Q_l − ṁ (e_l + Δ)   ⇒   m_l c_l dT_l/dt = Q_l − ṁ Δ
    let dtl = (q_l - mdot * p.latent) / (s.m_l * p.c_l);
    // d(m_g (c_v(T_g−T_r)+Δ))/dt = Q_g + ṁ (e_l + Δ)  ⇒  m_g c_v dT_g/dt = Q_g + ṁ (e_l − c_v (T_g − T_r))
    let dtg = (q_g + mdot * (e_l - p.c_v * (s.t_g - p.t_ref))) / (s.m_g * p.c_v);
    [-mdot, dtl, mdot, dtg]
}

/// RK4 step of `dt` with heat inputs to liquid and gas [W].
pub fn step(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64) -> TankState {
    let add = |s: &TankState, k: &[f64; 4], h: f64| TankState { m_l: s.m_l + h * k[0], t_l: s.t_l + h * k[1], m_g: s.m_g + h * k[2], t_g: s.t_g + h * k[3] };
    let k1 = deriv(s, p, q_l, q_g);
    let k2 = deriv(&add(s, &k1, 0.5 * dt), p, q_l, q_g);
    let k3 = deriv(&add(s, &k2, 0.5 * dt), p, q_l, q_g);
    let k4 = deriv(&add(s, &k3, dt), p, q_l, q_g);
    let mut k = [0.0; 4];
    for i in 0..4 {
        k[i] = (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
    add(s, &k, dt)
}
