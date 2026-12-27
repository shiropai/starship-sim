//! C106 — Variable-mass rigid body (spec §16.9; Duet D-27).
//! Pass: momentum and angular momentum are conserved under variable mass,
//! checked against published closed-form cases, not against the code itself.
//!
//! Source of the equations and of the closed-form cases: F. O. Eke,
//! "Dynamics of Variable Mass Systems", NASA/CR-1998-208246 (final report of
//! NASA grant NAG-2-4003, University of California, Davis, 1998),
//! NTRS 19980210404, https://ntrs.nasa.gov/citations/19980210404
//! (PDF sha256 a39b73fc0141da56c26cff1e63b013d827be6fb8a680de399b7d78f62bc076e6):
//! - eq. (4.1), printed p. 41: M = I·α + ω×I·ω + (ᴮdI/dt)·ω + ∫ρ[p×(ω×p)](v_r·n)dS;
//! - eq. (4.10), p. 43: the integral for a circular exit of radius R with a
//!   uniform exit velocity, −ṁ[(ℓ² + R²/4)(ω_x b₁ + ω_y b₂) + (R²/2)ω_z b₃];
//! - eqs. (4.18)-(4.22), pp. 44-45: I_z ω̇_z + θ ω_z = 0, ω_xy = ω_xy0 exp(−∫φ/I dt),
//!   θ = İ_z − ṁR²/2, φ = İ − ṁ(ℓ² + R²/4);
//! - §4.3.1, eqs. (4.26)-(4.31), pp. 47-48, uniform burn: I = m(R²/4 + h²/3),
//!   I_z = mR²/2, θ = 0 (spin constant), φ = −(2/3)ṁh²;
//! - §4.3.2, eqs. (4.32)-(4.39), pp. 49-50, end burn: m = 2ρπR²z,
//!   I = m(R²/4 + z²/3), İ = ṁ(R²/4 + z²), ℓ = 2h − z, φ = ṁh²(4z/h − 4).
//! The closed forms of ω_xy(t) below are 【推導】: eq. (4.22) integrated with
//! ṁ constant (uniform burn: ω_xy = ω_xy0 (m/m₀)^k, k = (2h²/3)/(R²/4 + h²/3);
//! end burn: ∫φ/I dt = 12h[G(z) − G(h)], G(ζ) = −(h/a²) ln ζ + (h/2a²) ln(ζ² + a²)
//! + (1/a) atan(ζ/a), a² = 3R²/4, partial fractions). Cylinder sizes, masses,
//! rates and spin rates are test inputs, not vehicle values.
//!
//! Tolerances: each analytic comparison is run at four steps; the error must
//! fall at RK4's fourth order (observed order ≥ 3.5 on every pair above
//! 1e-12) and the bound is about ten times the error measured at the finest
//! step (the measured value is written next to each bound).

use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};
use starship_core::check::InputError as CheckError;
use starship_core::physics::rigid_body::{try_derivative_variable, JetExit, VaryingInertia};
use starship_core::physics::structure::{try_composite, CompositeMass, MassPart};
use starship_core::physics::{try_derivative, try_rk4_step, BodyDeriv, BodyState, InputError, Loads};

fn diag(a: f64, b: f64, c: f64) -> Matrix3<f64> {
    Matrix3::from_diagonal(&Vector3::new(a, b, c))
}

fn state(m: f64, w: Vector3<f64>) -> BodyState {
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), m).unwrap();
    s.w = w;
    s
}

/// Integrate from t = 0 to `t_end` with `n` RK4 steps; `f` gives the derivative.
fn run<F>(s0: BodyState, t_end: f64, n: usize, mut f: F) -> Vec<BodyState>
where
    F: FnMut(f64, &BodyState) -> Result<BodyDeriv, InputError>,
{
    let h = t_end / n as f64;
    let mut out = vec![s0];
    let mut s = s0;
    for i in 0..n {
        s = try_rk4_step(i as f64 * h, &s, h, &mut f).unwrap();
        s.try_normalize().unwrap();
        out.push(s);
    }
    out
}

fn fmt_e(e: &[f64]) -> String {
    let v: Vec<String> = e.iter().map(|x| format!("{x:.3e}")).collect();
    format!("[{}]", v.join(", "))
}

/// Observed orders log2(e(h)/e(h/2)); pairs whose finer error is below 1e-12
/// (round-off level for these runs) are not checked.
fn checked_orders(name: &str, e: &[f64]) -> Vec<f64> {
    let all: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
    let ok: Vec<f64> = e.windows(2).zip(&all).filter(|(w, _)| w[1] >= 1e-12).map(|(_, o)| *o).collect();
    println!("C106: {name}: errors {}, orders {all:.3?}, checked {ok:.3?}", fmt_e(e));
    assert!(!ok.is_empty(), "{name}: no pair above round-off");
    ok
}

// ---------------------------------------------------------------------------
// Eke §4.3.1: uniform burn.

const R: f64 = 1.5;
const H: f64 = 4.0;
const M0: f64 = 1000.0;
const MDOT: f64 = -10.0;
const BURN: f64 = 70.0; // to m = 300 kg

fn uniform_inertia(m: f64) -> VaryingInertia {
    let it = R * R / 4.0 + H * H / 3.0; // eq. (4.26)
    let iz = R * R / 2.0; // eq. (4.27)
    VaryingInertia::try_new(diag(m * it, m * it, m * iz), diag(MDOT * it, MDOT * it, MDOT * iz)).unwrap() // eqs. (4.28), (4.29)
}

/// Exit at the right face, ℓ = h from the mass centre, radius R (Fig. 4.2).
fn uniform_exit() -> JetExit {
    JetExit { centre: Vector3::new(0.0, 0.0, H), normal: Vector3::new(0.0, 0.0, 1.0), radius: R }
}

fn uniform_exact(m: f64, w0: Vector3<f64>) -> (f64, f64) {
    let k = (2.0 * H * H / 3.0) / (R * R / 4.0 + H * H / 3.0);
    (w0.z, w0.xy().norm() * (m / M0).powf(k))
}

fn uniform_run(n: usize, mode: &str, w0: Vector3<f64>) -> BodyState {
    *uniform_traj(n, mode, w0).last().unwrap()
}

fn uniform_traj(n: usize, mode: &str, w0: Vector3<f64>) -> Vec<BodyState> {
    let exit = uniform_exit();
    let loads = Loads { mdot: MDOT, ..Default::default() };
    let s = run(state(M0, w0), BURN, n, |_, x| {
        let vi = uniform_inertia(x.m);
        match mode {
            "eke" => try_derivative_variable(x, &vi, &loads, Some(&exit)),
            "rigid" => try_derivative(x, &vi.inertia, &vi.inertia_inv, &loads),
            "idot_only" => try_derivative_variable(x, &vi, &loads, None),
            "jet_only" => {
                let vj = VaryingInertia { inertia_dot: Matrix3::zeros(), ..vi };
                try_derivative_variable(x, &vj, &loads, Some(&exit))
            }
            _ => unreachable!(),
        }
    });
    s
}

/// Largest relative error of ω_z and |ω_xy| over the trajectory.
fn worst<F: Fn(&BodyState) -> (f64, f64)>(traj: &[BodyState], exact: F) -> f64 {
    traj.iter()
        .map(|s| {
            let (wz, wxy) = exact(s);
            ((s.w.z - wz) / wz).abs().max(((s.w.xy().norm() - wxy) / wxy).abs())
        })
        .fold(0.0, f64::max)
}

#[test]
fn c106_uniform_burn_matches_eke() {
    let w0 = Vector3::new(0.3, 0.0, 2.0);
    let steps = [700, 1400, 2800, 5600];
    let mut e = vec![];
    for &n in &steps {
        let traj = uniform_traj(n, "eke", w0);
        let s = *traj.last().unwrap();
        let (wz, wxy) = uniform_exact(s.m, w0);
        // Full transverse vector: Eke eqs. (4.11)-(4.12) with I_z/I constant
        // turn (ω_x, ω_y) at λ = (I_z − I) ω_z / I while |ω_xy| follows (4.22)
        // (【推導】), so the phase error is checked too.
        let it = R * R / 4.0 + H * H / 3.0;
        let lam = (R * R / 2.0 - it) / it * w0.z;
        let dt = BURN / n as f64;
        let err = traj
            .iter()
            .enumerate()
            .map(|(k, x)| {
                let (wz, wxy) = uniform_exact(x.m, w0);
                let ph = lam * k as f64 * dt;
                let ex = Vector3::new(wxy * ph.cos(), wxy * ph.sin(), wz);
                (x.w - ex).norm() / ex.norm()
            })
            .fold(0.0, f64::max);
        println!("C106: uniform burn n = {n}: m = {:.6} kg, ω_z = {:.12} (exact {wz}), |ω_xy| = {:.12} (exact {wxy:.12})", s.m, s.w.z, s.w.xy().norm());
        e.push(err);
    }
    let ok = checked_orders("uniform burn (Eke 4.3.1)", &e);
    assert!(ok.iter().all(|&o| o >= 3.5), "fourth order lost: {ok:?}");
    assert!(e[3] < 6e-8, "uniform burn error {}", e[3]); // measured 5.4e-9
    // The transverse rate must really have decayed (so the test can tell a
    // missing term): exact ω_xy at burnout is 0.3 (0.3)^k, k ≈ 1.75.
    let (_, wxy) = uniform_exact(M0 + MDOT * BURN, w0);
    assert!(wxy < 0.3 * 0.2, "test case too weak: ω_xy = {wxy}");
}

/// Counterexamples: leaving out −İω, jet damping or both breaks Eke's result.
#[test]
fn c106_uniform_burn_counterexamples() {
    let w0 = Vector3::new(0.3, 0.0, 2.0);
    let (wz, wxy) = uniform_exact(M0 + MDOT * BURN, w0);
    for mode in ["rigid", "idot_only", "jet_only"] {
        let s = uniform_run(5600, mode, w0);
        let ez = ((s.w.z - wz) / wz).abs();
        let exy = ((s.w.xy().norm() - wxy) / wxy).abs();
        println!("C106: counterexample {mode}: ω_z = {:.6} (exact {wz}), |ω_xy| = {:.6} (exact {wxy:.6}), errors {ez:.3e} {exy:.3e}", s.w.z, s.w.xy().norm());
        assert!(ez.max(exy) > 0.1, "{mode} should not match Eke");
    }
    // −İω alone spins the body up as m₀/m (θ = İ_z): 2.0 × 1000/300.
    let s = uniform_run(5600, "idot_only", w0);
    assert!((s.w.z - 2.0 * M0 / s.m).abs() < 1e-8, "İω-only spin {}", s.w.z);
}

// ---------------------------------------------------------------------------
// Eke §4.3.2: end burn.

const ZF: f64 = 0.6 * H; // burnout at z = 0.6 h

fn end_props(m: f64) -> (VaryingInertia, JetExit) {
    let z = H * m / M0; // eq. (4.32): m ∝ z, m = M0 at z = h
    let it = R * R / 4.0 + z * z / 3.0; // eq. (4.34)
    let itd = R * R / 4.0 + z * z; // eq. (4.35)
    let vi = VaryingInertia::try_new(diag(m * it, m * it, m * R * R / 2.0), diag(MDOT * itd, MDOT * itd, MDOT * R * R / 2.0)).unwrap();
    let exit = JetExit { centre: Vector3::new(0.0, 0.0, 2.0 * H - z), normal: Vector3::new(0.0, 0.0, 1.0), radius: R }; // eq. (4.38)
    (vi, exit)
}

fn end_exact(z: f64, w0: f64) -> f64 {
    let a2 = 0.75 * R * R;
    let a = a2.sqrt();
    let g = |x: f64| -(H / a2) * x.ln() + (H / (2.0 * a2)) * (x * x + a2).ln() + (x / a).atan() / a;
    w0 * (-12.0 * H * (g(z) - g(H))).exp()
}

#[test]
fn c106_end_burn_matches_eke() {
    let w0 = Vector3::new(0.2, -0.1, 1.5);
    let burn = M0 * (1.0 - ZF / H) / -MDOT;
    let loads = Loads { mdot: MDOT, ..Default::default() };
    let steps = [700, 1400, 2800, 5600];
    let mut e = vec![];
    for &n in &steps {
        let traj = run(state(M0, w0), burn, n, |_, x| {
            let (vi, exit) = end_props(x.m);
            try_derivative_variable(x, &vi, &loads, Some(&exit))
        });
        let s = *traj.last().unwrap();
        let z = H * s.m / M0;
        let wxy = end_exact(z, w0.xy().norm());
        let err = worst(&traj, |x| (w0.z, end_exact(H * x.m / M0, w0.xy().norm())));
        println!("C106: end burn n = {n}: z = {z:.9} m, ω_z = {:.12}, |ω_xy| = {:.12} (exact {wxy:.12})", s.w.z, s.w.xy().norm());
        e.push(err);
    }
    let ok = checked_orders("end burn (Eke 4.3.2)", &e);
    assert!(ok.iter().all(|&o| o >= 3.5), "fourth order lost: {ok:?}");
    assert!(e[3] < 3e-9, "end burn error {}", e[3]); // measured 2.0e-10
    // The direction of ω_xy too 【推導】: Eke (4.11)-(4.12) turn it at
    // (I_z/I − 1) ω_z, with I_z/I = 2a²/(a² + z²), a² = 3R²/4, and z falling at
    // the constant rate c = h|ṁ|/m₀, so the angle turned is
    // ω_z [2a (atan(h/a) − atan(z/a))/c − t].
    let a = (0.75 * R * R).sqrt();
    let c = H * -MDOT / M0;
    let turned = |t: f64| w0.z * (2.0 * a * ((H / a).atan() - ((H - c * t) / a).atan()) / c - t);
    let mut e = vec![];
    for &n in &steps {
        let traj = run(state(M0, w0), burn, n, |_, x| {
            let (vi, exit) = end_props(x.m);
            try_derivative_variable(x, &vi, &loads, Some(&exit))
        });
        let off = |k: usize, x: &BodyState| {
            let t = k as f64 * burn / n as f64;
            let (sin, cos) = turned(t).sin_cos();
            let size = end_exact(H * x.m / M0, 1.0);
            let ex = Vector3::new((w0.x * cos - w0.y * sin) * size, (w0.x * sin + w0.y * cos) * size, w0.z);
            (x.w - ex).norm() / ex.norm()
        };
        e.push(traj.iter().enumerate().map(|(k, x)| off(k, x)).fold(0.0, f64::max));
    }
    let ok = checked_orders("end burn with its direction", &e);
    assert!(ok.iter().all(|&o| o >= 3.5), "fourth order lost: {ok:?}");
    assert!(e[3] < 6e-8, "end burn direction error {}", e[3]); // bound of the uniform burn
    assert!(turned(burn).abs() > 1.0, "test case too weak: turned {}", turned(burn));
    // Eq. (4.40)-(4.41): φ starts at 0 and ends positive, so ω_xy decays.
    assert!(end_exact(ZF, 1.0) < 0.9);
}

// ---------------------------------------------------------------------------
// Jet damping matrix against a direct quadrature of Eke's surface integral.

/// ∫ ρ (v_r·n) p × (ω × p) dS over a uniform circular exit, midpoint rule in
/// r (nr rings) and θ (nt sectors); p = c + s, s in the exit plane.
fn flux_quadrature(exit: &JetExit, mdot_out: f64, w: &Vector3<f64>, nr: usize, nt: usize) -> Vector3<f64> {
    let n = exit.normal.normalize();
    let a = if n.x.abs() < 0.9 { Vector3::x() } else { Vector3::y() };
    let e1 = n.cross(&a).normalize();
    let e2 = n.cross(&e1);
    let flux = mdot_out / (std::f64::consts::PI * exit.radius * exit.radius); // ρ v_r·n
    let (dr, dt) = (exit.radius / nr as f64, 2.0 * std::f64::consts::PI / nt as f64);
    let mut sum = Vector3::zeros();
    for i in 0..nr {
        let r = (i as f64 + 0.5) * dr;
        for j in 0..nt {
            let th = (j as f64 + 0.5) * dt;
            let p = exit.centre + (e1 * th.cos() + e2 * th.sin()) * r;
            sum += p.cross(&w.cross(&p)) * (flux * r * dr * dt);
        }
    }
    sum
}

#[test]
fn c106_jet_damping_matrix() {
    // Eke eq. (4.10): on-axis exit, ℓ = 3 m, R = 1.2 m.
    let (l, r, mo) = (3.0, 1.2, 25.0);
    let exit = JetExit { centre: Vector3::new(0.0, 0.0, -l), normal: Vector3::new(0.0, 0.0, -1.0), radius: r };
    let d = exit.try_damping_matrix(mo).unwrap();
    let expect = diag(mo * (l * l + r * r / 4.0), mo * (l * l + r * r / 4.0), mo * r * r / 2.0);
    println!("C106: Eke (4.10) matrix {d:?}");
    assert!((d - expect).abs().max() < 1e-12 * expect.abs().max());

    // A tilted, off-axis exit: closed form against quadrature, converging as
    // the midpoint rule's (Δr)² (θ sum is exact for these trig terms).
    let exit = JetExit { centre: Vector3::new(0.4, -0.7, -5.0), normal: Vector3::new(0.2, 0.1, -1.0), radius: 0.9 };
    let w = Vector3::new(0.31, -0.17, 0.52);
    let closed = -(exit.try_damping_matrix(mo).unwrap() * w);
    let mut e = vec![];
    for nr in [25, 50, 100, 200] {
        let q = -flux_quadrature(&exit, mo, &w, nr, 64);
        e.push((q - closed).norm() / closed.norm());
    }
    let o: Vec<f64> = e.windows(2).map(|p| (p[0] / p[1]).log2()).collect();
    println!("C106: jet damping vs quadrature: errors {}, orders {o:.3?}", fmt_e(&e));
    assert!(o.iter().all(|&x| x > 1.9 && x < 2.1), "quadrature should converge at order 2: {o:?}");
    assert!(e[3] < 1e-5);
}

// ---------------------------------------------------------------------------
// Angular momentum budgets.

/// H in ECI = q (I ω).
fn h_eci(s: &BodyState, inertia: &Matrix3<f64>) -> Vector3<f64> {
    UnitQuaternion::from_quaternion(s.q) * (inertia * s.w)
}

/// Mass moving inside a body that loses none (Eke eq. 4.1 with no flux):
/// H = I(t) ω stays constant in ECI. Asymmetric, time-varying inertia.
fn inner_inertia(t: f64) -> VaryingInertia {
    let (s, c) = ((0.3 * t).sin(), (0.3 * t).cos());
    let i = Matrix3::new(800.0 + 200.0 * s, 30.0 * s, -20.0 * c, 30.0 * s, 650.0 - 100.0 * s, 15.0, -20.0 * c, 15.0, 300.0 + 50.0 * c);
    let id = Matrix3::new(60.0 * c, 9.0 * c, 6.0 * s, 9.0 * c, -30.0 * c, 0.0, 6.0 * s, 0.0, -15.0 * s);
    VaryingInertia::try_new(i, id).unwrap()
}

#[test]
fn c106_internal_motion_conserves_angular_momentum() {
    let w0 = Vector3::new(0.4, -0.25, 0.9);
    let t_end = 30.0;
    let loads = Loads::default();
    let h0 = h_eci(&state(1.0e4, w0), &inner_inertia(0.0).inertia);
    let mut e = vec![];
    for n in [300, 600, 1200, 2400] {
        let traj = run(state(1.0e4, w0), t_end, n, |t, x| try_derivative_variable(x, &inner_inertia(t), &loads, None));
        let h = t_end / n as f64;
        let worst = traj.iter().enumerate().map(|(k, s)| (h_eci(s, &inner_inertia(k as f64 * h).inertia) - h0).norm()).fold(0.0, f64::max) / h0.norm();
        e.push(worst);
    }
    let ok = checked_orders("internal motion |ΔH|/|H₀|", &e);
    assert!(ok.iter().all(|&o| o >= 3.5), "{ok:?}");
    assert!(e[3] < 5e-9, "angular momentum drift {}", e[3]); // measured 4.9e-10

    // Counterexample: the rigid-body equation with the same I(t) (no −İω).
    let traj = run(state(1.0e4, w0), t_end, 2400, |t, x| {
        let vi = inner_inertia(t);
        try_derivative(x, &vi.inertia, &vi.inertia_inv, &loads)
    });
    let drift = (h_eci(traj.last().unwrap(), &inner_inertia(t_end).inertia) - h0).norm() / h0.norm();
    println!("C106: rigid equation with I(t): |ΔH|/|H₀| = {drift:.3e}");
    assert!(drift > 1e-2);
}

/// Mass leaving through a nozzle: H_body(t) + ∫ R J dτ = H₀ in ECI, J the
/// angular momentum carried out per second, from the quadrature above (not
/// from `try_damping_matrix`). Vehicle: dry structure plus a tank draining
/// from the bottom (its mass centre moves up), so the vehicle mass centre and
/// the exit distance change with time. All sizes are test inputs.
fn tank_vehicle(t: f64) -> (CompositeMass, f64) {
    let (rt, len0, m0, mdot) = (2.0, 12.0, 6000.0, -60.0);
    let m = m0 + mdot * t;
    let len = len0 * m / m0;
    let lend = len0 * mdot / m0;
    let cyl = |m: f64, l: f64| diag(m * (3.0 * rt * rt + l * l) / 12.0, m * (3.0 * rt * rt + l * l) / 12.0, m * rt * rt / 2.0);
    // d/dt of m(3R² + L²)/12 with L ∝ m: ṁ(3R² + L²)/12 + m·2L·L̇/12.
    let cyl_dot = (mdot * (3.0 * rt * rt + len * len) + m * 2.0 * len * lend) / 12.0;
    let liquid = MassPart {
        m,
        mdot,
        cm: Vector3::new(0.3, 0.0, -10.0 + len / 2.0),
        cm_dot: Vector3::new(0.0, 0.0, lend / 2.0),
        inertia: cyl(m, len),
        inertia_dot: diag(cyl_dot, cyl_dot, mdot * rt * rt / 2.0),
    };
    let dry = MassPart { m: 4000.0, mdot: 0.0, cm: Vector3::new(0.0, 0.1, 2.0), cm_dot: Vector3::zeros(), inertia: diag(9.0e4, 9.5e4, 1.2e4), inertia_dot: Matrix3::zeros() };
    (try_composite(&[liquid, dry]).unwrap(), -mdot)
}

fn tank_exit(c: &CompositeMass) -> JetExit {
    // Nozzle exit fixed in the body at (0.2, 0, -14) from the body origin.
    JetExit { centre: Vector3::new(0.2, 0.0, -14.0) - c.cm, normal: Vector3::new(0.05, 0.0, -1.0), radius: 0.8 }
}

#[test]
fn c106_jet_angular_momentum_budget() {
    let w0 = Vector3::new(0.05, -0.08, 0.3);
    let t_end = 60.0;
    let props = |t: f64| {
        let (c, mo) = tank_vehicle(t);
        (VaryingInertia::try_new(c.inertia, c.inertia_dot).unwrap(), tank_exit(&c), mo, c)
    };
    let m0 = tank_vehicle(0.0).0.m;
    let h0 = h_eci(&state(m0, w0), &props(0.0).0.inertia);
    let mut e = vec![];
    for n in [150, 300, 600, 1200] {
        let traj = run(state(m0, w0), t_end, n, |t, x| {
            let (vi, exit, mo, _) = props(t);
            try_derivative_variable(x, &vi, &Loads { mdot: -mo, ..Default::default() }, Some(&exit))
        });
        let h = t_end / n as f64;
        // J(t) in ECI at each step; composite Simpson over step pairs.
        let j: Vec<Vector3<f64>> = traj
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let (_, exit, mo, _) = props(k as f64 * h);
                UnitQuaternion::from_quaternion(s.q) * flux_quadrature(&exit, mo, &s.w, 400, 64)
            })
            .collect();
        let mut out = Vector3::zeros();
        let mut worst: f64 = 0.0;
        for k in (0..n).step_by(2) {
            out += (j[k] + j[k + 1] * 4.0 + j[k + 2]) * (h / 3.0);
            let hb = h_eci(&traj[k + 2], &props((k + 2) as f64 * h).0.inertia);
            worst = worst.max((hb + out - h0).norm() / h0.norm());
        }
        let hb_end = h_eci(&traj[n], &props(t_end).0.inertia);
        println!("C106: jet budget n = {n}: |H_body| {:.6} → {:.6}, |∫J| = {:.6}, worst |H_body + ∫J − H₀|/|H₀| = {worst:.3e}", h0.norm(), hb_end.norm(), out.norm());
        e.push(worst);
    }
    // The budget error falls at RK4/Simpson's fourth order until it reaches
    // the floor of the 400-ring quadrature of J (about 4e-8 of H₀; the
    // quadrature converges at order 2, test c106_jet_damping_matrix); the
    // bound is ten times the finest value. H_body must also really change.
    println!("C106: jet budget errors {}", fmt_e(&e));
    assert!(e[3] < 4e-7, "angular momentum budget does not close: {}", e[3]); // measured 3.9e-8
    let traj = run(state(m0, w0), t_end, 1200, |t, x| {
        let (vi, exit, mo, _) = props(t);
        try_derivative_variable(x, &vi, &Loads { mdot: -mo, ..Default::default() }, Some(&exit))
    });
    let lost = (h_eci(&traj[1200], &props(t_end).0.inertia) - h0).norm() / h0.norm();
    println!("C106: jet budget: H_body changed by {lost:.3}");
    assert!(lost > 0.1);
}

// ---------------------------------------------------------------------------
// Composite mass properties.

#[test]
fn c106_composite_rates_match_finite_differences() {
    let at = |t: f64| tank_vehicle(t).0;
    let t = 17.0;
    let c = at(t);
    let mut e = vec![];
    for dt in [0.4, 0.2, 0.1, 0.05] {
        let (p, m) = (at(t + dt), at(t - dt));
        let di = (p.inertia - m.inertia) / (2.0 * dt);
        let dc = (p.cm - m.cm) / (2.0 * dt);
        let err = ((di - c.inertia_dot).abs().max() / c.inertia_dot.abs().max()).max((dc - c.cm_dot).norm() / c.cm_dot.norm());
        e.push(err);
    }
    let o: Vec<f64> = e.windows(2).map(|p| (p[0] / p[1]).log2()).collect();
    println!("C106: composite İ, ċ vs central differences: errors {}, orders {o:.3?}; ċ = {:?}", fmt_e(&e), c.cm_dot);
    // Central differences converge at order 2 to the analytic rates (or are
    // exact to round-off when the rate is linear in t).
    assert!(e.iter().all(|&x| x < 1e-9) || o.iter().all(|&x| x > 1.9 && x < 2.1), "{e:?} {o:?}");
    assert!(c.cm_dot.norm() > 1e-3, "mass centre should move");
}

#[test]
fn c106_composite_point_masses() {
    // Two point masses on the z axis: I_xx = I_yy = m₁m₂ d²/(m₁ + m₂) about the mass centre.
    let pm = |m: f64, z: f64| MassPart { m, mdot: 0.0, cm: Vector3::new(0.0, 0.0, z), cm_dot: Vector3::zeros(), inertia: Matrix3::zeros(), inertia_dot: Matrix3::zeros() };
    let c = try_composite(&[pm(3.0, 1.0), pm(5.0, -3.0)]).unwrap();
    let mu = 3.0 * 5.0 / 8.0;
    assert!((c.cm.z - (3.0 - 15.0) / 8.0).abs() < 1e-15);
    assert!((c.inertia[(0, 0)] - mu * 16.0).abs() < 1e-12 && (c.inertia[(1, 1)] - mu * 16.0).abs() < 1e-12 && c.inertia[(2, 2)].abs() < 1e-15);
    // Errors.
    assert!(matches!(try_composite(&[]), Err(CheckError::OutOfDomain(_))));
    assert!(matches!(try_composite(&[pm(-1.0, 0.0), pm(3.0, 1.0)]), Err(CheckError::OutOfDomain(_))));
    assert!(matches!(try_composite(&[pm(0.0, 0.0)]), Err(CheckError::OutOfDomain(_))));
    assert!(matches!(try_composite(&[pm(f64::NAN, 0.0)]), Err(CheckError::NotFinite(_))));
}

// ---------------------------------------------------------------------------
// Existing behaviour and errors.

#[test]
fn c106_reduces_to_try_derivative_bit_for_bit() {
    let i = Matrix3::new(500.0, 12.0, -3.0, 12.0, 420.0, 7.0, -3.0, 7.0, 180.0);
    let vi = VaryingInertia::try_new(i, Matrix3::zeros()).unwrap();
    for k in 0..20 {
        let f = k as f64;
        let mut s = state(900.0 + f, Vector3::new(0.1 * f - 0.7, 0.3 - 0.05 * f, 0.2 + 0.01 * f));
        s.r = Vector3::new(6.4e6 + f, 1.0e3 * f, -5.0);
        s.v = Vector3::new(1.0, 7.5e3, f);
        s.q = Quaternion::new(0.9, 0.1 * f, -0.2, 0.3).normalize();
        let loads = Loads { force_eci: Vector3::new(1.0e5, -f, 3.0), accel_eci: Vector3::new(-9.8, 0.1, f), torque_body: Vector3::new(f, -2.0, 5.0), mdot: -0.5 * f };
        let a = try_derivative(&s, &vi.inertia, &vi.inertia_inv, &loads).unwrap();
        let b = try_derivative_variable(&s, &vi, &loads, None).unwrap();
        let bits = |d: &BodyDeriv| [d.dr.x, d.dr.y, d.dr.z, d.dv.x, d.dv.y, d.dv.z, d.dq.w, d.dq.i, d.dq.j, d.dq.k, d.dw.x, d.dw.y, d.dw.z, d.dm].map(f64::to_bits);
        assert_eq!(bits(&a), bits(&b), "case {k}");
    }
}

#[test]
fn c106_illegal_inputs() {
    let vi = uniform_inertia(M0);
    let s = state(M0, Vector3::new(0.1, 0.0, 1.0));
    let ok = Loads { mdot: MDOT, ..Default::default() };
    let exit = uniform_exit();
    assert!(try_derivative_variable(&s, &vi, &ok, Some(&exit)).is_ok());
    let bad_exit = |e: JetExit| try_derivative_variable(&s, &vi, &ok, Some(&e));
    assert!(matches!(bad_exit(JetExit { radius: -0.1, ..exit }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(bad_exit(JetExit { normal: Vector3::zeros(), ..exit }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(bad_exit(JetExit { centre: Vector3::new(f64::NAN, 0.0, 0.0), ..exit }), Err(InputError::NotFinite(_))));
    let mut bad = s;
    bad.m = 0.0;
    assert!(matches!(try_derivative_variable(&bad, &vi, &ok, None), Err(InputError::OutOfDomain(_))));
    let vbad = VaryingInertia { inertia_dot: diag(f64::INFINITY, 0.0, 0.0), ..vi };
    assert!(matches!(try_derivative_variable(&s, &vbad, &ok, None), Err(InputError::NotFinite(_))));
    assert!(matches!(VaryingInertia::try_new(Matrix3::zeros(), Matrix3::zeros()), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_derivative_variable(&s, &vi, &Loads { mdot: f64::NAN, ..ok }, None), Err(InputError::NotFinite(_))));
    assert!(matches!(exit.try_damping_matrix(f64::INFINITY), Err(InputError::NotFinite(_))));
    // D-27 review 1, section 3: mass coming in, and an inertia no body has
    assert!(matches!(exit.try_damping_matrix(-1.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_derivative_variable(&s, &vi, &Loads { mdot: 1.0, ..ok }, Some(&exit)), Err(InputError::OutOfDomain(_))));
    assert!(try_derivative_variable(&s, &vi, &Loads { mdot: 1.0, ..ok }, None).is_ok(), "without an exit the mass may grow");
    let lopsided = Matrix3::new(500.0, 12.0, 0.0, -12.0, 420.0, 0.0, 0.0, 0.0, 180.0);
    assert!(matches!(VaryingInertia::try_new(lopsided, Matrix3::zeros()), Err(InputError::OutOfDomain(_))));
    assert!(matches!(VaryingInertia::try_new(diag(500.0, -420.0, 180.0), Matrix3::zeros()), Err(InputError::OutOfDomain(_))));
    assert!(matches!(VaryingInertia::try_new(diag(500.0, 420.0, 180.0), lopsided), Err(InputError::OutOfDomain(_))));
}
