// C113 part 10 (Duet D-67): crate-internal tests for thermo::conduction and
// thermo::tank against closed-form solutions.
//
// The first item carries #[cfg(test)] on purpose: the C73 literal audit
// (tests/checkpoints/C73_first_principle.test.ts) reads only the text before
// the first "#[cfg(test)]" of a file, and this file is only compiled for
// tests (it is included from mod.rs with `#[cfg(test)] mod tests_c113;`).
//
// What is compared, and where each closed form comes from
// --------------------------------------------------------
// 1. Semi-infinite solid, constant surface flux q from t = 0.
//    Carslaw, H.S. (1906), "Introduction to the theory of Fourier's series and
//    integrals and the mathematical theory of the conduction of heat",
//    London: Macmillan, §86 "The Semi-Infinite Solid", pp.224–225 (HathiTrust
//    hvd.hw39th): with the face x = 0 held at zero and the initial
//    temperature V, v = V Θ(x / 2√(κt)), Θ(z) = (2/√π) ∫_0^z e^{−ξ²} dξ = erf z.
//    【推導】 constant flux: the flux f = −k ∂T/∂x obeys the same heat
//    equation (differentiate the equation in x). u = q − f starts at q and is
//    zero on the face, so by §86 u = q erf(x/2√(αt)) and f = q erfc(x/2√(αt)).
//    Integrating f/k from x to ∞ (T − T_i → 0 far away):
//      T − T_i = (2q/k) √(αt) ierfc(x / 2√(αt)),
//      ierfc z = e^{−z²}/√π − z erfc z   (integration by parts of ∫_z^∞ erfc),
//      i²erfc z = ∫_z^∞ ierfc = (erfc z − 2z ierfc z)/4  (differentiate to check:
//      d/dz gives −ierfc, and both sides vanish as z → ∞).
//    The solver holds cell averages (it conserves energy cell by cell), so the
//    reference is the exact cell average, from i²erfc in closed form.
// 2. Slab of thickness L, flux q into x = 0, adiabatic back face, uniform
//    initial temperature (the solver's boundary conditions; it has no
//    fixed-temperature back face, so a slab with two fixed faces cannot be
//    run). 【推導】 by separation of variables, ξ = (L − x)/L:
//      T − T_i = q t/(ρ c L) + (qL/k)(ξ²/2 − 1/6)
//               − (2qL/k) Σ_{n≥1} (−1)^n cos(nπξ)/(nπ)² e^{−n²π²αt/L²}.
//    Check: at t = 0 the series is the cosine series of ξ²/2 − 1/6 with the
//    opposite sign, so T = T_i; −k ∂T/∂x = q at ξ = 1 and 0 at ξ = 0; the mean
//    rises at q/(ρcL). The first two terms are the quasi-steady profile.
// 3. Tank (ideal-gas ullage, incompressible liquid; tank.rs equations).
//    【推導】 from those equations with f_evap = 0:
//    a) gas heated at constant volume: T_g = T_g0 + Q t/(m_g c_v) and
//       p = p_0 + (R/c_v) Q t / V_g, i.e. (γ − 1) Q t / V_g with γ − 1 = R/c_v;
//    b) liquid drained with no heat and no pressurant: the gas expands
//       reversibly and adiabatically, T_g V_g^{R/c_v} and p V_g^{γ} stay
//       constant, and the liquid temperature does not change;
//    c) open tank, first law: U(t) − U(0) = ∫ (Q − ṁ_out h_out + ṁ_p h_p) dt,
//       h_out = c_l (T_l − T_r) + p/ρ_l.
//    Liquid-oxygen properties are read from data/fluid_properties.yaml
//    (status sourced, NIST reference equation of state via CoolProp, C80);
//    masses, volumes, flows and heat inputs are test inputs 【非正規】.
//
// Thresholds (fixed before the runs; derived from the method order)
// ----------------------------------------------------------------
// Crank–Nicolson with centred fluxes is second order in h and dt; RK4 is
// fourth order in dt; Simpson's rule is fourth order. When h and dt are both
// halved, the error of a method of order p falls by 2^p, so the Richardson
// estimate of the fine-grid error is |y_coarse − y_fine| / (2^p − 1). Every
// convergent test asserts
//      max |y_fine − exact| ≤ S · max |y_coarse − y_fine| / (2^p − 1),
// with the safety factor S = 2 (chosen before running: it lets the next-order
// term be as large as the leading one on the coarse grid). A scheme of lower
// order than p, or one that converges to a different answer, fails it; the
// counterexamples below show that the same assertion rejects wrong closed
// forms. Two cases have exact discrete solutions and get round-off bounds
// instead (derivations at each test): the quasi-steady slab and the tank
// cases whose right-hand side is constant.
#[cfg(test)]
use super::conduction::Wall;
use super::tank::{step, step_open, Flows, TankProps, TankState};
use crate::math::{cos, erf, exp, ln, pow, sin};
use core::f64::consts::PI;

const EPS: f64 = f64::EPSILON;
const S: f64 = 2.0;

// ---------------------------------------------------------------------------
// Special functions (closed forms above; erf is libm's, crate::math::erf)

fn erfc(z: f64) -> f64 {
    1.0 - erf(z)
}

fn ierfc(z: f64) -> f64 {
    exp(-z * z) / PI.sqrt() - z * erfc(z)
}

fn i2erfc(z: f64) -> f64 {
    (erfc(z) - 2.0 * z * ierfc(z)) / 4.0
}

/// Composite Simpson's rule on [a, b] with `n` (even) panels.
fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += f(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

#[test]
fn erf_half_value_matches_carslaw_p225() {
    // Carslaw 1906 p.225: v = V/2 where x / 2√(κt) is about 0.477, printed to
    // three decimals, so the root of erf z = 1/2 must lie within 0.477 ± 0.0005.
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..80 {
        let m = 0.5 * (lo + hi);
        if erf(m) < 0.5 {
            lo = m
        } else {
            hi = m
        }
    }
    let root = 0.5 * (lo + hi);
    println!("D-67: erf z = 1/2 at z = {root:.6} (Carslaw p.225: 0.477)");
    assert!((root - 0.477).abs() <= 0.0005);
}

#[test]
fn repeated_erfc_integrals_match_quadrature() {
    // ierfc z = ∫_z^∞ erfc and i²erfc z = ∫_z^∞ ierfc, by Simpson to z = 8
    // (erfc 8 ≈ 1e−29, so the cut tail is below round-off). Simpson's error is
    // (b − a) h⁴ max|f⁗| / 180; with h = 8/4000 = 2e−3 and |f⁗| ≤ 8 for these
    // integrands on [0, 8], that is ≤ 8·1.6e−11·8/180 ≈ 6e−12; 1e−11 covers it.
    for &z in &[0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0] {
        let qi = simpson(erfc, z, 8.0, 4000);
        let qi2 = simpson(ierfc, z, 8.0, 4000);
        assert!((ierfc(z) - qi).abs() < 1e-11, "ierfc({z}): {} vs {qi}", ierfc(z));
        assert!((i2erfc(z) - qi2).abs() < 1e-11, "i2erfc({z}): {} vs {qi2}", i2erfc(z));
    }
    // Values at zero follow from the definitions: ierfc 0 = 1/√π, i²erfc 0 = 1/4.
    assert!((ierfc(0.0) - 1.0 / PI.sqrt()).abs() < 4.0 * EPS);
    assert!((i2erfc(0.0) - 0.25).abs() < 4.0 * EPS);
}

// ---------------------------------------------------------------------------
// Grid helpers

/// Average fine-grid cell pairs onto the coarse grid (uniform grids, 2:1).
fn restrict(fine: &[f64]) -> Vec<f64> {
    fine.chunks(2).map(|c| 0.5 * (c[0] + c[1])).collect()
}

fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// Richardson check: returns (fine error, allowed bound, observed order).
fn richardson(coarse: &[f64], fine: &[f64], exact_coarse: &[f64], p: f64) -> (f64, f64, f64) {
    let r = restrict(fine);
    let e_f = max_abs_diff(&r, exact_coarse);
    let e_c = max_abs_diff(coarse, exact_coarse);
    let d = max_abs_diff(coarse, &r);
    let bound = S * d / (pow(2.0, p) - 1.0);
    (e_f, bound, ln(e_c / e_f) / ln(2.0))
}

fn cell_edges(w: &Wall) -> Vec<(f64, f64)> {
    let mut x = 0.0;
    w.dx.iter().map(|d| { let e = (x, x + d); x += d; e }).collect()
}

// ---------------------------------------------------------------------------
// 1. Semi-infinite solid, constant flux

// Test inputs 【非正規】 (the closed form holds for any positive values):
// k = 1 W/m/K, ρc = 1e6 J/m³/K (α = 1e−6 m²/s), q = 1e4 W/m², T_i = 300 K,
// t = 100 s, so √(αt) = 1 cm and the surface rises 2q√(αt/π)/k ≈ 113 K.
// Depth L = 0.1 m = 10 √(αt): the back face sees ierfc(5) ≈ 1e−13 of the
// surface rise, far below the discretisation error, so the solid is
// effectively semi-infinite.
const SI_K: f64 = 1.0;
const SI_RHO: f64 = 1000.0;
const SI_CP: f64 = 1000.0;
const SI_Q: f64 = 1.0e4;
const SI_T0: f64 = 300.0;
const SI_T: f64 = 100.0;
const SI_L: f64 = 0.1;

/// Exact cell averages for the semi-infinite solid with flux `q` and
/// conductivity `k` (the counterexamples pass altered values).
fn semi_infinite_exact(w: &Wall, q: f64, k: f64, alpha: f64, t: f64) -> Vec<f64> {
    let s = 2.0 * (alpha * t).sqrt();
    cell_edges(w)
        .iter()
        .map(|&(a, b)| SI_T0 + 2.0 * q / k * (alpha * t).sqrt() * s * (i2erfc(a / s) - i2erfc(b / s)) / (b - a))
        .collect()
}

/// Run with `n` cells and 2n steps (dt = h · 50 s/m: halving h halves dt).
fn semi_infinite_run(n: usize) -> Wall {
    let mut w = Wall::uniform(SI_L, n, SI_K, SI_RHO, SI_CP, SI_T0);
    let steps = 2 * n;
    let dt = SI_T / steps as f64;
    for _ in 0..steps {
        w.step(dt, SI_Q);
    }
    w
}

#[test]
fn semi_infinite_flux_converges_to_carslaw_solution() {
    let alpha = SI_K / (SI_RHO * SI_CP);
    let runs: Vec<Wall> = [50, 100, 200].iter().map(|&n| semi_infinite_run(n)).collect();
    let rise = 2.0 * SI_Q / SI_K * (alpha * SI_T / PI).sqrt();
    for pair in runs.windows(2) {
        let (c, f) = (&pair[0], &pair[1]);
        let ex = semi_infinite_exact(c, SI_Q, SI_K, alpha, SI_T);
        let (e_f, bound, order) = richardson(&c.t, &f.t, &ex, 2.0);
        println!(
            "D-67 semi-infinite: {} → {} cells: fine error {e_f:.3e} K ({:.1e} of the {rise:.1} K surface rise), bound {bound:.3e} K, observed order {order:.2}",
            c.t.len(),
            f.t.len(),
            e_f / rise
        );
        assert!(e_f <= bound, "fine error {e_f} above the Richardson bound {bound}");
    }
    // The finest grid's own error against its exact cell averages, for the record.
    let f = &runs[2];
    let e = max_abs_diff(&f.t, &semi_infinite_exact(f, SI_Q, SI_K, alpha, SI_T));
    println!("D-67 semi-infinite: 200 cells, max error {e:.3e} K");
}

#[test]
fn semi_infinite_counterexamples_fail_the_same_check() {
    // Same runs, wrong closed forms: flux sign reversed, factor 2 dropped,
    // diffusivity taken as k/ρ (c_p forgotten). Each must break the bound.
    let alpha = SI_K / (SI_RHO * SI_CP);
    let (c, f) = (semi_infinite_run(100), semi_infinite_run(200));
    let wrong: [(&str, Vec<f64>); 3] = [
        ("flux sign", semi_infinite_exact(&c, -SI_Q, SI_K, alpha, SI_T)),
        ("factor 2", semi_infinite_exact(&c, 0.5 * SI_Q, SI_K, alpha, SI_T)),
        ("alpha = k/rho", semi_infinite_exact(&c, SI_Q, SI_K, SI_K / SI_RHO, SI_T)),
    ];
    for (name, ex) in wrong.iter() {
        let (e_f, bound, _) = richardson(&c.t, &f.t, ex, 2.0);
        println!("D-67 semi-infinite counterexample ({name}): error {e_f:.3e} K vs bound {bound:.3e} K");
        assert!(e_f > bound, "{name}: the check did not reject a wrong solution");
    }
}

// ---------------------------------------------------------------------------
// 2. Slab with flux in and an adiabatic back face

// Test inputs 【非正規】: L = 2 cm, k = 1 W/m/K, ρc = 1e6 J/m³/K
// (L²/α = 400 s), q = 1e4 W/m², T_i = 300 K.
const SL_L: f64 = 0.02;
const SL_K: f64 = 1.0;
const SL_RHO: f64 = 1000.0;
const SL_CP: f64 = 1000.0;
const SL_Q: f64 = 1.0e4;
const SL_T0: f64 = 300.0;

/// Exact cell averages of the series solution. `sixth` is the constant 1/6
/// of the quasi-steady profile (a counterexample alters it); `series` turns
/// the transient sum on or off.
fn slab_exact(w: &Wall, t: f64, sixth: f64, series: bool) -> Vec<f64> {
    let alpha = SL_K / (SL_RHO * SL_CP);
    let ql = SL_Q * SL_L / SL_K;
    cell_edges(w)
        .iter()
        .map(|&(a, b)| {
            let (lo, hi) = ((SL_L - b) / SL_L, (SL_L - a) / SL_L);
            let dxi = hi - lo;
            let mut v = SL_T0 + SL_Q * t / (SL_RHO * SL_CP * SL_L) + ql * ((hi * hi * hi - lo * lo * lo) / (6.0 * dxi) - sixth);
            if series {
                for n in 1..400 {
                    let np = n as f64 * PI;
                    let decay = exp(-np * np * alpha * t / (SL_L * SL_L));
                    // Every remaining term is below 2 ql decay/(nπ)²; stop at 1e−17 K.
                    if 2.0 * ql * decay / (np * np) < 1e-17 {
                        break;
                    }
                    let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
                    let avg_cos = (sin(np * hi) - sin(np * lo)) / (np * dxi);
                    v -= 2.0 * ql * sign * avg_cos / (np * np) * decay;
                }
            }
            v
        })
        .collect()
}

fn slab_run(n: usize, t: f64, steps: usize) -> Wall {
    let mut w = Wall::uniform(SL_L, n, SL_K, SL_RHO, SL_CP, SL_T0);
    let dt = t / steps as f64;
    for _ in 0..steps {
        w.step(dt, SL_Q);
    }
    w
}

#[test]
fn slab_transient_converges_to_series_solution() {
    // t = 40 s = 0.1 L²/α: the first mode still carries e^{−π²/10} ≈ 0.37 of
    // its amplitude, so the series matters. n cells and 5n steps (dt ∝ h).
    let t = 40.0;
    let runs: Vec<Wall> = [20, 40, 80].iter().map(|&n| slab_run(n, t, 5 * n)).collect();
    for pair in runs.windows(2) {
        let (c, f) = (&pair[0], &pair[1]);
        let ex = slab_exact(c, t, 1.0 / 6.0, true);
        let (e_f, bound, order) = richardson(&c.t, &f.t, &ex, 2.0);
        println!("D-67 slab t = {t} s: {} → {} cells: fine error {e_f:.3e} K, bound {bound:.3e} K, observed order {order:.2}", c.t.len(), f.t.len());
        assert!(e_f <= bound, "fine error {e_f} above the Richardson bound {bound}");
    }
    // Counterexamples on the same runs: the series left out, and 1/3 for 1/6.
    let (c, f) = (&runs[1], &runs[2]);
    for (name, ex) in [("no series", slab_exact(c, t, 1.0 / 6.0, false)), ("1/3 for 1/6", slab_exact(c, t, 1.0 / 3.0, true))] {
        let (e_f, bound, _) = richardson(&c.t, &f.t, &ex, 2.0);
        println!("D-67 slab counterexample ({name}): error {e_f:.3e} K vs bound {bound:.3e} K");
        assert!(e_f > bound, "{name}: the check did not reject a wrong solution");
    }
}

#[test]
fn slab_quasi_steady_is_reproduced_to_the_derived_bound() {
    // The quasi-steady solution (linear in t, quadratic in x) is an exact
    // solution of the discrete scheme when expressed as cell averages:
    // differences of cell averages of a quadratic equal h times its slope at
    // the shared face, the face flux q is exact, and Crank–Nicolson is exact
    // for a solution linear in t. So the discrete error is only (i) the
    // discrete transient left after `steps` steps and (ii) round-off.
    // (i) The transient starts as minus the quasi-steady profile, whose size
    // is at most (qL/k)/3 in every cell and whose mean is zero (both the
    // solver and the profile put exactly q t into the wall). Each discrete
    // mode m = 1..n−1 has eigenvalue μ_m = (4/h²) sin²(mπ/2n) and is
    // multiplied per step by ρ_m = (1 − αdt μ_m/2)/(1 + αdt μ_m/2); so
    // max |e| ≤ √n (qL/k)/3 · max_m |ρ_m|^steps (max norm ≤ Euclidean norm).
    // (ii) Round-off: each step's tridiagonal solve rounds each value a few
    // times; 64 n steps ε max|T| is a generous cap on its accumulation.
    let t = 2000.0; // 5 L²/α
    let alpha = SL_K / (SL_RHO * SL_CP);
    for &n in &[20usize, 40, 80] {
        let steps = 10 * n;
        let w = slab_run(n, t, steps);
        let ex = slab_exact(&w, t, 1.0 / 6.0, false);
        let h = SL_L / n as f64;
        let dt = t / steps as f64;
        let rho_max = (1..n)
            .map(|m| {
                let s = sin(m as f64 * PI / (2.0 * n as f64));
                let lam = alpha * dt * 4.0 * s * s / (h * h);
                ((1.0 - 0.5 * lam) / (1.0 + 0.5 * lam)).abs()
            })
            .fold(0.0, f64::max);
        let tmax = w.t.iter().cloned().fold(0.0, f64::max);
        let transient = (n as f64).sqrt() * SL_Q * SL_L / SL_K / 3.0 * pow(rho_max, steps as f64);
        let roundoff = 64.0 * n as f64 * steps as f64 * EPS * tmax;
        let bound = transient + roundoff;
        let e = max_abs_diff(&w.t, &ex);
        println!("D-67 slab quasi-steady, {n} cells, {steps} steps: error {e:.3e} K, bound {bound:.3e} K (transient {transient:.1e}, round-off {roundoff:.1e})");
        assert!(e <= bound, "error {e} above the derived bound {bound}");
        // Counterexample: the quasi-steady profile with 1/3 for 1/6 is off by
        // qL/(6k) = 33 K everywhere.
        let wrong = slab_exact(&w, t, 1.0 / 3.0, false);
        assert!(max_abs_diff(&w.t, &wrong) > bound);
    }
}

// ---------------------------------------------------------------------------
// 3. Tank

fn oxygen_props() -> TankProps {
    let d: serde_yaml::Value = serde_yaml::from_str(include_str!("../../../data/fluid_properties.yaml")).unwrap();
    let o = |k: &str| {
        assert_eq!(d["oxygen"][k]["status"].as_str(), Some("sourced"), "{k}");
        d["oxygen"][k]["value"].as_f64().unwrap()
    };
    // f_evap = 0 (no evaporation, which the closed forms need), t_ref and the
    // tank volume are test inputs 【非正規】.
    TankProps {
        c_l: o("liquid_cp"),
        c_v: o("vapor_cv"),
        latent: o("latent_internal_energy"),
        f_evap: 0.0,
        t_ref: 90.0,
        rho_l: o("liquid_density"),
        r_gas: o("gas_constant"),
        v_tank: 100.0,
    }
}

#[test]
fn tank_constant_volume_heating_matches_closed_form() {
    // With f_evap = 0 and no flows, dT_g/dt = Q_g/(m_g c_v) and dT_l/dt =
    // Q_l/(m_l c_l) are constants, so RK4 is exact and only round-off is left:
    // each step adds a few rounded operations to each temperature, bounded by
    // 8 ε |T| per step. The pressure follows p = p_0 + (R/c_v) Q_g t / V_g.
    let p = oxygen_props();
    let s0 = TankState { m_l: 5.0e4, t_l: 91.0, m_g: 300.0, t_g: 110.0 };
    let (q_l, q_g) = (2.0e4, 5.0e3);
    let (dt, n) = (0.5, 2000);
    let mut s = s0;
    for _ in 0..n {
        s = step(&s, &p, dt, q_l, q_g);
    }
    let t = dt * n as f64;
    let tg = s0.t_g + q_g * t / (s0.m_g * p.c_v);
    let tl = s0.t_l + q_l * t / (s0.m_l * p.c_l);
    let vg = s0.ullage_volume(&p);
    let pr = s0.pressure(&p) + p.r_gas / p.c_v * q_g * t / vg;
    let bound = |x: f64| 8.0 * n as f64 * EPS * x.abs();
    println!(
        "D-67 tank heating: T_g {:.6} K (closed form {tg:.6}), T_l {:.6} K ({tl:.6}), p {:.3} Pa ({pr:.3})",
        s.t_g,
        s.t_l,
        s.pressure(&p)
    );
    assert_eq!(s.m_l, s0.m_l);
    assert_eq!(s.m_g, s0.m_g);
    assert!((s.t_g - tg).abs() <= bound(tg));
    assert!((s.t_l - tl).abs() <= bound(tl));
    assert!((s.pressure(&p) - pr).abs() <= bound(pr) + 4.0 * EPS * pr);
    // Counterexample: c_p = c_v + R in place of c_v (heating at constant
    // pressure) predicts a smaller rise; it must be outside the bound.
    let tg_wrong = s0.t_g + q_g * t / (s0.m_g * (p.c_v + p.r_gas));
    assert!((s.t_g - tg_wrong).abs() > bound(tg_wrong));
}

/// Drain liquid at `mdot` for `t_end` in `n` steps, no heat, no pressurant.
fn drain(p: &TankProps, s0: &TankState, mdot: f64, t_end: f64, n: usize) -> TankState {
    let f = Flows { mdot_out: mdot, ..Flows::default() };
    let dt = t_end / n as f64;
    let mut s = *s0;
    for _ in 0..n {
        s = step_open(&s, p, dt, 0.0, 0.0, &f);
    }
    s
}

#[test]
fn tank_drain_is_a_reversible_adiabatic_expansion() {
    // f_evap = 0, Q = 0, no pressurant: m_l falls linearly (exact under RK4),
    // V_g = V − m_l/ρ_l grows, and m_g c_v dT_g = −p dV_g with p = m_g R T_g / V_g
    // gives T_g V_g^{R/c_v} = const. T_l: m_l c_l dT_l/dt = −ṁ p/ρ_l + p ṁ/ρ_l = 0.
    let p = oxygen_props();
    // Ullage 10 m³ → 90 m³ (expansion ratio 9) in 100 s.
    let s0 = TankState { m_l: 90.0 * p.rho_l, t_l: 91.0, m_g: 50.0, t_g: 120.0 };
    let (mdot, t_end) = (0.8 * p.rho_l, 100.0);
    let kappa = p.r_gas / p.c_v; // γ − 1
    let exact_tg = |s: &TankState| s0.t_g * pow(s0.ullage_volume(&p) / s.ullage_volume(&p), kappa);
    let runs: Vec<TankState> = [10, 20, 40].iter().map(|&n| drain(&p, &s0, mdot, t_end, n)).collect();
    for (i, pair) in runs.windows(2).enumerate() {
        let (c, f) = (pair[0], pair[1]);
        // Same end time, same exact liquid mass, so the exact T_g is the same.
        let ex = exact_tg(&f);
        let (e_f, d) = ((f.t_g - ex).abs(), (c.t_g - f.t_g).abs());
        let bound = S * d / 15.0;
        println!(
            "D-67 tank drain: {} → {} steps: T_g {:.9} K, closed form {ex:.9} K, fine error {e_f:.2e} K, bound {bound:.2e} K, observed order {:.2}",
            [10, 20, 40][i],
            [10, 20, 40][i + 1],
            f.t_g,
            ln((c.t_g - ex).abs() / e_f) / ln(2.0)
        );
        assert!(e_f <= bound, "fine error {e_f} above the Richardson bound {bound}");
        // Counterexample: exponent γ = 1 + R/c_v in place of γ − 1.
        let wrong = s0.t_g * pow(s0.ullage_volume(&p) / f.ullage_volume(&p), 1.0 + kappa);
        assert!((f.t_g - wrong).abs() > bound);
    }
    let f = runs[2];
    // Liquid mass is linear in t: exact up to round-off (n steps, a few ulps each).
    let ml = s0.m_l - mdot * t_end;
    assert!((f.m_l - ml).abs() <= 8.0 * 40.0 * EPS * s0.m_l);
    // Liquid temperature: the two pV terms cancel up to one rounding each per
    // stage; 4 stages × 40 steps × a few ulps of T_l.
    assert!((f.t_l - s0.t_l).abs() <= 8.0 * 160.0 * EPS * s0.t_l, "T_l drifted to {}", f.t_l);
    // p V_g^γ is the same invariant written for pressure (γ = 1 + R/c_v).
    let inv = |s: &TankState| s.pressure(&p) * pow(s.ullage_volume(&p), 1.0 + kappa);
    let rel = (inv(&f) - inv(&s0)).abs() / inv(&s0);
    println!("D-67 tank drain: p V^γ relative change {rel:.2e}");
    // The pressure carries the T_g error relative to T_g plus round-off.
    assert!(rel <= (f.t_g - exact_tg(&f)).abs() / f.t_g + 64.0 * EPS);
}

/// Open tank with heat, outflow and pressurant; returns the first-law
/// residual U(t) − U(0) − ∫(Q − ṁ_out h_out + ṁ_p h_p) dt, the integral of
/// h_out taken by Simpson's rule over the step end points. With
/// `flow_work = false` the p/ρ_l term of h_out is left out (counterexample).
fn first_law_residual(p: &TankProps, n: usize, flow_work: bool) -> f64 {
    let s0 = TankState { m_l: 6.0e4, t_l: 91.0, m_g: 400.0, t_g: 115.0 };
    let (q_l, q_g) = (3.0e4, 8.0e3);
    // Pressurant at 280 K on the e_g scale plus R T flow work (as C19).
    let h_p = p.c_v * (280.0 - p.t_ref) + p.latent + p.r_gas * 280.0;
    let f = Flows { mdot_out: 150.0, mdot_press: 1.2, h_press: h_p };
    let t_end = 200.0;
    let dt = t_end / n as f64;
    let h_out = |s: &TankState| if flow_work { s.outflow_enthalpy(p) } else { p.c_l * (s.t_l - p.t_ref) };
    let mut s = s0;
    let mut hs = vec![h_out(&s)];
    for _ in 0..n {
        s = step_open(&s, p, dt, q_l, q_g, &f);
        hs.push(h_out(&s));
    }
    let mut int_h = 0.0;
    for k in (0..n).step_by(2) {
        int_h += (hs[k] + 4.0 * hs[k + 1] + hs[k + 2]) * dt / 3.0;
    }
    s.energy(p) - s0.energy(p) - ((q_l + q_g) * t_end - f.mdot_out * int_h + f.mdot_press * h_p * t_end)
}

#[test]
fn open_tank_first_law_closes_at_fourth_order() {
    // RK4 and Simpson are both fourth order, the exact residual is zero, so
    // |r_fine| ≤ S |r_coarse − r_fine| / 15. Leaving out the flow work p/ρ_l
    // makes the residual tend to ṁ ∫p/ρ_l dt ≠ 0, which must fail the check.
    let p = oxygen_props();
    let r: Vec<f64> = [20, 40, 80].iter().map(|&n| first_law_residual(&p, n, true)).collect();
    for i in 0..2 {
        let bound = S * (r[i] - r[i + 1]).abs() / 15.0;
        println!("D-67 open tank: residual {:.3e} J → {:.3e} J, bound {bound:.3e} J, observed order {:.2}", r[i], r[i + 1], ln((r[i] / r[i + 1]).abs()) / ln(2.0));
        assert!(r[i + 1].abs() <= bound, "residual {} above {bound}", r[i + 1]);
    }
    let w: Vec<f64> = [40, 80].iter().map(|&n| first_law_residual(&p, n, false)).collect();
    let bound = S * (w[0] - w[1]).abs() / 15.0;
    println!("D-67 open tank counterexample (no flow work): residual {:.3e} J vs bound {bound:.3e} J", w[1]);
    assert!(w[1].abs() > bound);
}

#[test]
fn trig_helpers_agree_on_the_slab_basis() {
    // The slab series uses crate::math::{sin, cos}; at t = 0 its sum must
    // cancel the quasi-steady profile (T = T_i), which checks the coefficient
    // signs and the cosine series ξ² = 1/3 + Σ 4(−1)^n cos(nπξ)/(nπ)² at the
    // points ξ = 0, 1/4, 1/2, 1 (truncated after N terms; the tail is below
    // Σ_{n>N} 4/(nπ)² < 4/(π² N)).
    let big_n = 20_000;
    for &xi in &[0.0, 0.25, 0.5, 1.0] {
        let mut s = 1.0 / 3.0;
        for n in 1..=big_n {
            let np = n as f64 * PI;
            let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
            s += 4.0 * sign * cos(np * xi) / (np * np);
        }
        assert!((s - xi * xi).abs() < 4.0 / (PI * PI * big_n as f64), "ξ = {xi}: {s}");
    }
}
