//! C111: the one free number of the gravity turn (method, section 4). The
//! vehicle rises vertically, is tipped once at a given time and then follows its
//! Earth-relative velocity. The tip angle is solved so that the flight-path
//! angle at the cutoff speed has a wanted value.
//!
//! The flight here is translation only, with the long axis exactly where it is
//! told to be and no normal force: the reference of the control, not the flight
//! that is judged.

use crate::check::{finite, positive, InputError};
use crate::gnc::command_limit::turned;
use crate::mission::ascent::Command;
use crate::mission::attitude_flight::{Reference, Setup};
use crate::mission::booster::Phase;
use crate::physics::BodyState;
use nalgebra::Vector3;

/// Halvings of the bracket: 60 bring any bracket to rounding.
const HALVINGS: u32 = 60;
/// Longest flight looked at [s]; one that has not reached the cutoff speed by
/// then has none.
const LONGEST: f64 = 1_000.0;

/// Angle between two vectors [rad], with the crate's deterministic arc tangent.
fn between(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    crate::math::atan2(a.cross(b).norm(), a.dot(b))
}

/// State at the cutoff speed, between the two steps around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtCutoff {
    pub t: f64,
    /// Flight-path angle of the Earth-relative velocity above the horizontal [rad].
    pub flight_path: f64,
    /// Time at which the tower was cleared [s].
    pub clear_time: f64,
    /// Largest angle between the axis and the airspeed once the axis follows
    /// the velocity [rad].
    pub largest_alpha: f64,
}

/// `try_follow` without looking on the way.
pub fn try_to_cutoff(setup: &Setup, booster_propellant: f64, dt: f64) -> Result<Option<AtCutoff>, InputError> {
    try_follow(setup, booster_propellant, dt, |_, _, _| {})
}

/// Flies `setup` with an ideal attitude to the cutoff speed of its programme
/// in steps of `dt` [s]. A step ends at the tip time, and the whole step before
/// it is flown upright: a jump inside a step would leave an error of first order
/// in `dt`. `see` gets the time, the state and the axis after every step. None
/// when it falls back or never gets there.
pub fn try_follow(setup: &Setup, booster_propellant: f64, dt: f64, mut see: impl FnMut(f64, &BodyState, &Vector3<f64>)) -> Result<Option<AtCutoff>, InputError> {
    positive("dt", dt)?;
    positive("booster_propellant", booster_propellant)?;
    let mut s = setup.ascent.try_held(&setup.pad, setup.empty_stack + booster_propellant, 0.0)?;
    let (mut clear, mut before, mut largest) = (None, None, 0.0f64);
    let tip_time = match setup.reference {
        Reference::GravityTurn { time, .. } => Some(time),
        Reference::Table => None,
    };
    let air = setup.try_air(0.0, &s)?;
    let pad = setup.try_local(0.0, &s, &air)?;
    let mut wanted = setup.try_reference(0.0, &pad, None)?;
    let mut told = setup.try_told(None, &wanted, dt)?;
    let mut t = 0.0;
    while t < LONGEST {
        // half a step of slack, so that rounding leaves no sliver of a step
        let (step, end) = match tip_time {
            Some(time) if t < time && t + 1.5 * dt > time => (time - t, time),
            _ => (dt, t + dt),
        };
        let start = t;
        let clear_speed = clear.map(|c: (f64, f64)| c.1);
        // with limits the axis turns evenly over the step, at the rate told at its end
        let next = setup.try_told(told.as_ref(), &wanted, step)?;
        let turning = told.zip(next).map(|(from, to)| (from.axis, to.rate));
        s = setup.ascent.try_step(t, &s, step, |at, state: &BodyState, air| {
            let engines = setup.try_engines(state, air, Phase::Rising)?;
            let axis = match turning {
                Some((from, rate)) => turned(&from, &rate, at - start),
                None => setup.try_reference(start, &setup.try_local(at, state, air)?, clear_speed)?,
            };
            Ok(Command { axis, throttle: engines.throttle, engines: engines.running })
        })?;
        t = end;
        told = next;
        if s.m <= setup.empty_stack {
            return Ok(None);
        }
        let air = setup.try_air(t, &s)?;
        let risen = air.position.h - setup.pad.h;
        if risen < 0.0 {
            return Ok(None);
        }
        let local = setup.try_local(t, &s, &air)?;
        let speed = local.ground_velocity.norm();
        let path = crate::math::asin(local.ground_velocity.dot(&local.up) / speed);
        if clear.is_none() && risen >= setup.programme.tower_clear_height {
            clear = Some((t, speed));
        }
        wanted = setup.try_reference(t, &local, clear.map(|c| c.1))?;
        let axis = told.map_or(wanted, |told| told.axis);
        see(t, &s, &axis);
        if between(&wanted, &local.ground_velocity) < f64::EPSILON.sqrt() {
            largest = largest.max(between(&axis, &air.velocity_eci));
        }
        if speed >= setup.programme.meco_speed {
            let Some((clear_time, _)) = clear else { return Ok(None) };
            let (t0, v0, p0) = before.unwrap_or((t, speed, path));
            let share = if speed > v0 { (setup.programme.meco_speed - v0) / (speed - v0) } else { 1.0 };
            return Ok(Some(AtCutoff { t: t0 + share * (t - t0), flight_path: p0 + share * (path - p0), clear_time, largest_alpha: largest }));
        }
        before = Some((t, speed, path));
    }
    Ok(None)
}

/// Tip angle [rad] between 0 and `most` that gives `wanted` [rad] at the cutoff
/// speed when the vehicle is tipped at `time` [s]. A larger tip gives a smaller
/// flight-path angle; a flight that falls back counts as tipped too far. None
/// when no angle in the bracket does it.
pub fn try_solve_tip(setup: &Setup, booster_propellant: f64, time: f64, wanted: f64, most: f64, dt: f64) -> Result<Option<f64>, InputError> {
    finite("wanted", wanted)?;
    positive("tip time", time)?;
    positive("largest tip", most)?;
    let above = |angle: f64| -> Result<bool, InputError> {
        let tried = Setup { reference: Reference::GravityTurn { time, angle }, ..setup.clone() };
        Ok(try_to_cutoff(&tried, booster_propellant, dt)?.is_some_and(|c| c.flight_path > wanted))
    };
    if !above(0.0)? || above(most)? {
        return Ok(None);
    }
    let (mut low, mut high) = (0.0, most);
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if above(middle)? { low = middle } else { high = middle }
    }
    Ok(Some(0.5 * (low + high)))
}
