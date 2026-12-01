//! Aerodynamic coefficient table with multilinear interpolation
//! (spec §3.5 / §3.9 A, C16): any number of axes (Mach, α, β, deflection …),
//! strictly increasing breakpoints, values stored row-major. Interpolation
//! reproduces every node exactly, is continuous across cells, and refuses to
//! extrapolate (returns None outside the table).

#[derive(Clone, Debug)]
pub struct CoeffTable {
    pub axes: Vec<Vec<f64>>,
    pub values: Vec<f64>,
}

impl CoeffTable {
    pub fn new(axes: Vec<Vec<f64>>, values: Vec<f64>) -> Self {
        let n: usize = axes.iter().map(|a| a.len()).product();
        assert_eq!(n, values.len(), "value count must match the grid");
        for a in &axes {
            assert!(a.len() >= 2 && a.windows(2).all(|w| w[1] > w[0]), "breakpoints must increase");
        }
        Self { axes, values }
    }

    fn index(&self, idx: &[usize]) -> usize {
        let mut k = 0;
        for (d, &i) in idx.iter().enumerate() {
            k = k * self.axes[d].len() + i;
        }
        k
    }

    /// Multilinear interpolation at `x` (one coordinate per axis).
    pub fn eval(&self, x: &[f64]) -> Option<f64> {
        let nd = self.axes.len();
        assert_eq!(x.len(), nd);
        let mut lo = vec![0usize; nd];
        let mut t = vec![0.0f64; nd];
        for d in 0..nd {
            let a = &self.axes[d];
            if x[d] < a[0] || x[d] > a[a.len() - 1] {
                return None;
            }
            let mut i = 0;
            while i + 2 < a.len() && x[d] >= a[i + 1] {
                i += 1;
            }
            lo[d] = i;
            t[d] = (x[d] - a[i]) / (a[i + 1] - a[i]);
        }
        let mut sum = 0.0;
        for corner in 0..(1usize << nd) {
            let mut w = 1.0;
            let mut idx = lo.clone();
            for d in 0..nd {
                if corner >> d & 1 == 1 {
                    idx[d] += 1;
                    w *= t[d];
                } else {
                    w *= 1.0 - t[d];
                }
            }
            if w != 0.0 {
                sum += w * self.values[self.index(&idx)];
            }
        }
        Some(sum)
    }
}
