// What one C111 flight showed, gathered cycle by cycle (docs/findings/
// C111_ascent_control_method.md, sections 4.1 and 5).
#![allow(dead_code)]

use nalgebra::Vector3;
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
    /// Time with the deflection at its limit [s].
    pub at_limit: f64,
    /// Largest dynamic pressure × angle of attack [Pa deg].
    pub largest_q_alpha: f64,
    /// Largest angle of attack [deg]; past 90 deg the case is flown again with
    /// the slender-body term at the tail.
    pub largest_alpha: f64,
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

pub struct Limits {
    pub deflection: f64,
    pub period: f64,
    /// Height above the geoid at which the tower is cleared [m].
    pub tower_top: f64,
}

pub fn blank() -> Outcome {
    Outcome { ending: None, trim_share: 0.0, trim_mach: 0.0, exhausted_mach: None, deflection_share: 0.0, at_limit: 0.0, largest_q_alpha: 0.0, largest_alpha: 0.0, wide_time: 0.0, wide_alpha: 0.0, slow_share: 0.0, drift_at_tower: 0.0, side_changes: 0, last_side: 0.0, largest_error: 0.0, last_error: 0.0, last_rate: 0.0, ship_mass: None, staging: None }
}

pub fn add(o: Outcome, c: &Cycle, l: &Limits) -> Outcome {
    let (share, alpha, error) = (c.trim.norm() / l.deflection, c.alpha.norm(), c.error.norm());
    let when = |yes: bool, x: f64| if yes { x } else { 0.0 };
    Outcome {
        trim_share: o.trim_share.max(share),
        trim_mach: if share > o.trim_share { c.mach } else { o.trim_mach },
        exhausted_mach: o.exhausted_mach.or((share >= 1.0).then_some(c.mach)),
        deflection_share: o.deflection_share.max(c.deflection.norm() / l.deflection),
        at_limit: o.at_limit + when(c.deflection.norm() >= AT_LIMIT * l.deflection, l.period),
        largest_q_alpha: o.largest_q_alpha.max(c.dynamic_pressure * alpha),
        largest_alpha: o.largest_alpha.max(alpha),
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
        Some(Ending::HotStaging) if o.ship_mass.is_some_and(|m| m >= dry) => Verdict::Passed,
        Some(Ending::HotStaging) => Verdict::NoOrbit,
        Some(Ending::HitGround) => Verdict::HitGround,
        Some(Ending::OutOfPropellant) => Verdict::OutOfPropellant,
        Some(Ending::OutsideTables) | None => Verdict::OutsideTables,
    }
}
