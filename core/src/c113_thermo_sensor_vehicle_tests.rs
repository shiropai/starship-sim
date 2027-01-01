//! C113 part 3 — illegal inputs to conduction, tank, sensor, staging and math
//! APIs (spec §16.9 C113, Duet D-11).
//!
//! Pass (fixed before running; the same rules as part 1, D-06):
//!  1. Table-driven: for every public function in `thermo::{conduction, tank}`,
//!     `sensors`, `vehicle::staging` and `math` that takes a number, the
//!     checked `try_*` entry point is called with each numeric argument
//!     replaced in turn by NaN, +∞, −∞, 0, −1, −10³⁰⁰ and +10³⁰⁰:
//!       - NaN and ±∞ must return Err;
//!       - 0 must return Err where the argument must be > 0 (thickness, cell
//!         width, k, ρ, c_p, absolute temperature, dt, sample rate, ...);
//!         −1 and −10³⁰⁰ must return Err where it must be ≥ 0 (masses, flows,
//!         noise σ, latency, quantum, inertia diagonal; negative time steps);
//!       - +10³⁰⁰ (and −10³⁰⁰ where any sign is legal) must return Err or a
//!         result whose every number is finite: never a NaN or ∞ returned as
//!         a value, never a panic.
//!  2. With the legal inputs every checked function returns Ok with exactly
//!     the bits of the unchecked function (results for legal inputs are
//!     unchanged).
//!  3. Cases a single number cannot express: no cells, arrays of different
//!     lengths, a full tank, f_evap > 1, a step that leaves the domain, an
//!     empty part list, n > inner, a zero quaternion, steps_per_second = 0,
//!     range_min ≥ range_max, the real-domain edges of ln, log10, asin,
//!     acos, pow and atan2, overflow of exp, sinh and cosh, and state left
//!     unchanged on error (wall temperatures, sensor noise and schedule).
//!  4. The unchecked functions really misbehave on the same inputs (a NaN or
//!     wrong value returned silently, or a panic), so each check above guards
//!     against something real.
//!
//! All numbers below are test inputs, not physical claims.

use nalgebra::{Matrix3, Quaternion, Vector3};
use crate::math;
use crate::physics::BodyState;
use crate::sensors::{Sensor, SensorSpec};
use crate::thermo::conduction::Wall;
use crate::thermo::tank::{self, try_step_open, Flows, TankError, TankProps, TankState};
use crate::vehicle::staging::{hot_staging_running, separate, stack_inertia, try_hot_staging_running, try_separate, try_stack_inertia, Part};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, PartialEq)]
enum Dom {
    /// Any finite value is legal.
    Any,
    /// Must be ≥ 0.
    NonNeg,
    /// Must be > 0.
    Pos,
}

type Checked = Box<dyn Fn(&[f64]) -> Result<Vec<f64>, String>>;
type Unchecked = Box<dyn Fn(&[f64]) -> Vec<f64>>;

struct Api {
    name: &'static str,
    args: Vec<(&'static str, f64, Dom)>,
    checked: Checked,
    unchecked: Unchecked,
}

fn api(name: &'static str, args: &[(&'static str, f64, Dom)], checked: impl Fn(&[f64]) -> Result<Vec<f64>, String> + 'static, unchecked: impl Fn(&[f64]) -> Vec<f64> + 'static) -> Api {
    Api { name, args: args.to_vec(), checked: Box::new(checked), unchecked: Box::new(unchecked) }
}

fn e<T: std::fmt::Debug>(x: T) -> String {
    format!("{x:?}")
}

const HUGE: f64 = 1e300;

/// Bad values for one argument and whether each must be an error.
fn classes(dom: Dom) -> Vec<(&'static str, f64, bool)> {
    vec![
        ("NaN", f64::NAN, true),
        ("+Inf", f64::INFINITY, true),
        ("-Inf", f64::NEG_INFINITY, true),
        ("0", 0.0, dom == Dom::Pos),
        ("-1", -1.0, dom != Dom::Any),
        ("-1e300", -HUGE, dom != Dom::Any),
        ("+1e300", HUGE, false),
    ]
}

fn cat(parts: &[Vec<(&'static str, f64, Dom)>]) -> Vec<(&'static str, f64, Dom)> {
    parts.concat()
}

// ---- legal test inputs -----------------------------------------------------

const CELLS: usize = 5;

/// Wall: thickness [m], k [W/m/K], ρ [kg/m³], c_p [J/kg/K], T₀ [K].
fn wall_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("thickness", 0.01, Dom::Pos), ("k", 1.2, Dom::Pos), ("rho", 2000.0, Dom::Pos), ("cp", 900.0, Dom::Pos), ("t0", 300.0, Dom::Pos)]
}

fn wall(a: &[f64]) -> Wall {
    Wall::uniform(a[0], CELLS, a[1], a[2], a[3], a[4])
}

fn flat_wall(w: &Wall) -> Vec<f64> {
    [&w.dx, &w.k, &w.rho, &w.cp, &w.t].iter().flat_map(|v| v.iter().copied()).collect()
}

/// Tank properties (order of an oxygen tank, as in C91).
fn props_args() -> Vec<(&'static str, f64, Dom)> {
    vec![
        ("c_l", 1700.0, Dom::Pos),
        ("c_v", 650.0, Dom::Pos),
        ("latent", 1.9e5, Dom::Pos),
        ("f_evap", 0.3, Dom::NonNeg),
        ("t_ref", 90.0, Dom::Any),
        ("rho_l", 1141.0, Dom::Pos),
        ("r_gas", 259.8, Dom::Pos),
        ("v_tank", 10.0, Dom::Pos),
    ]
}

fn props(a: &[f64]) -> TankProps {
    TankProps { c_l: a[0], c_v: a[1], latent: a[2], f_evap: a[3], t_ref: a[4], rho_l: a[5], r_gas: a[6], v_tank: a[7] }
}

fn state_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("m_l", 5000.0, Dom::NonNeg), ("t_l", 91.0, Dom::Pos), ("m_g", 5.0, Dom::NonNeg), ("t_g", 120.0, Dom::Pos)]
}

fn state(a: &[f64]) -> TankState {
    TankState { m_l: a[0], t_l: a[1], m_g: a[2], t_g: a[3] }
}

fn flat_state(s: &TankState) -> Vec<f64> {
    vec![s.m_l, s.t_l, s.m_g, s.t_g]
}

fn step_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("dt", 0.1, Dom::Pos), ("q_l", 1.0e3, Dom::Any), ("q_g", 1.0e3, Dom::Any)]
}

fn flows_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("mdot_out", 50.0, Dom::NonNeg), ("mdot_press", 0.5, Dom::NonNeg), ("h_press", 3.3e5, Dom::Any)]
}

fn flows(a: &[f64]) -> Flows {
    Flows { mdot_out: a[0], mdot_press: a[1], h_press: a[2] }
}

/// Sensor spec: rate [Hz], σ, latency [s], quantum, range.
fn spec_args() -> Vec<(&'static str, f64, Dom)> {
    vec![
        ("sample_rate", 100.0, Dom::Pos),
        ("noise_sigma", 0.5, Dom::NonNeg),
        ("latency", 0.03, Dom::NonNeg),
        ("quantum", 0.01, Dom::NonNeg),
        ("range_min", -1.0e3, Dom::Any),
        ("range_max", 1.0e3, Dom::Any),
    ]
}

fn spec(a: &[f64]) -> SensorSpec {
    SensorSpec { sample_rate: a[0], noise_sigma: a[1], latency: a[2], quantum: a[3], range_min: a[4], range_max: a[5] }
}

fn legal_spec() -> SensorSpec {
    spec(&spec_args().iter().map(|x| x.1).collect::<Vec<_>>())
}

/// A sensor built with the legal spec, then given the spec under test (the
/// fields are public, so a checked method must check them itself).
fn sensor_with(a: &[f64]) -> Sensor {
    let mut s = Sensor::new(legal_spec(), 7);
    s.spec = spec(a);
    s
}

const SEED: u64 = 7;

fn part_args(tag: u8) -> Vec<(&'static str, f64, Dom)> {
    // Test inputs: a heavy lower part and a lighter upper part.
    if tag == 0 {
        vec![
            ("a.mass", 3.0e6, Dom::Pos),
            ("a.com.x", 0.1, Dom::Any),
            ("a.com.y", -0.2, Dom::Any),
            ("a.com.z", -20.0, Dom::Any),
            ("a.Ixx", 1.0e9, Dom::NonNeg),
            ("a.Iyy", 1.1e9, Dom::NonNeg),
            ("a.Izz", 1.0e8, Dom::NonNeg),
            ("a.Ixy", 1.0e6, Dom::Any),
        ]
    } else {
        vec![
            ("b.mass", 1.2e6, Dom::Pos),
            ("b.com.x", 0.0, Dom::Any),
            ("b.com.y", 0.3, Dom::Any),
            ("b.com.z", 40.0, Dom::Any),
            ("b.Ixx", 3.0e8, Dom::NonNeg),
            ("b.Iyy", 3.2e8, Dom::NonNeg),
            ("b.Izz", 2.0e7, Dom::NonNeg),
            ("b.Ixy", -2.0e5, Dom::Any),
        ]
    }
}

fn part(a: &[f64], engines: Vec<u32>) -> Part {
    let mut inertia = Matrix3::from_diagonal(&Vector3::new(a[4], a[5], a[6]));
    inertia[(0, 1)] = a[7];
    inertia[(1, 0)] = a[7];
    Part { mass: a[0], com: Vector3::new(a[1], a[2], a[3]), inertia, running: engines.clone(), engines }
}

fn parts(a: &[f64]) -> Vec<Part> {
    vec![part(&a[0..8], (0..33).collect()), part(&a[8..16], (33..39).collect())]
}

fn body_args() -> Vec<(&'static str, f64, Dom)> {
    vec![
        ("r.x", 6.5e6, Dom::Any),
        ("r.y", 1.0, Dom::Any),
        ("r.z", 2.0, Dom::Any),
        ("v.x", 3.0, Dom::Any),
        ("v.y", 2000.0, Dom::Any),
        ("v.z", 5.0, Dom::Any),
        ("q.w", 0.9, Dom::Any),
        ("q.i", 0.1, Dom::Any),
        ("q.j", 0.3, Dom::Any),
        ("q.k", 0.2, Dom::Any),
        ("w.x", 0.01, Dom::Any),
        ("w.y", -0.02, Dom::Any),
        ("w.z", 0.03, Dom::Any),
        ("m", 4.2e6, Dom::Pos),
    ]
}

fn body(a: &[f64]) -> BodyState {
    BodyState { r: Vector3::new(a[0], a[1], a[2]), v: Vector3::new(a[3], a[4], a[5]), q: Quaternion::new(a[6], a[7], a[8], a[9]), w: Vector3::new(a[10], a[11], a[12]), m: a[13] }
}

fn flat_bodies(v: &[BodyState]) -> Vec<f64> {
    v.iter().flat_map(|s| s.r.iter().chain(s.v.iter()).chain(s.q.coords.iter()).chain(s.w.iter()).chain(std::iter::once(&s.m)).copied().collect::<Vec<_>>()).collect()
}

fn math1(name: &'static str, x0: f64, dom: Dom, c: fn(f64) -> Result<f64, crate::check::InputError>, u: fn(f64) -> f64) -> Api {
    api(name, &[("x", x0, dom)], move |a| c(a[0]).map(|v| vec![v]).map_err(e), move |a| vec![u(a[0])])
}

fn apis() -> Vec<Api> {
    let mut v = Vec::new();

    // ---- conduction ----
    v.push(api(
        "Wall::try_uniform",
        &wall_args(),
        |a| Wall::try_uniform(a[0], CELLS, a[1], a[2], a[3], a[4]).map(|w| flat_wall(&w)).map_err(e),
        |a| flat_wall(&wall(a)),
    ));
    v.push(api(
        "Wall::try_graded",
        &[("dx0", 1.0e-4, Dom::Pos), ("r", 1.15, Dom::Pos), ("k", 16.0, Dom::Pos), ("rho", 7900.0, Dom::Pos), ("cp", 500.0, Dom::Pos), ("t0", 300.0, Dom::Pos)],
        |a| Wall::try_graded(a[0], a[1], CELLS, a[2], a[3], a[4], a[5]).map(|w| flat_wall(&w)).map_err(e),
        |a| flat_wall(&Wall::graded(a[0], a[1], CELLS, a[2], a[3], a[4], a[5])),
    ));
    v.push(api("Wall::try_centres", &wall_args(), |a| wall(a).try_centres().map_err(e), |a| wall(a).centres()));
    v.push(api(
        "Wall::try_step",
        &cat(&[wall_args(), vec![("dt", 0.1, Dom::Pos), ("q_in", 1.0e5, Dom::Any)]]),
        |a| {
            let mut w = wall(a);
            w.try_step(a[5], a[6]).map(|_| w.t.clone()).map_err(e)
        },
        |a| {
            let mut w = wall(a);
            w.step(a[5], a[6]);
            w.t
        },
    ));
    v.push(api(
        "Wall::try_energy",
        &cat(&[wall_args(), vec![("t_ref", 250.0, Dom::Any)]]),
        |a| wall(a).try_energy(a[5]).map(|x| vec![x]).map_err(e),
        |a| vec![wall(a).energy(a[5])],
    ));

    // ---- tank ----
    let sp = cat(&[state_args(), props_args()]);
    v.push(api("TankState::try_energy", &sp, |a| state(a).try_energy(&props(&a[4..])).map(|x| vec![x]).map_err(e), |a| vec![state(a).energy(&props(&a[4..]))]));
    v.push(api("TankState::try_mass", &state_args(), |a| state(a).try_mass().map(|x| vec![x]).map_err(e), |a| vec![state(a).mass()]));
    v.push(api("TankState::try_ullage_volume", &sp, |a| state(a).try_ullage_volume(&props(&a[4..])).map(|x| vec![x]).map_err(e), |a| vec![state(a).ullage_volume(&props(&a[4..]))]));
    v.push(api("TankState::try_pressure", &sp, |a| state(a).try_pressure(&props(&a[4..])).map(|x| vec![x]).map_err(e), |a| vec![state(a).pressure(&props(&a[4..]))]));
    v.push(api(
        "TankState::try_outflow_enthalpy",
        &sp,
        |a| state(a).try_outflow_enthalpy(&props(&a[4..])).map(|x| vec![x]).map_err(e),
        |a| vec![state(a).outflow_enthalpy(&props(&a[4..]))],
    ));
    v.push(api(
        "tank::try_step",
        &cat(&[sp.clone(), step_args()]),
        |a| tank::try_step(&state(a), &props(&a[4..12]), a[12], a[13], a[14]).map(|s| flat_state(&s)).map_err(e),
        |a| flat_state(&tank::step(&state(a), &props(&a[4..12]), a[12], a[13], a[14])),
    ));
    v.push(api(
        "tank::try_step_open",
        &cat(&[sp, step_args(), flows_args()]),
        |a| try_step_open(&state(a), &props(&a[4..12]), a[12], a[13], a[14], &flows(&a[15..])).map(|s| flat_state(&s)).map_err(e),
        |a| flat_state(&tank::step_open(&state(a), &props(&a[4..12]), a[12], a[13], a[14], &flows(&a[15..]))),
    ));

    // ---- sensors ----
    v.push(api(
        "Sensor::try_new",
        &cat(&[spec_args(), vec![("truth", 12.345, Dom::Any)]]),
        |a| Sensor::try_new(spec(a), SEED).and_then(|mut s| s.try_measure(a[6])).map(|x| vec![x]).map_err(e),
        |a| vec![Sensor::new(spec(a), SEED).measure(a[6])],
    ));
    v.push(api(
        "Sensor::try_measure",
        &cat(&[spec_args(), vec![("truth", 12.345, Dom::Any)]]),
        |a| sensor_with(a).try_measure(a[6]).map(|x| vec![x]).map_err(e),
        |a| vec![sensor_with(a).measure(a[6])],
    ));
    v.push(api(
        "Sensor::try_update",
        &cat(&[spec_args(), vec![("t", 0.05, Dom::Any), ("truth", 12.345, Dom::Any)]]),
        |a| sensor_with(a).try_update(a[6], a[7]).map(|r| r.into_iter().collect()).map_err(e),
        |a| sensor_with(a).update(a[6], a[7]).into_iter().collect(),
    ));
    v.push(api(
        "Sensor::try_update_step",
        &cat(&[spec_args(), vec![("truth", 12.345, Dom::Any)]]),
        |a| sensor_with(a).try_update_step(50, 1000, a[6]).map(|r| r.into_iter().collect()).map_err(e),
        |a| sensor_with(a).update_step(50, 1000, a[6]).into_iter().collect(),
    ));

    // ---- staging ----
    let pa = cat(&[part_args(0), part_args(1)]);
    v.push(api("staging::try_stack_inertia", &pa, |a| try_stack_inertia(&parts(a)).map(|m| m.iter().copied().collect()).map_err(e), |a| stack_inertia(&parts(a)).iter().copied().collect()));
    v.push(api(
        "staging::try_separate",
        &cat(&[body_args(), pa]),
        |a| try_separate(&body(a), &parts(&a[14..])).map(|v| flat_bodies(&v)).map_err(e),
        |a| flat_bodies(&separate(&body(a), &parts(&a[14..]))),
    ));

    // ---- math ----
    v.push(math1("math::try_exp", 1.5, Dom::Any, math::try_exp, math::exp));
    v.push(math1("math::try_ln", 1.5, Dom::Pos, math::try_ln, math::ln));
    v.push(api("math::try_pow", &[("x", 2.0, Dom::NonNeg), ("y", 0.5, Dom::Any)], |a| math::try_pow(a[0], a[1]).map(|x| vec![x]).map_err(e), |a| vec![math::pow(a[0], a[1])]));
    v.push(math1("math::try_sin", 0.7, Dom::Any, math::try_sin, math::sin));
    v.push(math1("math::try_cos", 0.7, Dom::Any, math::try_cos, math::cos));
    v.push(math1("math::try_tan", 0.7, Dom::Any, math::try_tan, math::tan));
    v.push(api("math::try_atan2", &[("y", 1.0, Dom::Any), ("x", 2.0, Dom::Any)], |a| math::try_atan2(a[0], a[1]).map(|x| vec![x]).map_err(e), |a| vec![math::atan2(a[0], a[1])]));
    v.push(math1("math::try_asin", 0.3, Dom::Any, math::try_asin, math::asin));
    v.push(math1("math::try_acos", 0.3, Dom::Any, math::try_acos, math::acos));
    v.push(math1("math::try_log10", 1.5, Dom::Pos, math::try_log10, math::log10));
    v.push(math1("math::try_tanh", 0.7, Dom::Any, math::try_tanh, math::tanh));
    v.push(math1("math::try_sinh", 0.7, Dom::Any, math::try_sinh, math::sinh));
    v.push(math1("math::try_cosh", 0.7, Dom::Any, math::try_cosh, math::cosh));
    v.push(math1("math::try_erf", 0.7, Dom::Any, math::try_erf, math::erf));
    v
}

fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn c113_every_api_refuses_each_class_of_illegal_input() {
    let mut failures = Vec::new();
    let (mut calls, mut errs) = (0usize, 0usize);
    let all = apis();
    for a in &all {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        for (i, (arg, _, dom)) in a.args.iter().enumerate() {
            for (class, bad, must_err) in classes(*dom) {
                let mut x = legal.clone();
                x[i] = bad;
                calls += 1;
                let r = catch_unwind(AssertUnwindSafe(|| (a.checked)(&x)));
                match r {
                    Err(_) => failures.push(format!("{}: {arg} = {class} panicked", a.name)),
                    Ok(Err(_)) => errs += 1,
                    Ok(Ok(out)) if must_err => failures.push(format!("{}: {arg} = {class} was accepted ({out:?})", a.name)),
                    Ok(Ok(out)) if !out.iter().all(|v| v.is_finite()) => failures.push(format!("{}: {arg} = {class} returned a non-finite value {out:?}", a.name)),
                    Ok(Ok(_)) => {}
                }
            }
        }
    }
    println!("C113 part 3: {} APIs, {calls} illegal calls, {errs} errors returned, {} failures", all.len(), failures.len());
    assert!(failures.is_empty(), "C113 failures:\n{}", failures.join("\n"));
}

#[test]
fn c113_legal_inputs_give_the_unchecked_results_bit_for_bit() {
    for a in apis() {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        let c = (a.checked)(&legal).unwrap_or_else(|err| panic!("{}: legal input refused: {err}", a.name));
        let u = (a.unchecked)(&legal);
        assert!(!u.is_empty() && u.iter().all(|v| v.is_finite()), "{}: the legal test input must give a finite result ({u:?})", a.name);
        assert_eq!(bits(&c), bits(&u), "{}: checked result differs from the unchecked one", a.name);
    }
    // Integer-only API.
    assert_eq!(try_hot_staging_running(13, 3), Ok(hot_staging_running(13, 3)));
    assert_eq!(try_hot_staging_running(13, 13), Ok(hot_staging_running(13, 13)));
    // A sensor run through many checked updates gives the unchecked readings.
    let (mut c, mut u) = (Sensor::try_new(legal_spec(), 3).unwrap(), Sensor::new(legal_spec(), 3));
    for n in 0..2000u64 {
        let truth = (n as f64) * 0.37;
        assert_eq!(c.try_update_step(n, 1000, truth).unwrap().map(f64::to_bits), u.update_step(n, 1000, truth).map(f64::to_bits));
        let t = n as f64 * 1.0e-3;
        assert_eq!(c.try_update(t, truth).unwrap().map(f64::to_bits), u.update(t, truth).map(f64::to_bits));
    }
    assert_eq!(c.samples_due(), u.samples_due());
    // A wall stepped many times through the checked call.
    let (mut wc, mut wu) = (Wall::try_graded(1.0e-4, 1.15, 40, 16.0, 7900.0, 500.0, 300.0).unwrap(), Wall::graded(1.0e-4, 1.15, 40, 16.0, 7900.0, 500.0, 300.0));
    for _ in 0..500 {
        wc.try_step(0.05, 2.0e5).unwrap();
        wu.step(0.05, 2.0e5);
    }
    assert_eq!(bits(&wc.t), bits(&wu.t));
}

#[test]
fn c113_cases_a_single_number_cannot_express() {
    // Wall: no cells; arrays of different lengths; empty wall.
    assert!(Wall::try_uniform(0.01, 0, 1.2, 2000.0, 900.0, 300.0).is_err());
    assert!(Wall::try_graded(1.0e-4, 1.15, 0, 16.0, 7900.0, 500.0, 300.0).is_err());
    let mut bad = Wall::uniform(0.01, CELLS, 1.2, 2000.0, 900.0, 300.0);
    bad.k.push(1.2);
    assert!(bad.try_step(0.1, 1.0e5).is_err());
    assert!(bad.try_energy(250.0).is_err());
    assert!(bad.try_centres().is_err());
    let mut empty = Wall { dx: vec![], k: vec![], rho: vec![], cp: vec![], t: vec![] };
    assert!(catch_unwind(AssertUnwindSafe(|| empty.try_step(0.1, 1.0e5))).map(|r| r.is_err()).unwrap_or(false), "an empty wall must be an error, not a panic");
    // Widths r^i that overflow.
    assert!(Wall::try_graded(1.0e-4, 1.0e100, CELLS, 16.0, 7900.0, 500.0, 300.0).is_err());
    // Wall left unchanged on error: NaN flux, and a cooling flux so strong that
    // the new temperatures would fall below 0 K.
    let mut w = wall(&wall_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let t0 = bits(&w.t);
    assert!(w.try_step(0.1, f64::NAN).is_err());
    assert!(w.try_step(-0.1, 1.0e5).is_err(), "negative time step");
    assert!(w.try_step(1.0, -1.0e12).is_err());
    assert_eq!(bits(&w.t), t0);

    // Tank: full tank; f_evap above 1; a step that leaves the domain.
    let p = props(&props_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let s = state(&state_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let full = TankState { m_l: p.v_tank * p.rho_l, ..s };
    assert!(full.try_ullage_volume(&p).is_err());
    assert!(full.try_pressure(&p).is_err());
    assert!(full.try_outflow_enthalpy(&p).is_err());
    assert!(tank::try_step(&full, &p, 0.1, 1.0e3, 0.0).is_err());
    assert!(full.try_energy(&p).is_ok() && full.try_mass().is_ok(), "energy and mass are defined without ullage");
    assert_eq!(try_step_open(&full, &p, 0.1, 1.0e3, 0.0, &Flows::default()), Err(TankError::NoUllage), "C91 behaviour kept");
    assert!(matches!(try_step_open(&s, &p, f64::NAN, 1.0e3, 0.0, &Flows::default()), Err(TankError::Input(_))));
    assert!(matches!(try_step_open(&s, &p, -0.1, 1.0e3, 0.0, &Flows::default()), Err(TankError::Input(_))));
    let p15 = TankProps { f_evap: 1.5, ..p };
    assert!(s.try_energy(&p15).is_err() && tank::try_step(&s, &p15, 0.1, 1.0e3, 0.0).is_err());
    assert!(matches!(try_step_open(&s, &p15, 0.1, 1.0e3, 0.0, &Flows::default()), Err(TankError::Input(_))));
    // 1 GW into the liquid for 10 s evaporates more than the 5 t of liquid.
    assert!(tank::try_step(&s, &p, 10.0, 1.0e9, 0.0).is_err());
    assert!(tank::step(&s, &p, 10.0, 1.0e9, 0.0).m_l < 0.0, "the unchecked step returns a negative mass");
    // Empty nodes are legal (C91).
    assert!(tank::try_step(&TankState { m_l: 0.0, ..s }, &p, 0.1, 1.0e3, 1.0e3).is_ok());
    assert!(tank::try_step(&TankState { m_g: 0.0, ..s }, &p, 0.1, 1.0e3, 1.0e3).is_ok());

    // Sensors: zero steps per second; range min ≥ max; latency beyond the
    // sample counter; state unchanged on error.
    let mut sn = Sensor::new(legal_spec(), 11);
    assert!(sn.try_update_step(5, 0, 1.0).is_err());
    assert!(Sensor::try_new(SensorSpec { range_min: 5.0, range_max: 5.0, ..legal_spec() }, 1).is_err());
    assert!(Sensor::try_new(SensorSpec { range_min: 6.0, range_max: 5.0, ..legal_spec() }, 1).is_err());
    assert!(Sensor::try_new(SensorSpec { latency: 1.0e18, ..legal_spec() }, 1).is_err());
    for k in 0..37u64 {
        sn.try_update_step(k, 1000, k as f64).unwrap();
    }
    let mut twin = sn.clone();
    assert!(sn.try_update(f64::NAN, 1.0).is_err());
    assert!(sn.try_update(1.0e300, 1.0).is_err(), "sample index beyond the counter");
    assert!(sn.try_update_step(u64::MAX, 1, 1.0).is_err(), "sample index beyond the counter");
    assert!(sn.try_measure(f64::INFINITY).is_err());
    sn.spec.latency = -0.01;
    assert!(sn.try_measure(1.0).is_err() && sn.try_update(1.0, 1.0).is_err());
    sn.spec.latency = legal_spec().latency;
    assert_eq!(sn.samples_due(), twin.samples_due());
    for k in 37..60u64 {
        assert_eq!(sn.try_update_step(k, 1000, 1.0).unwrap().map(f64::to_bits), twin.update_step(k, 1000, 1.0).map(f64::to_bits), "noise and delay line unchanged by the refused calls");
    }

    // Staging: no parts; n > inner; zero quaternion; negative inertia diagonal.
    let pa: Vec<f64> = cat(&[part_args(0), part_args(1)]).iter().map(|x| x.1).collect();
    let b = body(&body_args().iter().map(|x| x.1).collect::<Vec<_>>());
    assert!(try_stack_inertia(&[]).is_err());
    assert!(try_separate(&b, &[]).is_err());
    assert!(try_hot_staging_running(13, 14).is_err());
    assert!(try_separate(&BodyState { q: Quaternion::new(0.0, 0.0, 0.0, 0.0), ..b }, &parts(&pa)).is_err());
    let mut neg = parts(&pa);
    neg[1].inertia[(2, 2)] = -1.0;
    assert!(try_stack_inertia(&neg).is_err());

    // Math: real-domain edges (reported as outside the domain, not as a NaN result).
    use crate::check::InputError;
    let ood = InputError::OutOfDomain;
    for x in [0.0, -0.0, -1.0] {
        assert!(math::try_ln(x) == Err(ood("x")) && math::try_log10(x) == Err(ood("x")), "log of {x} is outside the real domain");
    }
    for x in [1.0 + f64::EPSILON, -1.0 - f64::EPSILON, 1.5] {
        assert!(math::try_asin(x) == Err(ood("x")) && math::try_acos(x) == Err(ood("x")), "asin/acos of {x} is outside the real domain");
    }
    for x in [1.0, -1.0] {
        assert_eq!(math::try_asin(x).map(f64::to_bits), Ok(math::asin(x).to_bits()));
        assert_eq!(math::try_acos(x).map(f64::to_bits), Ok(math::acos(x).to_bits()));
    }
    assert_eq!(math::try_pow(-8.0, 1.0 / 3.0), Err(ood("x")), "negative base, non-integer power");
    assert_eq!(math::try_pow(-2.0, 3.0), Ok(-8.0));
    assert_eq!(math::try_pow(0.0, -1.0), Err(ood("x")), "pole of 0 to a negative power");
    assert_eq!(math::try_pow(0.0, 0.0), Ok(1.0));
    assert_eq!(math::try_pow(10.0, 400.0), Err(InputError::NonFiniteResult("pow")), "overflow");
    assert!(math::try_atan2(0.0, 0.0) == Err(ood("y, x")) && math::try_atan2(-0.0, -0.0) == Err(ood("y, x")));
    assert_eq!(math::try_atan2(0.0, -1.0).map(f64::to_bits), Ok(math::atan2(0.0, -1.0).to_bits()));
    assert!(math::try_exp(710.0).is_err());
    assert_eq!(math::try_exp(709.0).map(f64::to_bits), Ok(math::exp(709.0).to_bits()));
    assert!(math::try_sinh(711.0).is_err() && math::try_sinh(-711.0).is_err() && math::try_cosh(711.0).is_err());
}

/// The checks guard against real failures of the unchecked functions.
#[test]
fn c113_unchecked_functions_misbehave_on_the_same_inputs() {
    // NaN or a wrong value returned silently.
    let mut w = Wall::uniform(f64::NAN, CELLS, 1.2, 2000.0, 900.0, 300.0);
    w.step(0.1, 1.0e5);
    assert!(w.t.iter().any(|x| x.is_nan()));
    let p = props(&props_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let s = state(&state_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let full = TankState { m_l: p.v_tank * p.rho_l, ..s };
    assert!(!full.pressure(&p).is_finite(), "no ullage: p = m R T / 0");
    assert!(tank::step(&s, &p, -0.1, 1.0e3, 0.0) != s, "a negative time step is integrated backwards silently");
    assert!(Sensor::new(legal_spec(), 1).measure(f64::NAN).is_nan(), "a NaN truth is returned as a reading");
    assert_eq!(Sensor::new(legal_spec(), 1).measure(f64::INFINITY), legal_spec().range_max, "an infinite truth is silently clamped to the range");
    assert!(math::ln(-1.0).is_nan() && math::asin(2.0).is_nan() && math::exp(1000.0).is_infinite());
    assert_eq!(math::atan2(0.0, 0.0), 0.0, "the zero vector silently gets direction 0");
    assert_eq!(stack_inertia(&[]), Matrix3::zeros(), "an empty stack silently has zero inertia");
    let b = body(&body_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let pa: Vec<f64> = cat(&[part_args(0), part_args(1)]).iter().map(|x| x.1).collect();
    let out = separate(&BodyState { q: Quaternion::new(0.0, 0.0, 0.0, 0.0), ..b }, &parts(&pa));
    assert!(flat_bodies(&out).iter().any(|x| x.is_nan()), "a zero quaternion gives NaN part states");
    // Panic.
    assert!(catch_unwind(|| {
        let mut e = Wall { dx: vec![], k: vec![], rho: vec![], cp: vec![], t: vec![] };
        e.step(0.1, 1.0)
    })
    .is_err());
    assert!(catch_unwind(|| Sensor::new(SensorSpec { sample_rate: 0.0, ..legal_spec() }, 1)).is_err());
    assert!(catch_unwind(|| Sensor::new(legal_spec(), 1).update_step(5, 0, 1.0)).is_err());
    assert!(catch_unwind(|| {
        let mut s = Sensor::new(legal_spec(), 1);
        s.spec.latency = -0.01;
        s.measure(1.0)
    })
    .is_err());
    assert!(catch_unwind(|| hot_staging_running(13, 14)).is_err());
}

/// The checked step of the C132 stack gives the bits of the unchecked one.
#[test]
fn c113_tps_checked_step_changes_nothing() {
    use crate::thermo::tps::{BackBc, ConductivityTable, Layer, Material, Solver, Stack, SurfaceBc, Table1};
    let cp = Table1::new(vec![100.0, 600.0, 2000.0], vec![600.0, 900.0, 1200.0]);
    let k = ConductivityTable { t: vec![100.0, 2000.0], p: vec![10.0, 1e5], k: vec![vec![0.02, 0.05], vec![0.1, 0.3]] };
    let wall = Stack::new(vec![Material { rho: 144.0, cp, k }], &[Layer::uniform(0, 0.02, 10)], 300.0);
    let surface = SurfaceBc::Radiative { q_absorbed: 1e4, emissivity: Table1::new(vec![100.0, 2000.0], vec![0.8, 0.7]), t_env: 250.0 };
    let solver = Solver { theta: 0.5, tol_k: 1e-8, max_iter: 50 };
    let (mut checked, mut unchecked) = (wall.clone(), wall);
    for _ in 0..20 {
        let a = checked.try_step(1.0, 2e3, &surface, BackBc::Film { h: 50.0, t_fluid: 90.0 }, solver).unwrap();
        let b = unchecked.step(1.0, 2e3, &surface, BackBc::Film { h: 50.0, t_fluid: 90.0 }, solver).unwrap();
        assert_eq!(a, b);
        assert_eq!(checked, unchecked);
    }
}

/// A reading taken in place (C93) is that of a copy, bit for bit, and one that is no
/// number leaves the sensor as it was: truth and bias together overflow and the noise
/// overflows the other way. With and without latency and with a bias that walks.
#[test]
fn c113_a_reading_that_is_no_number_leaves_the_sensor_as_it_was() {
    const HUGE: f64 = 1.7e308;
    for (latency, walk) in [(0.0, 0.0), (0.0, 1.0), (0.03, 0.0), (0.03, 1.0)] {
        let spec = SensorSpec { sample_rate: 100.0, noise_sigma: HUGE, latency, quantum: 0.0, range_min: -1.0, range_max: 1.0 };
        let mut s = crate::sensors::BiasedSensor::try_new(Sensor::new(spec, 3), HUGE, walk, 5).unwrap();
        let (mut refused, mut read) = (0, 0);
        for k in 0..400 {
            let truth = if k % 2 == 0 { HUGE } else { -HUGE };
            let (before, mut copy) = (format!("{s:?}"), s.clone());
            let wanted = copy.measure(truth, 0.01);
            match s.try_measure(truth, 0.01) {
                Ok(v) => {
                    read += 1;
                    assert_eq!((v.to_bits(), format!("{s:?}")), (wanted.to_bits(), format!("{copy:?}")));
                }
                Err(_) => {
                    refused += 1;
                    assert!(wanted.is_nan());
                    assert_eq!(format!("{s:?}"), before);
                    // the same numbers would be drawn again
                    s = copy;
                }
            }
        }
        assert!(refused > 10 && read > 10, "{latency} {walk}: {refused} {read}");
    }
}
