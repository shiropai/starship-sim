//! Pseudo-arclength continuation for small nonlinear systems (supervisor
//! rulings 5 and 6). n unknowns, n − 1 equations: the solution set is a curve,
//! followed with an Euler predictor along the unit tangent and a Newton
//! corrector on the equations plus the arclength condition. Folds (turning
//! points) and crossings of loop gain 1 are passed without trouble, which a
//! natural-parameter continuation cannot do.

/// Dense linear solve with partial pivoting; `None` if singular.
pub fn lin_solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let piv = (c..n).max_by(|&i, &k| a[i][c].abs().partial_cmp(&a[k][c].abs()).unwrap_or(core::cmp::Ordering::Equal))?;
        if a[piv][c] == 0.0 || !a[piv][c].is_finite() {
            return None;
        }
        a.swap(c, piv);
        b.swap(c, piv);
        for r in 0..n {
            if r != c {
                let f = a[r][c] / a[c][c];
                for k in c..n {
                    a[r][k] -= f * a[c][k];
                }
                b[r] -= f * b[c];
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// Forward-difference Jacobian (step 1e−7 in each unknown; the unknowns are
/// logarithms or ratios of order 1).
pub fn jacobian<E>(f: &impl Fn(&[f64]) -> Result<Vec<f64>, E>, y: &[f64]) -> Result<Vec<Vec<f64>>, E> {
    let r0 = f(y)?;
    let mut j = vec![vec![0.0; y.len()]; r0.len()];
    for k in 0..y.len() {
        let h = 1e-7;
        let mut yy = y.to_vec();
        yy[k] += h;
        let r1 = f(&yy)?;
        for i in 0..r0.len() {
            j[i][k] = (r1[i] - r0[i]) / h;
        }
    }
    Ok(j)
}

/// Unit tangent of the curve at `y`, oriented like `prev`.
pub fn tangent<E>(f: &impl Fn(&[f64]) -> Result<Vec<f64>, E>, y: &[f64], prev: &[f64]) -> Result<Option<Vec<f64>>, E> {
    let mut a = jacobian(f, y)?;
    a.push(prev.to_vec());
    let mut rhs = vec![0.0; y.len()];
    rhs[y.len() - 1] = 1.0;
    Ok(lin_solve(a, rhs).map(|t| {
        let n = t.iter().map(|x| x * x).sum::<f64>().sqrt();
        t.iter().map(|x| x / n).collect()
    }))
}

/// Newton corrector: solve f(y) = 0 together with c·(y − y_ref) = 0.
/// Converged when the largest update is below 1e−11.
pub fn correct<E>(f: &impl Fn(&[f64]) -> Result<Vec<f64>, E>, y_ref: &[f64], c: &[f64]) -> Option<Vec<f64>> {
    let mut y = y_ref.to_vec();
    for _ in 0..30 {
        let r = f(&y).ok()?;
        let mut a = jacobian(f, &y).ok()?;
        a.push(c.to_vec());
        let mut rhs: Vec<f64> = r.iter().map(|x| -x).collect();
        rhs.push(-(0..y.len()).map(|k| c[k] * (y[k] - y_ref[k])).sum::<f64>());
        let dx = lin_solve(a, rhs)?;
        y.iter_mut().zip(&dx).for_each(|(a, b)| *a += b);
        if dx.iter().fold(0.0f64, |m, x| m.max(x.abs())) < 1e-11 {
            return Some(y);
        }
    }
    None
}

/// Follow the curve from `y0` in the direction of `t0`. `visit(prev, next,
/// tangent)` sees every accepted step and returns false to stop. The step
/// grows by 1.3 after success up to `ds_max(y)` and halves on failure; the
/// walk ends (returns false) when the step falls below 1e−9 or after
/// `max_steps`.
pub fn follow<E>(
    f: &impl Fn(&[f64]) -> Result<Vec<f64>, E>,
    y0: &[f64],
    t0: &[f64],
    ds0: f64,
    ds_max: impl Fn(&[f64]) -> f64,
    max_steps: usize,
    mut visit: impl FnMut(&[f64], &[f64], &[f64]) -> bool,
) -> bool {
    let (mut y, mut tprev, mut ds) = (y0.to_vec(), t0.to_vec(), ds0);
    for _ in 0..max_steps {
        let t = match tangent(f, &y, &tprev) {
            Ok(Some(t)) => t,
            _ => return false,
        };
        loop {
            let yp: Vec<f64> = y.iter().zip(&t).map(|(a, b)| a + ds * b).collect();
            if let Some(yn) = correct(f, &yp, &t) {
                if !visit(&y, &yn, &t) {
                    return true;
                }
                y = yn;
                break;
            }
            ds *= 0.5;
            if ds < 1e-9 {
                return false;
            }
        }
        tprev = t;
        ds = (ds * 1.3).min(ds_max(&y));
    }
    false
}
