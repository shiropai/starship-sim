//! One-dimensional transient conduction through a layered wall (spec §3.9 B, C18).
//!
//! Finite volumes on a non-uniform grid, Crank–Nicolson in time (tridiagonal
//! solve each step). Boundary at x = 0: prescribed heat flux into the wall;
//! back face: adiabatic. Material properties per cell (k, ρ, c_p) come from
//! the caller (sourced or design values in vehicle.yaml), none are built in.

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
    pub fn uniform(thickness: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
        let dx = vec![thickness / cells as f64; cells];
        Self { dx, k: vec![k; cells], rho: vec![rho; cells], cp: vec![cp; cells], t: vec![t0; cells] }
    }

    /// Geometrically graded cells: first cell `dx0`, growth factor `r`.
    pub fn graded(dx0: f64, r: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
        let mut d = dx0;
        let dx: Vec<f64> = (0..cells).map(|_| { let v = d; d *= r; v }).collect();
        Self { dx, k: vec![k; cells], rho: vec![rho; cells], cp: vec![cp; cells], t: vec![t0; cells] }
    }

    /// Cell-centre positions [m].
    pub fn centres(&self) -> Vec<f64> {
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
    pub fn step(&mut self, dt: f64, q_in: f64) {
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
    pub fn energy(&self, t_ref: f64) -> f64 {
        (0..self.t.len()).map(|i| self.rho[i] * self.cp[i] * self.dx[i] * (self.t[i] - t_ref)).sum()
    }
}
