//! Success-rate intervals and quantiles (C116 part 0, Duet D-57).
//!
//! Sources:
//! - Wilson interval: NIST/SEMATECH e-Handbook of Statistical Methods,
//!   §7.2.4.1 "Confidence intervals" (https://www.itl.nist.gov/div898/handbook/prc/section2/prc241.htm):
//!   U.L., L.L. = (p̂ + z²/2n ± z √(p̂(1 − p̂)/n + z²/4n²)) / (1 + z²/n),
//!   with z = z_{1−α/2} (two-sided) or z_α (one-sided).
//! - Clopper–Pearson ("exact") interval: same page, "Exact Intervals for
//!   Small Numbers of Failures": Σ_{k=0}^{N_d} C(N,k) p_U^k (1 − p_U)^{N−k} = α/2
//!   and Σ_{k=0}^{N_d−1} C(N,k) p_L^k (1 − p_L)^{N−k} = 1 − α/2.
//! - Sample quantiles: e-Handbook §7.2.6.2 "Percentiles"
//!   (https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm):
//!   p(N + 1) = k + d (Hyndman–Fan R6, the Handbook's default) or
//!   1 + p(N − 1) = k + d (R7), Y_(p) = Y_[k] + d (Y_[k+1] − Y_[k]), clamped
//!   to Y_[1] and Y_[N].
//! - Distribution-free quantile interval 【推導】: for a continuous
//!   distribution the number B of observations below the q-quantile ξ_q is
//!   Binomial(n, q), so P(Y_[r] ≤ ξ_q < Y_[s]) = P(r ≤ B ≤ s − 1)
//!   = F(s − 1) − F(r − 1), F the binomial CDF. r is the largest index with
//!   F(r − 1) ≤ α/2 and s the smallest with F(s − 1) ≥ 1 − α/2, so each tail
//!   is at most α/2 and the coverage, returned exactly, is at least 1 − α.
//!   (The order-statistic construction is textbook material; no worked
//!   example with reproducible numbers was found on the e-Handbook or
//!   Dataplot pages, so C116 checks it against exact binomial sums.)
//!
//! Numerics: Φ(z) = erfc(−z/√2)/2 with libm's erfc (FreeBSD msun port);
//! Φ⁻¹ and the Clopper–Pearson limits are found by bisection run until the
//! midpoint no longer differs from an end (the full f64 resolution, no
//! tolerance constant). The binomial terms are formed in log space with
//! libm's lgamma, so n up to millions stays finite.

use crate::check::InputError;
use core::f64::consts::FRAC_1_SQRT_2;

fn finite(name: &'static str, x: f64) -> Result<f64, InputError> {
    if x.is_finite() { Ok(x) } else { Err(InputError::NotFinite(name)) }
}

/// A probability strictly inside (0, 1).
fn open_unit(name: &'static str, x: f64) -> Result<f64, InputError> {
    finite(name, x)?;
    if x > 0.0 && x < 1.0 { Ok(x) } else { Err(InputError::OutOfDomain(name)) }
}

/// Standard normal CDF Φ(z) = erfc(−z/√2)/2.
pub fn try_normal_cdf(z: f64) -> Result<f64, InputError> {
    if z.is_nan() {
        return Err(InputError::NotFinite("z"));
    }
    Ok(0.5 * libm::erfc(-z * FRAC_1_SQRT_2))
}

/// Bisection of a monotone `f` on [lo, hi] for f(x) = target, run until the
/// midpoint equals an end. `increasing` says which way f goes.
fn bisect<F: Fn(f64) -> f64>(mut lo: f64, mut hi: f64, target: f64, increasing: bool, f: F) -> f64 {
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            return mid;
        }
        let v = f(mid);
        if v == target {
            return mid;
        }
        let below = v < target;
        if below == increasing {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

/// Φ⁻¹(p) for 0 < p < 1, by bisection on [`try_normal_cdf`].
pub fn try_normal_quantile(p: f64) -> Result<f64, InputError> {
    open_unit("p", p)?;
    let (mut lo, mut hi) = (-1.0f64, 1.0f64);
    while 0.5 * libm::erfc(-lo * FRAC_1_SQRT_2) > p {
        lo *= 2.0;
    }
    while 0.5 * libm::erfc(-hi * FRAC_1_SQRT_2) < p {
        hi *= 2.0;
    }
    Ok(bisect(lo, hi, p, true, |z| 0.5 * libm::erfc(-z * FRAC_1_SQRT_2)))
}

fn check_counts(x: u64, n: u64) -> Result<(), InputError> {
    if n == 0 {
        return Err(InputError::OutOfDomain("n = 0"));
    }
    if x > n {
        return Err(InputError::OutOfDomain("successes > n"));
    }
    Ok(())
}

/// Binomial CDF F(k; n, p) = Σ_{i=0}^{k} C(n,i) p^i (1 − p)^{n−i}, p in [0, 1].
pub fn try_binomial_cdf(k: u64, n: u64, p: f64) -> Result<f64, InputError> {
    finite("p", p)?;
    if !(0.0..=1.0).contains(&p) {
        return Err(InputError::OutOfDomain("p"));
    }
    if k > n {
        return Err(InputError::OutOfDomain("k > n"));
    }
    Ok(binom_cdf(k, n, p))
}

fn binom_cdf(k: u64, n: u64, p: f64) -> f64 {
    if k >= n || p <= 0.0 {
        return 1.0;
    }
    if p >= 1.0 {
        return 0.0;
    }
    let nf = n as f64;
    let (lp, lq) = (libm::log(p), libm::log1p(-p));
    let lgn = libm::lgamma(nf + 1.0);
    let mut s = 0.0;
    for i in 0..=k {
        let fi = i as f64;
        let lc = lgn - libm::lgamma(fi + 1.0) - libm::lgamma(nf - fi + 1.0);
        s += libm::exp(lc + fi * lp + (nf - fi) * lq);
    }
    s.min(1.0)
}

/// Wilson interval for `x` successes in `n` trials with the normal variate
/// `z` > 0: (lower, upper) as in e-Handbook §7.2.4.1 (lower with −z).
pub fn try_wilson_z(x: u64, n: u64, z: f64) -> Result<(f64, f64), InputError> {
    check_counts(x, n)?;
    finite("z", z)?;
    if !(z > 0.0) {
        return Err(InputError::OutOfDomain("z"));
    }
    let nf = n as f64;
    let ph = x as f64 / nf;
    let z2 = z * z;
    let centre = ph + z2 / (2.0 * nf);
    let half = z * (ph * (1.0 - ph) / nf + z2 / (2.0 * 2.0 * nf * nf)).sqrt();
    let den = 1.0 + z2 / nf;
    // At x = 0 the lower limit is exactly 0 (centre = half), and at x = n
    // the upper is exactly 1; rounding would leave ~1e-17 there.
    let lo = if x == 0 { 0.0 } else { ((centre - half) / den).max(0.0) };
    let hi = if x == n { 1.0 } else { ((centre + half) / den).min(1.0) };
    if lo.is_finite() && hi.is_finite() { Ok((lo, hi)) } else { Err(InputError::NonFiniteResult("wilson")) }
}

/// Two-sided Wilson interval at confidence `level` (0 < level < 1).
pub fn try_wilson(x: u64, n: u64, level: f64) -> Result<(f64, f64), InputError> {
    open_unit("level", level)?;
    let z = try_normal_quantile(1.0 - 0.5 * (1.0 - level))?;
    try_wilson_z(x, n, z)
}

/// Two-sided Clopper–Pearson interval at confidence `level`: p_L = 0 for
/// x = 0 and p_U = 1 for x = n.
pub fn try_clopper_pearson(x: u64, n: u64, level: f64) -> Result<(f64, f64), InputError> {
    check_counts(x, n)?;
    open_unit("level", level)?;
    let a2 = 0.5 * (1.0 - level);
    let lo = if x == 0 { 0.0 } else { bisect(0.0, 1.0, 1.0 - a2, false, |p| binom_cdf(x - 1, n, p)) };
    let hi = if x == n { 1.0 } else { bisect(0.0, 1.0, a2, false, |p| binom_cdf(x, n, p)) };
    Ok((lo, hi))
}

/// Which sample-quantile definition (Hyndman–Fan numbering, e-Handbook §7.2.6.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantileMethod {
    /// p(N + 1) = k + d — the e-Handbook's and Dataplot's default.
    R6,
    /// 1 + p(N − 1) = k + d — Excel's and R's default.
    R7,
}

fn sorted(data: &[f64]) -> Result<Vec<f64>, InputError> {
    if data.is_empty() {
        return Err(InputError::OutOfDomain("no data"));
    }
    if !data.iter().all(|x| x.is_finite()) {
        return Err(InputError::NotFinite("data"));
    }
    let mut y = data.to_vec();
    y.sort_by(|a, b| a.total_cmp(b));
    Ok(y)
}

/// Sample quantile Y_(p), 0 ≤ p ≤ 1, of `data` (any order).
pub fn try_quantile(data: &[f64], p: f64, method: QuantileMethod) -> Result<f64, InputError> {
    finite("p", p)?;
    if !(0.0..=1.0).contains(&p) {
        return Err(InputError::OutOfDomain("p"));
    }
    let y = sorted(data)?;
    let n = y.len() as f64;
    let pos = match method {
        QuantileMethod::R6 => p * (n + 1.0),
        QuantileMethod::R7 => 1.0 + p * (n - 1.0),
    };
    let k = pos.floor();
    let d = pos - k;
    if k < 1.0 {
        return Ok(y[0]);
    }
    if k >= n {
        return Ok(y[y.len() - 1]);
    }
    let i = k as usize; // 1-based k → y[k − 1], y[k]
    Ok(y[i - 1] + d * (y[i] - y[i - 1]))
}

/// Distribution-free interval for the q-quantile: order statistics Y_[r] and
/// Y_[s] (1-based) and the exact coverage P(r ≤ B ≤ s − 1), B ~ Bin(n, q).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuantileInterval {
    pub lower: f64,
    pub upper: f64,
    pub r: usize,
    pub s: usize,
    pub coverage: f64,
}

/// See the module notes. Too few data for the level is an error.
pub fn try_quantile_interval(data: &[f64], q: f64, level: f64) -> Result<QuantileInterval, InputError> {
    open_unit("q", q)?;
    open_unit("level", level)?;
    let y = sorted(data)?;
    let n = y.len() as u64;
    let a2 = 0.5 * (1.0 - level);
    // F(j) for j = 0..n−1; F(r − 1) ≤ α/2 for the largest r ≥ 1, F(s − 1) ≥ 1 − α/2 for the smallest s ≤ n.
    let f: Vec<f64> = (0..n).map(|j| binom_cdf(j, n, q)).collect();
    let r = (1..=n).rev().find(|&r| f[(r - 1) as usize] <= a2);
    let s = (1..=n).find(|&s| f[(s - 1) as usize] >= 1.0 - a2);
    let (Some(r), Some(s)) = (r, s) else {
        return Err(InputError::OutOfDomain("too few data for this level"));
    };
    if r >= s {
        return Err(InputError::OutOfDomain("too few data for this level"));
    }
    let coverage = f[(s - 1) as usize] - f[(r - 1) as usize];
    Ok(QuantileInterval { lower: y[(r - 1) as usize], upper: y[(s - 1) as usize], r: r as usize, s: s as usize, coverage })
}
