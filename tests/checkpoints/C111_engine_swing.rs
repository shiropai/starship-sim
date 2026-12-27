//! C111 with the inertia of the swinging engines (supervisor ruling 109,
//! section 2c). The vehicle is made up; the engine numbers are the upper end
//! of ruling 109. NOTHING here says anything about the margins of Starship.
//!
//! Pass (fixed before the first run):
//!  1. force and moment per rad/s² are those worked out by hand from Greensite
//!     eqs. (103), (106), (109), and those of `GimballedEngine` with the signs
//!     of the flight's axes, within 1e-12;
//!  2. the force across turns round at √(T / (m ℓ)): 1 % below that frequency it has
//!     the sign of the thrust's, 1 % above the other;
//!  3. over a move of the actuator the acceleration adds up to the change of the
//!     rate: exactly (1e-9 of the rate limit) for a step large enough to reach the
//!     rate limit at once and for one that ends at the stop; for a small one the
//!     error falls at second order or faster and is below 1 % of the largest
//!     rate at 20 ms;
//!  4. in the flight the first cycle in which the engines move changes speed
//!     and rates (pitch, yaw, roll) by the impulse worked out by hand, within 1 %;
//!     with the sign turned round that would be off by 200 %;
//!  5. an engine without distance and inertia flies bit for bit as without mass;
//!  6. impossible engines are refused.
//! NOT covered: the linear margins (D-116), which must use the same two numbers.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use made_up_stack::{setup, EMPTY, FULL, RAD, VERTICAL};
use nalgebra::{Matrix3, UnitQuaternion, Vector3};
use starship_core::check::InputError;
use starship_core::gnc::attitude::{Actuator, ActuatorState};
use starship_core::mission::attitude_flight::AttitudeFlight;
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::physics::structure::{try_tail_wags_dog_frequency, GimballedEngine};

type V3 = Vector3<f64>;

const ENGINE: EngineSwing = EngineSwing { mass: 1720.0, distance: 2.9, inertia: 0.0 };
const WEIGHTLESS: EngineSwing = EngineSwing { mass: 0.0, distance: 0.0, inertia: 0.0 };
const PERIOD: f64 = 0.02;

#[test]
fn numbers_are_those_of_greensite() {
    // 1720 × 2.9 = 4988; 4988 × (2.9 + 46.5) = 246,407.2; with I_o = 1,000 more
    let e = EngineSwing { inertia: 1000.0, ..ENGINE };
    assert!((e.push() - 4988.0).abs() < 1e-9 && (e.turn(46.5) - 247_407.2).abs() < 1e-6);
    let hinged = GimballedEngine { mass: e.mass, inertia_cg: Matrix3::from_diagonal_element(e.inertia), gimbal: V3::x() * -46.5, gimbal_to_cg: V3::x() * -e.distance };
    // deflection (pitch, yaw) swings the lower end to ŷ, ẑ: about −ẑ and ŷ
    let (pitch, yaw) = (0.7, -0.4);
    let about = V3::new(0.0, yaw, -pitch);
    let (force, torque) = (hinged.try_reaction_force(&about).unwrap(), hinged.try_reaction_torque(&about).unwrap());
    let ours = (V3::new(0.0, -pitch, -yaw) * e.push(), V3::new(0.0, -yaw, pitch) * e.turn(46.5));
    assert!((force - ours.0).norm() < 1e-12 * force.norm() && (torque - ours.1).norm() < 1e-12 * torque.norm(), "{force} {torque}");
}

#[test]
fn force_turns_round_above_its_frequency() {
    let thrust = 2.4517e6;
    let turning = try_tail_wags_dog_frequency(thrust, ENGINE.mass, ENGINE.distance).unwrap();
    println!("{:.2} Hz", turning / (2.0 * std::f64::consts::PI));
    let force = |frequency: f64| thrust - ENGINE.push() * frequency * frequency;
    assert!(force(0.99 * turning) > 0.0 && force(1.01 * turning) < 0.0);
}

fn actuator() -> Actuator {
    Actuator { frequency: 18.0, damping: 0.5, rate_limit: 5.0 * RAD, angle_limit: 10.5 * RAD }
}

/// Largest |sum of the acceleration − change of the rate| over the move to
/// `command`, in rad/s, and the largest rate; Simpson over every step, as the
/// flight integrates.
fn missed(start: ActuatorState, command: f64, dt: f64) -> (f64, f64) {
    let a = actuator();
    let (mut s, mut sum, mut worst, mut fastest) = (start, start.rate, 0.0f64, 0.0f64);
    for _ in 0..(1.0 / dt).round() as usize {
        let to = a.try_step(&s, command, dt).unwrap();
        let at = |share: f64| a.acceleration(&s, &to, share, command, dt);
        sum += dt / 6.0 * (at(0.0) + 4.0 * at(0.5) + at(1.0));
        s = to;
        (worst, fastest) = (worst.max((sum - s.rate).abs()), fastest.max(s.rate.abs()));
    }
    (worst, fastest)
}

#[test]
fn acceleration_adds_up_to_the_rate() {
    let (a, dt) = (actuator(), PERIOD);
    let still = ActuatorState::default();
    let fast = a.try_step(&still, 6.0 * RAD, dt).unwrap();
    assert_eq!(fast.rate, a.rate_limit);
    let one = |s: &ActuatorState, command: f64| {
        let to = a.try_step(s, command, dt).unwrap();
        let at = |share: f64| a.acceleration(s, &to, share, command, dt);
        (dt / 6.0 * (at(0.0) + 4.0 * at(0.5) + at(1.0)) - (to.rate - s.rate)).abs() / a.rate_limit
    };
    assert!(one(&still, 6.0 * RAD) < 1e-9, "{}", one(&still, 6.0 * RAD));
    let near = ActuatorState { angle: 10.45 * RAD, rate: a.rate_limit };
    assert_eq!(a.try_step(&near, 20.0 * RAD, dt).unwrap().angle, a.angle_limit);
    assert!(one(&near, 20.0 * RAD) < 1e-9);
    let small: Vec<(f64, f64)> = [0.02, 0.01, 0.005].iter().map(|h| missed(still, 0.05 * RAD, *h)).collect();
    println!("small move, missed and largest rate: {small:?}");
    println!("large move, missed over largest rate: {:?}", [0.02, 0.01, 0.005].map(|h| missed(still, 3.0 * RAD, h)).map(|m| m.0 / m.1));
    assert!(small.windows(2).all(|p| p[0].0 / p[1].0 > 3.5) && small[0].0 < 0.01 * small[0].1);
}

/// The flight after two cycles (the command of the first acts in the second),
/// turning at `w` at the start.
fn two_cycles(engine: EngineSwing, w: V3) -> AttitudeFlight {
    let mut s = setup(0.0, VERTICAL);
    s.truth.gimbal.engine = engine;
    let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
    flight.state.w = w;
    for _ in 0..2 {
        flight.try_cycle_step().unwrap().unwrap();
    }
    flight
}

#[test]
fn flight_takes_the_impulse_worked_out_by_hand() {
    // rates that ask for far more than the rate limit allows: every engine
    // moves at 5 deg/s after one period. Thirteen engines, arm 48 − 1.5 m.
    let rate = 5.0 * RAD;
    let m = EMPTY + FULL;
    for (axis, sign) in [(1, 1.0), (1, -1.0), (2, 1.0), (0, 1.0)] {
        let mut w = V3::zeros();
        w[axis] = 0.03 * sign;
        let (with, without) = (two_cycles(ENGINE, w), two_cycles(WEIGHTLESS, w));
        let turn = UnitQuaternion::from_quaternion(without.state.q).inverse();
        let dv = turn * (with.state.v - without.state.v);
        let dw = with.state.w - without.state.w;
        // the engines are driven against the rate
        let (force, spin) = (13.0 * 4988.0 * rate, 13.0 * 4988.0 * (2.9 + 46.5) * rate);
        let (dv_hand, dw_hand) = match axis {
            // ω_y > 0 turns the nose towards −ẑ: yaw deflection > 0, force −ẑ
            1 => (V3::z() * (-force / m), V3::y() * (-spin / 6.0e9)),
            // ω_z > 0 turns the nose towards ŷ: pitch deflection < 0, force +ŷ
            2 => (V3::y() * (force / m), V3::z() * (-spin / 6.0e9)),
            _ => (V3::zeros(), V3::x() * (-13.0 * 4988.0 * 2.0 * rate / 5.0e7)),
        };
        println!("axis {axis}: dv {dv:?} by hand {:?}; dw {dw:?} by hand {:?}", dv_hand * sign, dw_hand * sign);
        assert!((dw - dw_hand * sign).norm() < 0.01 * dw_hand.norm());
        assert!((dv - dv_hand * sign).norm() < 0.01 * (force / m));
    }
}

#[test]
fn engine_without_arm_changes_nothing() {
    let w = V3::new(0.01, 0.02, -0.01);
    let (a, b) = (two_cycles(EngineSwing { distance: 0.0, ..ENGINE }, w), two_cycles(WEIGHTLESS, w));
    assert!(a.state == b.state && a.state != two_cycles(ENGINE, w).state);
}

#[test]
fn impossible_engines_are_refused() {
    let refused = |engine: EngineSwing| {
        let mut s = setup(0.0, VERTICAL);
        s.truth.gimbal.engine = engine;
        AttitudeFlight::try_new(s, FULL).err()
    };
    assert!(refused(ENGINE).is_none());
    assert_eq!(refused(EngineSwing { mass: f64::NAN, ..ENGINE }), Some(InputError::NotFinite("engine mass")));
    assert_eq!(refused(EngineSwing { distance: -1.0, ..ENGINE }), Some(InputError::OutOfDomain("engine distance")));
    assert_eq!(refused(EngineSwing { inertia: -1.0, ..ENGINE }), Some(InputError::OutOfDomain("engine inertia")));
}
