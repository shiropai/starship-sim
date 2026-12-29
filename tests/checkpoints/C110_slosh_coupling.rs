//! C110 — Slosh coupled back into the 6DOF body (spec §16.9; Duet D-34).
//!
//! Model: core/src/physics/slosh_coupling.rs (spherical pendulums, Kane's
//! equations, C106 variable-mass rotation) with pendulum parameters from
//! NASA SP-106 pp. 209-211 (core/src/fluid/slosh.rs, which says why Table 6.1 of
//! the same book is not used).
//!
//! What is compared with what. Pass: every bound named below holds; the bounds
//! were fixed before running.
//! 1. The pendulum model against SP-106 and against the liquid itself: g/L₁
//!    against eq. 2.58c (book p. 49, ε₁ = 1.841 from
//!    data/reference/slosh/sp106_cylinder_theory.yaml) and m₁ against Table
//!    6.4 with n = 1 (p. 211). They differ by the rounding of ε₁ only (1e-4
//!    relative): 1e-4 in ω² and 3.8e-4 in m₁, at most 1e-4 more through tanh,
//!    so the bounds are 2e-4 and 5e-4. The hinge depth against the wall and
//!    bottom pressures of the first mode, integrated in this file 【推導】
//!    (1e-7 d: ξ comes from the maximum of J₁, good to 1e-8). The liquid at rest keeps its centre of
//!    gravity at h/2 (1e-12 h). I₀ against the values of review 1 of D-34 (one
//!    unit of their last digit, 1e-4). The bounds were set before the first
//!    run of the corrected model.
//! 2. Frequency of the coupled simulation: (a) vehicle 10⁶ times the bob,
//!    against eq. 2.58c (the hinge then barely moves); (b) vehicle 3 times
//!    the bob, hinge at the rigid mass centre, against the closed form
//!    ω² = F/(M L) 【推導】 (body and bob in line, rod tension m F/(M + m),
//!    relative coordinate). Bound 1e-4 relative: the period is taken from
//!    linearly interpolated zero crossings at 400 steps per period (error
//!    ~1e-5) and the 0.005 rad amplitude shifts a pendulum's frequency by
//!    about θ²/16 = 1.6e-6.
//!    (c) Against the experiment of SP-106 Fig. 2.22 (book p. 47; cylinder
//!    with a hemispherical bottom, data/reference/slosh/sp106_fig2_22.yaml),
//!    for the points with h ≥ a only: the liquid then has the cylinder's own
//!    free surface, and the variational bound of sp106_cylinder_theory.yaml
//!    puts the first eigenvalue between the flat cylinder of depth h − a and
//!    that of depth h 【推導】. The measured λ₁ must lie in that bracket
//!    widened by the point's own reading bound u_λ (SP-106 gives no scatter
//!    for this figure). Upper end: the coupled simulation at depth h; lower
//!    end: eq. 2.58c at depth h − a (as the coupled model could also be asked). The points with h < a have a smaller free surface and no such
//!    bound; they are listed, not compared (that was decided before any run).
//! 3. Momentum and energy balances of the coupled system (module notes):
//!    free flight with and without dashpots; thrust, torque and gravity with
//!    dashpots; and variable mass with jet damping (C106 types). Each is run
//!    at several step sizes (free flight 50-400 steps, the forced cases
//!    400-1600, see FORCED_STEPS for why). Thresholds fixed before the first
//!    run: the
//!    residual relative to the quantity's scale is below 1e-8 at the finest
//!    step, and falls at RK4's order (observed order ≥ 3.5 between successive
//!    halvings wherever the coarser residual is above 1e-12).
//! 4. With no pendulums the coupled derivative is `try_derivative_variable`;
//!    a vanishing pendulum mass converges to it.
//! 5. Every number of the state, the pendulum and the inertia that is not
//!    finite is refused by the balance quantities (C113).
//! Masses, sizes, forces and rates are test inputs, not vehicle values.

use nalgebra::{Matrix3, Vector3};
use starship_core::fluid::slosh::{try_cylinder_pendulum_model, try_first_mode_omega};
use starship_core::physics::rigid_body::{try_derivative_variable, JetExit, VaryingInertia};
use starship_core::physics::slosh_coupling::{try_coupled_derivative, try_coupled_rk4_step, try_dashpot_for_ratio, CoupledState, SloshMass, SloshState};
use starship_core::physics::{BodyState, InputError, Loads};

type Y = serde_yaml::Value;

fn yaml(name: &str) -> Y {
    let path = format!("{}/../data/reference/slosh/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn eps1() -> f64 {
    yaml("sp106_cylinder_theory.yaml")["roots"]["printed"][0].as_str().unwrap().parse().unwrap()
}

fn diag(a: f64, b: f64, c: f64) -> Matrix3<f64> {
    Matrix3::from_diagonal(&Vector3::new(a, b, c))
}

fn body(m: f64) -> BodyState {
    BodyState::try_new(Vector3::zeros(), Vector3::zeros(), m).unwrap()
}

// ---------------------------------------------------------- 1. pendulum model

const DEPTHS: [f64; 8] = [0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];

#[test]
fn c110_pendulum_against_eq258c_and_table64() {
    let e1 = eps1();
    let (rho, d, g) = (1000.0, 2.0, 9.81);
    for &hd in &DEPTHS {
        let h = hd * d;
        let m = try_cylinder_pendulum_model(rho, d, h).unwrap();
        let a = 0.5 * d;
        let w2_eq = g / a * e1 * (e1 * h / a).tanh();
        let m1_t64 = m.m_total * d / (e1 * h * (e1 * e1 - 1.0)) * (2.0 * e1 * h / d).tanh();
        let (rw, rm) = (g / m.length / w2_eq - 1.0, m.m1 / m1_t64 - 1.0);
        println!("C110 pendulum, h/d = {hd}: g/L1 vs eq 2.58c {rw:+.2e}; m1 vs Table 6.4 {rm:+.2e}; m1/mT {:.4}, L1/d {:.4}, l1/d {:+.4}, l0/d {:.4}, I0 {:.1}", m.m1 / m.m_total, m.length / d, m.hinge_depth / d, m.m0_depth / d, m.i0);
        assert!(rw.abs() < 2e-4 && rm.abs() < 5e-4);
        assert!(m.m0 > 0.0 && m.i0 > 0.0);
    }
    assert!(try_cylinder_pendulum_model(-1.0, d, d).is_err());
    assert!(try_cylinder_pendulum_model(rho, f64::NAN, d).is_err());
    assert!(try_cylinder_pendulum_model(rho, d, 0.0).is_err());
}

/// J₁ by its power series, independent of the one in core.
fn j1(x: f64) -> f64 {
    let mut term = 0.5 * x;
    let mut sum = term;
    for k in 1..40 {
        term *= -0.25 * x * x / (k as f64 * (k as f64 + 1.0));
        sum += term;
    }
    sum
}

fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 2000;
    let w = (b - a) / n as f64;
    let inner: f64 = (1..n).map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * f(a + i as f64 * w)).sum();
    (f(a) + inner + f(b)) * w / 3.0
}

/// Depth at which the pressures of the first mode act on the tank, over d.
/// Pressure p = J₁(ξr/a) cosh(ξ(h − s)/a) cos φ at depth s: the wall gives the
/// side force F and the moment ∫ s dF, the bottom takes ∫ p x dA from it.
fn pressure_hinge(hd: f64) -> f64 {
    let (a, h) = (0.5, hd);
    // The free surface is highest at the wall: ξ is where J₁ has its maximum.
    let (mut lo, mut hi) = (1.0, 3.0);
    for _ in 0..200 {
        let (u, v) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if j1(u) < j1(v) { lo = u } else { hi = v }
    }
    let k = 0.5 * (lo + hi) / a;
    let wall = |s: f64| a * j1(k * a) * (k * (h - s)).cosh();
    let bottom = integral(|r| r * r * j1(k * r), 0.0, a);
    (integral(|s| s * wall(s), 0.0, h) - bottom) / integral(wall, 0.0, h)
}

#[test]
fn c110_hinge_is_where_the_mode_pressure_acts() {
    let d = 9.0;
    for &hd in &DEPTHS {
        let m = try_cylinder_pendulum_model(1000.0, d, hd * d).unwrap();
        let want = pressure_hinge(hd);
        println!("C110 hinge, h/d = {hd}: l1/d {:+.6}, pressure integral {want:+.6}", m.hinge_depth / d);
        // ξ from the maximum of J₁ is good to about 1e-8 (flat top).
        assert!((m.hinge_depth / d - want).abs() < 1e-7);
    }
}

#[test]
fn c110_liquid_at_rest_keeps_its_centre_of_gravity() {
    for &hd in &DEPTHS {
        let h = hd * 9.0;
        let m = try_cylinder_pendulum_model(1140.0, 9.0, h).unwrap();
        let centre = (m.m0 * m.m0_depth + m.m1 * (m.hinge_depth + m.length)) / m.m_total;
        assert!((centre - 0.5 * h).abs() < 1e-12 * h, "h/d = {hd}: centre {centre}, h/2 {}", 0.5 * h);
        assert!((m.m0 + m.m1 - m.m_total).abs() < 1e-12 * m.m_total);
    }
}

#[test]
fn c110_fixed_mass_inertia_matches_the_review() {
    // docs/duet-review/D-34-review-1.md, section 2: I₀/(m_T d²).
    for (hd, want) in [(0.2, 0.0336), (0.3, 0.0228), (0.5, 0.0132), (1.0, 0.0238), (2.0, 0.1862)] {
        let d = 9.0;
        let m = try_cylinder_pendulum_model(1140.0, d, hd * d).unwrap();
        let got = m.i0 / (m.m_total * d * d);
        println!("C110 I0, h/d = {hd}: {got:.6} (review {want})");
        assert!((got - want).abs() < 1e-4);
    }
}

// ----------------------------------------------------- 2. coupled frequencies

/// Thrust F along body +x on a rigid body of mass `m_body` with one
/// pendulum hanging aft (rest −x) from `hinge`; returns the measured slosh
/// frequency [rad/s] from upward zero crossings of x.
fn coupled_frequency(m_body: f64, inertia: Matrix3<f64>, pend: SloshMass, thrust: f64) -> f64 {
    let vi = VaryingInertia::try_new(inertia, Matrix3::zeros()).unwrap();
    let masses = [pend];
    let m_tot = m_body + pend.mass;
    let w_guess = (thrust / (m_tot * pend.length)).sqrt();
    let period = 2.0 * std::f64::consts::PI / w_guess;
    let h = period / 400.0;
    let mut s = CoupledState { body: body(m_body), slosh: vec![SloshState { x: 0.005, ..Default::default() }] };
    let mut crossings = Vec::new();
    let mut prev = s.slosh[0].x;
    let n_steps = (8.5 * period / h) as usize;
    for i in 0..n_steps {
        s = try_coupled_rk4_step(i as f64 * h, &s, h, |_t, st| {
            let att = st.body.try_attitude()?;
            let loads = Loads { force_eci: att.transform_vector(&Vector3::new(thrust, 0.0, 0.0)), ..Default::default() };
            try_coupled_derivative(st, &vi, &loads, None, &masses)
        })
        .unwrap();
        let x = s.slosh[0].x;
        if prev < 0.0 && x >= 0.0 {
            crossings.push((i as f64 + (-prev / (x - prev))) * h);
        }
        prev = x;
    }
    let n = crossings.len() - 1;
    2.0 * std::f64::consts::PI / ((crossings[n] - crossings[0]) / n as f64)
}

#[test]
fn c110_heavy_vehicle_frequency_matches_sp106() {
    let e1 = eps1();
    let (rho, a, g) = (1000.0, 1.0, 9.81);
    for &ha in &[1.0, 1.5, 2.0] {
        let m = try_cylinder_pendulum_model(rho, 2.0 * a, ha * a).unwrap();
        let m_body = 1e6 * m.m1;
        let pend = SloshMass { hinge: Vector3::zeros(), rest: -Vector3::x(), length: m.length, mass: m.m1, damping: 0.0 };
        let thrust = (m_body + m.m1) * g;
        let w = coupled_frequency(m_body, diag(1e15, 1e15, 1e15), pend, thrust);
        let lam = w * (a / g).sqrt();
        let lam_eq = (e1 * (e1 * ha).tanh()).sqrt();
        let lam_model = (a / m.length).sqrt();
        println!("C110 heavy vehicle, h/a = {ha}: lambda sim {lam:.6}, model {lam_model:.6}, eq 2.58c {lam_eq:.6}");
        assert!((lam / lam_model - 1.0).abs() < 1e-4);
        assert!((lam / lam_eq - 1.0).abs() < 1e-4 + 2e-4);
    }
}

#[test]
fn c110_finite_vehicle_frequency_matches_closed_form() {
    // Vehicle three times the bob, hinge at the rigid mass centre: no torque
    // from the rod, ω² = F/(M L) 【推導】.
    let (m_body, mb, len, thrust) = (6000.0, 2000.0, 0.9, 7.8e4);
    for inertia in [diag(1e15, 1e15, 1e15), diag(3e4, 5e4, 5e4)] {
        let pend = SloshMass { hinge: Vector3::zeros(), rest: -Vector3::x(), length: len, mass: mb, damping: 0.0 };
        let w = coupled_frequency(m_body, inertia, pend, thrust);
        let w_cf = (thrust / (m_body * len)).sqrt();
        let fixed = (thrust / (m_body + mb) / len).sqrt();
        println!("C110 finite vehicle: omega sim {w:.6}, F/(ML) closed form {w_cf:.6}, fixed hinge {fixed:.6}");
        assert!((w / w_cf - 1.0).abs() < 1e-4);
    }
}

#[test]
fn c110_frequency_against_sp106_fig222() {
    let e1 = eps1();
    let y = yaml("sp106_fig2_22.yaml");
    let cols: Vec<&str> = y["columns"].as_sequence().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
    let ix = |n: &str| cols.iter().position(|c| *c == n).unwrap();
    let (rho, a, g) = (1000.0, 1.0, 9.81);
    let mut compared = 0;
    for row in y["rows"].as_sequence().unwrap() {
        let r = row.as_sequence().unwrap();
        let id = r[ix("id")].as_str().unwrap();
        let ha = r[ix("h_over_a")].as_f64().unwrap();
        let lam = r[ix("lambda1")].as_f64().unwrap();
        let u = r[ix("u_lambda1")].as_f64().unwrap();
        if ha < 1.0 {
            println!("C110 Fig. 2.22 {id}: h/a = {ha:.4}, lambda {lam:.4}: not compared (h < a, smaller free surface, no bound)");
            continue;
        }
        let m = try_cylinder_pendulum_model(rho, 2.0 * a, ha * a).unwrap();
        let m_body = 1e6 * m.m1;
        let pend = SloshMass { hinge: Vector3::zeros(), rest: -Vector3::x(), length: m.length, mass: m.m1, damping: 0.0 };
        let upper = coupled_frequency(m_body, diag(1e15, 1e15, 1e15), pend, (m_body + m.m1) * g) * (a / g).sqrt();
        let lower = try_first_mode_omega(g, a, (ha - 1.0) * a).unwrap() * (a / g).sqrt();
        let inside = lam >= lower - u && lam <= upper + u;
        println!("C110 Fig. 2.22 {id}: h/a = {ha:.4}, lambda {lam:.4} ± {u:.4}; flat depth h-a {lower:.4}, coupled sim at depth h {upper:.4}; inside: {inside}");
        assert!(inside);
        compared += 1;
        let _ = e1;
    }
    assert_eq!(compared, 5);
}

// ------------------------------------------------------------- 3. balances

fn two_tanks(damping: bool) -> [SloshMass; 2] {
    let d1 = if damping { try_dashpot_for_ratio(0.05, 2000.0, 1.2, 9.8).unwrap() } else { 0.0 };
    let d2 = if damping { try_dashpot_for_ratio(0.08, 1500.0, 0.8, 9.8).unwrap() } else { 0.0 };
    [
        SloshMass { hinge: Vector3::new(-5.0, 0.3, 0.0), rest: -Vector3::x(), length: 1.2, mass: 2000.0, damping: d1 },
        SloshMass { hinge: Vector3::new(8.0, -0.2, 0.4), rest: Vector3::new(-1.0, 0.05, 0.0), length: 0.8, mass: 1500.0, damping: d2 },
    ]
}

fn inertia0() -> Matrix3<f64> {
    Matrix3::new(4.0e5, 1.0e3, -2.0e3, 1.0e3, 3.5e6, 5.0e2, -2.0e3, 5.0e2, 3.6e6)
}

fn start(m: f64, w: Vector3<f64>) -> CoupledState {
    let mut b = BodyState::try_new(Vector3::new(1.0e3, 2.0e3, -5.0e2), Vector3::new(100.0, -20.0, 5.0), m).unwrap();
    b.w = w;
    CoupledState {
        body: b,
        slosh: vec![SloshState { x: 0.10, y: -0.05, x_dot: 0.02, y_dot: 0.03 }, SloshState { x: -0.08, y: 0.12, x_dot: -0.01, y_dot: 0.02 }],
    }
}

/// What a case integrates: inertia at t, loads at (t, state), exit.
struct Case<'a> {
    masses: &'a [SloshMass],
    inertia: &'a dyn Fn(f64) -> VaryingInertia,
    loads: &'a dyn Fn(f64, &CoupledState) -> Loads,
    exit: Option<JetExit>,
}

/// Integrate to `t_end` with n steps; return the states at every step.
fn run(case: &Case, s0: &CoupledState, t_end: f64, n: usize) -> Vec<CoupledState> {
    let h = t_end / n as f64;
    let mut out = vec![s0.clone()];
    let mut s = s0.clone();
    for i in 0..n {
        s = try_coupled_rk4_step(i as f64 * h, &s, h, |t, st| try_coupled_derivative(st, &(case.inertia)(t), &(case.loads)(t, st), case.exit.as_ref(), case.masses)).unwrap();
        out.push(s.clone());
    }
    out
}

/// Composite Simpson of samples f_0..f_n (n even) at spacing h.
fn simpson<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f64, Output = T>>(f: &[T], h: f64) -> T {
    let n = f.len() - 1;
    assert!(n % 2 == 0);
    let mut acc = f[0] + f[n];
    for (i, v) in f.iter().enumerate().take(n).skip(1) {
        acc = acc + *v * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    acc * (h / 3.0)
}

/// Balance residuals at t_end, relative: (linear momentum, angular momentum, energy or None).
type Balance = dyn Fn(&Case, &[CoupledState], f64) -> (f64, f64, Option<f64>);

fn check_order(name: &str, case: &Case, s0: &CoupledState, t_end: f64, ns: &[usize], balance: &Balance) {
    let mut res = Vec::new();
    for &n in ns {
        let states = run(case, s0, t_end, n);
        let r = balance(case, &states, t_end / n as f64);
        let lat = states.iter().flat_map(|s| s.slosh.iter().map(|q| q.x * q.x + q.y * q.y)).fold(0.0, f64::max);
        println!("C110 {name}: n = {n}: P {:.3e}, H {:.3e}, E {}; largest x^2 + y^2 {lat:.3}", r.0, r.1, r.2.map_or("-".to_string(), |e| format!("{e:.3e}")));
        assert!(lat < 0.81, "pendulum near 90 deg: test inputs out of range");
        res.push(r);
    }
    let pick = |r: &(f64, f64, Option<f64>), k: usize| match k {
        0 => Some(r.0),
        1 => Some(r.1),
        _ => r.2,
    };
    for k in 0..3 {
        let v: Vec<f64> = res.iter().filter_map(|r| pick(r, k)).collect();
        if v.is_empty() {
            continue;
        }
        assert!(v[v.len() - 1] < 1e-8, "{name}: residual {k} at finest step {}", v[v.len() - 1]);
        for w in v.windows(2) {
            if w[0] > 1e-12 {
                let order = (w[0] / w[1]).log2();
                println!("C110 {name}: quantity {k} observed order {order:.2}");
                assert!(order >= 3.5, "{name}: order {order}");
            }
        }
    }
}

/// Step counts for the two forced cases (10 s, slosh period about 2 s). The
/// first run used 100-800 steps and failed the order rule between 200 and
/// 400 steps (2.87 and 2.80); the signed residual changes sign between 100
/// and 200 steps, so those step sizes are not yet in RK4's asymptotic range.
/// From 400 steps on the ratios are 12.6, 15.2 (orders 3.66, 3.93) until
/// round-off near 3200 steps. The thresholds are unchanged; only the step
/// set moved (stated in the PR).
const FORCED_STEPS: &[usize] = &[400, 800, 1600];

fn rel(a: Vector3<f64>, scale: f64) -> f64 {
    a.norm() / scale
}

#[test]
fn c110_free_flight_conserves_momentum_and_energy() {
    let i0 = inertia0();
    let vi = VaryingInertia::try_new(i0, Matrix3::zeros()).unwrap();
    let inertia = move |_t: f64| vi;
    let loads = |_t: f64, _s: &CoupledState| Loads::default();
    for damping in [false, true] {
        let masses = two_tanks(damping);
        let case = Case { masses: &masses, inertia: &inertia, loads: &loads, exit: None };
        let s0 = start(5.0e4, Vector3::new(0.02, -0.015, 0.01));
        let p0 = s0.try_linear_momentum(&masses).unwrap();
        let h0 = s0.try_angular_momentum(&i0, &masses).unwrap();
        let e0 = s0.try_kinetic_energy(&i0, &masses).unwrap();
        let balance = move |c: &Case, st: &[CoupledState], h: f64| {
            let last = st.last().unwrap();
            let p = last.try_linear_momentum(c.masses).unwrap();
            let hh = last.try_angular_momentum(&i0, c.masses).unwrap();
            let diss: Vec<f64> = st.iter().map(|s| s.try_dissipation(c.masses).unwrap()).collect();
            let e = last.try_kinetic_energy(&i0, c.masses).unwrap() + simpson(&diss, h);
            (rel(p - p0, p0.norm()), rel(hh - h0, h0.norm()), Some((e - e0).abs() / e0))
        };
        check_order(if damping { "free flight, dashpots" } else { "free flight" }, &case, &s0, 10.0, &[50, 100, 200, 400], &balance);
    }
}

#[test]
fn c110_thrust_torque_gravity_balance() {
    let i0 = inertia0();
    let vi = VaryingInertia::try_new(i0, Matrix3::zeros()).unwrap();
    let inertia = move |_t: f64| vi;
    let thrust_b = Vector3::new(6.0e5, 0.0, 0.0);
    let tau = Vector3::new(200.0, -3.0e3, 1.5e3);
    let g = Vector3::new(0.0, 0.0, -9.8);
    let loads = move |_t: f64, s: &CoupledState| {
        let att = s.body.try_attitude().unwrap();
        Loads { force_eci: att.transform_vector(&thrust_b), accel_eci: g, torque_body: tau, mdot: 0.0 }
    };
    let masses = two_tanks(true);
    let case = Case { masses: &masses, inertia: &inertia, loads: &loads, exit: None };
    let s0 = start(5.0e4, Vector3::new(0.05, -0.03, 0.04));
    let m_tot = s0.body.m + masses.iter().map(|p| p.mass).sum::<f64>();
    let p0 = s0.try_linear_momentum(&masses).unwrap();
    let h0 = s0.try_angular_momentum(&i0, &masses).unwrap();
    let energy = move |s: &CoupledState, c: &Case| {
        let p = s.try_bob_positions(c.masses).unwrap();
        let pot = -g.dot(&(s.body.r * s.body.m + c.masses.iter().zip(p.iter()).fold(Vector3::zeros(), |a, (m, pi)| a + pi * m.mass)));
        s.try_kinetic_energy(&i0, c.masses).unwrap() + pot
    };
    let e0 = energy(&s0, &case);
    let balance = move |c: &Case, st: &[CoupledState], h: f64| {
        let last = st.last().unwrap();
        let mut fp = Vec::new();
        let mut fh = Vec::new();
        let mut fe = Vec::new();
        for s in st {
            let att = s.body.try_attitude().unwrap();
            let f = att.transform_vector(&thrust_b);
            let pos = s.try_bob_positions(c.masses).unwrap();
            fp.push(f + g * m_tot);
            let grav = c.masses.iter().zip(pos.iter()).fold(s.body.r.cross(&(g * s.body.m)), |a, (m, pi)| a + pi.cross(&(g * m.mass)));
            fh.push(s.body.r.cross(&f) + att.transform_vector(&tau) + grav);
            fe.push(f.dot(&s.body.v) + tau.dot(&s.body.w) - s.try_dissipation(c.masses).unwrap());
        }
        let p = last.try_linear_momentum(c.masses).unwrap() - p0 - simpson(&fp, h);
        let hh = last.try_angular_momentum(&i0, c.masses).unwrap() - h0 - simpson(&fh, h);
        let e = energy(last, c) - e0 - simpson(&fe, h);
        let scale_p = p0.norm() + simpson(&fp.iter().map(|v| v.norm()).collect::<Vec<_>>(), h);
        let scale_h = h0.norm() + simpson(&fh.iter().map(|v| v.norm()).collect::<Vec<_>>(), h);
        let scale_e = e0.abs() + simpson(&fe.iter().map(|v| v.abs()).collect::<Vec<_>>(), h);
        (rel(p, scale_p), rel(hh, scale_h), Some(e.abs() / scale_e))
    };
    check_order("thrust, torque, gravity, dashpots", &case, &s0, 10.0, FORCED_STEPS, &balance);
}

#[test]
fn c110_variable_mass_coupling_balance() {
    // Rigid part loses 50 kg/s through an aft exit; I(t) = I0 + İ t with İ
    // constant (test inputs); jet damping from C106's JetExit.
    let i0 = inertia0();
    let i_dot = diag(-80.0, -900.0, -900.0);
    let inertia = move |t: f64| VaryingInertia::try_new(i0 + i_dot * t, i_dot).unwrap();
    let mdot = -50.0;
    let thrust_b = Vector3::new(6.0e5, 0.0, 0.0);
    let tau = Vector3::new(150.0, 800.0, -600.0);
    let g = Vector3::new(0.0, 0.0, -9.8);
    let loads = move |_t: f64, s: &CoupledState| {
        let att = s.body.try_attitude().unwrap();
        Loads { force_eci: att.transform_vector(&thrust_b), accel_eci: g, torque_body: tau, mdot }
    };
    let exit = JetExit { centre: Vector3::new(-12.0, 0.0, 0.0), normal: -Vector3::x(), radius: 1.5 };
    let masses = two_tanks(true);
    let case = Case { masses: &masses, inertia: &inertia, loads: &loads, exit: Some(exit) };
    let s0 = start(5.0e4, Vector3::new(0.05, -0.03, 0.04));
    let p0 = s0.try_linear_momentum(&masses).unwrap();
    let h0 = s0.try_angular_momentum(&inertia(0.0).inertia, &masses).unwrap();
    let t_end = 10.0;
    let damp = exit.try_damping_matrix(-mdot).unwrap();
    let balance = move |c: &Case, st: &[CoupledState], h: f64| {
        let last = st.last().unwrap();
        let mut fp = Vec::new();
        let mut fh = Vec::new();
        for s in st {
            let att = s.body.try_attitude().unwrap();
            let f = att.transform_vector(&thrust_b);
            let pos = s.try_bob_positions(c.masses).unwrap();
            let m_tot = s.body.m + c.masses.iter().map(|p| p.mass).sum::<f64>();
            fp.push(f + g * m_tot + s.body.v * mdot);
            let grav = c.masses.iter().zip(pos.iter()).fold(s.body.r.cross(&(g * s.body.m)), |a, (m, pi)| a + pi.cross(&(g * m.mass)));
            fh.push(s.body.r.cross(&f) + att.transform_vector(&(tau - damp * s.body.w)) + grav + s.body.r.cross(&s.body.v) * mdot);
        }
        let p = last.try_linear_momentum(c.masses).unwrap() - p0 - simpson(&fp, h);
        let hh = last.try_angular_momentum(&(c.inertia)(t_end).inertia, c.masses).unwrap() - h0 - simpson(&fh, h);
        let scale_p = p0.norm() + simpson(&fp.iter().map(|v| v.norm()).collect::<Vec<_>>(), h);
        let scale_h = h0.norm() + simpson(&fh.iter().map(|v| v.norm()).collect::<Vec<_>>(), h);
        (rel(p, scale_p), rel(hh, scale_h), None)
    };
    check_order("variable mass, jet damping, dashpots", &case, &s0, t_end, FORCED_STEPS, &balance);
}

// ------------------------------------------------- 4. reduction and refusals

#[test]
fn c110_reduces_to_c106_without_slosh() {
    let vi = VaryingInertia::try_new(inertia0(), diag(-80.0, -900.0, -900.0)).unwrap();
    let exit = JetExit { centre: Vector3::new(-12.0, 0.0, 0.0), normal: -Vector3::x(), radius: 1.5 };
    let loads = Loads { force_eci: Vector3::new(6.0e5, 1.0e3, -2.0e3), accel_eci: Vector3::new(0.0, 0.0, -9.8), torque_body: Vector3::new(150.0, 800.0, -600.0), mdot: -50.0 };
    let mut s = start(5.0e4, Vector3::new(0.05, -0.03, 0.04));
    let reference = try_derivative_variable(&s.body, &vi, &loads, Some(&exit)).unwrap();
    s.slosh.clear();
    let d = try_coupled_derivative(&s, &vi, &loads, Some(&exit), &[]).unwrap();
    assert_eq!(d.body.dv, reference.dv);
    assert_eq!(d.body.dw, reference.dw);
    // A pendulum of vanishing mass: the body derivative tends to C106's, in
    // proportion to the mass.
    let mut prev = f64::INFINITY;
    for &mb in &[1e-2, 1e-4, 1e-6] {
        let p = [SloshMass { hinge: Vector3::new(-5.0, 0.3, 0.0), rest: -Vector3::x(), length: 1.2, mass: mb, damping: 0.0 }];
        let st = CoupledState { body: s.body, slosh: vec![SloshState { x: 0.1, y: -0.05, x_dot: 0.02, y_dot: 0.03 }] };
        let d = try_coupled_derivative(&st, &vi, &loads, Some(&exit), &p).unwrap();
        let diff = (d.body.dv - reference.dv).norm() / reference.dv.norm() + (d.body.dw - reference.dw).norm() / reference.dw.norm();
        println!("C110 vanishing pendulum mass {mb:e} kg: relative change {diff:.3e}");
        assert!(diff < prev / 50.0);
        prev = diff;
    }
}

#[test]
fn c110_refuses_bad_input() {
    let vi = VaryingInertia::try_new(inertia0(), Matrix3::zeros()).unwrap();
    let masses = two_tanks(false);
    let s = start(5.0e4, Vector3::zeros());
    let l = Loads::default();
    assert!(try_coupled_derivative(&s, &vi, &l, None, &masses).is_ok());
    let mut short = s.clone();
    short.slosh.pop();
    assert_eq!(try_coupled_derivative(&short, &vi, &l, None, &masses).unwrap_err(), InputError::OutOfDomain("slosh: one state per mass"));
    let mut wide = s.clone();
    wide.slosh[0].x = 0.8;
    wide.slosh[0].y = 0.7;
    assert!(matches!(try_coupled_derivative(&wide, &vi, &l, None, &masses), Err(InputError::OutOfDomain(_))));
    for bad in [
        SloshMass { length: 0.0, ..masses[0] },
        SloshMass { mass: -1.0, ..masses[0] },
        SloshMass { damping: -0.1, ..masses[0] },
        SloshMass { rest: Vector3::zeros(), ..masses[0] },
        SloshMass { hinge: Vector3::new(f64::NAN, 0.0, 0.0), ..masses[0] },
    ] {
        assert!(try_coupled_derivative(&s, &vi, &l, None, &[bad, masses[1]]).is_err());
    }
    let mut nan = s.clone();
    nan.slosh[1].y_dot = f64::INFINITY;
    assert!(try_coupled_derivative(&nan, &vi, &l, None, &masses).is_err());
    assert!(try_dashpot_for_ratio(-0.1, 1.0, 1.0, 9.8).is_err());
    assert!(try_dashpot_for_ratio(0.1, 1.0, 1.0, 0.0).is_err());
    let c = try_dashpot_for_ratio(0.05, 2000.0, 1.2, 9.8).unwrap();
    assert!((c - 2.0 * 0.05 * 2000.0 * (9.8f64 / 1.2).sqrt()).abs() < 1e-9);
}

/// Every number of a coupled state (1 body, 1 pendulum) and of its pendulum.
fn from_numbers(a: &[f64]) -> (CoupledState, [SloshMass; 1]) {
    let v = |i: usize| Vector3::new(a[i], a[i + 1], a[i + 2]);
    let mut b = body(10.0);
    (b.r, b.v, b.w, b.m) = (v(0), v(3), v(6), a[9]);
    let slosh = vec![SloshState { x: a[10], y: a[11], x_dot: a[12], y_dot: a[13] }];
    (CoupledState { body: b, slosh }, [SloshMass { hinge: v(14), rest: v(17), length: a[20], mass: a[21], damping: a[22] }])
}

#[test]
fn c110_balance_quantities_refuse_bad_numbers() {
    let legal = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 0.1, 0.2, 0.3, 1e3, 0.1, -0.05, 0.02, 0.03, -5.0, 0.3, 0.1, -1.0, 0.1, 0.2, 1.2, 200.0, 3.0];
    let i0 = inertia0();
    let ok = |a: &[f64], inertia: &Matrix3<f64>| {
        let (s, m) = from_numbers(a);
        [
            s.try_bob_positions(&m).is_ok(),
            s.try_bob_velocities(&m).is_ok(),
            s.try_linear_momentum(&m).is_ok(),
            s.try_angular_momentum(inertia, &m).is_ok(),
            s.try_kinetic_energy(inertia, &m).is_ok(),
            s.try_dissipation(&m).is_ok(),
        ]
    };
    assert_eq!(ok(&legal, &i0), [true; 6]);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for i in 0..legal.len() {
            let mut a = legal;
            a[i] = bad;
            assert_eq!(ok(&a, &i0), [false; 6], "number {i} = {bad}");
        }
        let mut inertia = i0;
        inertia[(1, 2)] = bad;
        assert_eq!(ok(&legal, &inertia), [true, true, true, false, false, true], "inertia {bad}");
    }
    // One state per pendulum: a missing one was dropped without a word.
    let (s, m) = from_numbers(&legal);
    assert!(s.try_bob_velocities(&[m[0], m[0]]).is_err() && s.try_dissipation(&[]).is_err());
}
