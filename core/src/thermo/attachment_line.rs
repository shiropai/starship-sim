//! Turbulent heating and transition on the windward line of a swept cylinder
//! (C76 part 7, used by C50; supervisor rulings 41 and 42; method in
//! docs/findings/C50_turbulent_windward_line.md).
//!
//! Heating: Beckwith & Gallagher, NASA TR R-104 (1961), eq. (2) p. 7 and
//! eq. (A16), with the skin-friction constants n = 4 and a = 0.0228 (p. 7).
//! With enthalpies in place of temperatures and k = μ c_p/Pr the length scale
//! cancels【推導】:
//!   q = Pr^(−2/3) a^0.8 (49/376)^0.2 (ρ_r μ_r)^0.8 μ₀^(−0.6)
//!       · (V sin Λ)^0.6 (du/dx)^0.2 (h_aw − h_w).
//! μ₀ is taken at the free-stream total enthalpy, h_aw with the turbulent
//! recovery factor Pr^(1/3) (p. 8). The reference state r is the wall in
//! TR R-104 and the boundary-layer edge in NASA TN D-3094 (p. 10); ruling 42
//! keeps both.
//!
//! Transition: R̄* = W/√(ν* du/dx) (NTRS 20000081770), W = V sin Λ. Ruling 42:
//! ν* at the reference enthalpy h* = h_e + 0.1(h_w − h_e) + 0.6(h_r − h_e)
//! 【推導】, the enthalpy form of the usual T*. Onset values: NASA
//! TM-1998-112224 section 1.3.2, pp. 11–12.

use crate::check::{finite_all, finite_result, non_negative, positive, InputError};
use crate::math::{cos, log10, pow, sin};
use crate::thermo::stagnation::{try_radiative_equilibrium_flux, try_tauber_swept_cylinder};

/// Prandtl number of all TR R-104 calculations (symbol list, p. 2).
pub const PRANDTL: f64 = 0.7;
/// Skin-friction constant a of TR R-104 eq. (3), p. 7 (n = 4 is in the exponents).
pub const FRICTION_A: f64 = 0.0228;
/// Profile constant of TR R-104 eq. (2).
pub const PROFILE: f64 = 49.0 / 376.0;
/// R̄* where transition begins with a gross disturbance (TM-1998-112224).
pub const ONSET_DISTURBED: f64 = 250.0;
/// R̄* where it begins without trip wires, lower end of 650–700 (same source).
pub const ONSET_SMOOTH: f64 = 650.0;

const MIN_NODES: usize = 2;

/// Air as a function of enthalpy [J/kg, zero at 0 K] or temperature [K] and
/// pressure [Pa]. States outside the data are errors, never extrapolated.
pub trait AirProperties {
    fn temperature(&self, h: f64, p: f64) -> Result<f64, InputError>;
    fn enthalpy(&self, t: f64, p: f64) -> Result<f64, InputError>;
    /// Density [kg/m³].
    fn density(&self, t: f64, p: f64) -> Result<f64, InputError>;
    /// Dynamic viscosity [Pa·s].
    fn viscosity(&self, t: f64, p: f64) -> Result<f64, InputError>;
}

/// One row of data/reference/c76/equilibrium_air.csv.
#[derive(Clone, Copy, Debug)]
pub struct AirRow {
    pub temperature: f64,
    pub log10_pressure: f64,
    pub enthalpy: f64,
    pub log10_density_over_pressure: f64,
    pub log10_viscosity: f64,
}

/// Equilibrium air, bilinear in temperature and log10 of pressure.
pub struct EquilibriumAir {
    temperatures: Vec<f64>,
    log_pressures: Vec<f64>,
    /// [enthalpy, log10(ρ/p), log10 μ], temperature by temperature.
    values: Vec<[f64; 3]>,
}

impl EquilibriumAir {
    /// Rows sorted by temperature, then pressure, on a full grid. The enthalpy
    /// must rise with temperature at every pressure.
    pub fn try_new(rows: &[AirRow]) -> Result<Self, InputError> {
        let first = rows.first().ok_or(InputError::OutOfDomain("air table"))?;
        let log_pressures: Vec<f64> = rows.iter().take_while(|r| r.temperature == first.temperature).map(|r| r.log10_pressure).collect();
        let n = log_pressures.len();
        let temperatures: Vec<f64> = rows.iter().step_by(n).map(|r| r.temperature).collect();
        let rising = |x: &[f64]| x.len() >= MIN_NODES && x.windows(2).all(|w| w[0] < w[1]);
        let on_grid = rows.len() == n * temperatures.len()
            && rows.iter().enumerate().all(|(k, r)| r.temperature == temperatures[k / n] && r.log10_pressure == log_pressures[k % n]);
        let monotonic = rows.iter().zip(rows.iter().skip(n)).all(|(a, b)| a.enthalpy < b.enthalpy);
        let values: Vec<[f64; 3]> = rows.iter().map(|r| [r.enthalpy, r.log10_density_over_pressure, r.log10_viscosity]).collect();
        if !(rising(&temperatures) && rising(&log_pressures) && on_grid && monotonic && values.iter().flatten().all(|x| x.is_finite())) {
            return Err(InputError::OutOfDomain("air table"));
        }
        Ok(Self { temperatures, log_pressures, values })
    }

    fn at_row(&self, row: usize, column: (usize, f64), value: usize) -> f64 {
        let k = row * self.log_pressures.len() + column.0;
        self.values[k][value] + column.1 * (self.values[k + 1][value] - self.values[k][value])
    }

    fn at(&self, t: f64, p: f64, value: usize) -> Result<f64, InputError> {
        let (row, f) = cell(&self.temperatures, t, "air temperature")?;
        let column = self.column(p)?;
        let (a, b) = (self.at_row(row, column, value), self.at_row(row + 1, column, value));
        Ok(a + f * (b - a))
    }

    fn column(&self, p: f64) -> Result<(usize, f64), InputError> {
        positive("air pressure", p)?;
        cell(&self.log_pressures, log10(p), "air pressure")
    }
}

/// The interval of `nodes` that holds `x` and the position inside it.
fn cell(nodes: &[f64], x: f64, name: &'static str) -> Result<(usize, f64), InputError> {
    // Written so that NaN is outside too.
    if !(x >= nodes[0] && x <= nodes[nodes.len() - 1]) {
        return Err(InputError::OutOfDomain(name));
    }
    let k = nodes.partition_point(|n| *n <= x).clamp(1, nodes.len() - 1) - 1;
    Ok((k, (x - nodes[k]) / (nodes[k + 1] - nodes[k])))
}

impl AirProperties for EquilibriumAir {
    fn temperature(&self, h: f64, p: f64) -> Result<f64, InputError> {
        let column = self.column(p)?;
        let along: Vec<f64> = (0..self.temperatures.len()).map(|row| self.at_row(row, column, 0)).collect();
        let (row, f) = cell(&along, h, "air enthalpy")?;
        Ok(self.temperatures[row] + f * (self.temperatures[row + 1] - self.temperatures[row]))
    }
    fn enthalpy(&self, t: f64, p: f64) -> Result<f64, InputError> {
        self.at(t, p, 0)
    }
    fn density(&self, t: f64, p: f64) -> Result<f64, InputError> {
        Ok(p * pow(10.0, self.at(t, p, 1)?))
    }
    fn viscosity(&self, t: f64, p: f64) -> Result<f64, InputError> {
        Ok(pow(10.0, self.at(t, p, 2)?))
    }
}

/// Free stream and cylinder. `sweep` is the angle between the flow and the
/// normal of the cylinder axis [rad]; `p_s` the pressure on the windward line.
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub speed: f64,
    pub sweep: f64,
    pub h_inf: f64,
    pub p_inf: f64,
    pub p_s: f64,
    pub radius: f64,
}

/// The flow at the edge of the boundary layer on the windward line.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub pressure: f64,
    /// Speed along the cylinder, V sin Λ [m/s].
    pub spanwise: f64,
    /// Static enthalpy, h∞ + ½(V cos Λ)² [J/kg].
    pub enthalpy: f64,
    pub total_enthalpy: f64,
    /// Viscosity at the total enthalpy, μ₀ of eq. (2) [Pa·s].
    pub total_viscosity: f64,
    /// Turbulent recovery enthalpy [J/kg].
    pub recovery_enthalpy: f64,
    pub temperature: f64,
    /// Chordwise velocity gradient (1/r)√(2(p_s − p∞)/ρ_s) [1/s] (TP-2914 eq. (39a)).
    pub gradient: f64,
}

pub fn try_edge(air: &dyn AirProperties, s: &Stream) -> Result<Edge, InputError> {
    positive("speed", s.speed)?;
    non_negative("h_inf", s.h_inf)?;
    non_negative("p_inf", s.p_inf)?;
    positive("radius", s.radius)?;
    positive("p_s - p_inf", s.p_s - s.p_inf)?;
    if !(s.sweep >= 0.0 && s.sweep < core::f64::consts::FRAC_PI_2) {
        return Err(InputError::OutOfDomain("sweep"));
    }
    let normal = s.speed * cos(s.sweep);
    let enthalpy = s.h_inf + 0.5 * normal * normal;
    let total_enthalpy = s.h_inf + 0.5 * s.speed * s.speed;
    let temperature = air.temperature(enthalpy, s.p_s)?;
    let gradient = (2.0 * (s.p_s - s.p_inf) / air.density(temperature, s.p_s)?).sqrt() / s.radius;
    finite_result("gradient", &[gradient])?;
    Ok(Edge {
        pressure: s.p_s,
        spanwise: s.speed * sin(s.sweep),
        enthalpy,
        total_enthalpy,
        total_viscosity: air.viscosity(air.temperature(total_enthalpy, s.p_s)?, s.p_s)?,
        recovery_enthalpy: enthalpy + pow(PRANDTL, 1.0 / 3.0) * (total_enthalpy - enthalpy),
        temperature,
        gradient,
    })
}

/// Where the density and viscosity of the turbulent formula are taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    Wall,
    Edge,
}

/// Turbulent heat flux [W/m²] into a wall at `t_w` [K].
pub fn try_turbulent_flux(air: &dyn AirProperties, e: &Edge, t_w: f64, reference: Reference) -> Result<f64, InputError> {
    let h_w = air.enthalpy(t_w, e.pressure)?;
    Ok(try_turbulent_conductance(air, e, t_w, reference)? * (e.recovery_enthalpy - h_w))
}

/// q/(h_aw − h_w) [kg/(m²·s)] of the turbulent formula.
pub fn try_turbulent_conductance(air: &dyn AirProperties, e: &Edge, t_w: f64, reference: Reference) -> Result<f64, InputError> {
    let t_r = match reference {
        Reference::Wall => t_w,
        Reference::Edge => e.temperature,
    };
    let rho_mu = air.density(t_r, e.pressure)? * air.viscosity(t_r, e.pressure)?;
    let g = pow(PRANDTL, -2.0 / 3.0)
        * pow(FRICTION_A * rho_mu, 0.8)
        * pow(PROFILE * e.gradient, 0.2)
        * pow(e.total_viscosity, -0.6)
        * pow(e.spanwise, 0.6);
    finite_result("conductance", &[g])?;
    Ok(g)
}

/// R̄* of the attachment line for a wall at `t_w` [K].
pub fn try_r_star(air: &dyn AirProperties, e: &Edge, t_w: f64) -> Result<f64, InputError> {
    let h_w = air.enthalpy(t_w, e.pressure)?;
    let h_star = e.enthalpy + 0.1 * (h_w - e.enthalpy) + 0.6 * (e.recovery_enthalpy - e.enthalpy);
    let t_star = air.temperature(h_star, e.pressure)?;
    let nu = air.viscosity(t_star, e.pressure)? / air.density(t_star, e.pressure)?;
    let r = e.spanwise / (nu * e.gradient).sqrt();
    finite_result("r_star", &[r])?;
    Ok(r)
}

/// A wall that radiates away all the heat it receives.
#[derive(Clone, Copy, Debug)]
pub struct EquilibriumWall {
    pub temperature: f64,
    /// ε σ T⁴ [W/m²].
    pub flux: f64,
}

/// Solves q(T_w) = ε σ T_w⁴ between `cold` and `hot` [K] by bisection to the
/// last bit. q falls and ε σ T⁴ rises with T_w, so there is one solution;
/// no sign change between the ends is an error.
pub fn try_equilibrium_wall(eps: f64, (cold, hot): (f64, f64), flux: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<EquilibriumWall, InputError> {
    let surplus = |t: f64| Ok::<f64, InputError>(flux(t)? - try_radiative_equilibrium_flux(eps, t)?);
    if !(cold < hot && surplus(cold)? >= 0.0 && surplus(hot)? <= 0.0) {
        return Err(InputError::OutOfDomain("equilibrium wall temperature"));
    }
    let (mut lo, mut hi) = (cold, hot);
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            return Ok(EquilibriumWall { temperature: lo, flux: try_radiative_equilibrium_flux(eps, lo)? });
        }
        if surplus(mid)? >= 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

/// Laminar and turbulent heating of one flight state, each with its own
/// radiative-equilibrium wall.
#[derive(Clone, Copy, Debug)]
pub struct WindwardLine {
    pub edge: Edge,
    pub laminar: EquilibriumWall,
    pub turbulent_wall: EquilibriumWall,
    pub turbulent_edge: EquilibriumWall,
    /// R̄* with the laminar wall: the state the line is in before transition.
    pub r_star: f64,
    /// Whether a wall is colder than the coldest temperature searched. Its flux
    /// is then the radiated flux at that temperature, an upper bound.
    pub bounded: bool,
}

impl WindwardLine {
    /// Heat flux [W/m²] when the line is turbulent from R̄* ≥ `onset` on. The
    /// formula gives 0 without sweep, which TR R-104 p. 7 calls "not
    /// physically realistic", so the laminar value is the lower limit.
    /// `onset` ≥ 0; infinity is a line that never turns turbulent.
    pub fn try_flux(&self, onset: f64, reference: Reference) -> Result<f64, InputError> {
        if !(onset >= 0.0) {
            return Err(InputError::OutOfDomain("onset"));
        }
        let turbulent = match reference {
            Reference::Wall => self.turbulent_wall.flux,
            Reference::Edge => self.turbulent_edge.flux,
        };
        finite_all("windward line", [&self.r_star, &self.laminar.flux, &turbulent])?;
        Ok(if self.r_star >= onset { self.laminar.flux.max(turbulent) } else { self.laminar.flux })
    }
}

/// `try_equilibrium_wall`; a wall that would be colder than `walls.0` is given
/// at that temperature. The flux falls as the wall warms, so what it radiates
/// there is an upper bound of the true flux, and nothing is extrapolated.
fn try_wall_or_bound(eps: f64, walls: (f64, f64), flux: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<EquilibriumWall, InputError> {
    let radiated = try_radiative_equilibrium_flux(eps, walls.0)?;
    if flux(walls.0)? < radiated {
        return Ok(EquilibriumWall { temperature: walls.0, flux: radiated });
    }
    try_equilibrium_wall(eps, walls, flux)
}

/// `rho` is the free-stream density, for the laminar formula (TP-2914 eq. (41));
/// `walls` the range of wall temperatures searched [K].
pub fn try_windward_line(air: &dyn AirProperties, s: &Stream, rho: f64, eps: f64, walls: (f64, f64)) -> Result<WindwardLine, InputError> {
    let edge = try_edge(air, s)?;
    let laminar = try_wall_or_bound(eps, walls, &|t| try_tauber_swept_cylinder(rho, s.speed, s.radius, s.sweep, s.h_inf, air.enthalpy(t, s.p_s)?))?;
    let turbulent = |reference| try_wall_or_bound(eps, walls, &|t| try_turbulent_flux(air, &edge, t, reference));
    let (turbulent_wall, turbulent_edge) = (turbulent(Reference::Wall)?, turbulent(Reference::Edge)?);
    Ok(WindwardLine {
        edge,
        laminar,
        turbulent_wall,
        turbulent_edge,
        r_star: try_r_star(air, &edge, laminar.temperature)?,
        bounded: [laminar, turbulent_wall, turbulent_edge].iter().any(|w| w.temperature <= walls.0),
    })
}
