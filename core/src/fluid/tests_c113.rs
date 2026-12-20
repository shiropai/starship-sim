// C113 part 8 (Duet D-68): crate-internal tests for fluid::pipe,
// fluid::settling and fluid::slosh against independent solutions, measured
// pipe-friction data and analytic limits.
//
// The first item carries #[cfg(test)] on purpose: the C73 literal audit
// (tests/checkpoints/C73_first_principle.test.ts) reads only the text before
// the first "#[cfg(test)]" of a file, and this file is only compiled for
// tests (it is included from mod.rs with `#[cfg(test)] mod tests_c113;`).
//
// Sources
// -------
// * Nikuradse, J. (1933), "Strömungsgesetze in rauhen Rohren", VDI
//   Forschungsheft 361; English translation "Laws of Flow in Rough Pipes",
//   NACA TM 1292, November 1950 (NTRS 19930093938):
//   - eq. (2), p.10: laminar resistance λ = 64/Re;
//   - eq. (4), p.11: fully rough range λ = 1/(1.74 + 2 log10(r/k))²;
//   - table 7, p.36: measurements for r/k = 15, k = 0.16 cm, d = 4.82 cm;
//     the rows with log Re ≥ 5.5 (fully rough range) are copied below as
//     (log10 Re, log10(100 λ)), three printed decimals each.
//   k is the sand-grain size, the roughness that Colebrook's ε stands for
//   (ε/D = k/d = 1/(2 r/k)).
// * Abramson, H.N. (ed.) (1966), "The dynamic behavior of liquids in moving
//   containers", NASA SP-106, eq. 2.19 and the root ε₁ = 1.841, report p.22
//   (as cited in slosh.rs and C20).
// * Salzman, J.A. & Masica, W.J. (1967), NASA TN D-3789, eqs. (1), (2), (5),
//   (11) (as cited in settling.rs).
//
// Independent solution of the Colebrook equation 【推導】
// ------------------------------------------------------
// With x = 1/√f, a = ε/(3.7 D), b = 2.51/Re and κ = 2/ln 10 the equation is
// x = −κ ln(a + b x). Put y = a + b x and u = y/(bκ): then u + ln u = L with
// L = a/(bκ) − ln(bκ), so u is the Lambert W function written in log form,
// and x = −κ (ln(bκ) + ln u). The test solves u + ln u = L by Newton's
// method on u; the model instead starts from Swamee–Jain and runs Newton on x.
// The Moody chart (Moody 1944) is a plot of the Colebrook equation; no
// tabulated chart values with a page number were found 【找不到】, so the
// published comparison is with Nikuradse's measured values and laws above.
//
// Analytic limits 【推導】
// ------------------------
// * Slosh, SP-106 eq. 2.19, ω² = (g/a) ξ tanh(ξh/a): deep liquid gives
//   ω² = g ξ/a; shallow liquid gives ω² = g h (ξ/a)², the shallow-water wave
//   ω = k √(g h) with k = ξ/a, and 1 − z²/3 ≤ tanh z / z ≤ 1 bounds the gap.
// * ξ₁₁: first root of J₁′ = (J₀ − J₂)/2, with J_n from Bessel's integral
//   J_n(x) = (1/π) ∫₀^π cos(nτ − x sin τ) dτ by the trapezoidal rule (the
//   integrand extends to a smooth 2π-periodic even function, so the rule
//   converges faster than any power of the step).
// * Pendulum: small angles, θ = θ₀ e^{−ζωt}(cos ω_d t + ζ/√(1−ζ²) sin ω_d t),
//   ω_d = ω√(1−ζ²); large angles without damping, period
//   T = 2π / (ω · AGM(1, cos(θ₀/2))) (complete elliptic integral by the
//   arithmetic-geometric mean); constant lateral acceleration, equilibrium
//   tan θ = −a/g.
// * Reorientation, TN D-3789 eq. (2): V₀ = 0.48 √(aR) [1 − (0.84/Bo)^{Bo/4.7}]
//   tends to 0.48 √(aR) as Bo → ∞, and near Bo = 0.84 to
//   0.48 √(aR) (Bo − 0.84)/4.7 (derivative of the bracket at 0.84 is 1/4.7).
//   At fixed Bo and Weber number, every time in eqs. (1), (2), (5), (11)
//   scales as a^{−1/2} (Froude scaling).
//
// Tolerances are fixed before the runs and derived at each test. RK4
// convergence tests use the Richardson bound of D-67:
//   |y_fine − exact| ≤ S |y_coarse − y_fine| / (2⁴ − 1), S = 2 (chosen).
#[cfg(test)]
use super::pipe::{friction_factor, pressure_drop, NEWTON_STEPS, RE_LAMINAR};
use super::settling::reorientation::{settle_time, ullage_velocity, BO_CRIT};
use super::slosh::{first_mode_omega, xi11, SloshPendulum};
use crate::math::{atan2, cos, ln, log10, pow, sin};
use core::f64::consts::{LN_10, PI};

const EPS: f64 = f64::EPSILON;
const S: f64 = 2.0;

// ---------------------------------------------------------------------------
// Pipe friction

/// Colebrook by the log-form Lambert W (derivation above).
fn colebrook_lambert(re: f64, rr: f64) -> f64 {
    let kappa = 2.0 / LN_10;
    let a = rr / 3.7;
    let bk = 2.51 / re * kappa;
    let l = a / bk - ln(bk);
    // Newton on h(u) = u + ln u − L, h′ = 1 + 1/u, from u = L − ln L (L > 1 here).
    assert!(l > 1.0);
    let mut u = l - ln(l);
    for _ in 0..60 {
        let du = (u + ln(u) - l) / (1.0 + 1.0 / u);
        u -= du;
        if du.abs() <= 1e-17 * u {
            break;
        }
    }
    let x = -kappa * (ln(bk) + ln(u));
    1.0 / (x * x)
}

/// Swamee–Jain alone, for the counterexample (no Newton steps).
fn swamee_jain(re: f64, rr: f64) -> f64 {
    0.25 / pow(log10(rr / 3.7 + 5.74 / pow(re, 0.9)), 2.0)
}

#[test]
fn colebrook_matches_independent_lambert_solution() {
    // Both solve the same equation in double precision. Each evaluation of
    // the equation rounds a log and two products (a few ε in x); the root is
    // well conditioned (|dg/dx| = 1 + κb/(a + bx) ≥ 1), so x differs by a few
    // ε·x and f = x⁻² by twice that. Allowed: 64 ε relative in f.
    let mut worst = 0.0f64;
    let mut worst_sj = 0.0f64;
    for &re in &[RE_LAMINAR, 2.0e3, 4.0e3, 1.0e4, 1.0e5, 1.0e6, 1.0e7, 1.0e8] {
        for &rr in &[0.0, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 5e-2] {
            let f = friction_factor(re, rr);
            let fw = colebrook_lambert(re, rr);
            worst = worst.max(((f - fw) / fw).abs());
            worst_sj = worst_sj.max(((swamee_jain(re, rr) - fw) / fw).abs());
        }
    }
    println!("D-68: friction factor vs Lambert-W Colebrook: worst relative {worst:.2e} ({NEWTON_STEPS} Newton steps); Swamee–Jain alone {worst_sj:.2e}");
    assert!(worst <= 64.0 * EPS);
    // Counterexample: the explicit start alone is a different function; the
    // same tolerance rejects it.
    assert!(worst_sj > 64.0 * EPS);
}

#[test]
fn laminar_is_nikuradse_eq2_and_hagen_poiseuille() {
    // NACA TM 1292 eq. (2), p.10: λ = 64/Re, below the model's switch.
    for &re in &[1.0, 10.0, 100.0, 1000.0, RE_LAMINAR - 1.0] {
        assert_eq!(friction_factor(re, 1e-3), 64.0 / re);
    }
    // Then Δp = (64/Re)(L/D) ρ v²/2 = 32 μ L v / D² (Hagen–Poiseuille).
    // A handful of rounded products: 16 ε relative.
    let (rho, mu, v, d, l) = (1141.0, 1.9e-4, 1.0e-4, 0.1, 10.0);
    let dp = pressure_drop(rho, mu, v, d, l, 0.0);
    let hp = 32.0 * mu * l * v / (d * d);
    assert!(rho * v * d / mu < RE_LAMINAR);
    assert!(((dp - hp) / hp).abs() <= 16.0 * EPS, "{dp} vs {hp}");
}

/// NACA TM 1292 table 7, p.36: r/k = 15, k = 0.16 cm, d = 4.82 cm,
/// rows with log10 Re ≥ 5.5: (log10 Re, log10(100 λ)).
const NIKURADSE_T7: [(f64, f64); 11] = [
    (5.567, 0.778),
    (5.613, 0.780),
    (5.690, 0.784),
    (5.834, 0.781),
    (5.882, 0.777),
    (5.959, 0.778),
    (6.008, 0.780),
    (5.793, 0.780),
    (5.857, 0.777),
    (5.930, 0.778),
    (5.987, 0.780),
];

#[test]
fn rough_pipe_matches_nikuradse_measurements() {
    // Compare in x = 1/√λ. Budget, fixed before the comparison:
    //  * printing: log10(100λ) to ±0.0005 → λ to ±0.115 % → x to ±0.0024;
    //  * scatter: the same rows' printed 1/√λ − 2 log(r/k) runs 1.71 … 1.75
    //    about Nikuradse's fit 1.74 (table 7, p.36): up to 0.03;
    //  * Colebrook's rough limit 2 log10(3.7 D/ε) is 2 log10(r/k) + 1.7383,
    //    0.0017 below 1.74.
    // Sum 0.034; allowed 0.035.
    let rr = 1.0 / 30.0;
    let x_of = |f: f64| 1.0 / f.sqrt();
    let mut worst = 0.0f64;
    let mut worst_wrong = f64::INFINITY;
    for &(lre, l100) in NIKURADSE_T7.iter() {
        let re = pow(10.0, lre);
        let lam = pow(10.0, l100) / 100.0;
        worst = worst.max((x_of(friction_factor(re, rr)) - x_of(lam)).abs());
        // Counterexample: r/k taken as D/ε (radius for diameter), ε/D = 1/15.
        worst_wrong = worst_wrong.min((x_of(friction_factor(re, 2.0 * rr)) - x_of(lam)).abs());
    }
    println!("D-68: Nikuradse table 7 (r/k = 15): worst |Δ(1/√λ)| {worst:.4}; with ε/D = k/r it would be at least {worst_wrong:.3}");
    assert!(worst <= 0.035);
    assert!(worst_wrong > 0.035);
}

#[test]
fn fully_rough_limit_is_nikuradse_eq4() {
    // NACA TM 1292 eq. (4), p.11: 1/√λ = 1.74 + 2 log10(r/k), Re → ∞. At
    // Re = 1e12 the viscous term 2.51/(Re√f) is below 1e−10 of ε/(3.7D) for
    // ε/D ≥ 1e−4, so the model sits at its rough limit 2 log10(3.7 D/ε) =
    // 2 log10(r/k) + 2 log10(7.4). Nikuradse prints 1.74 (±0.005);
    // 2 log10 7.4 = 1.7383, so allowed |Δx| ≤ 0.005.
    for &rr in &[1e-4, 1e-3, 1e-2, 1.0 / 30.0, 0.1] {
        let r_over_k = 1.0 / (2.0 * rr);
        let x = 1.0 / friction_factor(1e12, rr).sqrt();
        let x_n = 1.74 + 2.0 * log10(r_over_k);
        assert!((x - x_n).abs() <= 0.005, "ε/D = {rr}: {x} vs {x_n}");
        // Counterexample: natural log in place of log10 in eq. (4).
        let x_wrong = 1.74 + 2.0 * ln(r_over_k);
        assert!((x - x_wrong).abs() > 0.005);
    }
}

// ---------------------------------------------------------------------------
// Slosh frequency

/// J_n(x) by Bessel's integral, trapezoidal rule with m panels on [0, π].
fn bessel_integral(n: f64, x: f64, m: usize) -> f64 {
    let h = PI / m as f64;
    let mut s = 0.5 * (cos(0.0) + cos(n * PI - x * sin(PI)));
    for i in 1..m {
        let t = i as f64 * h;
        s += cos(n * t - x * sin(t));
    }
    s * h / PI
}

#[test]
fn xi11_matches_bessel_integral_root_and_sp106() {
    // Root of J₁′ = (J₀ − J₂)/2 on [1.5, 2.2] by bisection. With 64 panels
    // the trapezoidal error is of the order of the first neglected Fourier
    // coefficient, J_{128}(2.2) ~ (1.1)^{128}/128! < 1e−200; bisection to the
    // last bit; |J₁″(ξ₁₁)| ≈ 0.4, so an error of a few ε in J₁′ moves the
    // root by ~1e−15. Allowed 1e−12.
    let d = |x: f64| 0.5 * (bessel_integral(0.0, x, 64) - bessel_integral(2.0, x, 64));
    let (mut lo, mut hi) = (1.5f64, 2.2f64);
    let flo = d(lo);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if (d(mid) > 0.0) == (flo > 0.0) { lo = mid } else { hi = mid }
    }
    let root = 0.5 * (lo + hi);
    println!("D-68: ξ₁₁ model {:.15}, Bessel integral {root:.15}", xi11());
    assert!((xi11() - root).abs() < 1e-12);
    // SP-106 p.22 prints ε₁ = 1.841: half a unit in the last place.
    assert!((xi11() - 1.841).abs() <= 5e-4);
    // Counterexample: the first root of J₁ (3.8317…), a frequent mix-up,
    // is nowhere near.
    let j1 = |x: f64| bessel_integral(1.0, x, 64);
    let (mut lo, mut hi) = (3.0f64, 4.5f64);
    let flo = j1(lo);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if (j1(mid) > 0.0) == (flo > 0.0) { lo = mid } else { hi = mid }
    }
    assert!((0.5 * (lo + hi) - 1.841).abs() > 5e-4);
}

#[test]
fn slosh_frequency_deep_and_shallow_limits() {
    let (g, a) = (9.80665, 4.5);
    let xi = xi11();
    // Deep: h/a = 20, tanh(36.8) = 1 − 2e^{−73.6}, below ε: ω² = gξ/a to a
    // few rounded operations (8 ε relative in ω²).
    let w = first_mode_omega(g, a, 20.0 * a);
    let deep = g * xi / a;
    assert!(((w * w - deep) / deep).abs() <= 8.0 * EPS);
    // Shallow: h/a = δ; ω²/(g h ξ²/a²) = tanh z / z with z = ξδ, which lies in
    // [1 − z²/3, 1]; allowed that interval widened by 8 ε.
    for &delta in &[1e-1, 1e-2, 1e-3] {
        let h = delta * a;
        let w = first_mode_omega(g, a, h);
        let ratio = w * w / (g * h * xi * xi / (a * a));
        let z = xi * delta;
        assert!(ratio <= 1.0 + 8.0 * EPS && ratio >= 1.0 - z * z / 3.0 - 8.0 * EPS, "δ = {delta}: {ratio}");
        // Counterexample: the deep-water law at shallow depth is far off.
        assert!(((w * w - deep) / deep).abs() > z * z / 3.0 + 8.0 * EPS);
    }
}

// ---------------------------------------------------------------------------
// Slosh pendulum

fn pendulum(length: f64, zeta: f64, theta: f64) -> SloshPendulum {
    SloshPendulum { length, zeta, theta, theta_dot: 0.0 }
}

fn run(p: &mut SloshPendulum, t: f64, n: usize, g: f64, a_lat: f64) {
    let dt = t / n as f64;
    for _ in 0..n {
        p.step(dt, g, a_lat);
    }
}

#[test]
fn damped_small_oscillation_converges_to_linear_solution() {
    // θ₀ = 1e−6 rad: sin θ − θ ≤ θ³/6 ≈ 2e−19, 13 orders below θ, so the
    // linear solution is the reference. ζ = 0.05, two periods, 80 to 320
    // steps per period. (First run used 20 to 80 steps per period: the
    // error changes sign between 20 and 40 steps per period, so that pair is
    // not yet in the dt⁴ range and the 40→80 pair missed the bound; the
    // step counts were raised, the bound and S were not changed.)
    let (g, len, zeta, th0) = (9.80665f64, 1.2f64, 0.05f64, 1e-6f64);
    let w = (g / len).sqrt();
    let wd = w * (1.0 - zeta * zeta).sqrt();
    let t = 2.0 * 2.0 * PI / w;
    let exact = th0 * crate::math::exp(-zeta * w * t) * (cos(wd * t) + zeta / (1.0 - zeta * zeta).sqrt() * sin(wd * t));
    let ys: Vec<f64> = [160, 320, 640].iter().map(|&n| { let mut p = pendulum(len, zeta, th0); run(&mut p, t, n, g, 0.0); p.theta }).collect();
    for i in 0..2 {
        let (e_f, bound) = ((ys[i + 1] - exact).abs(), S * (ys[i] - ys[i + 1]).abs() / 15.0);
        println!("D-68 damped pendulum: fine error {e_f:.2e} rad, bound {bound:.2e} rad, order {:.2}", ln((ys[i] - exact).abs() / e_f) / ln(2.0));
        assert!(e_f <= bound);
        // Counterexample: undamped reference.
        let wrong = th0 * cos(w * t);
        assert!((ys[i + 1] - wrong).abs() > bound);
    }
}

/// Arithmetic-geometric mean.
fn agm(mut a: f64, mut b: f64) -> f64 {
    for _ in 0..60 {
        let (an, bn) = (0.5 * (a + b), (a * b).sqrt());
        a = an;
        b = bn;
        if (a - b).abs() <= EPS * a {
            break;
        }
    }
    0.5 * (a + b)
}

#[test]
fn large_swing_returns_after_the_elliptic_period() {
    // θ₀ = 1 rad, no damping. After one exact period the state is back at
    // (θ₀, 0); RK4 error falls as dt⁴, checked with the Richardson bound.
    let (g, len, th0) = (9.80665f64, 1.2f64, 1.0f64);
    let w = (g / len).sqrt();
    let period = 2.0 * PI / (w * agm(1.0, cos(0.5 * th0)));
    let ys: Vec<f64> = [50, 100, 200].iter().map(|&n| { let mut p = pendulum(len, 0.0, th0); run(&mut p, period, n, g, 0.0); p.theta }).collect();
    for i in 0..2 {
        let (e_f, bound) = ((ys[i + 1] - th0).abs(), S * (ys[i] - ys[i + 1]).abs() / 15.0);
        println!("D-68 large swing: period {period:.6} s (small-angle {:.6} s), fine error {e_f:.2e} rad, bound {bound:.2e} rad", 2.0 * PI / w);
        assert!(e_f <= bound);
    }
    // Counterexample: stopping at the small-angle period 2π/ω (6.6 % short
    // at 1 rad) leaves the pendulum far from θ₀.
    let mut p = pendulum(len, 0.0, th0);
    run(&mut p, 2.0 * PI / w, 200, g, 0.0);
    assert!((p.theta - th0).abs() > S * (ys[1] - ys[2]).abs() / 15.0);
}

#[test]
fn lateral_acceleration_equilibrium_is_held() {
    // Start at tan θ = −a/g with θ̇ = 0. The restoring acceleration there
    // vanishes up to the rounding of sin, cos and two products, at most
    // f = 4 ε (g + |a|)/L; a linear oscillator of ω_e² = √(g² + a²)/L driven
    // by f stays within 2f/ω_e² = 8 ε (g + |a|)/√(g² + a²) of equilibrium.
    // RK4's own rounding adds a few ε |θ| per step: 4 ε |θ_e| per step.
    let (g, len, a_lat) = (9.80665, 1.2, 2.5);
    let th_e = atan2(-a_lat, g);
    let mut p = pendulum(len, 0.0, th_e);
    let n = 1000;
    run(&mut p, 20.0, n, g, a_lat);
    let r = (g * g + a_lat * a_lat).sqrt();
    let bound = 8.0 * EPS * (g + a_lat) / r + 4.0 * n as f64 * EPS * th_e.abs();
    println!("D-68 lateral equilibrium: drift {:.2e} rad, bound {bound:.2e} rad", (p.theta - th_e).abs());
    assert!((p.theta - th_e).abs() <= bound);
    // Counterexample: the sign flipped (tan θ = +a/g) is not an equilibrium.
    let mut q = pendulum(len, 0.0, -th_e);
    run(&mut q, 1.0, 50, g, a_lat);
    assert!((q.theta + th_e).abs() > 1e-3);
}

// ---------------------------------------------------------------------------
// Reorientation (settling) limits

#[test]
fn ullage_velocity_limits() {
    let (a, r) = (0.05f64, 4.5f64);
    let v_inf = 0.48 * (a * r).sqrt();
    // Bo → ∞: (0.84/Bo)^{Bo/4.7} underflows long before Bo = 1e4
    // (e^{−(1e4/4.7) ln(1e4/0.84)} = e^{−2e4}), so V₀ = 0.48 √(aR) exactly.
    assert_eq!(ullage_velocity(a, r, 1.0e4), v_inf);
    // At and below the critical Bond number: no motion.
    assert_eq!(ullage_velocity(a, r, BO_CRIT), 0.0);
    assert_eq!(ullage_velocity(a, r, 0.5), 0.0);
    // Just above: V₀/(0.48√(aR)) = φ(Bo) with φ(0.84) = 0, φ′ = 1/4.7 and
    // φ″/(2φ′) = (1/0.84 − 1/4.7)/2 ≈ 0.49. So φ/(δ/4.7) − 1 is about 0.49 δ;
    // allowed 0.6 δ, plus the cancellation in 1 − (≈1): 4 ε / (δ/4.7).
    for &delta in &[1e-2, 1e-3, 1e-4] {
        let phi = ullage_velocity(a, r, BO_CRIT + delta) / v_inf;
        let lin = delta / 4.7;
        let bound = 0.6 * delta + 4.0 * EPS / lin;
        assert!((phi / lin - 1.0).abs() <= bound, "δ = {delta}: {}", phi / lin);
        // Counterexample: dropping the +1 of the product rule gives slope
        // ln(1)/4.7 = 0; slope 1/(4.7·0.84) (another slip) is also rejected.
        assert!((phi / (delta / (4.7 * 0.84)) - 1.0).abs() > bound);
    }
}

#[test]
fn settle_time_scales_as_inverse_root_acceleration() {
    // Fixed Bo and Weber number (β scaled with a): V₀ ∝ √a, a_L ∝ a, so
    // t ∝ a^{−1/2}; with a → 4a every square root doubles exactly in binary
    // floating point, and the result is t/2 to within one rounding per
    // operation: 8 ε relative.
    let (a, r, bo, x_l, h, beta) = (0.02, 4.5, 50.0, 6.0, 2.0, 2.0);
    let t1 = settle_time(a, r, bo, x_l, h, beta).expect("no geyser");
    let t4 = settle_time(4.0 * a, r, bo, x_l, h, 4.0 * beta).expect("no geyser");
    assert!(((t1 / t4 - 2.0) / 2.0).abs() <= 8.0 * EPS, "{t1} / {t4}");
    // Counterexample: a^{−1} scaling (constant-velocity thinking) fails.
    assert!(((t1 / t4 - 4.0) / 4.0).abs() > 8.0 * EPS);
}

