// What one C111 flight showed, gathered cycle by cycle (docs/findings/
// C111_ascent_control_method.md, sections 4.1 and 5).
#![allow(dead_code)]

use nalgebra::{Vector2, Vector3};
use starship_core::aero::stack::Region;
use starship_core::check::InputError;
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle, Ending};
use starship_core::mission::booster::ShipStart;

/// How a case counts. "Outside the tables" is "not known": neither passed nor
/// a sign that the vehicle cannot bear it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    /// The deflection that balances the steady moments reached the limit.
    TrimExhausted,
    /// Hot staging reached, but the deflection was at its limit and later at it the
    /// other way: all control was spent and it went too far (ruling 148, section 4).
    BothStops,
    OutsideTables,
    HitGround,
    OutOfPropellant,
    /// Hot staging reached, but the Ship does not get to the orbit.
    NoOrbit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub ending: Option<Ending>,
    /// Largest `trim` over the limit of the deflection, and its Mach number.
    pub trim_share: f64,
    pub trim_mach: f64,
    /// Mach number at which `trim` first reached the limit. What the flight does
    /// after that has no meaning.
    pub exhausted_mach: Option<f64>,
    /// Largest deflection flown over its limit.
    pub deflection_share: f64,
    /// Largest deflection that an engine can have got, were it at the worst place for the
    /// roll, over its limit: reported only.
    pub reach_share: f64,
    /// Time with the deflection at its limit [s].
    pub at_limit: f64,
    /// The directions in which the deflection has been at its limit: the two ends of an
    /// arc of at most 90 deg; and whether it was ever at it the other way later.
    pub stops: Option<[Vector2<f64>; 2]>,
    pub both_stops: bool,
    /// Time with an actuator of pitch or yaw at its rate limit [s]; the deflection [rad]
    /// of the cycle before.
    pub at_rate_limit: f64,
    /// The same for the roll, and the fastest that an engine can have swung, were it at the
    /// worst place for the roll, over the limit of one actuator: reported only (ruling 156).
    pub roll_at_rate_limit: f64,
    pub swing_rate_share: f64,
    /// Pitch, yaw, roll.
    pub last_deflection: Option<Vector3<f64>>,
    /// Largest dynamic pressure × angle of attack [Pa deg].
    pub largest_q_alpha: f64,
    /// Largest angle of attack [deg]; past 90 deg the case is flown again with
    /// the slender-body term at the tail.
    pub largest_alpha: f64,
    /// Largest angle of attack [deg] with a dynamic pressure above `ENOUGH_PRESSURE`, and
    /// its Mach number: below Mach `SPLIT`, and from there on (ruling 153, section 4).
    pub loaded_alpha: [Option<[f64; 2]>; 2],
    /// Time in the tables without a measurement (Mach 0.3 to 0.4, above 15
    /// deg) [s], and the largest angle of attack there [deg].
    pub wide_time: f64,
    pub wide_alpha: f64,
    /// Below the first Mach number of the main table: largest moment of the air
    /// over the largest moment of the engines.
    pub slow_share: f64,
    /// Horizontal distance from the pad when the tower is cleared [m].
    pub drift_at_tower: f64,
    /// How often the constant offset of the body changed its side (ruling 133), and the
    /// side it was on last.
    pub side_changes: u32,
    pub last_side: f64,
    /// Largest attitude error [rad]; error [rad] and rate [rad/s] at the end.
    pub largest_error: f64,
    pub last_error: f64,
    pub last_rate: f64,
    /// Mass of the Ship at the target orbit [kg], None without hot staging or
    /// without a way to the target.
    pub ship_mass: Option<f64>,
    /// Place [m] and speed over the ground [m/s] at hot staging, Earth-fixed axes.
    pub staging: Option<[Vector3<f64>; 2]>,
}

/// What wind did to the path at hot staging: distance [m] and speed [m/s] across the
/// direction the same case flies in without wind (ruling 128, section 2).
pub fn aside(with: &Outcome, without: &Outcome) -> Option<[f64; 2]> {
    let (a, b) = (with.staging?, without.staging?);
    let along = b[1].try_normalize(0.0)?;
    let across = |d: Vector3<f64>| (d - along * d.dot(&along)).norm();
    Some([across(a[0] - b[0]), across(a[1] - b[1])])
}

/// Share of the limit from which the deflection counts as "at the limit".
const AT_LIMIT: f64 = 0.999;
/// Share of the largest change in a cycle from which an actuator counts as at its rate
/// limit.
const AT_RATE_LIMIT: f64 = 0.98;
/// Dynamic pressure [Pa] above which an angle of attack is looked at on its own, and the
/// Mach number below which the linear margins go to larger angles (ruling 153, section 4).
const ENOUGH_PRESSURE: f64 = 1000.0;
const SPLIT: f64 = 0.4;

pub struct Limits {
    /// Of one actuator [rad/s].
    pub rate: f64,
    pub deflection: f64,
    pub period: f64,
    /// Height above the geoid at which the tower is cleared [m].
    pub tower_top: f64,
}

pub fn blank() -> Outcome {
    Outcome { ending: None, trim_share: 0.0, trim_mach: 0.0, exhausted_mach: None, deflection_share: 0.0, reach_share: 0.0, at_limit: 0.0, stops: None, both_stops: false, at_rate_limit: 0.0, roll_at_rate_limit: 0.0, swing_rate_share: 0.0, last_deflection: None, largest_q_alpha: 0.0, largest_alpha: 0.0, loaded_alpha: [None; 2], wide_time: 0.0, wide_alpha: 0.0, slow_share: 0.0, drift_at_tower: 0.0, side_changes: 0, last_side: 0.0, largest_error: 0.0, last_error: 0.0, last_rate: 0.0, ship_mass: None, staging: None }
}

/// Whether a deflection at the limit in the direction of `d` is the other way from one
/// of `stops`, more than 90 deg from it, and the arc with `d` in it. The ends are enough:
/// what is across from a direction within the arc is across from one of them.
fn stopped(stops: Option<[Vector2<f64>; 2]>, d: &Vector2<f64>) -> (bool, [Vector2<f64>; 2]) {
    let Some([right, left]) = stops else { return (false, [*d; 2]) };
    let other_way = d.dot(&right) < 0.0 || d.dot(&left) < 0.0;
    (other_way, [if d.perp(&right) > 0.0 { *d } else { right }, if left.perp(d) > 0.0 { *d } else { left }])
}

/// `largest` with the angle of attack `alpha` [deg] of a cycle in it.
fn loaded(largest: [Option<[f64; 2]>; 2], c: &Cycle, alpha: f64) -> [Option<[f64; 2]>; 2] {
    let here = usize::from(c.mach >= SPLIT);
    let larger = c.dynamic_pressure > ENOUGH_PRESSURE && largest[here].is_none_or(|[a, _]| alpha > a);
    std::array::from_fn(|k| if larger && k == here { Some([alpha, c.mach]) } else { largest[k] })
}

pub fn add(o: Outcome, c: &Cycle, l: &Limits) -> Outcome {
    let (share, alpha, error) = (c.trim.norm() / l.deflection, c.alpha.norm(), c.error.norm());
    let when = |yes: bool, x: f64| if yes { x } else { 0.0 };
    let at_limit = c.deflection.norm() >= AT_LIMIT * l.deflection;
    let (other_way, stops) = if at_limit { stopped(o.stops, &c.deflection) } else { (false, [c.deflection; 2]) };
    let deflection = c.deflection.push(c.roll);
    // over the largest change in a cycle
    let swung = o.last_deflection.map_or(Vector3::zeros(), |d| (deflection - d) / (l.rate * l.period));
    Outcome {
        trim_share: o.trim_share.max(share),
        trim_mach: if share > o.trim_share { c.mach } else { o.trim_mach },
        exhausted_mach: o.exhausted_mach.or((share >= 1.0).then_some(c.mach)),
        deflection_share: o.deflection_share.max(c.deflection.norm() / l.deflection),
        reach_share: o.reach_share.max((c.deflection.norm() + c.roll.abs()) / l.deflection),
        at_limit: o.at_limit + when(at_limit, l.period),
        stops: if at_limit && !o.both_stops { Some(stops) } else { o.stops },
        both_stops: o.both_stops || other_way,
        at_rate_limit: o.at_rate_limit + when(swung.xy().amax() >= AT_RATE_LIMIT, l.period),
        roll_at_rate_limit: o.roll_at_rate_limit + when(swung.z.abs() >= AT_RATE_LIMIT, l.period),
        swing_rate_share: o.swing_rate_share.max(swung.xy().norm() + swung.z.abs()),
        last_deflection: Some(deflection),
        largest_q_alpha: o.largest_q_alpha.max(c.dynamic_pressure * alpha),
        largest_alpha: o.largest_alpha.max(alpha),
        loaded_alpha: loaded(o.loaded_alpha, c, alpha),
        wide_time: o.wide_time + when(c.region == Region::Wide, l.period),
        wide_alpha: o.wide_alpha.max(when(c.region == Region::Wide, alpha)),
        slow_share: o.slow_share.max(when(c.region == Region::Slow, c.aero_share)),
        drift_at_tower: if c.height < l.tower_top { c.drift } else { o.drift_at_tower },
        side_changes: o.side_changes + u32::from(c.offset_side * o.last_side < 0.0),
        last_side: if c.offset_side == 0.0 { o.last_side } else { c.offset_side },
        largest_error: o.largest_error.max(error),
        last_error: error,
        last_rate: c.rate.norm(),
        ..o
    }
}

/// Flies to the end and gathers; a flight still going at `latest` [s] is an error.
pub fn try_fly(flight: &mut AttitudeFlight, l: &Limits, start: &ShipStart, ship: f64, latest: f64) -> Result<Outcome, InputError> {
    let mut o = blank();
    while let Some(c) = flight.try_cycle_step()? {
        o = add(o, &c, l);
        if flight.time() > latest {
            return Err(InputError::OutOfDomain("the flight does not end"));
        }
    }
    let staged = flight.ending() == Some(Ending::HotStaging);
    let ship_mass = if staged { flight.try_ship_cutoff_mass(start, ship)? } else { None };
    let staging = if staged { Some(flight.try_over_ground(flight.time(), &flight.state)?) } else { None };
    Ok(Outcome { ending: flight.ending(), ship_mass, staging, ..o })
}

/// What else happened in a flight whose trim ran out: how it ended when that was
/// not hot staging. Listed beside the verdict.
pub fn also(o: &Outcome) -> Option<Ending> {
    o.ending.filter(|e| o.trim_share >= 1.0 && *e != Ending::HotStaging)
}

/// Conditions 3 and 4 of the method for a Ship of dry mass `dry` [kg]. Trim that
/// ran out comes first: what follows in such a flight has no meaning.
pub fn verdict(o: &Outcome, dry: f64) -> Verdict {
    if o.trim_share >= 1.0 {
        return Verdict::TrimExhausted;
    }
    match o.ending {
        Some(Ending::HotStaging) if o.both_stops => Verdict::BothStops,
        Some(Ending::HotStaging) if o.ship_mass.is_some_and(|m| m >= dry) => Verdict::Passed,
        Some(Ending::HotStaging) => Verdict::NoOrbit,
        Some(Ending::HitGround) => Verdict::HitGround,
        Some(Ending::OutOfPropellant) => Verdict::OutOfPropellant,
        Some(Ending::OutsideTables) | None => Verdict::OutsideTables,
    }
}
