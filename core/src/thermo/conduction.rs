//! One-dimensional transient conduction through a layered wall (spec §3.9 B, C18).
//!
//! Finite volumes on a non-uniform grid, Crank–Nicolson in time (tridiagonal
//! solve each step). Boundary at x = 0: prescribed heat flux into the wall;
//! back face: adiabatic. Material properties per cell (k, ρ, c_p) come from
//! the caller (sourced or design values in vehicle.yaml), none are built in.

use crate::check;
use crate::check::InputError;

#[derive(Clone, Debug)]
pub struct Wall {
    /// Cell thicknesses [m].
    pub dx: Vec<f64>,
    /// Conductivity [W/m/K], density [kg/m³], heat capacity [J/kg/K] per cell.
    pub k: Vec<f64>,
    pub rho: Vec<f64>,
    pub cp: Vec<f64>,
    /// Cell temperatures [K].
    pub t: Vec<f64>,
}

impl Wall {
    pub(crate) fn uniform(thickness: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
        let dx = vec![thickness / cells as f64; cells];
        Self { dx, k: vec![k; cells], rho: vec![rho; cells], cp: vec![cp; cells], t: vec![t0; cells] }
    }

    /// Geometrically graded cells: first cell `dx0`, growth factor `r`.
    pub(crate) fn graded(dx0: f64, r: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
        let mut d = dx0;
        let dx: Vec<f64> = (0..cells).map(|_| { let v = d; d *= r; v }).collect();
        Self { dx, k: vec![k; cells], rho: vec![rho; cells], cp: vec![cp; cells], t: vec![t0; cells] }
    }

    /// Cell-centre positions [m].
    pub(crate) fn centres(&self) -> Vec<f64> {
        let mut x = 0.0;
        self.dx.iter().map(|d| { let c = x + 0.5 * d; x += d; c }).collect()
    }

    /// Conductance between cell i and i+1 [W/m²/K] (series resistance).
    fn g(&self, i: usize) -> f64 {
        1.0 / (0.5 * self.dx[i] / self.k[i] + 0.5 * self.dx[i + 1] / self.k[i + 1])
    }

    /// Advance by `dt` with surface heat flux `q_in` [W/m²] (Crank–Nicolson).
    ///
    /// C93 S-4: no heap allocation per step. The tridiagonal system lives in
    /// per-thread scratch vectors that are only grown, so after the first step
    /// of a given size a step allocates nothing. Every value is computed by the
    /// same expressions in the same order as before, so results are bit-identical.
    pub(crate) fn step(&mut self, dt: f64, q_in: f64) {
        thread_local! {
            static SCRATCH: core::cell::RefCell<[Vec<f64>; 4]> =
                const { core::cell::RefCell::new([Vec::new(), Vec::new(), Vec::new(), Vec::new()]) };
        }
        SCRATCH.with(|cell| {
            let mut guard = cell.borrow_mut();
            let [a, b, c, d] = &mut *guard;
            self.step_with(dt, q_in, a, b, c, d);
        });
    }

    fn step_with(&mut self, dt: f64, q_in: f64, a: &mut Vec<f64>, b: &mut Vec<f64>, c: &mut Vec<f64>, d: &mut Vec<f64>) {
        let n = self.t.len();
        for v in [&mut *a, &mut *b, &mut *c, &mut *d] {
            v.resize(n, 0.0);
        }
        for i in 0..n {
            let cap = self.rho[i] * self.cp[i] * self.dx[i] / dt;
            let gl = if i > 0 { self.g(i - 1) } else { 0.0 };
            let gr = if i + 1 < n { self.g(i) } else { 0.0 };
            a[i] = -0.5 * gl;
            c[i] = -0.5 * gr;
            b[i] = cap + 0.5 * (gl + gr);
            let tl = if i > 0 { self.t[i - 1] } else { 0.0 };
            let tr = if i + 1 < n { self.t[i + 1] } else { 0.0 };
            d[i] = cap * self.t[i] + 0.5 * (gl * (tl - self.t[i]) + gr * (tr - self.t[i]));
        }
        d[0] += q_in;
        // Thomas algorithm
        for i in 1..n {
            let m = a[i] / b[i - 1];
            b[i] -= m * c[i - 1];
            d[i] -= m * d[i - 1];
        }
        self.t[n - 1] = d[n - 1] / b[n - 1];
        for i in (0..n - 1).rev() {
            self.t[i] = (d[i] - c[i] * self.t[i + 1]) / b[i];
        }
    }

    /// Stored energy per area relative to `t_ref` [J/m²].
    pub(crate) fn energy(&self, t_ref: f64) -> f64 {
        (0..self.t.len()).map(|i| self.rho[i] * self.cp[i] * self.dx[i] * (self.t[i] - t_ref)).sum()
    }
}

// ---------------------------------------------------------------------------
// C113 (Duet D-11): checked entry points. The unchecked functions above are open to the crate only; they keep
// their signatures and results; the `try_*` versions return an error instead
// of a panic (no cells, mismatched arrays) or a NaN/∞ temperature, and give
// the bits of the unchecked function for legal inputs.


impl Wall {
    /// The wall's arrays: at least one cell, all the same length; cell widths,
    /// conductivities, densities and heat capacities finite and > 0;
    /// temperatures finite and > 0 K (absolute temperature).
    fn check(&self) -> Result<(), InputError> {
        let n = self.t.len();
        if n == 0 {
            return Err(InputError::OutOfDomain("cells"));
        }
        if self.dx.len() != n || self.k.len() != n || self.rho.len() != n || self.cp.len() != n {
            return Err(InputError::OutOfDomain("wall arrays"));
        }
        for (name, v) in [("dx", &self.dx), ("k", &self.k), ("rho", &self.rho), ("cp", &self.cp), ("t", &self.t)] {
            for &x in v.iter() {
                check::positive(name, x)?;
            }
        }
        Ok(())
    }

    /// Checked [`Wall::uniform`]: thickness, k, ρ, c_p > 0; T₀ > 0 K; at
    /// least one cell; the cell width thickness/cells must come out > 0.
    pub fn try_uniform(thickness: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Result<Self, InputError> {
        check::positive("thickness", thickness)?;
        if cells == 0 {
            return Err(InputError::OutOfDomain("cells"));
        }
        for (name, x) in [("k", k), ("rho", rho), ("cp", cp), ("t0", t0)] {
            check::positive(name, x)?;
        }
        let w = Self::uniform(thickness, cells, k, rho, cp, t0);
        w.check().map_err(|_| InputError::NonFiniteResult("dx"))?;
        Ok(w)
    }

    /// Checked [`Wall::graded`]: first width dx₀ and ratio r > 0; k, ρ, c_p > 0;
    /// T₀ > 0 K; at least one cell; every width dx₀·rⁱ must stay finite and > 0.
    pub fn try_graded(dx0: f64, r: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Result<Self, InputError> {
        check::positive("dx0", dx0)?;
        check::positive("r", r)?;
        if cells == 0 {
            return Err(InputError::OutOfDomain("cells"));
        }
        for (name, x) in [("k", k), ("rho", rho), ("cp", cp), ("t0", t0)] {
            check::positive(name, x)?;
        }
        let w = Self::graded(dx0, r, cells, k, rho, cp, t0);
        w.check().map_err(|_| InputError::NonFiniteResult("dx"))?;
        Ok(w)
    }

    /// Checked [`Wall::centres`]: a valid wall; the positions must be finite.
    pub fn try_centres(&self) -> Result<Vec<f64>, InputError> {
        self.check()?;
        let c = self.centres();
        check::finite_result("centres", c.iter())?;
        Ok(c)
    }

    /// Checked [`Wall::step`]: a valid wall, dt > 0, finite surface flux. The
    /// new temperatures must be finite and > 0 K; otherwise the wall is left
    /// as it was and an error is returned.
    pub fn try_step(&mut self, dt: f64, q_in: f64) -> Result<(), InputError> {
        self.check()?;
        check::positive("dt", dt)?;
        check::finite("q_in", q_in)?;
        thread_local! {
            /// Only grown, like the scratch of [`Wall::step`] (C93 S-4).
            static BEFORE: core::cell::RefCell<Vec<f64>> = const { core::cell::RefCell::new(Vec::new()) };
        }
        BEFORE.with(|cell| {
            let mut before = cell.borrow_mut();
            before.clear();
            before.extend_from_slice(&self.t);
            self.step(dt, q_in);
            if self.t.iter().all(|x| x.is_finite() && *x > 0.0) {
                return Ok(());
            }
            self.t.copy_from_slice(&before);
            Err(InputError::NonFiniteResult("t"))
        })
    }

    /// Checked [`Wall::energy`]: a valid wall, finite reference temperature,
    /// finite result.
    pub fn try_energy(&self, t_ref: f64) -> Result<f64, InputError> {
        self.check()?;
        check::finite("t_ref", t_ref)?;
        let e = self.energy(t_ref);
        check::finite_result("energy", [e].iter())?;
        Ok(e)
    }
}
