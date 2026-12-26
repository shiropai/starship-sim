// Least squares with simple bounds, for the calibration tests (C28).
//
// Levenberg–Marquardt on the free parameters. A parameter is held at a bound
// only while the gradient pushes it outwards, and is released as soon as it
// does not (active set). A step is projected into the box and accepted only if
// the sum of squares falls, so clipping one parameter cannot carry the others
// to a worse point.
//
// Last digits: a model integrated with fixed time steps has tiny jumps in its
// slope wherever a step crosses the knot of a table. Within
// `NEAR` of the minimum they hide the fall of the sum of squares, so there the
// undamped step is taken as long as it shortens the step that remains (with a
// large residual the shortening is only linear). The condition for `converged` is the same.

/// Largest undamped step, in units of `Bounds::scale`, at which a point counts
/// as a minimum. Fixed before the first run.
pub const STEP_TOLERANCE: f64 = 1e-4;
/// Largest undamped step [scaled] and rise of the sum of squares (relative) in
/// that last phase.
const NEAR: f64 = 1e-2;
const NEAR_RISE: f64 = 1e-6;
const SHORTENING: f64 = 0.95;
const MAX_ITERATIONS: usize = 200;
const DAMPING: [f64; 3] = [1e-3, 1e-12, 1e12]; // start, least, most
/// Damping of a parameter without effect, relative to the largest column.
const ZERO_COLUMN: f64 = 1e-3;
/// Difference step for the Jacobian, in units of `Bounds::scale`; wide enough
/// to average over those jumps.
const DIFFERENCE: f64 = 1e-2;

pub struct Bounds {
    pub low: Vec<f64>,
    pub high: Vec<f64>,
    /// Typical size of a change of each parameter.
    pub scale: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct Fit {
    pub x: Vec<f64>,
    pub residual: Vec<f64>,
    /// ∂r/∂x times the scale, one column per parameter.
    pub jacobian: Vec<Vec<f64>>,
    /// Held at a bound, the gradient pointing outwards.
    pub at_bound: Vec<bool>,
    /// Largest undamped step of the free parameters, scaled.
    pub last_step: f64,
    pub converged: bool,
}

pub fn sum_of_squares(r: &[f64]) -> f64 {
    r.iter().map(|x| x * x).sum()
}

pub fn root_mean_square(r: &[f64]) -> f64 {
    (sum_of_squares(r) / r.len() as f64).sqrt()
}

/// Gaussian elimination with partial pivoting.
pub fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let p = (i..n).max_by(|x, y| a[*x][i].abs().partial_cmp(&a[*y][i].abs()).unwrap()).unwrap();
        a.swap(i, p);
        b.swap(i, p);
        for k in i + 1..n {
            let f = a[k][i] / a[i][i];
            for j in i..n {
                a[k][j] -= f * a[i][j];
            }
            b[k] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (b[i] - (i + 1..n).map(|j| a[i][j] * x[j]).sum::<f64>()) / a[i][i];
    }
    x
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// JᵀJ over the chosen columns.
pub fn normal_matrix(jacobian: &[Vec<f64>], columns: &[usize]) -> Vec<Vec<f64>> {
    columns.iter().map(|&i| columns.iter().map(|&j| dot(&jacobian[i], &jacobian[j])).collect()).collect()
}

/// Central differences, one-sided where a bound is in the way.
fn jacobian(f: &impl Fn(&[f64]) -> Option<Vec<f64>>, x: &[f64], b: &Bounds) -> Option<Vec<Vec<f64>>> {
    (0..x.len())
        .map(|j| {
            let at = |v: f64| {
                let mut q = x.to_vec();
                q[j] = v;
                f(&q)
            };
            let h = DIFFERENCE * b.scale[j];
            let (lo, hi) = ((x[j] - h).max(b.low[j]), (x[j] + h).min(b.high[j]));
            let (r0, r1) = (at(lo)?, at(hi)?);
            Some(r1.iter().zip(&r0).map(|(p, m)| (p - m) / (hi - lo) * b.scale[j]).collect())
        })
        .collect()
}

/// Step of the free parameters [scaled], zero for the held ones.
fn step(jacobian: &[Vec<f64>], residual: &[f64], held: &[bool], damping: f64) -> Vec<f64> {
    let free: Vec<usize> = (0..held.len()).filter(|&i| !held[i]).collect();
    let mut a = normal_matrix(jacobian, &free);
    let largest = (0..free.len()).map(|i| a[i][i]).fold(0.0, f64::max);
    for (i, row) in a.iter_mut().enumerate() {
        // The second part moves on where a parameter has no effect (zero
        // column); with no damping such a point stays singular.
        row[i] += damping * (row[i] + ZERO_COLUMN * largest);
    }
    let dx = solve(a, free.iter().map(|&i| -dot(&jacobian[i], residual)).collect());
    let mut out = vec![0.0; held.len()];
    for (&i, d) in free.iter().zip(dx) {
        out[i] = d;
    }
    out
}

/// None when the model cannot be evaluated at the start.
pub fn fit(f: impl Fn(&[f64]) -> Option<Vec<f64>>, start: &[f64], b: &Bounds) -> Option<Fit> {
    let n = start.len();
    let clip = |x: Vec<f64>| -> Vec<f64> { (0..n).map(|i| x[i].clamp(b.low[i], b.high[i])).collect() };
    let mut x = clip(start.to_vec());
    let mut residual = f(&x)?;
    let mut damping = DAMPING[0];
    for _ in 0..MAX_ITERATIONS {
        let point = examine(&f, x.clone(), residual.clone(), b)?;
        if point.converged {
            return Some(point);
        }
        if point.last_step < NEAR {
            if let Some(next) = refine(&f, &point, b) {
                (x, residual) = (next.x, next.residual);
                continue;
            }
            // Refused where one of those jumps lies between the two points:
            // damped steps, each of which must lower the sum of squares, go on.
        }
        // More damping until the sum of squares falls.
        let accepted = loop {
            let dx = step(&point.jacobian, &residual, &point.at_bound, damping);
            let trial = clip((0..n).map(|i| x[i] + dx[i] * b.scale[i]).collect());
            match f(&trial) {
                Some(r) if sum_of_squares(&r) < sum_of_squares(&residual) => break Some((trial, r)),
                _ if damping >= DAMPING[2] => break None,
                _ => damping *= 10.0,
            }
        };
        let Some((next, r)) = accepted else { return Some(point) };
        (x, residual) = (next, r);
        damping = (0.1 * damping).max(DAMPING[1]);
    }
    examine(&f, x, residual, b)
}

/// The undamped step, if it shortens the step that remains.
fn refine(f: &impl Fn(&[f64]) -> Option<Vec<f64>>, point: &Fit, b: &Bounds) -> Option<Fit> {
    let dx = step(&point.jacobian, &point.residual, &point.at_bound, 0.0);
    let x: Vec<f64> = (0..dx.len()).map(|i| (point.x[i] + dx[i] * b.scale[i]).clamp(b.low[i], b.high[i])).collect();
    let r = f(&x)?;
    let level = sum_of_squares(&r) <= sum_of_squares(&point.residual) * (1.0 + NEAR_RISE);
    examine(f, x, r, b).filter(|next| level && next.last_step < SHORTENING * point.last_step)
}

/// The conditions of a minimum at `x`: parameters at a bound are held there by
/// the gradient, and the undamped step of the others is negligible.
pub fn examine(f: &impl Fn(&[f64]) -> Option<Vec<f64>>, x: Vec<f64>, residual: Vec<f64>, b: &Bounds) -> Option<Fit> {
    let jacobian = jacobian(f, &x, b)?;
    let at_bound: Vec<bool> = (0..x.len())
        .map(|i| {
            let slope = dot(&jacobian[i], &residual);
            (x[i] <= b.low[i] && slope > 0.0) || (x[i] >= b.high[i] && slope < 0.0)
        })
        .collect();
    let last_step = step(&jacobian, &residual, &at_bound, 0.0).iter().map(|d| if d.is_nan() { f64::INFINITY } else { d.abs() }).fold(0.0, f64::max);
    Some(Fit { converged: last_step < STEP_TOLERANCE, x, residual, jacobian, at_bound, last_step })
}
