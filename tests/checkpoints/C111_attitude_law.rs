//! C111 part 1: the attitude law of the ascent, the engine actuator and the
//! sharing of the deflection among the engines (docs/findings/
//! C111_ascent_control_method.md, sections 3 and 6; supervisor ruling 99).
//! Source of the law: NTRS 20220000587, eqs. 7 to 9 (pp. 3-4).
//!
//! Pass (fixed before the first run):
//!  1. rigid body, no air, perfect actuator: the step response equals the
//!     closed solution of the second-order equation within 1e-6 of the step;
//!  2. with air the closed loop has the chosen frequency and damping: the same
//!     comparison within 1e-6, and the low-frequency gain margin equals eq. 9:
//!     just above it the body is held, just below it diverges;
//!  3. the actuator alone follows the closed solution of its own second-order
//!     equation within 1e-6, never exceeds its rate or its angle limit, and
//!     needs at least angle / rate for a large step;
//!  4. mirrored commands give mirrored deflections, pitch and yaw exchanged
//!     give exchanged ones, no engine passes the limit, and roll gives way
//!     before pitch and yaw;
//!  5. three broken controllers fail: the gain with the wrong sign, half of the
//!     aerodynamic term only, and an actuator of 0.1 deg/s. The sound one holds
//!     the same case;
//!  6. arguments that are not finite or outside the domain are refused.
//! NOT covered: margins (D-116), the flight (D-27), wind, any number of
//! Starship. The plants below are made up for the checks only.

use starship_core::check::InputError;
use starship_core::gnc::attitude::{try_allocate, try_gains, Actuator, ActuatorState, Gains, Plant};

const RAD: f64 = std::f64::consts::PI / 180.0;
const PLANT: Plant = Plant { inertia: 2.0e9, aero_moment: 3.0e8, control_moment: 2.5e9 };
const STILL: Plant = Plant { aero_moment: 0.0, ..PLANT };
const OMEGA: f64 = 0.6;
const FAST: Actuator = Actuator { frequency: 25.0, damping: 0.6, rate_limit: 8.0 * RAD, angle_limit: 10.5 * RAD };

/// x'' + 2 z w x' + w^2 x = 0 from (1, 0), z < 1.
fn closed(w: f64, z: f64, t: f64) -> f64 {
    let d = w * (1.0 - z * z).sqrt();
    (-z * w * t).exp() * ((d * t).cos() + z * w / d * (d * t).sin())
}

/// Angle after `end` seconds from 1 rad with a perfect actuator (RK4).
fn turn(p: &Plant, g: &Gains, end: f64) -> f64 {
    let dt = 1e-3;
    let acc = |x: [f64; 2]| [x[1], (p.aero_moment * x[0] + p.control_moment * g.command(x[0], x[1])) / p.inertia];
    let mut x = [1.0, 0.0];
    for _ in 0..(end / dt).round() as usize {
        let add = |k: [f64; 2], h: f64| [x[0] + h * k[0], x[1] + h * k[1]];
        let k1 = acc(x);
        let k2 = acc(add(k1, dt / 2.0));
        let k3 = acc(add(k2, dt / 2.0));
        let k4 = acc(add(k3, dt));
        x = std::array::from_fn(|i| x[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));
    }
    x[0]
}

/// Largest angle in the last quarter of 60 s, from a turn of 2 deg, with the
/// real actuator, commanded every 0.02 s.
fn held(p: &Plant, g: &Gains, actuator: &Actuator) -> f64 {
    let (dt, mut x, mut s, mut worst) = (0.02, [2.0 * RAD, 0.0], ActuatorState::default(), 0.0f64);
    for i in 0..3000 {
        s = actuator.try_step(&s, g.command(x[0], x[1]), dt).unwrap();
        let rate = x[1] + dt * (p.aero_moment * x[0] + p.control_moment * s.angle) / p.inertia;
        x = [x[0] + dt * rate, rate];
        if !x[0].is_finite() || x[0].abs() > 10.0 {
            return f64::INFINITY;
        }
        if i >= 2250 {
            worst = worst.max(x[0].abs());
        }
    }
    worst
}

#[test]
fn step_response_is_the_closed_solution_without_and_with_air() {
    for p in [STILL, PLANT] {
        for z in [0.7, 0.9] {
            let g = try_gains(&p, OMEGA, z).unwrap();
            for t in [1.0, 3.0, 8.0] {
                let (is, should) = (turn(&p, &g, t), closed(OMEGA, z, t));
                assert!((is - should).abs() < 1e-6, "damping {z}, {t} s: {is} {should}");
            }
        }
    }
}

#[test]
fn low_frequency_margin_is_equation_9() {
    let g = try_gains(&PLANT, OMEGA, 0.7).unwrap();
    let margin = g.low_frequency_margin(&PLANT).unwrap();
    assert!((margin - (1.0 + PLANT.inertia * OMEGA * OMEGA / PLANT.aero_moment)).abs() < 1e-12);
    assert!(try_gains(&STILL, OMEGA, 0.7).unwrap().low_frequency_margin(&STILL).is_none(), "no air, no such margin");
    let scaled = |f: f64| Gains { proportional: g.proportional * f / margin, ..g };
    // 2 % from the margin the slow root is k_d M_δ / (0.02 M_α) = 280 s long
    let long = 4000.0;
    assert!(turn(&PLANT, &scaled(1.02), long).abs() < 0.05);
    assert!(turn(&PLANT, &scaled(0.98), long).abs() > 2.0);
}

#[test]
fn actuator_follows_its_equation_and_keeps_its_limits() {
    let free = Actuator { rate_limit: 1e6, angle_limit: 1.0, ..FAST };
    let (dt, target, mut s) = (1e-3, 0.01, ActuatorState::default());
    for i in 1..=400 {
        s = free.try_step(&s, target, dt).unwrap();
        let should = target * (1.0 - closed(free.frequency, free.damping, f64::from(i) * dt));
        assert!((s.angle - should).abs() < 1e-6 * target, "{i}: {} {should}", s.angle);
    }
    let (mut s, mut arrived) = (ActuatorState::default(), None);
    for i in 1..=400 {
        let next = FAST.try_step(&s, 1.0, 0.02).unwrap();
        assert!((next.angle - s.angle).abs() <= FAST.rate_limit * 0.02 * (1.0 + 1e-12) && next.angle <= FAST.angle_limit && next.rate.abs() <= FAST.rate_limit);
        s = next;
        if arrived.is_none() && s.angle == FAST.angle_limit {
            arrived = Some(f64::from(i) * 0.02);
        }
    }
    let time = arrived.expect("the limit is reached");
    assert!((10.5 / 8.0..10.5 / 8.0 + 0.2).contains(&time), "{time}");
    // it leaves the stop again
    for _ in 0..200 {
        s = FAST.try_step(&s, 0.0, 0.02).unwrap();
    }
    assert!(s.angle.abs() < 1e-6);
}

#[test]
fn sharing_among_the_engines_is_symmetric_and_keeps_the_limit() {
    let limit = 10.5 * RAD;
    let directions: Vec<f64> = (0..13).map(|i| f64::from(i) * 0.7).collect();
    let largest = |d: &starship_core::gnc::attitude::Deflection| directions.iter().map(|a| d.of_engine(*a).norm()).fold(0.0, f64::max);
    for (p, y, r) in [(0.02, -0.05, 0.01), (0.1, 0.1, 0.1), (0.5, 0.2, 0.3), (0.0, 0.0, 0.4), (0.0, 0.0, 0.0)] {
        let d = try_allocate(p, y, r, limit).unwrap();
        assert!(largest(&d) <= limit * (1.0 + 1e-12), "{p} {y} {r}: {}", largest(&d));
        let mirrored = try_allocate(-p, -y, -r, limit).unwrap();
        assert_eq!((mirrored.pitch, mirrored.yaw, mirrored.roll), (-d.pitch, -d.yaw, -d.roll));
        let exchanged = try_allocate(y, p, r, limit).unwrap();
        assert_eq!((exchanged.pitch, exchanged.yaw, exchanged.roll), (d.yaw, d.pitch, d.roll));
    }
    let small = try_allocate(0.02, -0.05, 0.01, limit).unwrap();
    assert_eq!((small.pitch, small.yaw, small.roll), (0.02, -0.05, 0.01), "within the limit nothing is changed");
    let crowded = try_allocate(0.15, 0.0, 0.1, limit).unwrap();
    assert_eq!(crowded.pitch, 0.15);
    assert!((crowded.roll - (limit - 0.15)).abs() < 1e-12, "roll gets what is left");
    let full = try_allocate(0.5, 0.0, 0.1, limit).unwrap();
    assert!((full.pitch - limit).abs() < 1e-15 && full.roll == 0.0);
}

#[test]
fn broken_controllers_fail() {
    let g = try_gains(&PLANT, OMEGA, 0.7).unwrap();
    assert!(held(&PLANT, &g, &FAST) < 0.01 * RAD, "the sound one holds");
    let wrong_sign = Gains { proportional: -g.proportional, ..g };
    assert!(held(&PLANT, &wrong_sign, &FAST) > 10.0 * RAD);
    let half = Gains { proportional: 0.5 * PLANT.aero_moment / PLANT.control_moment, ..g };
    assert!(held(&PLANT, &half, &FAST) > 2.0 * RAD);
    let slow = Actuator { rate_limit: 0.1 * RAD, ..FAST };
    assert!(held(&PLANT, &g, &slow) > 2.0 * RAD);
}

#[test]
fn bad_arguments_are_refused() {
    use InputError::{NotFinite, OutOfDomain};
    assert_eq!(try_gains(&Plant { inertia: 0.0, ..PLANT }, OMEGA, 0.7).err(), Some(OutOfDomain("inertia")));
    assert_eq!(try_gains(&Plant { control_moment: -1.0, ..PLANT }, OMEGA, 0.7).err(), Some(OutOfDomain("control moment")));
    assert_eq!(try_gains(&Plant { aero_moment: f64::NAN, ..PLANT }, OMEGA, 0.7).err(), Some(NotFinite("aerodynamic moment")));
    assert_eq!(try_gains(&PLANT, 0.0, 0.7).err(), Some(OutOfDomain("control frequency")));
    assert_eq!(try_gains(&PLANT, OMEGA, 0.0).err(), Some(OutOfDomain("control damping")));
    let s = ActuatorState::default();
    assert_eq!(FAST.try_step(&s, f64::NAN, 0.02).err(), Some(NotFinite("actuator command")));
    assert_eq!(FAST.try_step(&s, 0.0, 0.0).err(), Some(OutOfDomain("dt")));
    assert_eq!(Actuator { rate_limit: 0.0, ..FAST }.try_step(&s, 0.0, 0.02).err(), Some(OutOfDomain("actuator rate limit")));
    assert_eq!(FAST.try_step(&ActuatorState { angle: 1.0, rate: 0.0 }, 0.0, 0.02).err(), Some(OutOfDomain("actuator angle")));
    assert_eq!(try_allocate(0.0, f64::INFINITY, 0.0, 0.1).err(), Some(NotFinite("deflection")));
    assert_eq!(try_allocate(0.0, 0.0, 0.0, 0.0).err(), Some(OutOfDomain("deflection limit")));
}
