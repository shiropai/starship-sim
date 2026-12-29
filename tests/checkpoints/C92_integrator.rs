//! C92 — Integrator (spec §3.2, §16.9; Duet D-15).
//! Pass: RK4 convergence order 4 (Richardson orders of one trajectory at
//! halving steps, checked only on step pairs whose errors are above 100 × the
//! round-off floor, supervisor ruling 14); quaternion norm drift ≤ 1e−12; a
//! contact that starts and ends inside one sub-step is detected; illegal
//! states, steps and contact inputs return `Err`.
//!
//! The order is measured against closed-form solutions, not against the
//! integrator itself:
//! - forced harmonic oscillator x'' + k x = A cos(Ωt) (time- and
//!   state-dependent load, evaluated at every RK4 stage);
//! - torque-free symmetric top (Euler's equations): ω₃ constant, (ω₁, ω₂)
//!   turns at λ = (I₃ − I₁) ω₃ / I₁ (Goldstein, Poole & Safko, *Classical
//!   Mechanics*, 3rd ed., Addison-Wesley 2002, §5.6, eqs. 5.56–5.60).
//! The same oscillator with the load frozen at the start of each step is run as
//! a counterexample: it must lose the fourth order (the old bench/determinism
//! behaviour), so the order test can tell the two apart.
//! Oscillator, top, grazing-contact and contact parameters are test inputs.

use nalgebra::{Matrix3, Quaternion, Vector3};
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::contact_signature;
use starship_core::determinism::{determinism_hash, try_determinism_hash};
use starship_core::bench::CoastStep;
use starship_core::physics::{
    contact_gaps, hermite_dip, plane_contact, try_derivative, try_rk4_step, try_rk4_substeps, try_rk4_substeps_events, BodyDeriv, BodyState, ContactParams, InputError, Loads, Plane,
};
use starship_core::PHYSICS_DT;

/// Errors of one run per step size, observed orders log2(e(2h)/e(h)), the
/// round-off floor (larger error of the two smallest steps, as in C82) and the
/// orders of the pairs whose errors are both ≥ 100 × floor.
fn orders(name: &str, steps: &[f64], err: impl Fn(f64) -> f64) -> (Vec<f64>, f64, Vec<f64>) {
    let e: Vec<f64> = steps.iter().map(|&h| err(h)).collect();
    let n = e.len();
    let floor = e[n - 1].max(e[n - 2]);
    let all: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
    let checked: Vec<f64> = e.windows(2).zip(&all).filter(|(w, _)| w[1] >= 100.0 * floor).map(|(_, o)| *o).collect();
    let es: Vec<String> = e.iter().map(|x| format!("{x:.3e}")).collect();
    println!("C92: {name}: steps {steps:?} s, errors {es:?}, orders {all:.3?}, floor {floor:.2e}, checked {checked:.3?}");
    (e, floor, checked)
}

// ---- forced harmonic oscillator ------------------------------------------

const K: f64 = 1.0; // stiffness / mass [1/s²]
const A: f64 = 0.5; // forcing amplitude [m/s²]
const OMEGA: f64 = 1.7; // forcing frequency [rad/s]
const X0: f64 = 1.0;
const V0: f64 = 0.0;
const T_OSC: f64 = 10.0;

fn osc_exact(t: f64) -> f64 {
    let w0 = K.sqrt();
    let p = A / (K - OMEGA * OMEGA);
    (X0 - p) * (w0 * t).cos() + V0 / w0 * (w0 * t).sin() + p * (OMEGA * t).cos()
}

fn osc_loads(t: f64, x: &BodyState) -> Loads {
    Loads { accel_eci: Vector3::new(-K * x.r.x + A * (OMEGA * t).cos(), 0.0, 0.0), ..Default::default() }
}

fn osc_run(h: f64, frozen: bool) -> f64 {
    let inertia = Matrix3::identity();
    let n = (T_OSC / h).round() as usize;
    let mut s = BodyState::try_new(Vector3::new(X0, 0.0, 0.0), Vector3::new(V0, 0.0, 0.0), 1.0).unwrap();
    for i in 0..n {
        let t = i as f64 * h;
        let held = osc_loads(t, &s);
        s = try_rk4_step(t, &s, h, |tt, x| try_derivative(x, &inertia, &inertia, &if frozen { held } else { osc_loads(tt, x) })).unwrap();
    }
    (s.r.x - osc_exact(n as f64 * h)).abs()
}

#[test]
fn c92_order_four_forced_oscillator() {
    // Asymptotic range: Ωh ≤ 0.25 (h ≤ 0.125 s); coarser steps are not in
    // the h⁴ regime and are not part of the study.
    let steps: Vec<f64> = (0..=10).map(|j| 0.125 / f64::powi(2.0, j)).collect();
    let (_, _, staged) = orders("oscillator, load at every stage", &steps, |h| osc_run(h, false));
    assert!(staged.len() >= 2, "fewer than two step pairs above 100 x the round-off floor");
    for o in &staged {
        assert!((3.5..=4.5).contains(o), "observed order {o} outside 3.5-4.5");
    }
    // Counterexample: the load frozen over the step is only first order.
    // Its errors are far above round-off at every step, so all pairs count.
    let (e, _, _) = orders("oscillator, load frozen over the step", &steps, |h| osc_run(h, true));
    let frozen: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
    assert!(frozen.iter().all(|o| *o < 1.5), "frozen-load orders {frozen:?}: the test cannot tell frozen from staged loads");
}

// ---- torque-free symmetric top -------------------------------------------

fn top_error(h: f64) -> f64 {
    let inertia = Matrix3::from_diagonal(&Vector3::new(1.0, 1.0, 2.0));
    let inv = inertia.try_inverse().unwrap();
    let w0 = Vector3::new(0.3, 0.0, 1.0);
    let lambda = (2.0 - 1.0) * w0.z / 1.0;
    let t_end = 20.0;
    let n = (t_end / h).round() as usize;
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), 1.0).unwrap();
    s.w = w0;
    for i in 0..n {
        s = try_rk4_step(i as f64 * h, &s, h, |_, x| try_derivative(x, &inertia, &inv, &Loads::default())).unwrap();
    }
    let t = n as f64 * h;
    let exact = Vector3::new(w0.x * (lambda * t).cos(), w0.x * (lambda * t).sin(), w0.z);
    (s.w - exact).norm()
}

#[test]
fn c92_order_four_symmetric_top() {
    // Same asymptotic range as the oscillator: λh ≤ 0.125 (λ = 1 rad/s).
    let steps: Vec<f64> = (0..=10).map(|j| 0.125 / f64::powi(2.0, j)).collect();
    let (_, _, checked) = orders("symmetric top", &steps, top_error);
    assert!(checked.len() >= 2, "fewer than two step pairs above 100 x the round-off floor");
    for o in &checked {
        assert!((3.5..=4.5).contains(o), "observed order {o} outside 3.5-4.5");
    }
}

// ---- quaternion norm -----------------------------------------------------

/// Plain RK4 without the re-normalisation, for the report-only comparison.
fn rk4_raw(s: &BodyState, h: f64, f: impl Fn(&BodyState) -> BodyDeriv) -> BodyState {
    let k1 = f(s);
    let k2 = f(&s.try_add_scaled(&k1, 0.5 * h).unwrap());
    let k3 = f(&s.try_add_scaled(&k2, 0.5 * h).unwrap());
    let k4 = f(&s.try_add_scaled(&k3, h).unwrap());
    BodyState {
        r: s.r,
        v: s.v,
        q: s.q + (k1.dq + k2.dq * 2.0 + k3.dq * 2.0 + k4.dq) * (h / 6.0),
        w: s.w + (k1.dw + 2.0 * k2.dw + 2.0 * k3.dw + k4.dw) * (h / 6.0),
        m: s.m,
    }
}

#[test]
fn c92_quaternion_norm_drift() {
    // C07's asymmetric body (inertia diag(1, 2, 3), test input), spin near
    // the unstable intermediate axis, 100 s at the runtime step.
    let inertia = Matrix3::from_diagonal(&Vector3::new(1.0, 2.0, 3.0));
    let inv = inertia.try_inverse().unwrap();
    let mut s = BodyState::try_new(Vector3::zeros(), Vector3::zeros(), 1.0).unwrap();
    s.w = Vector3::new(0.3, 1.0, 0.2);
    let mut raw = s;
    let steps = (100.0 / PHYSICS_DT).round() as usize;
    let (mut drift, mut raw_drift) = (0.0f64, 0.0f64);
    for i in 0..steps {
        s = try_rk4_step(i as f64 * PHYSICS_DT, &s, PHYSICS_DT, |_, x| try_derivative(x, &inertia, &inv, &Loads::default())).unwrap();
        raw = rk4_raw(&raw, PHYSICS_DT, |x| try_derivative(x, &inertia, &inv, &Loads::default()).unwrap());
        drift = drift.max((s.q.norm() - 1.0).abs());
        raw_drift = raw_drift.max((raw.q.norm() - 1.0).abs());
    }
    println!("C92: quaternion norm drift over 100 s at {PHYSICS_DT} s: {drift:.3e} (without re-normalisation {raw_drift:.3e}, report only)");
    assert!(drift <= 1e-12, "quaternion norm drift {drift:e} > 1e-12");
}

// ---- grazing contact -----------------------------------------------------

// A point at the centre of mass, 10 nm above the plane z = 0, moving down at
// v0 while a constant acceleration a pushes it up: z(τ) = z0 − v0 τ + ½ a τ².
// The lowest point, z0 − v0²/(2a) = −2.5 nm, is reached at τ* = v0/a = 50 µs,
// in the middle of one 0.1 ms contact sub-step, and z(0.1 ms) = 10 nm > 0, so
// both ends of the sub-step are out of contact.
const Z0: f64 = 1.0e-8;
const ACC: f64 = 10.0;
const VDOWN: f64 = 5.0e-4;
const SUB: f64 = 1.0e-4;

fn graze_setup() -> (BodyState, Vec<Vector3<f64>>, Plane, ContactParams) {
    let s = BodyState::try_new(Vector3::new(0.0, 0.0, Z0), Vector3::new(0.0, 0.0, -VDOWN), 1.0).unwrap();
    (s, vec![Vector3::zeros()], Plane { n: Vector3::new(0.0, 0.0, 1.0), d0: 0.0 }, ContactParams { k: 1.0e6, c: 0.0, mu: 0.0, v_slip: 0.01 })
}

#[test]
fn c92_hermite_dip_exact_on_a_parabola() {
    // The cubic Hermite interpolant reproduces a parabola exactly, so the dip
    // time is τ* = v0/a.
    let g1 = Z0 - VDOWN * SUB + 0.5 * ACC * SUB * SUB;
    let td = hermite_dip(Z0, -VDOWN, g1, -VDOWN + ACC * SUB, SUB).expect("dip below the plane inside the step");
    println!("C92: Hermite dip at {td:.6e} s (exact {:.6e} s)", VDOWN / ACC);
    assert!((td - VDOWN / ACC).abs() <= 1e-12 * SUB);
    // A dip that stays above the plane, and a step that ends in contact, are not grazes.
    assert_eq!(hermite_dip(1.0e-7, -VDOWN, 1.0e-7, VDOWN, SUB), None);
    assert_eq!(hermite_dip(Z0, -VDOWN, -1.0e-9, -VDOWN, SUB), None);
}

#[test]
fn c92_grazing_contact_detected() {
    let (s, pts, plane, p) = graze_setup();
    let inertia = Matrix3::identity();
    let rate = |_: f64, x: &BodyState| -> Result<BodyDeriv, InputError> {
        let cl = plane_contact(x, &pts, &plane, &p)?;
        try_derivative(x, &inertia, &inertia, &Loads { force_eci: cl.force_eci, accel_eci: Vector3::new(0.0, 0.0, ACC), ..Default::default() })
    };
    let sig = |x: &BodyState| contact_signature(x, &pts, &plane, &p);
    let (_, new_events) = try_rk4_substeps_events(0.0, &s, SUB, 1, rate, sig, |x| contact_gaps(x, &pts, &plane)).unwrap();
    // Counterexample: the end-of-step signature check alone (no gaps) misses it.
    let (_, old_events) = try_rk4_substeps_events(0.0, &s, SUB, 1, rate, sig, |_| Vec::new()).unwrap();
    println!("C92: grazing contact inside one {SUB} s sub-step: events with the gap check {new_events}, end check only {old_events}");
    assert_eq!(old_events, 0, "counterexample: the end check alone should miss the graze");
    assert!(new_events >= 1, "the graze inside the sub-step was not detected");
    // Without a dip the gap check finds nothing.
    let mut high = s;
    high.r.z = 1.0e-7;
    let (_, none) = try_rk4_substeps_events(0.0, &high, SUB, 1, rate, sig, |x| contact_gaps(x, &pts, &plane)).unwrap();
    assert_eq!(none, 0);
}

#[test]
fn c92_grazing_dips_tried_in_time_order() {
    // D-15 review 1: an earlier dip that does not change the contact state
    // (here a phantom gap whose interpolant dips at 20 µs but belongs to no
    // contact point) must not hide the real graze at 50 µs.
    let (s, pts, plane, p) = graze_setup();
    let inertia = Matrix3::identity();
    let rate = |_: f64, x: &BodyState| -> Result<BodyDeriv, InputError> {
        let cl = plane_contact(x, &pts, &plane, &p)?;
        try_derivative(x, &inertia, &inertia, &Loads { force_eci: cl.force_eci, accel_eci: Vector3::new(0.0, 0.0, ACC), ..Default::default() })
    };
    let sig = |x: &BodyState| contact_signature(x, &pts, &plane, &p);
    // Phantom: g(τ) = 1 nm − 0.2 mm/s τ + ½ (10 m/s²) τ², lowest −1 nm at 20 µs.
    let phantom = |x: &BodyState| {
        let tau = (x.v.z + VDOWN) / ACC; // time since the start, from the exact velocity
        (1.0e-9 - 2.0e-4 * tau + 0.5 * ACC * tau * tau, -2.0e-4 + ACC * tau)
    };
    let both = |x: &BodyState| {
        let mut g = vec![phantom(x)];
        g.extend(contact_gaps(x, &pts, &plane));
        g
    };
    let td = hermite_dip(phantom(&s).0, phantom(&s).1, 3.1e-8, 8.0e-4, SUB).unwrap();
    assert!((td - 2.0e-5).abs() < 1e-12 * SUB, "phantom dip at {td}");
    let (_, events) = try_rk4_substeps_events(0.0, &s, SUB, 1, rate, sig, both).unwrap();
    println!("C92: phantom dip at {td:.3e} s before the real graze: events {events}");
    assert!(events >= 1, "the real graze after a phantom dip was missed");
}

// ---- illegal input -------------------------------------------------------

fn free(_: f64, x: &BodyState) -> Result<BodyDeriv, InputError> {
    let i = Matrix3::identity();
    try_derivative(x, &i, &i, &Loads::default())
}

#[test]
fn c92_illegal_step_or_state_is_an_error() {
    let ok = BodyState::try_new(Vector3::new(1.0, 2.0, 3.0), Vector3::new(0.1, 0.0, 0.0), 2.0).unwrap();
    assert!(try_rk4_step(0.0, &ok, 0.01, free).is_ok());
    let bad_h = [0.0, -0.01, f64::NAN, f64::INFINITY];
    for h in bad_h {
        assert!(try_rk4_step(0.0, &ok, h, free).is_err(), "h = {h} accepted");
        assert!(try_rk4_substeps(0.0, &ok, h, 4, free).is_err(), "h = {h} accepted by substeps");
    }
    assert!(try_rk4_step(f64::NAN, &ok, 0.01, free).is_err(), "t = NaN accepted");
    assert!(try_rk4_substeps(0.0, &ok, 0.01, 0, free).is_err(), "n = 0 accepted");
    let sig = |_: &BodyState| 0u64;
    assert!(try_rk4_substeps_events(0.0, &ok, 0.01, 0, free, sig, |_| Vec::new()).is_err(), "n = 0 accepted by substeps_events");
    let mut states = Vec::new();
    for (field, v) in [("m", 0.0), ("m", -1.0), ("m", f64::NAN), ("r", f64::NAN), ("v", f64::INFINITY), ("w", f64::NAN)] {
        let mut s = ok;
        match field {
            "m" => s.m = v,
            "r" => s.r.y = v,
            "v" => s.v.z = v,
            _ => s.w.x = v,
        }
        states.push((format!("{field} = {v}"), s));
    }
    let mut zq = ok;
    zq.q = Quaternion::new(0.0, 0.0, 0.0, 0.0);
    states.push(("q = 0".into(), zq));
    for (what, s) in &states {
        assert!(try_rk4_step(0.0, s, 0.01, free).is_err(), "state {what} accepted");
        assert!(plane_contact(s, &[Vector3::zeros()], &Plane { n: Vector3::z(), d0: 0.0 }, &ContactParams { k: 1.0, c: 0.0, mu: 0.0, v_slip: 0.01 }).is_err(), "state {what} accepted by plane_contact");
    }
    // A derivative that blows up is an error, not a non-finite state.
    let huge = |_: f64, x: &BodyState| -> Result<BodyDeriv, InputError> {
        let i = Matrix3::identity();
        try_derivative(x, &i, &i, &Loads { force_eci: Vector3::new(1.0e308, 0.0, 0.0), ..Default::default() })
    };
    assert!(try_rk4_step(0.0, &ok, 1.0e10, huge).is_err(), "overflowing step accepted");
    // The derivative's own error is passed up unchanged.
    let fails = |_: f64, _: &BodyState| -> Result<BodyDeriv, InputError> { Err(InputError::OutOfDomain("test")) };
    assert_eq!(try_rk4_step(0.0, &ok, 0.01, fails).unwrap_err(), InputError::OutOfDomain("test"));
}

#[test]
fn c92_illegal_contact_input_is_an_error() {
    let s = BodyState::try_new(Vector3::new(0.0, 0.0, -0.01), Vector3::zeros(), 1.0).unwrap();
    let pts = [Vector3::zeros()];
    let plane = Plane { n: Vector3::z(), d0: 0.0 };
    let p = ContactParams { k: 1.0e6, c: 1.0e3, mu: 0.3, v_slip: 0.01 };
    let ok = plane_contact(&s, &pts, &plane, &p).unwrap();
    assert!(ok.in_contact == 1 && ok.force_eci.z > 0.0);
    assert!(plane_contact(&s, &[Vector3::new(f64::NAN, 0.0, 0.0)], &plane, &p).is_err(), "NaN point accepted");
    for (what, pl) in [("zero normal", Plane { n: Vector3::zeros(), d0: 0.0 }), ("NaN normal", Plane { n: Vector3::new(f64::NAN, 0.0, 1.0), d0: 0.0 }), ("infinite offset", Plane { n: Vector3::z(), d0: f64::INFINITY })] {
        assert!(plane_contact(&s, &pts, &pl, &p).is_err(), "{what} accepted");
    }
    for (what, q) in [
        ("k < 0", ContactParams { k: -1.0, ..p }),
        ("c < 0", ContactParams { c: -1.0, ..p }),
        ("mu < 0", ContactParams { mu: -0.1, ..p }),
        ("v_slip = 0", ContactParams { v_slip: 0.0, ..p }),
        ("k = NaN", ContactParams { k: f64::NAN, ..p }),
    ] {
        assert!(plane_contact(&s, &pts, &plane, &q).is_err(), "{what} accepted");
    }
    // An overflowing force is an error, not an infinite load.
    assert!(plane_contact(&s, &pts, &Plane { n: Vector3::z(), d0: 1.0e10 }, &ContactParams { k: 1.0e308, ..p }).is_err(), "overflowing force accepted");
}

#[test]
fn c92_callers_pass_results_up() {
    // The checked native paths behind the wasm exports return Ok on their
    // built-in legal scenarios and agree with the panicking native API.
    assert!(CoastStep::new().try_run(20).is_ok());
    assert_eq!(try_determinism_hash(20261201, 200), Ok(determinism_hash(20261201, 200)));
}
