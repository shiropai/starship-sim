//! C111: the linear model from engine command to attitude (supervisor ruling
//! 110, section 5 item 3) against the flight program. The vehicle is made up;
//! NOTHING here is a margin or says anything about Starship.
//!
//! Pass (fixed before the first run):
//!  1. at seven complex frequencies the polynomials equal the two equations of
//!     motion solved directly, within 1e-12, with and without engine inertia;
//!     without air and inertia they are M_δ ω² / (I s² (s² + 2ζω s + ω²));
//!  2. the flight program, driven by a small sine of the command around 60 s of a
//!     vertical flight, answers as the model says, below and above the
//!     frequency (3.5 Hz) at which the reaction of the engines turns round: the
//!     difference of both as complex numbers is less than 3 % of the model's
//!     answer without engine inertia (which has no zero there), at 1 to 4.5 Hz.
//!     The first run failed with 3.8 % at 4.5 Hz: the model had been given the
//!     vehicle at the start of the sine, 1.5 s and 37 t before the middle of the
//!     reading. The second failed with 3.04 %: at steps of 20 ms the mean
//!     acceleration of ruling 110 delays the reaction by 2ζω dt²/12 = 0.6 ms
//!     【推導】. The limit was kept; the flight is now integrated at 5 ms (control
//!     still 50 Hz), and at 20 ms it must agree with the model that has this delay;
//!     Added on review (2026-12-27-b), limit set after seeing the numbers, so it
//!     only guards against later damage and validates nothing: with the three
//!     known effects of holding and of the step put in, both runs agree within
//!     0.5 %;
//!  3. a model with a delay of one period, without the reaction, or with its
//!     sign turned round misses that by more than twice the limit at some
//!     frequency;
//!  4. impossible planes are refused.
//! NOT covered: gains, margins (D-116), and the coefficients of the real tables.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use made_up_stack::{setup, EMPTY, FULL, SLOPE, STATION, VERTICAL};
use nalgebra::{Complex, DMatrix, DVector, UnitQuaternion, Vector3};
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::{AscentPlane, CommandToAttitude};
use starship_core::gnc::attitude::Actuator;
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle};
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::mass_flow::Outflow;

type C = Complex<f64>;

const ENGINE: EngineSwing = EngineSwing { mass: 1720.0, distance: 2.9, inertia: 0.0 };
const OUTFLOW: Outflow = Outflow { exit: 0.0, spread: 11.0, spread_after_meco: 1.0 };
const PERIOD: f64 = 0.02;
const TURN: f64 = 2.0 * std::f64::consts::PI;
/// Cycles before the sine starts, before its answer is read, and while it is.
const BEFORE: usize = 3000;
const SETTLE: usize = 50;
const READ: usize = 100;
const LIMIT: f64 = 0.03;
const GUARD: f64 = 0.005;

fn actuator() -> Actuator {
    setup(0.0, VERTICAL).truth.gimbal.actuator
}

fn value(c: &[f64], s: C) -> C {
    c.iter().fold(C::new(0.0, 0.0), |sum, x| sum * s + x)
}

fn answer(m: &CommandToAttitude, s: C) -> C {
    value(&m.numerator, s) / value(&m.denominator, s) * (-s * m.delay).exp()
}

fn made_up_plane() -> AscentPlane {
    AscentPlane { mass: 4.0e6, inertia: 4.0e9, airspeed: 400.0, axial: 7.0e7, normal_force: 9.0e6, aero_moment: 4.0e8, rate_moment: -3.0e7, rate_force: 2.0e6, control_force: 3.0e7, control_moment: 1.5e9, swing_force: 6.5e4, swing_moment: 3.4e6 }
}

#[test]
fn polynomials_solve_the_equations() {
    let a = actuator();
    for p in [made_up_plane(), AscentPlane { swing_force: 0.0, swing_moment: 0.0, ..made_up_plane() }] {
        let model = p.try_command_to_attitude(&a, PERIOD).unwrap();
        assert!(model.numerator[0] != 0.0 && model.denominator.len() == 6 && model.delay == 0.03);
        for s in [(0.0, 0.1), (0.0, 1.0), (0.3, 2.0), (-0.2, 5.0), (0.0, 22.0), (1.0, 40.0), (0.7, 0.0)].map(|(x, y)| C::new(x, y)) {
            // unknowns θ and v, engines at δ = 1
            let (sq, one) = (s * s, C::new(1.0, 0.0));
            let (m11, m12) = (sq * p.inertia - s * p.rate_moment - one * p.aero_moment, one * (p.aero_moment / p.airspeed));
            let (m21, m22) = (-(one * (p.axial + p.normal_force) + s * p.rate_force), s * p.mass + one * (p.normal_force / p.airspeed));
            let (b1, b2) = (one * p.control_moment + sq * p.swing_moment, -(one * p.control_force + sq * p.swing_force));
            let direct = (b1 * m22 - m12 * b2) / (m11 * m22 - m12 * m21) * a.frequency.powi(2) / (sq + s * (2.0 * a.damping * a.frequency) + one * a.frequency.powi(2)) * (-s * 0.03).exp();
            assert!((answer(&model, s) - direct).norm() < 1e-12 * direct.norm(), "{s}");
        }
    }
    let plain = AscentPlane { normal_force: 0.0, aero_moment: 0.0, rate_moment: 0.0, rate_force: 0.0, swing_force: 0.0, swing_moment: 0.0, ..made_up_plane() };
    let s = C::new(0.2, 3.0);
    let hand = C::new(1.5e9 * a.frequency.powi(2) / 4.0e9, 0.0) / (s * s * (s * s + s * (2.0 * a.damping * a.frequency) + a.frequency.powi(2))) * (-s * 0.03).exp();
    assert!((answer(&plain.try_command_to_attitude(&a, PERIOD).unwrap(), s) - hand).norm() < 1e-12 * hand.norm());
}

/// Pitch attitude [rad] per cycle from the start of the sine `size` × sin(Ω t),
/// against the axes at that moment; with what the first cycle saw, the state's
/// mass and airspeed then, and the mass one cycle later.
fn driven(substeps: u32, before: usize, size: f64, omega: f64) -> (Vec<f64>, Cycle, [f64; 3]) {
    let mut s = setup(SLOPE, VERTICAL);
    s.truth.gimbal.engine = ENGINE;
    s.truth.outflow = Some(OUTFLOW);
    s.law.substeps = substeps;
    let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
    for _ in 0..before {
        flight.try_cycle_step().unwrap().unwrap();
    }
    let axes = UnitQuaternion::from_quaternion(flight.state.q);
    let sound = flight.try_speed_of_sound(flight.time(), &flight.state).unwrap();
    let (mut seen, mass) = (Vec::new(), flight.state.m);
    let (mut first, mut then) = (None, 0.0);
    for i in 0..SETTLE + READ {
        let nose = UnitQuaternion::from_quaternion(flight.state.q) * Vector3::x();
        seen.push((axes.inverse() * nose).y.asin());
        let command = Vector3::new(size * (omega * i as f64 * PERIOD).sin(), 0.0, 0.0);
        let cycle = flight.try_commanded_step(&command).unwrap().unwrap();
        if i == 0 {
            (first, then) = (Some(cycle), flight.state.m);
        }
    }
    let first = first.unwrap();
    (seen, first, [mass, first.mach * sound, then])
}

/// Answer of the flight to the sine: half the difference of +size and −size,
/// fitted by sine, cosine and a slow drift (polynomial of 5th degree).
fn flown(substeps: u32, omega: f64) -> C {
    let size = 5e-3 / omega;
    let (up, down) = (driven(substeps, BEFORE, size, omega).0, driven(substeps, BEFORE, -size, omega).0);
    let half = READ as f64 / 2.0;
    let rows: Vec<Vec<f64>> = (SETTLE..SETTLE + READ)
        .map(|i| {
            let (phase, x) = (omega * i as f64 * PERIOD, ((i - SETTLE) as f64 - half) / half);
            [phase.sin(), phase.cos()].into_iter().chain((0..6).map(|n| x.powi(n))).collect()
        })
        .collect();
    let wanted = DVector::from_iterator(READ, (SETTLE..SETTLE + READ).map(|i| 0.5 * (up[i] - down[i]) / size));
    let fit = DMatrix::from_fn(READ, 8, |i, j| rows[i][j]).svd(true, true).solve(&wanted, 1e-12).unwrap();
    C::new(fit[0], fit[1])
}

/// The made-up vehicle in the middle of the reading, from the numbers it is
/// made of, not from the program: mass properties are straight lines.
fn plane_in_the_middle() -> AscentPlane {
    let (_, cycle, [mass, airspeed, then]) = driven(1, BEFORE + SETTLE + READ / 2, 0.0, 1.0);
    let loss = (mass - then) / PERIOD;
    let share = (mass - EMPTY) / FULL;
    let (centre, inertia) = (80.0 - 32.0 * share, 1.2e9 + 4.8e9 * share);
    let arm = centre - 1.5;
    // the gains are built from the same thrust: k_d = 2 ζ ω I / M_δ
    let control_moment = 2.0 * 0.9 * 0.8 * inertia / cycle.gains[0].derivative;
    let area = std::f64::consts::PI * 4.5 * 4.5;
    let normal_force = SLOPE * cycle.dynamic_pressure * area;
    let push = 13.0 * 1720.0 * 2.9;
    AscentPlane {
        mass,
        inertia,
        airspeed,
        // the throttle holds 18 m/s²
        axial: 18.0 * mass,
        normal_force,
        aero_moment: normal_force * (STATION - centre),
        // −İ (the inertia falls: it drives) and jet damping
        rate_moment: loss * 4.8e9 / FULL - loss * (centre * centre + 0.5 * 11.0),
        rate_force: 2.0 * loss * centre,
        control_force: control_moment / arm,
        control_moment,
        swing_force: push,
        swing_moment: push * (2.9 + arm),
    }
}

/// The answer with what the model leaves out, for steps of `dt` [s] 【推導】:
/// holding the command makes it smaller, sin(x)/x with x = Ω T/2; the deflection
/// goes in straight lines, δ + dt²/12 δ''; the mean of δ'' over a step makes the
/// reaction (1 − ω² dt²/12) times as large and 2ζω dt²/12 later.
fn with_the_step(still: C, model: C, s: C, dt: f64, a: &Actuator) -> C {
    let (part, x) = (dt * dt / 12.0, 0.5 * s.im * PERIOD);
    let thrust = still * (s * s * part + 1.0);
    let reaction = (model - still) * (1.0 - a.frequency.powi(2) * part) * (-s * (2.0 * a.damping * a.frequency * part)).exp();
    (thrust + reaction) * (x.sin() / x)
}

#[test]
fn flight_answers_a_sine_as_the_model_says() {
    let (p, a) = (plane_in_the_middle(), actuator());
    println!("{p:?}");
    let model = p.try_command_to_attitude(&a, PERIOD).unwrap();
    let still = AscentPlane { swing_force: 0.0, swing_moment: 0.0, ..p }.try_command_to_attitude(&a, PERIOD).unwrap();
    let early = CommandToAttitude { delay: PERIOD, ..model.clone() };
    let (mut worst, mut coarse_worst) = ([0.0f64; 4], 0.0f64);
    for hz in [1.0, 2.0, 3.0, 3.3, 3.6, 4.0, 4.5] {
        let s = C::new(0.0, TURN * hz);
        let (got, scale) = (flown(4, TURN * hz), answer(&still, s).norm());
        // the same reaction with the other sign
        let turned = answer(&still, s) * 2.0 - answer(&model, s);
        let misses = [answer(&model, s), answer(&early, s), answer(&still, s), turned].map(|m| (got - m).norm() / scale);
        let m = answer(&model, s);
        println!("{hz} Hz: flown {:.4e} at {:.1} deg, model {:.4e} at {:.1} deg; misses {:.4} (one period {:.3}, no reaction {:.3}, turned {:.3})", got.norm(), got.arg().to_degrees(), m.norm(), m.arg().to_degrees(), misses[0], misses[1], misses[2], misses[3]);
        // 20 ms: the mean over the step delays the reaction by 2ζω dt²/12
        let (coarse, late) = (flown(1, TURN * hz), 2.0 * a.damping * a.frequency * PERIOD * PERIOD / 12.0);
        let expected = (m - answer(&still, s)) * (C::new(0.0, -TURN * hz * late)).exp() + answer(&still, s);
        println!("   at 20 ms: misses {:.4}, {:.4} with the delay of {:.2} ms", (coarse - m).norm() / scale, (coarse - expected).norm() / scale, 1e3 * late);
        for (flight, dt) in [(got, 0.25 * PERIOD), (coarse, PERIOD)] {
            let miss = (flight - with_the_step(answer(&still, s), answer(&model, s), s, dt, &a)).norm() / scale;
            println!("   all three effects, {:.0} ms: misses {miss:.4}", 1e3 * dt);
            assert!(miss < GUARD);
        }
        coarse_worst = coarse_worst.max((coarse - expected).norm() / scale);
        worst = std::array::from_fn(|k| worst[k].max(misses[k]));
    }
    assert!(worst[0] < LIMIT && coarse_worst < LIMIT, "{worst:?} {coarse_worst}");
    assert!(worst[1..].iter().all(|w| *w > 2.0 * LIMIT), "{worst:?}");
}

#[test]
fn impossible_planes_are_refused() {
    let (a, p) = (actuator(), made_up_plane());
    let refused = |p: AscentPlane| p.try_command_to_attitude(&a, PERIOD).err();
    assert_eq!(refused(AscentPlane { airspeed: 0.0, ..p }), Some(InputError::OutOfDomain("airspeed")));
    assert_eq!(refused(AscentPlane { inertia: f64::NAN, ..p }), Some(InputError::NotFinite("inertia")));
    assert_eq!(refused(AscentPlane { swing_force: -1.0, ..p }), Some(InputError::OutOfDomain("swing force")));
    assert!(p.try_command_to_attitude(&a, 0.0).is_err());
    assert!(p.try_command_to_attitude(&Actuator { frequency: 0.0, ..a }, PERIOD).is_err());
}
