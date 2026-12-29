//! C132 part 1 (Duet D-25): one-dimensional transient conduction through a
//! thermal protection stack (coating, tile, strain-isolation pad, adhesive,
//! structure) with temperature- and pressure-dependent properties, a
//! radiatively cooled outer surface and a back face that can soak into a
//! cryogenic tank wall. Not wired into the entry simulation (C138 does that).
//!
//! Model (stated so the tests can check it):
//! - Finite volumes, one material per cell. Cell energy per area is
//!   ρ Δx H(T) with the enthalpy H(T) = ∫ c_p dT, integrated exactly over the
//!   piecewise-linear c_p table, so the stored energy is a state function
//!   and the scheme conserves energy for any c_p(T).
//! - Face flux between cells i and i+1: G (T_i − T_{i+1}), with the series
//!   conductance G = 1 / (Δx_i / 2k_i + Δx_{i+1} / 2k_{i+1}) and each k taken
//!   at its own cell temperature and the step's gas pressure.
//! - Time: θ-method on the fluxes (θ = ½ is Crank–Nicolson, θ = 1 backward
//!   Euler). Each step is solved by Newton iterations on the residual; the
//!   Jacobian keeps the exact dH/dT = c_p and the exact radiation derivative
//!   4εσT³ but holds k and ε fixed (their derivatives are left out), so the
//!   iteration converges linearly near the root; it stops when the largest
//!   temperature change is below the caller's tolerance.
//! - Interior fluxes cancel pairwise, so the change in stored energy equals
//!   dt times the θ-weighted surface flux in minus the back-face flux out,
//!   up to the Newton tolerance and rounding (C132 energy test).
//! - Outer surface: either an absorbed heat flux minus grey re-radiation
//!   ε(T)σ(T⁴ − T_env⁴), applied at the first cell (use a thin first cell),
//!   or a prescribed surface temperature behind half the first cell.
//! - Back face: adiabatic, a fixed temperature behind half the last cell, or
//!   a film coefficient h to a fluid at T_∞ (for example propellant in a tank).
//!
//! No material data are built in: every table comes from the caller (the
//! C132 test loads the NASA RP-1289 transcriptions in data/reference/c132/).

use crate::env::constants::STEFAN_BOLTZMANN;
use crate::gnc::check::{self, InputError};
use crate::math::ln;

/// A piecewise-linear table y(x). Below the first and above the last point
/// the end values are held (the checked entry points refuse such arguments).
#[derive(Clone, Debug, PartialEq)]
pub struct Table1 {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
}

impl Table1 {
    pub fn new(x: Vec<f64>, y: Vec<f64>) -> Self {
        Self { x, y }
    }

    /// Index i with x[i] ≤ v < x[i+1] (clamped to the table).
    fn segment(&self, v: f64) -> usize {
        let n = self.x.len();
        if n < 2 || v <= self.x[0] {
            return 0;
        }
        let mut i = 0;
        while i + 2 < n && v >= self.x[i + 1] {
            i += 1;
        }
        i
    }

    /// y(v) of a valid table at a finite `v`, linear between points, end values
    /// held outside.
    pub fn try_eval(&self, v: f64) -> Result<f64, InputError> {
        self.check("table")?;
        check::finite("table argument", v)?;
        Ok(self.eval(v))
    }

    /// Unchecked [`Self::try_eval`]: an infinite `v` would give an end value.
    pub(crate) fn eval(&self, v: f64) -> f64 {
        let n = self.x.len();
        if n == 1 || v <= self.x[0] {
            return self.y[0];
        }
        if v >= self.x[n - 1] {
            return self.y[n - 1];
        }
        let i = self.segment(v);
        let f = (v - self.x[i]) / (self.x[i + 1] - self.x[i]);
        self.y[i] + f * (self.y[i + 1] - self.y[i])
    }

    /// Exact ∫_{x[0]}^{v} y dx of the piecewise-linear table with the end
    /// values held outside (negative for v < x[0]).
    pub fn integral_from_start(&self, v: f64) -> f64 {
        let n = self.x.len();
        if n == 1 || v <= self.x[0] {
            return self.y[0] * (v - self.x[0]);
        }
        let mut s = 0.0;
        let mut i = 0;
        while i + 1 < n && self.x[i + 1] <= v {
            s += 0.5 * (self.y[i] + self.y[i + 1]) * (self.x[i + 1] - self.x[i]);
            i += 1;
        }
        if i + 1 == n {
            return s + self.y[n - 1] * (v - self.x[n - 1]);
        }
        let yv = self.eval(v);
        s + 0.5 * (self.y[i] + yv) * (v - self.x[i])
    }

    fn check(&self, name: &'static str) -> Result<(), InputError> {
        if self.x.is_empty() || self.x.len() != self.y.len() {
            return Err(InputError::OutOfDomain(name));
        }
        check::finite_all(name, self.x.iter().chain(self.y.iter()))?;
        if self.x.windows(2).any(|w| w[1] <= w[0]) {
            return Err(InputError::OutOfDomain(name));
        }
        Ok(())
    }

    fn covers(&self, v: f64) -> bool {
        v >= self.x[0] && v <= self.x[self.x.len() - 1]
    }
}

/// Conductivity k(T, p): rows in temperature, columns in gas pressure,
/// linear in T and linear in ln p between columns; pressures outside the
/// columns use the nearest column (held). A single column means k(T) only.
#[derive(Clone, Debug, PartialEq)]
pub struct ConductivityTable {
    /// Temperatures [K], increasing.
    pub t: Vec<f64>,
    /// Gas pressures [Pa], increasing and > 0 (one entry for k(T) only).
    pub p: Vec<f64>,
    /// k[i][j] at t[i], p[j] [W/(m·K)].
    pub k: Vec<Vec<f64>>,
}

impl ConductivityTable {
    /// k(T) with no pressure dependence.
    pub fn temperature_only(t: Vec<f64>, k: Vec<f64>) -> Self {
        let k = k.into_iter().map(|v| vec![v]).collect();
        Self { t, p: vec![1.0], k }
    }

    /// Column j at temperature `temp`, linear in T, end values held.
    fn column_at(&self, j: usize, temp: f64) -> f64 {
        let n = self.t.len();
        if n == 1 || temp <= self.t[0] {
            return self.k[0][j];
        }
        if temp >= self.t[n - 1] {
            return self.k[n - 1][j];
        }
        let mut i = 0;
        while i + 2 < n && temp >= self.t[i + 1] {
            i += 1;
        }
        let f = (temp - self.t[i]) / (self.t[i + 1] - self.t[i]);
        self.k[i][j] + f * (self.k[i + 1][j] - self.k[i][j])
    }

    /// k of a valid table at a finite temperature `temp` [K] and gas pressure
    /// `p` > 0 [Pa], end values held outside.
    pub fn try_eval(&self, temp: f64, p: f64) -> Result<f64, InputError> {
        self.check()?;
        check::finite("k table temperature", temp)?;
        check::positive("k table pressure", p)?;
        Ok(self.eval(temp, p))
    }

    /// Unchecked [`Self::try_eval`].
    pub(crate) fn eval(&self, temp: f64, p: f64) -> f64 {
        let m = self.p.len();
        if m == 1 || p <= self.p[0] {
            return self.column_at(0, temp);
        }
        if p >= self.p[m - 1] {
            return self.column_at(m - 1, temp);
        }
        let mut j = 0;
        while j + 2 < m && p >= self.p[j + 1] {
            j += 1;
        }
        let f = (ln(p) - ln(self.p[j])) / (ln(self.p[j + 1]) - ln(self.p[j]));
        let a = self.column_at(j, temp);
        let b = self.column_at(j + 1, temp);
        a + f * (b - a)
    }

    fn check(&self) -> Result<(), InputError> {
        if self.t.is_empty() || self.p.is_empty() || self.k.len() != self.t.len() {
            return Err(InputError::OutOfDomain("k table"));
        }
        if self.k.iter().any(|r| r.len() != self.p.len()) {
            return Err(InputError::OutOfDomain("k table"));
        }
        for &v in self.p.iter() {
            check::positive("k table pressure", v)?;
        }
        for r in self.k.iter() {
            for &v in r.iter() {
                check::positive("k table value", v)?;
            }
        }
        check::finite_all("k table temperature", self.t.iter())?;
        if self.t.windows(2).any(|w| w[1] <= w[0]) || self.p.windows(2).any(|w| w[1] <= w[0]) {
            return Err(InputError::OutOfDomain("k table"));
        }
        Ok(())
    }
}

/// One material: density, c_p(T) and k(T, p).
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    /// Density [kg/m³].
    pub rho: f64,
    /// Specific heat c_p(T) [J/(kg·K)] against T [K].
    pub cp: Table1,
    /// Conductivity [W/(m·K)].
    pub k: ConductivityTable,
}

impl Material {
    /// Specific enthalpy relative to the first c_p table temperature [J/kg].
    pub fn enthalpy(&self, temp: f64) -> f64 {
        self.cp.integral_from_start(temp)
    }

    fn check(&self) -> Result<(), InputError> {
        check::positive("rho", self.rho)?;
        self.cp.check("cp table")?;
        if self.cp.y.iter().any(|v| *v <= 0.0) {
            return Err(InputError::OutOfDomain("cp table"));
        }
        self.k.check()
    }

    /// Whether `temp` lies inside both property tables.
    pub fn covers(&self, temp: f64) -> bool {
        self.cp.covers(temp) && temp >= self.k.t[0] && temp <= self.k.t[self.k.t.len() - 1]
    }
}

/// One layer of the stack, split into cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// Index into the stack's material list.
    pub material: usize,
    /// Cell widths [m], outer surface first.
    pub dx: Vec<f64>,
}

impl Layer {
    /// `cells` equal cells over `thickness`.
    pub fn uniform(material: usize, thickness: f64, cells: usize) -> Self {
        Self { material, dx: vec![thickness / cells as f64; cells] }
    }

    /// Cells growing by `ratio` from `dx0` at the outer side, scaled so they
    /// add up to `thickness`.
    pub fn graded(material: usize, thickness: f64, cells: usize, ratio: f64) -> Self {
        let mut w = Vec::with_capacity(cells);
        let mut d = 1.0;
        let mut s = 0.0;
        for _ in 0..cells {
            w.push(d);
            s += d;
            d *= ratio;
        }
        Self { material, dx: w.into_iter().map(|v| v * thickness / s).collect() }
    }
}

/// Outer-surface condition for one step.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceBc {
    /// Absorbed heat flux q [W/m²] in, grey re-radiation ε(T_s)σ(T_s⁴ − T_env⁴)
    /// out, with the surface at the first cell's temperature.
    Radiative { q_absorbed: f64, emissivity: Table1, t_env: f64 },
    /// Prescribed surface temperature [K] behind half the first cell.
    Temperature(f64),
}

/// Back-face condition for one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BackBc {
    Adiabatic,
    /// Fixed temperature [K] behind half the last cell.
    Temperature(f64),
    /// Film coefficient h [W/(m²·K)] to a fluid at T_∞ [K], in series with
    /// half the last cell.
    Film { h: f64, t_fluid: f64 },
}

/// Fluxes of one step [W/m²], θ-weighted over the step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepFluxes {
    /// Net flux into the stack at the outer surface (absorbed minus radiated).
    pub surface_in: f64,
    /// Re-radiated flux (0 for a prescribed surface temperature).
    pub radiated: f64,
    /// Flux leaving through the back face.
    pub back_out: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// Solver settings (numerical, from the caller).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solver {
    /// θ of the θ-method (½ Crank–Nicolson, 1 backward Euler).
    pub theta: f64,
    /// Stop when max |ΔT| of a Newton update is below this [K].
    pub tol_k: f64,
    /// Give up after this many Newton iterations.
    pub max_iter: usize,
}

/// The layered wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    pub materials: Vec<Material>,
    /// Cell widths [m], outer surface first.
    pub dx: Vec<f64>,
    /// Material index of each cell.
    pub mat: Vec<usize>,
    /// Cell temperatures [K].
    pub t: Vec<f64>,
}

struct Boundary {
    /// Flux into cell 0 and its derivative with respect to T_0.
    q0: f64,
    dq0: f64,
    rad: f64,
    /// Flux out of the last cell and its derivative with respect to T_{n−1}.
    qb: f64,
    dqb: f64,
}

impl Stack {
    /// Stack the layers (outer first) at a uniform initial temperature.
    pub fn new(materials: Vec<Material>, layers: &[Layer], t0: f64) -> Self {
        let mut dx = Vec::new();
        let mut mat = Vec::new();
        for l in layers {
            for &d in l.dx.iter() {
                dx.push(d);
                mat.push(l.material);
            }
        }
        let n = dx.len();
        Self { materials, dx, mat, t: vec![t0; n] }
    }

    /// Cell-centre depths [m] from the outer surface.
    pub fn centres(&self) -> Vec<f64> {
        let mut x = 0.0;
        self.dx.iter().map(|d| { let c = x + 0.5 * d; x += d; c }).collect()
    }

    fn k_cell(&self, i: usize, temp: f64, p: f64) -> f64 {
        self.materials[self.mat[i]].k.eval(temp, p)
    }

    /// Conductance between cells i and i+1 at temperatures (a, b).
    fn g(&self, i: usize, a: f64, b: f64, p: f64) -> f64 {
        1.0 / (0.5 * self.dx[i] / self.k_cell(i, a, p) + 0.5 * self.dx[i + 1] / self.k_cell(i + 1, b, p))
    }

    /// Stored energy per area [J/m²], relative to each material's first c_p
    /// table temperature.
    pub fn energy(&self) -> f64 {
        (0..self.t.len()).map(|i| self.cell_energy(i, self.t[i])).sum()
    }

    fn cell_energy(&self, i: usize, temp: f64) -> f64 {
        let m = &self.materials[self.mat[i]];
        m.rho * self.dx[i] * m.enthalpy(temp)
    }

    fn boundary(&self, t: &[f64], p: f64, s: &SurfaceBc, b: BackBc) -> Boundary {
        let n = t.len();
        let (q0, dq0, rad) = match s {
            SurfaceBc::Radiative { q_absorbed, emissivity, t_env } => {
                let e = emissivity.eval(t[0]);
                let r = e * STEFAN_BOLTZMANN * (t[0] * t[0] * t[0] * t[0] - t_env * t_env * t_env * t_env);
                (q_absorbed - r, -4.0 * e * STEFAN_BOLTZMANN * t[0] * t[0] * t[0], r)
            }
            SurfaceBc::Temperature(ts) => {
                let g = 2.0 * self.k_cell(0, t[0], p) / self.dx[0];
                (g * (ts - t[0]), -g, 0.0)
            }
        };
        let (qb, dqb) = match b {
            BackBc::Adiabatic => (0.0, 0.0),
            BackBc::Temperature(tb) => {
                let g = 2.0 * self.k_cell(n - 1, t[n - 1], p) / self.dx[n - 1];
                (g * (t[n - 1] - tb), g)
            }
            BackBc::Film { h, t_fluid } => {
                let g = 1.0 / (0.5 * self.dx[n - 1] / self.k_cell(n - 1, t[n - 1], p) + 1.0 / h);
                (g * (t[n - 1] - t_fluid), g)
            }
        };
        Boundary { q0, dq0, rad, qb, dqb }
    }

    /// Net flux into each cell from its faces and boundaries at state `t`.
    fn net_flux(&self, t: &[f64], p: f64, bd: &Boundary, out: &mut [f64]) {
        let n = t.len();
        for v in out.iter_mut() {
            *v = 0.0;
        }
        for i in 0..n.saturating_sub(1) {
            let f = self.g(i, t[i], t[i + 1], p) * (t[i] - t[i + 1]);
            out[i] -= f;
            out[i + 1] += f;
        }
        out[0] += bd.q0;
        out[n - 1] -= bd.qb;
    }

    /// Advance by `dt` [s] at gas pressure `p` [Pa]. On failure to converge
    /// the stack is left unchanged.
    pub(crate) fn step(&mut self, dt: f64, p: f64, surface: &SurfaceBc, back: BackBc, solver: Solver) -> Result<StepFluxes, InputError> {
        let n = self.t.len();
        let th = solver.theta;
        let old = self.t.clone();
        let bd_old = self.boundary(&old, p, surface, back);
        let mut f_old = vec![0.0; n];
        self.net_flux(&old, p, &bd_old, &mut f_old);
        let e_old: Vec<f64> = (0..n).map(|i| self.cell_energy(i, old[i])).collect();

        let mut t = old.clone();
        let mut f_new = vec![0.0; n];
        let (mut a, mut b, mut c, mut d) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        let mut iterations = 0;
        let bd_new = loop {
            if iterations >= solver.max_iter {
                return Err(InputError::NonFiniteResult("tps newton"));
            }
            iterations += 1;
            let bd = self.boundary(&t, p, surface, back);
            self.net_flux(&t, p, &bd, &mut f_new);
            for i in 0..n {
                let m = &self.materials[self.mat[i]];
                let cap = m.rho * self.dx[i] * m.cp.eval(t[i]) / dt;
                let gl = if i > 0 { self.g(i - 1, t[i - 1], t[i], p) } else { 0.0 };
                let gr = if i + 1 < n { self.g(i, t[i], t[i + 1], p) } else { 0.0 };
                a[i] = -th * gl;
                c[i] = -th * gr;
                b[i] = cap + th * (gl + gr);
                if i == 0 {
                    b[i] -= th * bd.dq0;
                }
                if i + 1 == n {
                    b[i] += th * bd.dqb;
                }
                // Residual (energy in minus stored), negated for J ΔT = −R.
                let r = (self.cell_energy(i, t[i]) - e_old[i]) / dt - (th * f_new[i] + (1.0 - th) * f_old[i]);
                d[i] = -r;
            }
            for i in 1..n {
                let m = a[i] / b[i - 1];
                b[i] -= m * c[i - 1];
                d[i] -= m * d[i - 1];
            }
            let mut dt_k = vec![0.0; n];
            dt_k[n - 1] = d[n - 1] / b[n - 1];
            for i in (0..n - 1).rev() {
                dt_k[i] = (d[i] - c[i] * dt_k[i + 1]) / b[i];
            }
            let mut worst: f64 = 0.0;
            for i in 0..n {
                t[i] += dt_k[i];
                let v = if dt_k[i] < 0.0 { -dt_k[i] } else { dt_k[i] };
                if v > worst {
                    worst = v;
                }
            }
            if !t.iter().all(|x| x.is_finite() && *x > 0.0) {
                return Err(InputError::NonFiniteResult("t"));
            }
            if worst < solver.tol_k {
                break self.boundary(&t, p, surface, back);
            }
        };
        self.t = t;
        Ok(StepFluxes {
            surface_in: th * bd_new.q0 + (1.0 - th) * bd_old.q0,
            radiated: th * bd_new.rad + (1.0 - th) * bd_old.rad,
            back_out: th * bd_new.qb + (1.0 - th) * bd_old.qb,
            iterations,
        })
    }

    /// Checked [`Stack::step`]: a valid stack (cells, widths > 0, materials
    /// valid, every cell temperature inside its material's tables), dt > 0,
    /// p > 0, 0 < θ ≤ 1, tol > 0, finite boundary values, emissivity in
    /// (0, 1], h > 0, and the new temperatures inside the tables too
    /// (otherwise the stack is restored and an error returned).
    pub fn try_step(&mut self, dt: f64, p: f64, surface: &SurfaceBc, back: BackBc, solver: Solver) -> Result<StepFluxes, InputError> {
        self.check()?;
        check::positive("dt", dt)?;
        check::positive("p", p)?;
        check::positive("theta", solver.theta)?;
        if solver.theta > 1.0 || solver.max_iter == 0 {
            return Err(InputError::OutOfDomain("solver"));
        }
        check::positive("tol_k", solver.tol_k)?;
        match surface {
            SurfaceBc::Radiative { q_absorbed, emissivity, t_env } => {
                check::finite("q_absorbed", *q_absorbed)?;
                check::non_negative("t_env", *t_env)?;
                emissivity.check("emissivity")?;
                if emissivity.y.iter().any(|e| *e <= 0.0 || *e > 1.0) {
                    return Err(InputError::OutOfDomain("emissivity"));
                }
            }
            SurfaceBc::Temperature(ts) => check::positive("surface temperature", *ts)?,
        }
        match back {
            BackBc::Adiabatic => {}
            BackBc::Temperature(tb) => check::positive("back temperature", tb)?,
            BackBc::Film { h, t_fluid } => {
                check::positive("h", h)?;
                check::positive("t_fluid", t_fluid)?;
            }
        }
        let before = self.t.clone();
        let r = self.step(dt, p, surface, back, solver);
        match r {
            Ok(fl) => {
                let inside = (0..self.t.len()).all(|i| self.materials[self.mat[i]].covers(self.t[i]));
                if inside {
                    check::finite_result("fluxes", [fl.surface_in, fl.radiated, fl.back_out].iter())?;
                    Ok(fl)
                } else {
                    self.t = before;
                    Err(InputError::OutOfDomain("temperature outside property table"))
                }
            }
            Err(e) => {
                self.t = before;
                Err(e)
            }
        }
    }

    /// A valid stack: at least one cell; dx, mat and t the same length; every
    /// width finite and > 0; every material index valid and every material
    /// valid; every temperature inside its material's tables.
    pub fn check(&self) -> Result<(), InputError> {
        let n = self.t.len();
        if n == 0 || self.dx.len() != n || self.mat.len() != n {
            return Err(InputError::OutOfDomain("cells"));
        }
        for m in self.materials.iter() {
            m.check()?;
        }
        for i in 0..n {
            check::positive("dx", self.dx[i])?;
            if self.mat[i] >= self.materials.len() {
                return Err(InputError::OutOfDomain("material index"));
            }
            check::finite("t", self.t[i])?;
            if !self.materials[self.mat[i]].covers(self.t[i]) {
                return Err(InputError::OutOfDomain("temperature outside property table"));
            }
        }
        Ok(())
    }
}
