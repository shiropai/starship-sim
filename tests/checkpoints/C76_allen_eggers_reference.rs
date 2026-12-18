//! C76 — Allen & Eggers ballistic-entry reference (Duet D-51; spec §16.9
//! C76 第一準則, R-模組 general rule).
//!
//! Source: H. J. Allen and A. J. Eggers, Jr., "A Study of the Motion and
//! Aerodynamic Heating of Ballistic Missiles Entering the Earth's Atmosphere
//! at High Supersonic Speeds", NACA Report 1381 (1958; supersedes NACA TN
//! 4047, 1957), NTRS 19930091020,
//! https://ntrs.nasa.gov/citations/19930091020 (PDF read 2026-12-15).
//!   - p. 2, eq. (1): planar equations of motion with drag and gravity;
//!     eq. (2): exponential density ρ = ρ₀ e^(−βy); eq. (7): ρ₀ = 0.0034
//!     slug/ft³, β = 1/22,000 ft⁻¹ ("good agreement" with the NACA standard
//!     atmosphere from 20,000 to 180,000 ft); C_D = 1 for the paper's sphere.
//!   - p. 3: entry at 40 miles altitude ("outer reach") with 10,000, 20,000
//!     and 30,000 ft/s.
//!   - p. 4, eqs. (11)–(17): gravity neglected, straight flight path at the
//!     entry angle θ_E:
//!       (13) V = V_E exp(−K e^(−βy)),  K = C_D ρ₀ A / (2βm sin θ_E)
//!       (14) −(dV/dt) = (C_D ρ₀ A V_E² / 2m) e^(−βy) exp(−2K e^(−βy))
//!       (15) y₁ = (1/β) ln(C_D ρ₀ A / (βm sin θ_E))  (altitude of the peak)
//!       (16) V₁ = V_E e^(−1/2) ≈ 0.61 V_E
//!       (17) peak deceleration = β V_E² sin θ_E / (2e)  (×1/g in the paper)
//!     valid if y₁ > 0 (p. 4, eq. (20) otherwise).
//!
//! What is compared: the repo's 3-DOF entry integrator
//! (`gnc::entry3d::try_step`, RK4) with Ω = 0, J2 = 0, C_L = 0 and the
//! paper's exponential density passed as the density callback. The repo model
//! keeps the two things the paper drops: point-mass gravity μ/r² and the
//! curvature of a round Earth. Neither can be switched off, so the tolerance
//! is derived from them (【推導】, derivation below) instead of being chosen.
//!
//! Tolerance derivation. With θ the local flight-path angle below the
//! horizontal (y altitude, r = R + y, g = μ/r²), the repo model obeys exactly
//!   dV/dt = −D/m + g sin θ,   dy/dt = −V sin θ,   D/m = ρ V² C_D A / 2m,
//! so   d ln V / dy = ρ C_D A / (2m sin θ) − g / V².
//! Integrating from the entry altitude y_E down to y and subtracting eq. (13)
//! (which integrates from y = ∞ with θ = θ_E and no gravity):
//!   ln(V/V_AE) = −∫_y^{y_E} (ρC_DA/2m)(1/sin θ − 1/sin θ_E) dy'
//!                + K e^(−βy_E) + ∫_y^{y_E} g/V² dy'.
//! Hence |ln(V/V_AE)| ≤ E(y) = K e^(−βy) · max|sin θ_E / sin θ − 1|
//!                            + K e^(−βy_E) + ∫_y^{y_E} g/V² dy',
//! three terms: path-angle drift from gravity and curvature, drag above the
//! entry altitude (the paper calls that factor "very nearly unity", p. 3),
//! and the gravity work. The density is the same function of altitude in
//! both, so the drag deceleration ratio at one altitude is (V/V_AE)² and the
//! two peaks differ by at most |ln(a_peak/a_AE,peak)| ≤ 2 max(E(y_sim,peak),
//! E(y₁)) (argument at the check). E(y) is
//! evaluated along the computed trajectory (an a-posteriori bound; the
//! gravity integral is summed with the larger endpoint value on each step,
//! which over-estimates it). The integration error is added with a
//! Richardson estimate S·|q_{h/2} − q_{h/4}|/(2⁴ − 1), S = 2, and the
//! observed order of ln V(y₁) must be 4 ± 0.5. S, the order window and the
//! bound were fixed before the first run. Changed after the first run
//! (disclosed): the steps were fixed at 0.02/0.01/0.005 s, which put the
//! slow vertical case at roundoff (observed order 1.67); they are now
//! 0.2/0.1/0.05 of the drag time scale τ = H/(V_E sin θ_E), and the peak
//! bound was narrowed from 2·sup E over the whole run to the two peak
//! altitudes (stricter, not looser).
//!
//! Test inputs (math verification, spec §16.1 H; not flight parameters):
//!   - ρ₀, β converted from eq. (7) with 1 ft = 0.3048 m and 1 slug =
//!     0.45359237 kg × 9.80665 m/s² / 0.3048 m (【推導】 from the
//!     international foot and pound and standard gravity; NIST SP 811 was not
//!     reachable from this environment to cite the tabulated factor).
//!   - 40 miles read as statute miles, 64,373.76 m (【推導】; only the small
//!     K e^(−βy_E) term depends on it, and it is in the bound).
//!   - m/(C_D A) = 500 kg/m² (test input chosen so that y₁ ≈ 21 km > 0; the
//!     paper's result (17) says the peak does not depend on it).
//!
//! Counterexamples: a forward-Euler stepper and an RK4 with its middle stages
//! taken at the full step (both built from the public `deriv`) must fail, and
//! so must a reference with K 10 % too large.

use nalgebra::Vector3;
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::gnc::entry3d::{deriv, try_aero_accel, try_from_spherical, try_step, Aero3, Env3, State3};

const FT: f64 = 0.3048;
const SLUG: f64 = 0.45359237 * 9.80665 / FT;
/// Eq. (7), p. 2: ρ₀ = 0.0034 slug/ft³.
const RHO0_SLUG_FT3: f64 = 0.0034;
/// Eq. (7), p. 2: 1/β = 22,000 ft.
const SCALE_HEIGHT_FT: f64 = 22_000.0;
/// p. 3: "40 miles altitude" (statute miles).
const ENTRY_ALT_FT: f64 = 40.0 * 5280.0;
/// Test input: m/(C_D A) [kg/m²].
const BALLISTIC: f64 = 500.0;

const ENV: Env3 = Env3 { spin: 0.0, j2: 0.0 };
const AERO: Aero3 = Aero3 { mass: BALLISTIC, sref: 1.0, cl: 0.0, cd: 1.0 };
/// Richardson safety factor and RK4 order (fixed before the first run).
const S: f64 = 2.0;
const P: i32 = 4;
/// Step sizes as fractions of the drag time scale τ = H / (V_E sin θ_E).
const STEPS: [f64; 3] = [0.2, 0.1, 0.05];

fn rho0() -> f64 {
    RHO0_SLUG_FT3 * SLUG / (FT * FT * FT)
}
fn h_scale() -> f64 {
    SCALE_HEIGHT_FT * FT
}
fn y_entry() -> f64 {
    ENTRY_ALT_FT * FT
}
fn rho_at(r: &Vector3<f64>) -> f64 {
    rho0() * (-(r.norm() - R_EARTH_EQ) / h_scale()).exp()
}

/// Closed-form reference, eqs. (13)–(17).
#[derive(Clone, Copy)]
struct AllenEggers {
    v_e: f64,
    sin_e: f64,
    /// K = C_D ρ₀ A / (2 β m sin θ_E); `k_scale` ≠ 1 only in a counterexample.
    k: f64,
}

impl AllenEggers {
    fn new(v_e: f64, sin_e: f64, k_scale: f64) -> Self {
        AllenEggers { v_e, sin_e, k: k_scale * rho0() * h_scale() / (2.0 * BALLISTIC * sin_e) }
    }
    fn speed(&self, y: f64) -> f64 {
        self.v_e * (-self.k * (-y / h_scale()).exp()).exp()
    }
    fn decel(&self, y: f64) -> f64 {
        let x = (-y / h_scale()).exp();
        rho0() / (2.0 * BALLISTIC) * self.v_e * self.v_e * x * (-2.0 * self.k * x).exp()
    }
    fn y_peak(&self) -> f64 {
        h_scale() * (2.0 * self.k).ln()
    }
    fn v_peak(&self) -> f64 {
        self.v_e * (-0.5f64).exp()
    }
    fn decel_peak(&self) -> f64 {
        self.v_e * self.v_e * self.sin_e / (2.0 * std::f64::consts::E * h_scale())
    }
}

#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    y: f64,
    yd: f64,
    v: f64,
    vd: f64,
    sin_th: f64,
    g: f64,
}

fn sample(t: f64, s: &State3) -> Sample {
    let d = deriv(s, &AERO, 0.0, ENV, &rho_at);
    let r = s.r.norm();
    let up = s.r / r;
    let v = s.v.norm();
    let yd = up.dot(&s.v);
    Sample { t, y: r - R_EARTH_EQ, yd, v, vd: s.v.dot(&d.v) / v, sin_th: -yd / v, g: MU_EARTH / (r * r) }
}

type Stepper = fn(&State3, f64) -> State3;

fn repo_step(s: &State3, h: f64) -> State3 {
    try_step(s, &AERO, 0.0, ENV, &rho_at, h).unwrap()
}

/// Counterexample: forward Euler on the same right-hand side.
fn euler_step(s: &State3, h: f64) -> State3 {
    let k = deriv(s, &AERO, 0.0, ENV, &rho_at);
    State3 { r: s.r + k.r * h, v: s.v + k.v * h }
}

/// Counterexample: RK4 with stages 2 and 3 evaluated at the full step instead
/// of the half step (a plausible coding slip; first order).
fn broken_rk4_step(s: &State3, h: f64) -> State3 {
    let f = |x: &State3| deriv(x, &AERO, 0.0, ENV, &rho_at);
    let add = |x: &State3, k: &State3, c: f64| State3 { r: x.r + k.r * c, v: x.v + k.v * c };
    let k1 = f(s);
    let k2 = f(&add(s, &k1, h));
    let k3 = f(&add(s, &k2, h));
    let k4 = f(&add(s, &k3, h));
    State3 { r: s.r + (k1.r + (k2.r + k3.r) * 2.0 + k4.r) * (h / 6.0), v: s.v + (k1.v + (k2.v + k3.v) * 2.0 + k4.v) * (h / 6.0) }
}

struct Run {
    samples: Vec<Sample>,
    accel_checked: f64,
}

fn integrate(step: Stepper, v_e: f64, theta_deg: f64, h: f64, y_stop: f64) -> Run {
    // Equator, heading east, flight-path angle −θ (below the horizontal).
    let mut s = try_from_spherical(0.0, 0.0, R_EARTH_EQ + y_entry(), v_e, -theta_deg.to_radians(), 90f64.to_radians()).unwrap();
    let mut t = 0.0;
    let mut samples = vec![sample(t, &s)];
    let mut accel_checked = 0.0f64;
    while samples.last().unwrap().y > y_stop {
        s = step(&s, h);
        t += h;
        let smp = sample(t, &s);
        // The drag the integrator applies is ρV²/(2B) along −v̂ (C_L = 0).
        let a = try_aero_accel(&s, &AERO, rho_at(&s.r), 0.0).unwrap().norm();
        let expect = rho_at(&s.r) * smp.v * smp.v / (2.0 * BALLISTIC);
        accel_checked = accel_checked.max((a - expect).abs() / expect.max(f64::MIN_POSITIVE));
        samples.push(smp);
        assert!(samples.len() < 2_000_000, "integration did not reach y_stop");
    }
    Run { samples, accel_checked }
}

fn hermite(p0: f64, p1: f64, d0: f64, d1: f64, h: f64, u: f64) -> f64 {
    let (u2, u3) = (u * u, u * u * u);
    (2.0 * u3 - 3.0 * u2 + 1.0) * p0 + (u3 - 2.0 * u2 + u) * h * d0 + (-2.0 * u3 + 3.0 * u2) * p1 + (u3 - u2) * h * d1
}

impl Run {
    /// Index i such that y_i ≥ y > y_{i+1} (altitude decreases monotonically
    /// here because sin θ > 0 throughout).
    fn bracket(&self, y: f64) -> usize {
        let s = &self.samples;
        assert!(y <= s[0].y && y > s[s.len() - 1].y, "altitude {y} outside the run");
        s.windows(2).position(|w| w[0].y >= y && w[1].y < y).unwrap()
    }
    /// Speed at altitude y: cubic Hermite in time for y(t) and V(t) (error
    /// O(h⁴), the order of RK4), y(t) = y solved by bisection.
    fn speed_at(&self, y: f64) -> f64 {
        let i = self.bracket(y);
        let (a, b) = (self.samples[i], self.samples[i + 1]);
        let h = b.t - a.t;
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if hermite(a.y, b.y, a.yd, b.yd, h, mid) > y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hermite(a.v, b.v, a.vd, b.vd, h, 0.5 * (lo + hi))
    }
    fn decel_at(&self, y: f64) -> f64 {
        let v = self.speed_at(y);
        rho0() * (-y / h_scale()).exp() * v * v / (2.0 * BALLISTIC)
    }
    /// Peak drag deceleration: golden-section search of decel_at(y) around
    /// the largest sample.
    fn decel_peak(&self) -> (f64, f64) {
        let s = &self.samples;
        let a: Vec<f64> = s.iter().map(|p| rho0() * (-p.y / h_scale()).exp() * p.v * p.v / (2.0 * BALLISTIC)).collect();
        let k = (1..a.len() - 1).max_by(|&i, &j| a[i].partial_cmp(&a[j]).unwrap()).unwrap();
        let (mut lo, mut hi) = (s[k + 1].y + 1e-9, s[k - 1].y - 1e-9);
        let gr = 0.5 * (5f64.sqrt() - 1.0);
        for _ in 0..200 {
            let m1 = hi - gr * (hi - lo);
            let m2 = lo + gr * (hi - lo);
            if self.decel_at(m1) > self.decel_at(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let y = 0.5 * (lo + hi);
        (y, self.decel_at(y))
    }
}

/// The assumption-error bound E(y) of the module docs, evaluated on a run.
struct Bound {
    k: f64,
    top: f64,
    /// For each sample i: cumulative gravity term from y_E to y_i and the
    /// largest |sin θ_E / sin θ − 1| from the entry to sample i.
    grav: Vec<f64>,
    drift: Vec<f64>,
}

impl Bound {
    fn new(run: &Run) -> Bound {
        let s = &run.samples;
        let sin_e = s[0].sin_th;
        let (mut grav, mut drift): (Vec<f64>, Vec<f64>) = (vec![0.0], vec![0.0]);
        for w in s.windows(2) {
            let gv = (w[0].g / (w[0].v * w[0].v)).max(w[1].g / (w[1].v * w[1].v));
            grav.push(grav.last().unwrap() + gv * (w[0].y - w[1].y).abs());
            drift.push(f64::max(*drift.last().unwrap(), (sin_e / w[1].sin_th - 1.0).abs()));
        }
        let k = rho0() * h_scale() / (2.0 * BALLISTIC * sin_e);
        Bound { k, top: k * (-y_entry() / h_scale()).exp(), grav, drift }
    }
    fn at(&self, run: &Run, y: f64) -> f64 {
        let i = run.bracket(y) + 1;
        self.k * (-y / h_scale()).exp() * self.drift[i] + self.top + self.grav[i]
    }
}

#[derive(Debug)]
struct Report {
    y_peak_ref: f64,
    y_peak_sim: f64,
    v_err: f64,
    v_bound: f64,
    a_err: f64,
    a_bound: f64,
    order: f64,
    profile_worst_ratio: f64,
}

/// The whole C76 Allen–Eggers check for one entry case; Err names the first
/// condition that fails.
fn check_case(step: Stepper, v_e: f64, theta_deg: f64, k_scale: f64) -> Result<Report, String> {
    let sin_e = theta_deg.to_radians().sin();
    let reference = AllenEggers::new(v_e, sin_e, k_scale);
    let exact_ref = AllenEggers::new(v_e, sin_e, 1.0);
    let y1 = exact_ref.y_peak();
    if !(y1 > 0.0) {
        return Err(format!("y1 = {y1} m: peak below sea level, eq. (20) case, outside the check"));
    }
    let y_stop = y1 - 2.0 * h_scale();
    let tau = h_scale() / (v_e * sin_e);
    let runs: Vec<Run> = STEPS.iter().map(|&f| integrate(step, v_e, theta_deg, f * tau, y_stop)).collect();
    for r in &runs {
        if r.accel_checked > 1e-12 {
            return Err(format!("aero acceleration differs from ρV²/2B by {:.1e}", r.accel_checked));
        }
    }
    let fine = &runs[2];
    let bound = Bound::new(fine);

    // (a) Numerical convergence of ln V(y1): observed order 4 ± 0.5.
    let q: Vec<f64> = runs.iter().map(|r| r.speed_at(y1).ln()).collect();
    let (d1, d2) = ((q[0] - q[1]).abs(), (q[1] - q[2]).abs());
    if d1 < 1e-12 {
        return Err(format!("step differences {d1:.1e} at roundoff; choose larger steps"));
    }
    let order = (d1 / d2).log2();
    if (order - P as f64).abs() > 0.5 {
        return Err(format!("observed order {order:.2}, expected {P} ± 0.5"));
    }
    let num_v = S * d2 / (2f64.powi(P) - 1.0);

    // (b) Speed at the peak altitude, eqs. (15)–(16).
    let v_err = (fine.speed_at(y1) / reference.v_peak()).ln().abs();
    let v_bound = bound.at(fine, y1) + num_v;
    if v_err > v_bound {
        return Err(format!("|ln V(y1)/V1| = {v_err:.3e} > bound {v_bound:.3e}"));
    }

    // (c) Speed profile from the entry down to y1 − 2H, eq. (13).
    let mut worst_ratio = 0.0f64;
    for j in 0..25 {
        let y = y_stop + 1.0 + (y_entry() - 2_000.0 - y_stop) * j as f64 / 24.0;
        let qs: Vec<f64> = runs.iter().map(|r| r.speed_at(y).ln()).collect();
        let num = S * (qs[1] - qs[2]).abs() / (2f64.powi(P) - 1.0);
        let err = (qs[2] - reference.speed(y).ln()).abs();
        let b = bound.at(fine, y) + num;
        if err > b {
            return Err(format!("|ln V/V_AE| = {err:.3e} > bound {b:.3e} at y = {y:.0} m"));
        }
        worst_ratio = worst_ratio.max(err / b);
    }

    // (d) Peak drag deceleration, eq. (17).
    let peaks: Vec<(f64, f64)> = runs.iter().map(|r| r.decel_peak()).collect();
    let num_a = S * (peaks[1].1.ln() - peaks[2].1.ln()).abs() / (2f64.powi(P) - 1.0);
    let a_err = (peaks[2].1 / reference.decel_peak()).ln().abs();
    // a_sim,peak = a_sim(y_s) ≤ a_AE(y_s) e^{2E(y_s)} ≤ a_AE,max e^{2E(y_s)} and
    // a_sim,peak ≥ a_sim(y1) ≥ a_AE,max e^{−2E(y1)}, so only E at the two
    // peak altitudes enters.
    let a_bound = 2.0 * f64::max(bound.at(fine, peaks[2].0), bound.at(fine, y1)) + num_a;
    if a_err > a_bound {
        return Err(format!("|ln a_peak/a_AE| = {a_err:.3e} > bound {a_bound:.3e}"));
    }
    Ok(Report { y_peak_ref: y1, y_peak_sim: peaks[2].0, v_err, v_bound, a_err, a_bound, order, profile_worst_ratio: worst_ratio })
}

/// Entry cases: the paper's three vertical entry speeds (p. 3) and one
/// inclined case where gravity and curvature bend the path.
const CASES: [(f64, f64); 5] = [
    (10_000.0 * FT, 90.0),
    (20_000.0 * FT, 90.0),
    (30_000.0 * FT, 90.0),
    (20_000.0 * FT, 45.0),
    (20_000.0 * FT, 30.0),
];

#[test]
fn c76_allen_eggers_peak_formulas_follow_from_eq14() {
    // Independent of the integrator: maximise eq. (14) numerically and check
    // eqs. (15), (16), (17) (transcription check of the reference).
    for &(v_e, th) in &CASES {
        let r = AllenEggers::new(v_e, th.to_radians().sin(), 1.0);
        let (mut lo, mut hi) = (-50_000.0, 150_000.0);
        let gr = 0.5 * (5f64.sqrt() - 1.0);
        for _ in 0..300 {
            let m1 = hi - gr * (hi - lo);
            let m2 = lo + gr * (hi - lo);
            if r.decel(m1) > r.decel(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let y = 0.5 * (lo + hi);
        let rel_a = (r.decel(y) / r.decel_peak() - 1.0).abs();
        let rel_v = (r.speed(r.y_peak()) / r.v_peak() - 1.0).abs();
        println!("C76 A&E: V_E {v_e:.1} m/s θ {th}°: y1 {:.1} m (search {y:.1}), peak {:.2} g, |Δa|/a {rel_a:.1e}, |ΔV|/V {rel_v:.1e}", r.y_peak(), r.decel_peak() / starship_core::env::constants::G0);
        assert!(rel_a < 1e-9 && rel_v < 1e-12);
        assert!((y - r.y_peak()).abs() < 1.0, "peak altitude {y} vs eq. (15) {}", r.y_peak());
    }
}

#[test]
fn c76_repo_integrator_matches_allen_eggers_within_derived_bound() {
    for &(v_e, th) in &CASES {
        let rep = check_case(repo_step, v_e, th, 1.0).unwrap_or_else(|e| panic!("V_E {v_e} θ {th}: {e}"));
        println!(
            "C76 A&E vs entry3d: V_E {v_e:.1} m/s θ {th}°: y1 {:.0} m (sim peak {:.0} m), |ln V/V1| {:.3e} ≤ {:.3e}, |ln a/a_max| {:.3e} ≤ {:.3e}, order {:.2}, profile worst err/bound {:.6}",
            rep.y_peak_ref, rep.y_peak_sim, rep.v_err, rep.v_bound, rep.a_err, rep.a_bound, rep.order, rep.profile_worst_ratio
        );
    }
}

#[test]
fn c76_counterexample_euler_fails() {
    for &(v_e, th) in &CASES {
        let r = check_case(euler_step, v_e, th, 1.0);
        println!("C76 counterexample Euler V_E {v_e:.1} θ {th}°: {:?}", r.as_ref().err());
        assert!(r.as_ref().is_err_and(|e| e.starts_with("observed order")));
    }
}

#[test]
fn c76_counterexample_full_step_stages_fails() {
    for &(v_e, th) in &CASES {
        let r = check_case(broken_rk4_step, v_e, th, 1.0);
        println!("C76 counterexample RK4 full-step stages V_E {v_e:.1} θ {th}°: {:?}", r.as_ref().err());
        assert!(r.as_ref().is_err_and(|e| e.starts_with("observed order")));
    }
}

#[test]
fn c76_counterexample_reference_k_ten_percent_high_fails() {
    for &(v_e, th) in &CASES {
        let r = check_case(repo_step, v_e, th, 1.1);
        println!("C76 counterexample K×1.1 V_E {v_e:.1} θ {th}°: {:?}", r.as_ref().err());
        assert!(r.as_ref().is_err_and(|e| e.contains("> bound")));
    }
}
