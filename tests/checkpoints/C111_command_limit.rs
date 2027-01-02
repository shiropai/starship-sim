//! C111 (ruling 148, section 3): the limits on how the direction that is told turns.
//! Pass, fixed before running:
//!  1. wherever the wanted direction jumps, the whole turning rate and its change stay
//!     within the limits, to rounding, and a step turns by no more than rate × dt;
//!  2. with a wanted direction at rest it stops there: overshoot below 1 % of the step
//!     and below 0.02 deg, in any direction and from a turning start;
//!  3. a wanted direction that turns evenly below the limit is followed within 0.001 deg;
//!  4. straight behind it picks a way round and arrives; the first one is at rest;
//!  5. NaN, infinite, zero and not unit directions, and steps and limits that are not
//!     positive, are errors.
//! Counterexample: without the limit on the change, check 1 fails on a step.
//! NOT covered: the flight (C111_command_flight).

use nalgebra::{Rotation3, Unit, Vector3};
use starship_core::determinism::SplitMix64;
use starship_core::gnc::command_limit::{CommandLimits, Told};

const RAD: f64 = std::f64::consts::PI / 180.0;
const LIMITS: CommandLimits = CommandLimits { rate: 1.0 * RAD, acceleration: 1.14 * RAD };
const DT: f64 = 0.02;
/// Room for rounding, relative.
const ROUNDING: f64 = 1.0 + 1e-9;

fn any(random: &mut SplitMix64) -> Vector3<f64> {
    Vector3::from_fn(|_, _| random.next_signed()).normalize()
}

/// `v` turned by `angle` [rad] about an axis across it.
fn aside(v: &Vector3<f64>, angle: f64, random: &mut SplitMix64) -> Vector3<f64> {
    (Rotation3::from_axis_angle(&Unit::new_normalize(v.cross(&any(random))), angle) * v).normalize()
}

fn angle(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// What is told over the steps of `wanted`, and whether it ever broke a limit.
fn follow(limits: &CommandLimits, wanted: &[Vector3<f64>]) -> (Vec<Told>, bool) {
    let mut out = vec![Told::try_at_rest(&wanted[0], DT).unwrap()];
    for w in &wanted[1..] {
        out.push(limits.try_next(out.last().unwrap(), w, DT).unwrap());
    }
    let broken = out.windows(2).any(|p| p[1].rate.norm() > LIMITS.rate * ROUNDING || (p[1].rate - p[0].rate).norm() > LIMITS.acceleration * DT * ROUNDING + 1e-6 * LIMITS.acceleration * DT || angle(&p[0].axis, &p[1].axis) > LIMITS.rate * DT * ROUNDING + 1e-12);
    (out, broken)
}

#[test]
fn neither_limit_is_broken_wherever_the_wanted_direction_jumps() {
    let mut random = SplitMix64(1_480_001);
    for _ in 0..200 {
        let mut w = any(&mut random);
        let wanted: Vec<_> = (0..2_000).map(|k| {
            if k % 150 == 149 {
                w = aside(&w, 4.0 * RAD * random.next_signed(), &mut random);
            }
            w
        }).collect();
        assert!(!follow(&LIMITS, &wanted).1);
    }
    let start = Vector3::x();
    let step: Vec<_> = (0..200).map(|k| if k == 0 { start } else { aside(&start, 2.0 * RAD, &mut SplitMix64(3)) }).collect();
    assert!(follow(&CommandLimits { acceleration: 1e6, ..LIMITS }, &step).1, "the check does not see a jump of the rate");
}

#[test]
fn it_stops_where_it_is_told_to() {
    let mut random = SplitMix64(1_480_002);
    let mut worst = (0.0f64, 0.0f64);
    for k in 0..300 {
        let size = [0.01, 0.1, 0.5, 1.4, 2.5, 3.8, 20.0][k % 7] * RAD;
        let start = any(&mut random);
        let end = aside(&start, size, &mut random);
        // from rest, or already turning towards somewhere else
        let first = if k % 2 == 0 { vec![start; 2] } else { vec![aside(&start, 5.0 * RAD, &mut random); 60] };
        let wanted: Vec<_> = std::iter::once(start).chain(first).chain(vec![end; 1_600]).collect();
        let (told, broken) = follow(&LIMITS, &wanted);
        let last = told.last().unwrap();
        assert!(!broken && angle(&last.axis, &end) < 1e-9 && last.rate.norm() < 1e-9, "{k}: {last:?}");
        if k % 2 == 0 {
            let past = told.iter().map(|t| angle(&start, &t.axis) - size).fold(0.0, f64::max);
            worst = (worst.0.max(past / size), worst.1.max(past));
        }
    }
    println!("overshoot from rest: {:.2e} of the step, {:.2e} deg", worst.0, worst.1 / RAD);
    assert!(worst.0 < 0.01 && worst.1 < 0.02 * RAD);
}

#[test]
fn a_direction_that_turns_evenly_is_followed() {
    let about = Unit::new_normalize(Vector3::new(0.2, 1.0, 0.3));
    let start = about.cross(&Vector3::x()).normalize();
    for rate in [0.1, 0.5, 0.9] {
        let wanted: Vec<_> = (0..1_500).map(|k| (Rotation3::from_axis_angle(&about, rate * RAD * DT * f64::from(k)) * start).normalize()).collect();
        let (told, broken) = follow(&LIMITS, &wanted);
        let behind = angle(&told.last().unwrap().axis, wanted.last().unwrap());
        println!("{rate} deg/s: {:.1e} deg behind", behind / RAD);
        assert!(!broken && behind < 0.001 * RAD);
    }
}

#[test]
fn straight_behind_it_picks_a_way_and_arrives() {
    for start in [Vector3::x(), Vector3::y(), -Vector3::z()] {
        let wanted: Vec<_> = (0..11_000).map(|k| if k == 0 { start } else { -start }).collect();
        let (told, broken) = follow(&LIMITS, &wanted);
        assert!(told[0].rate == Vector3::zeros() && told[0].axis == start);
        assert!(!broken && told[1].rate.norm() > 0.0 && angle(&told.last().unwrap().axis, &-start) < 1e-9);
    }
}

#[test]
fn what_is_not_a_direction_or_a_limit_is_an_error() {
    let still = Told::try_at_rest(&Vector3::x(), DT).unwrap();
    for bad in [Vector3::new(f64::NAN, 0.0, 0.0), Vector3::new(f64::INFINITY, 0.0, 0.0), Vector3::zeros(), Vector3::new(1.1, 0.0, 0.0)] {
        assert!(LIMITS.try_next(&still, &bad, DT).is_err() && Told::try_at_rest(&bad, DT).is_err(), "{bad:?}");
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(LIMITS.try_next(&still, &Vector3::x(), bad).is_err() && Told::try_at_rest(&Vector3::x(), bad).is_err());
        assert!(CommandLimits { rate: bad, ..LIMITS }.try_next(&still, &Vector3::x(), DT).is_err());
        assert!(CommandLimits { acceleration: bad, ..LIMITS }.try_next(&still, &Vector3::x(), DT).is_err());
    }
}
