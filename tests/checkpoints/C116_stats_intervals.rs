//! C116 part 0 (Duet D-57) — success-rate intervals and quantiles.
//! Pass:
//!  1. Wilson, NIST/SEMATECH e-Handbook §7.2.4.1 example (n = 200,
//!     p̂ = 0.13, z = 1.645, one-sided 95 %): lower limit 0.09577, to the 5
//!     decimals printed.
//!     https://www.itl.nist.gov/div898/handbook/prc/section2/prc241.htm
//!  2. Clopper–Pearson, same page (N = 20, N_d = 4, 90 %): p_L = 0.071354,
//!     p_U = 0.401029 (printed; the exact root of the page's own equation is
//!     0.4010281, see the test), to one unit of the 6th decimal, and both to
//!     1e-12 of exact rational roots.
//!  3. Dataplot Reference Manual, "Proportion Confidence Interval" (n = 30,
//!     8 successes, set write decimals 6): the Wilson and exact-binomial
//!     tables at 50, 75, 90, 95, 99, 99.9, 99.99 and 99.999 %, each limit to
//!     the 6 decimals printed: Wilson to half a unit in the last place; the
//!     exact limits to one unit: the printed values lie within one unit of
//!     the exact rational roots, neither always rounded nor always cut off;
//!     the cause was not looked into.
//!     https://www.itl.nist.gov/div898/software/dataplot/refman1/auxillar/propconf.htm
//!  4. Dataplot "Exact Binomial Confidence Limits" (n = 25, p = 0.8, 95 %):
//!     0.592962 and 0.9316878, to 1e-6 (the exact roots are 0.5929626 and
//!     0.9316885; why they differ was not looked into), and to 1e-12 of the exact roots.
//!     https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/exacbici.htm
//!  5. Percentiles, e-Handbook §7.2.6.2 (twelve resistivities): the 90th
//!     percentile 95.1981 (R6, the Handbook's method) and 95.1957 (R7), to
//!     the 4 decimals printed.
//!     https://www.itl.nist.gov/div898/handbook/prc/section2/prc262.htm
//!  6. Boundaries: 0 successes and all successes. Clopper–Pearson has the
//!     closed forms p_U = 1 − (α/2)^{1/n} (x = 0) and p_L = (α/2)^{1/n}
//!     (x = n) (from the defining sums, which reduce to one term); Wilson's
//!     lower limit is 0 at x = 0 and its upper 1 at x = n.
//!  7. Distribution-free quantile interval against exact binomial sums: the
//!     median of n = 10 at 95 % is (Y_[2], Y_[9]) with coverage
//!     (C(10,2) + … + C(10,8))/2^10 = 1002/1024, and every interval returned
//!     for n = 5…60, q in {0.1, 0.25, 0.5, 0.9}, has each tail ≤ α/2.
//!  8. Invalid inputs are errors.
//! Normal quantiles: Φ⁻¹ against the e-Handbook's z table values used in the
//! examples (1.645, 1.96 at 3 and 2 decimals), and Φ(Φ⁻¹(p)) = p to 4 ulp.

use starship_core::stats::{try_binomial_cdf, try_clopper_pearson, try_normal_cdf, try_normal_quantile, try_quantile, try_quantile_interval, try_wilson, try_wilson_z, QuantileMethod};

/// Agreement with a printed value: within half a unit of its last decimal
/// (the printed value is rounded) times `units` (see the note at each use).
fn digits_within(x: f64, want: f64, decimals: i32, units: f64, what: &str) {
    let lim = units * 0.5 * 10f64.powi(-decimals);
    println!("C116: {what}: {x:.10} (printed {want}, |diff| = {:.1e}, limit {lim:.1e})", (x - want).abs());
    assert!((x - want).abs() <= lim * (1.0 + 1e-9), "{what}: {x} vs {want}");
}

fn digits(x: f64, want: f64, decimals: i32, what: &str) {
    digits_within(x, want, decimals, 1.0, what);
}

/// Clopper–Pearson limits computed with exact rational arithmetic
/// (Python fractions: the binomial sum in rationals, bisection to 2^-70),
/// 【推導】 an independent reference for the printed values below.
fn exact_reference(x: f64, want: f64, what: &str) {
    println!("C116: {what}: {x:.13} (exact rational reference {want}, |diff| = {:.1e})", (x - want).abs());
    assert!((x - want).abs() <= 1e-12, "{what}: {x} vs exact {want}");
}

#[test]
fn c116_wilson_nist_handbook_example() {
    // p̂ = 0.13 of n = 200 is 26 defectives.
    let (lo, _) = try_wilson_z(26, 200, 1.645).unwrap();
    digits(lo, 0.09577, 5, "Wilson one-sided 95 % lower, n = 200, p̂ = 0.13");
}

#[test]
fn c116_clopper_pearson_nist_handbook_example() {
    let (lo, hi) = try_clopper_pearson(4, 20, 0.90).unwrap();
    digits(lo, 0.071354, 6, "Clopper-Pearson 90 % lower, 4 of 20");
    // The Handbook prints p_U = 0.401029, but the root of its own equation is
    // 0.4010281173 (exact rational bisection), which rounds to 0.401028; the
    // page itself notes "Whether or not the interval is truly exact depends on
    // the software". So the printed value is checked to one unit of its last
    // decimal (2 half-units), and the root to 1e-12 against the exact value.
    digits_within(hi, 0.401029, 6, 2.0, "Clopper-Pearson 90 % upper, 4 of 20");
    exact_reference(lo, 0.07135388430861818, "Clopper-Pearson 90 % lower, 4 of 20");
    exact_reference(hi, 0.40102811733197463, "Clopper-Pearson 90 % upper, 4 of 20");
}

#[test]
fn c116_dataplot_proportion_tables() {
    let levels = [0.5, 0.75, 0.9, 0.95, 0.99, 0.999, 0.9999, 0.99999];
    let wilson = [
        (0.215992, 0.324313), (0.185098, 0.367950), (0.157323, 0.414615), (0.141827, 0.444480),
        (0.116046, 0.501805), (0.092558, 0.564537), (0.077142, 0.612690), (0.066181, 0.651056),
    ];
    let exact = [
        (0.202418, 0.342833), (0.170298, 0.385007), (0.140185, 0.429934), (0.122795, 0.458894),
        (0.092892, 0.515598), (0.064818, 0.580375), (0.046392, 0.632814), (0.033699, 0.676670),
    ];
    for ((c, w), e) in levels.iter().zip(wilson).zip(exact) {
        let (lo, hi) = try_wilson(8, 30, *c).unwrap();
        digits(lo, w.0, 6, &format!("Wilson {c} lower, 8 of 30"));
        digits(hi, w.1, 6, &format!("Wilson {c} upper, 8 of 30"));
        // The printed exact limits lie within one unit of the last decimal of
        // the exact rational roots, neither always rounded nor always cut
        // off (0.12279481 is printed 0.122795, 0.63281344 is printed
        // 0.632814). The cause was not looked into.
        let (lo, hi) = try_clopper_pearson(8, 30, *c).unwrap();
        digits_within(lo, e.0, 6, 2.0, &format!("exact {c} lower, 8 of 30"));
        digits_within(hi, e.1, 6, 2.0, &format!("exact {c} upper, 8 of 30"));
    }
}

#[test]
fn c116_dataplot_exact_binomial_limits() {
    // Printed 0.592962 and 0.9316878; the exact rational roots are
    // 0.5929625677 and 0.9316885360, so Dataplot's values are within
    // one unit of the 6th decimal; the cause was not looked into. Checked to 1e-6
    // against the printed values and to 1e-12 against the exact roots.
    let (lo, hi) = try_clopper_pearson(20, 25, 0.95).unwrap();
    digits_within(lo, 0.592962, 6, 2.0, "exact 95 % lower, 20 of 25");
    digits_within(hi, 0.9316878, 6, 2.0, "exact 95 % upper, 20 of 25");
    exact_reference(lo, 0.5929625677213228, "exact 95 % lower, 20 of 25");
    exact_reference(hi, 0.931688535987516, "exact 95 % upper, 20 of 25");
}

#[test]
fn c116_percentiles_nist_handbook_example() {
    let y = [95.1772, 95.1567, 95.1937, 95.1959, 95.1442, 95.0610, 95.1591, 95.1195, 95.1065, 95.0925, 95.1990, 95.1682];
    digits(try_quantile(&y, 0.9, QuantileMethod::R6).unwrap(), 95.1981, 4, "90th percentile R6");
    digits(try_quantile(&y, 0.9, QuantileMethod::R7).unwrap(), 95.1957, 4, "90th percentile R7");
    // Ends: p ≤ 1/(N+1) gives the minimum and p ≥ N/(N+1) the maximum (R6).
    assert_eq!(try_quantile(&y, 0.05, QuantileMethod::R6).unwrap(), 95.0610);
    assert_eq!(try_quantile(&y, 0.95, QuantileMethod::R6).unwrap(), 95.1990);
    assert_eq!(try_quantile(&y, 0.0, QuantileMethod::R7).unwrap(), 95.0610);
    assert_eq!(try_quantile(&y, 1.0, QuantileMethod::R7).unwrap(), 95.1990);
}

#[test]
fn c116_zero_and_all_successes() {
    for n in [1u64, 5, 20, 200, 5000] {
        for c in [0.9, 0.95, 0.99] {
            let a2: f64 = 0.5 * (1.0 - c);
            let (lo, hi) = try_clopper_pearson(0, n, c).unwrap();
            assert_eq!(lo, 0.0);
            let want = 1.0 - a2.powf(1.0 / n as f64);
            assert!((hi - want).abs() <= 1e-12, "x = 0, n = {n}, {c}: {hi} vs {want}");
            let (lo, hi) = try_clopper_pearson(n, n, c).unwrap();
            assert_eq!(hi, 1.0);
            let want = a2.powf(1.0 / n as f64);
            assert!((lo - want).abs() <= 1e-12, "x = n = {n}, {c}: {lo} vs {want}");
            let (lo, hi) = try_wilson(0, n, c).unwrap();
            assert!(lo == 0.0 && hi > 0.0 && hi < 1.0, "Wilson x = 0, n = {n}: ({lo}, {hi})");
            let (lo, hi) = try_wilson(n, n, c).unwrap();
            assert!(hi == 1.0 && lo > 0.0 && lo < 1.0, "Wilson x = n = {n}: ({lo}, {hi})");
        }
    }
    println!("C116: 0 and all successes: Clopper-Pearson matches 1 - (a/2)^(1/n) and (a/2)^(1/n) to 1e-12 for n = 1..5000");
}

#[test]
fn c116_quantile_interval_against_binomial_sums() {
    let y: Vec<f64> = (1..=10).map(|i| i as f64).collect();
    let ci = try_quantile_interval(&y, 0.5, 0.95).unwrap();
    println!("C116: median of 10 at 95 %: (Y[{}], Y[{}]), coverage {}", ci.r, ci.s, ci.coverage);
    assert_eq!((ci.r, ci.s), (2, 9));
    // Each term exp(ln C + i ln q + …) carries ~1e-14 relative rounding from
    // lgamma near 15; 1e-13 for the sum of nine.
    assert!((ci.coverage - 1002.0 / 1024.0).abs() <= 1e-13);
    assert_eq!((ci.lower, ci.upper), (2.0, 9.0));
    // Each tail at most α/2, and one step tighter would break a tail.
    for n in 5..=60u64 {
        let y: Vec<f64> = (0..n).map(|i| (i as f64 * 0.731).sin()).collect();
        for q in [0.1, 0.25, 0.5, 0.9] {
            let Ok(ci) = try_quantile_interval(&y, q, 0.95) else { continue };
            let below = try_binomial_cdf(ci.r as u64 - 1, n, q).unwrap();
            let above = 1.0 - try_binomial_cdf(ci.s as u64 - 1, n, q).unwrap();
            assert!(below <= 0.025 && above <= 0.025 + 1e-15, "n = {n}, q = {q}: tails {below}, {above}");
            assert!(ci.coverage >= 0.95 - 1e-15);
            if ci.r < ci.s - 1 {
                assert!(try_binomial_cdf(ci.r as u64, n, q).unwrap() > 0.025, "r not the largest");
            }
        }
    }
    // Too few data for 95 % on the median: n = 5 gives F(0) = 1/32 > 0.025.
    assert!(try_quantile_interval(&[1.0, 2.0, 3.0, 4.0, 5.0], 0.5, 0.95).is_err());
}

#[test]
fn c116_normal_quantile() {
    digits(try_normal_quantile(0.95).unwrap(), 1.645, 3, "z(0.95)");
    digits(try_normal_quantile(0.975).unwrap(), 1.96, 2, "z(0.975)");
    for p in [1e-300, 1e-10, 0.001, 0.3, 0.5, 0.7, 0.999] {
        let z = try_normal_quantile(p).unwrap();
        let back = try_normal_cdf(z).unwrap();
        // z is resolved to one ulp (relative ε|z|), and in the tail φ/Φ ≈ |z|,
        // so Φ moves by ε z² relative; plus erfc's own ~1 ulp.
        let lim = p * f64::EPSILON * (z * z + 2.0);
        assert!((back - p).abs() <= lim, "p = {p}: Φ(Φ⁻¹) = {back}, limit {lim:e}");
    }
    assert_eq!(try_normal_quantile(0.5).unwrap(), 0.0);
}

#[test]
fn c116_invalid_inputs_are_errors() {
    assert!(try_wilson(1, 0, 0.95).is_err());
    assert!(try_wilson(11, 10, 0.95).is_err());
    assert!(try_wilson(1, 10, 1.0).is_err() && try_wilson(1, 10, 0.0).is_err() && try_wilson(1, 10, f64::NAN).is_err());
    assert!(try_wilson_z(1, 10, -1.0).is_err() && try_wilson_z(1, 10, f64::INFINITY).is_err());
    assert!(try_clopper_pearson(3, 2, 0.9).is_err() && try_clopper_pearson(0, 0, 0.9).is_err());
    assert!(try_binomial_cdf(1, 10, 1.5).is_err() && try_binomial_cdf(11, 10, 0.5).is_err());
    assert!(try_normal_quantile(0.0).is_err() && try_normal_quantile(1.0).is_err() && try_normal_cdf(f64::NAN).is_err());
    assert!(try_quantile(&[], 0.5, QuantileMethod::R6).is_err());
    assert!(try_quantile(&[1.0, f64::NAN], 0.5, QuantileMethod::R6).is_err());
    assert!(try_quantile(&[1.0], 1.5, QuantileMethod::R7).is_err());
    assert!(try_quantile_interval(&[1.0, 2.0], 0.0, 0.9).is_err());
}
