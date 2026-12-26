//! Aerodynamic coefficient table with multilinear interpolation
//! (spec §3.5 / §3.9 A, C16): any number of axes (Mach, α, β, deflection …),
//! strictly increasing breakpoints, values stored row-major. Interpolation
//! reproduces every node exactly, is continuous across cells, and refuses to
//! extrapolate (returns None outside the table).

use crate::check::InputError;

/// Largest number of axes `eval` handles without allocating: 2^8 = 256
/// corners per query. The tables in core have at most 3 axes (C16, bench).
pub const MAX_DIMS: usize = 8;
/// Axes whose weights `eval` multiplies once for all corners.
const SHARED_DIMS: usize = 4;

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

    /// Multilinear interpolation at `x` (one coordinate per axis). None
    /// outside the table, and None for a table with more than `MAX_DIMS`
    /// axes (`try_eval` tells the two apart). Allocates nothing (C93, Duet
    /// D-94): the cell index and fractions live in fixed-size arrays.
    pub fn eval(&self, x: &[f64]) -> Option<f64> {
        let nd = self.axes.len();
        assert_eq!(x.len(), nd);
        if nd > MAX_DIMS {
            return None;
        }
        // Per axis: the weights of the lower and the upper node, and the step
        // of one node in `values`; `first` is the lowest corner of the cell.
        let mut weight = [[0.0f64; 2]; MAX_DIMS];
        let mut stride = [0usize; MAX_DIMS];
        let mut first = 0;
        for d in 0..nd {
            let a = &self.axes[d];
            if x[d] < a[0] || x[d] > a[a.len() - 1] {
                return None;
            }
            let mut i = 0;
            while i + 2 < a.len() && x[d] >= a[i + 1] {
                i += 1;
            }
            let t = (x[d] - a[i]) / (a[i + 1] - a[i]);
            weight[d] = [1.0 - t, t];
            first = first * a.len() + i;
        }
        let mut step = 1;
        for d in (0..nd).rev() {
            stride[d] = step;
            step *= self.axes[d].len();
        }
        // The weight of a corner is the product over the axes in order. Corners
        // that differ only in the later axes share the product of the first
        // ones, so those products are formed once (C48).
        let shared = nd.min(SHARED_DIMS);
        let mut start = [(1.0f64, first); 1 << SHARED_DIMS];
        for d in 0..shared {
            for c in 0..1usize << d {
                let (w, k) = start[c];
                start[c] = (w * weight[d][0], k);
                start[c + (1 << d)] = (w * weight[d][1], k + stride[d]);
            }
        }
        let mut sum = 0.0;
        for later in 0..1usize << (nd - shared) {
            for &(mut w, mut k) in &start[..1 << shared] {
                for d in shared..nd {
                    let upper = later >> (d - shared) & 1;
                    w *= weight[d][upper];
                    k += upper * stride[d];
                }
                if w != 0.0 {
                    sum += w * self.values[k];
                }
            }
        }
        Some(sum)
    }

    /// Checked `eval`: Err for more than `MAX_DIMS` axes, a coordinate count
    /// that differs from the axis count, or a NaN or infinite coordinate
    /// (none panics; C113 rule: a public API returns an error for illegal
    /// input, Duet D-94 review 1 R1); Ok(None) for a finite coordinate
    /// outside the table, Ok(Some(value)) inside. `eval` itself is unchanged
    /// and still returns Some(NaN) for a NaN coordinate, so it stays
    /// bit-identical to the previous implementation.
    pub fn try_eval(&self, x: &[f64]) -> Result<Option<f64>, InputError> {
        if self.axes.len() > MAX_DIMS {
            return Err(InputError::OutOfDomain("axes"));
        }
        if x.len() != self.axes.len() {
            return Err(InputError::OutOfDomain("x"));
        }
        if x.iter().any(|v| !v.is_finite()) {
            return Err(InputError::OutOfDomain("x"));
        }
        Ok(self.eval(x))
    }
}
