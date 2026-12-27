//! C134 part 2 (Duet D-115): water hammer in one feed line by the method of
//! characteristics (MOC).
//!
//! Equations: J. B. Turpin, "Variable Step Integration Coupled with the Method
//! of Characteristics Solution for Water-Hammer Analysis, A Case Study",
//! NASA Marshall Space Flight Center, 52nd JANNAF Propulsion Meeting, 2004
//! (NTRS 20040076876), PDF p. 2, eqs. (1)-(6b), with g_c = 1 in SI:
//!   ∂V/∂t + (1/ρ) ∂P/∂x + f V|V|/(2D) = 0,   ∂P/∂t + ρ a² ∂V/∂x = 0   (1), (2)
//!   dV/dt ± (1/(ρa)) dP/dt + f V|V|/(2D) = 0  along dx/dt = ±a       (3), (4)
//!   (V_P − V_A) + (P_P − P_A)/(ρa) + f V_A|V_A| Δt/(2D) = 0          (5b)
//!   (V_P − V_B) − (P_P − P_B)/(ρa) + f V_B|V_B| Δt/(2D) = 0          (6b)
//! on a grid with Δt = Δx / a (Courant number 1), friction held at the start
//! of the step as in (5b), (6b). Gravity is neglected (a horizontal line, as
//! in Turpin). The Darcy factor f is quasi-steady from `fluid::pipe` at the
//! local Reynolds number (unsteady friction is not modelled).
//!
//! Wave speed: NASA SP-125 (Huzel & Huang 1971, NTRS 19710019929) eq. (8-38),
//! printed p. 342 (PDF p. 351): c = c′ / √(1 + 2.5 E_p a (1 − 0.8ν)/(E t_c)),
//! c′ the free acoustic speed of the liquid, E_p its bulk modulus, a the tube
//! radius, t_c the wall thickness, E and ν the wall's modulus and Poisson
//! ratio. With D = 2a this is c′ / √(1 + c₁ E_p D/(E t_c)) with c₁ = 1.25 − ν;
//! `try_wave_speed` takes c₁ as an input so the caller states the wall
//! restraint it assumes. Instantaneous surge: SP-125 eq. (8-37),
//! p_s = c ẇ/(π a² g) with ẇ = ρ π a² V g the weight flow, i.e. ρ c ΔV
//! (Joukowsky).
//!
//! Boundaries: upstream a reservoir at fixed pressure; downstream a valve
//! discharging to a fixed back pressure, V = τ(t) V₀ √(ΔP/ΔP₀) (orifice law,
//! the same K ρ v²/2 form as SP-125 eq. 7-9 with K ∝ 1/τ²). A node pressure
//! at or below the vapor pressure is an error: column separation is not
//! modelled, so the run stops instead of computing a pressure that cannot
//! exist in the liquid.

use crate::check::{finite, non_negative, positive, InputError};
use crate::fluid::pipe::friction_factor;

/// Wave speed in a liquid-filled elastic tube [m/s] (SP-125 eq. 8-38 form).
/// `restraint` is c₁ (1.25 − ν reproduces SP-125's expression).
pub fn try_wave_speed(free_sound_speed: f64, bulk_modulus: f64, diameter: f64, wall: f64, wall_modulus: f64, restraint: f64) -> Result<f64, InputError> {
    positive("free sound speed", free_sound_speed)?;
    positive("bulk modulus", bulk_modulus)?;
    positive("diameter", diameter)?;
    positive("wall thickness", wall)?;
    positive("wall modulus", wall_modulus)?;
    non_negative("restraint factor", restraint)?;
    let c = free_sound_speed / (1.0 + restraint * bulk_modulus * diameter / (wall_modulus * wall)).sqrt();
    finite("wave speed", c).map_err(|_| InputError::NonFiniteResult("wave speed"))?;
    Ok(c)
}

/// Joukowsky surge ρ a ΔV [Pa] for an instantaneous velocity change ΔV.
pub fn try_joukowsky(rho: f64, wave_speed: f64, dv: f64) -> Result<f64, InputError> {
    positive("rho", rho)?;
    positive("wave speed", wave_speed)?;
    finite("velocity change", dv)?;
    Ok(rho * wave_speed * dv)
}

/// Wall friction model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Friction {
    /// No wall friction (the analytic Joukowsky case).
    None,
    /// Darcy factor from `fluid::pipe` at the local Reynolds number.
    Darcy {
        /// Dynamic viscosity [Pa·s] (> 0).
        mu: f64,
        /// Wall roughness [m] (≥ 0).
        roughness: f64,
    },
}

/// One line from a reservoir to a valve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// Length [m] (> 0).
    pub length: f64,
    /// Inside diameter [m] (> 0).
    pub diameter: f64,
    /// Wave speed [m/s] (> 0), from `try_wave_speed` with sourced inputs.
    pub wave_speed: f64,
    /// Liquid density [kg/m³] (> 0).
    pub rho: f64,
    /// Wall friction.
    pub friction: Friction,
    /// Number of reaches (≥ 1); Δx = L/n, Δt = Δx/a.
    pub reaches: usize,
}

/// Operating point and valve motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transient {
    /// Reservoir pressure [Pa].
    pub p_reservoir: f64,
    /// Back pressure downstream of the valve [Pa].
    pub p_back: f64,
    /// Initial steady velocity [m/s] (> 0).
    pub v0: f64,
    /// Vapor pressure of the liquid [Pa] (≥ 0).
    pub p_vapor: f64,
    /// Valve closure time [s] (≥ 0; 0 = instantaneous); τ = 1 − t/t_c.
    pub closure_time: f64,
    /// Simulated time [s] (> 0).
    pub duration: f64,
}

/// Result of a run.
#[derive(Clone, Debug, PartialEq)]
pub struct History {
    /// Time step [s].
    pub dt: f64,
    /// Valve-end pressure at t = 0, dt, 2dt, … [Pa].
    pub p_valve: Vec<f64>,
    /// Reservoir-end velocity at the same times [m/s].
    pub v_inlet: Vec<f64>,
    /// Valve-end velocity at the same times [m/s].
    pub v_outlet: Vec<f64>,
    /// Node pressures at t = 0 [Pa].
    pub p_initial: Vec<f64>,
    /// Node pressures at the last time [Pa].
    pub p_final: Vec<f64>,
}

fn friction_term(line: &Line, v: f64, dt: f64) -> f64 {
    match line.friction {
        Friction::None => 0.0,
        Friction::Darcy { mu, roughness } => {
            let re = line.rho * v.abs() * line.diameter / mu;
            if re == 0.0 {
                0.0
            } else {
                friction_factor(re, roughness / line.diameter) * v * v.abs() * dt / (2.0 * line.diameter)
            }
        }
    }
}

fn check_inputs(line: &Line, tr: &Transient) -> Result<(), InputError> {
    for (n, v) in [("length", line.length), ("diameter", line.diameter), ("wave speed", line.wave_speed), ("rho", line.rho), ("v0", tr.v0), ("duration", tr.duration)] {
        positive(n, v)?;
    }
    if let Friction::Darcy { mu, roughness } = line.friction {
        positive("mu", mu)?;
        non_negative("roughness", roughness)?;
    }
    if line.reaches == 0 {
        return Err(InputError::OutOfDomain("reaches = 0"));
    }
    finite("p_reservoir", tr.p_reservoir)?;
    finite("p_back", tr.p_back)?;
    non_negative("p_vapor", tr.p_vapor)?;
    non_negative("closure time", tr.closure_time)
}

/// Runs the MOC from the steady state with velocity v0 until `duration`.
pub fn try_run(line: &Line, tr: &Transient) -> Result<History, InputError> {
    check_inputs(line, tr)?;
    let n = line.reaches;
    let dx = line.length / n as f64;
    let dt = dx / line.wave_speed;
    let b = line.rho * line.wave_speed;
    // Steady state: the same friction term as (5b) per reach, so the discrete
    // scheme starts exactly at rest in time.
    let r0 = friction_term(line, tr.v0, dt);
    let mut p: Vec<f64> = (0..=n).map(|i| tr.p_reservoir - (i as f64) * b * r0).collect();
    let mut v = vec![tr.v0; n + 1];
    let dp0 = p[n] - tr.p_back;
    if !(dp0 > 0.0) {
        return Err(InputError::OutOfDomain("no forward pressure drop across the open valve"));
    }
    if p.iter().any(|&x| x <= tr.p_vapor) {
        return Err(InputError::OutOfDomain("pressure at or below the vapor pressure"));
    }
    let steps = libm_ceil(tr.duration / dt);
    let mut h = History { dt, p_valve: vec![p[n]], v_inlet: vec![v[0]], v_outlet: vec![v[n]], p_initial: p.clone(), p_final: vec![] };
    let mut pn = p.clone();
    let mut vn = v.clone();
    for k in 1..=steps {
        let t = k as f64 * dt;
        for i in 1..n {
            let cp = v[i - 1] + p[i - 1] / b - friction_term(line, v[i - 1], dt);
            let cm = v[i + 1] - p[i + 1] / b - friction_term(line, v[i + 1], dt);
            vn[i] = 0.5 * (cp + cm);
            pn[i] = 0.5 * b * (cp - cm);
        }
        // Reservoir (C− from node 1).
        let cm = v[1] - p[1] / b - friction_term(line, v[1], dt);
        pn[0] = tr.p_reservoir;
        vn[0] = cm + tr.p_reservoir / b;
        // Valve (C+ from node n−1): V = Cp − P/b and V = B √(P − p_back) (signed).
        let cp = v[n - 1] + p[n - 1] / b - friction_term(line, v[n - 1], dt);
        let tau = if tr.closure_time == 0.0 { 0.0 } else { (1.0 - t / tr.closure_time).max(0.0) };
        let bv = tau * tr.v0 / dp0.sqrt();
        let c = cp - tr.p_back / b;
        if bv == 0.0 {
            vn[n] = 0.0;
            pn[n] = b * cp;
        } else {
            // s²/b + bv s ∓ c = 0, s = √|P − p_back|.
            let sign = if c >= 0.0 { 1.0 } else { -1.0 };
            let s = 0.5 * b * (-bv + (bv * bv + 4.0 * c.abs() / b).sqrt());
            vn[n] = sign * bv * s;
            pn[n] = tr.p_back + sign * s * s;
        }
        if pn.iter().any(|&x| !(x > tr.p_vapor)) {
            return Err(InputError::OutOfDomain("pressure at or below the vapor pressure (column separation not modelled)"));
        }
        if pn.iter().chain(vn.iter()).any(|x| !x.is_finite()) {
            return Err(InputError::NonFiniteResult("water hammer state"));
        }
        core::mem::swap(&mut p, &mut pn);
        core::mem::swap(&mut v, &mut vn);
        h.p_valve.push(p[n]);
        h.v_inlet.push(v[0]);
        h.v_outlet.push(v[n]);
    }
    h.p_final = p;
    Ok(h)
}

fn libm_ceil(x: f64) -> usize {
    let k = x as usize;
    if (k as f64) < x { k + 1 } else { k }
}
