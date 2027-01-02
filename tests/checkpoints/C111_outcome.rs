//! C111 part 6: what a flight is counted as (docs/findings/
//! C111_ascent_control_method.md, sections 4.1 and 5). Made-up stack only
//! (tests/support/made_up_stack.rs).
//!
//! Pass (fixed before the first run):
//!  1. every ending has its own verdict; trim that ran out counts before
//!     "outside the tables", and exactly the limit counts as run out; a flight
//!     "outside the tables" is never "passed"; with trim run out the other
//!     ending is still named;
//!  2. the gathered numbers of three hand-written cycles are the ones worked
//!     out by hand;
//!  3. a sound made-up flight passes with a light Ship and is `NoOrbit` with a
//!     dry mass above the mass left; with 40 times the normal force the trim runs
//!     out; with tables up to 0.5 deg the same gust gives `OutsideTables`;
//!  4. a flight that does not end in the given time is an error;
//!  5. what wind did to the path is counted across the direction of the flight
//!     without wind, by hand; a flight that never gets to hot staging has none.
//! NOT covered: Starship; margins (D-116).

#[path = "../support/ascent_outcome.rs"]
mod ascent_outcome;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use ascent_outcome::{add, also, aside, blank, try_fly, verdict, Limits, Outcome, Verdict};
use booster_stage::ship_start;
use made_up_stack::{aero, setup, FULL, RAD, SLOPE, TURN};
use nalgebra::{Vector2, Vector3};
use starship_core::aero::stack::Region;
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::attitude::Gains;
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle, Ending, GustShape, Setup};

const LIMITS: Limits = Limits { rate: 5.0 * RAD, deflection: 10.5 * RAD, period: 0.02, tower_top: 150.0 };
/// Mass of the made-up Ship and its propellant [kg].
const SHIP: f64 = 1.7e6;

#[test]
fn every_ending_has_its_own_verdict() {
    let o = |ending: Option<Ending>, trim_share: f64, ship_mass: Option<f64>| Outcome { ending, trim_share, ship_mass, ..blank() };
    let cases = [
        (o(Some(Ending::HotStaging), 0.5, Some(130e3)), Verdict::Passed),
        (o(Some(Ending::HotStaging), 0.5, Some(120e3)), Verdict::NoOrbit),
        (o(Some(Ending::HotStaging), 0.5, None), Verdict::NoOrbit),
        (o(Some(Ending::HotStaging), 1.0, Some(130e3)), Verdict::TrimExhausted),
        (o(Some(Ending::OutsideTables), 0.5, None), Verdict::OutsideTables),
        (Outcome { both_stops: true, ..o(Some(Ending::HotStaging), 0.5, Some(130e3)) }, Verdict::BothStops),
        (Outcome { both_stops: true, ..o(Some(Ending::HotStaging), 1.0, Some(130e3)) }, Verdict::TrimExhausted),
        (Outcome { both_stops: true, ..o(Some(Ending::OutsideTables), 0.5, None) }, Verdict::OutsideTables),
        (o(Some(Ending::OutsideTables), 1.2, None), Verdict::TrimExhausted),
        (o(None, 0.5, Some(130e3)), Verdict::OutsideTables),
        (o(Some(Ending::HitGround), 0.5, None), Verdict::HitGround),
        (o(Some(Ending::OutOfPropellant), 0.5, None), Verdict::OutOfPropellant),
    ];
    for (outcome, wanted) in cases {
        assert_eq!(verdict(&outcome, 126e3), wanted, "{outcome:?}");
    }
    assert_eq!(also(&o(Some(Ending::OutsideTables), 1.2, None)), Some(Ending::OutsideTables));
    assert_eq!(also(&o(Some(Ending::OutsideTables), 0.9, None)), None);
    assert_eq!(also(&o(Some(Ending::HotStaging), 1.2, None)), None);
}

#[test]
fn gathered_numbers_are_those_worked_out_by_hand() {
    let gains = [Gains { proportional: 1.0, derivative: 1.0 }; 2];
    let first = Cycle {
        t: 0.0, height: 100.0, drift: 3.0, mach: 0.2, dynamic_pressure: 100.0, alpha: Vector2::new(30.0, 40.0), error: Vector2::new(0.03, 0.04), rate: Vector2::zeros(),
        deflection: Vector2::new(LIMITS.deflection, 0.0), roll: -0.25 * LIMITS.deflection, trim: Vector2::new(0.0, 0.25 * LIMITS.deflection), region: Region::Slow, aero_share: 0.05, offset_side: 1.0, gains, told: Vector3::x(), wanted: Vector3::x(),
    };
    let second = Cycle { height: 200.0, drift: 9.0, mach: 0.35, dynamic_pressure: 6000.0, alpha: Vector2::new(0.0, 20.0), error: Vector2::zeros(), rate: Vector2::new(0.0, 0.01), deflection: Vector2::zeros(), trim: Vector2::new(0.5 * LIMITS.deflection, 0.0), region: Region::Wide, aero_share: 0.3, offset_side: 0.0, ..first };
    let third = Cycle { mach: 1.0, dynamic_pressure: 30_000.0, alpha: Vector2::new(2.0, 0.0), trim: Vector2::zeros(), region: Region::Main, offset_side: -1.0, ..second };
    // no offset in between is no change of its own; back and forth are two
    let sides = |s: &[f64]| s.iter().fold(blank(), |o, side| add(o, &Cycle { offset_side: *side, ..first }, &LIMITS)).side_changes;
    assert_eq!([sides(&[1.0, 0.0, -1.0]), sides(&[-1.0, -1.0]), sides(&[1.0, -1.0, 1.0]), sides(&[0.0, 0.0])], [1, 0, 2, 0]);
    let o = [first, second, third].iter().fold(blank(), |o, c| add(o, c, &LIMITS));
    assert_eq!((o.exhausted_mach, o.side_changes), (None, 1));
    let spent = |mach: f64, share: f64| Cycle { mach, trim: Vector2::new(share * LIMITS.deflection, 0.0), ..first };
    let late = [spent(0.4, 0.9), spent(0.5, 1.0), spent(0.6, 3.0)].iter().fold(blank(), |o, c| add(o, c, &LIMITS));
    assert_eq!(late.exhausted_mach, Some(0.5));
    let close = |a: f64, b: f64| (a - b).abs() < 1e-12 * b.abs().max(1.0);
    assert!(close(o.trim_share, 0.5) && close(o.trim_mach, 0.35), "{o:?}");
    assert!(close(o.at_limit, 0.02) && close(o.wide_time, 0.02) && close(o.wide_alpha, 20.0));
    assert!(close(o.largest_alpha, 50.0) && close(o.largest_q_alpha, 120_000.0) && close(o.slow_share, 0.05) && close(o.drift_at_tower, 3.0));
    // the 50 deg of the first cycle are at 100 Pa and do not count above 1 kPa
    assert!(close(o.reach_share, 1.25) && o.loaded_alpha == [Some([20.0, 0.35]), Some([2.0, 1.0])], "{o:?}");
    assert!(close(o.largest_error, 0.05) && close(o.last_error, 0.0) && close(o.last_rate, 0.01));
}

#[test]
fn at_the_limit_one_way_and_later_the_other_does_not_pass() {
    let cycle = |share: f64, towards_deg: f64| {
        let d = (towards_deg * RAD).sin_cos();
        Cycle { t: 0.0, height: 200.0, drift: 0.0, mach: 0.5, dynamic_pressure: 1e4, alpha: Vector2::zeros(), error: Vector2::zeros(), rate: Vector2::zeros(), deflection: Vector2::new(d.1, d.0) * (share * LIMITS.deflection), roll: 0.0, trim: Vector2::zeros(), region: Region::Main, aero_share: 0.0, offset_side: 0.0, gains: [Gains { proportional: 1.0, derivative: 1.0 }; 2], told: Vector3::x(), wanted: Vector3::x() }
    };
    let both = |c: &[(f64, f64)]| {
        let o = c.iter().fold(blank(), |o, (share, towards)| add(o, &cycle(*share, *towards), &LIMITS));
        (o.both_stops, verdict(&Outcome { ending: Some(Ending::HotStaging), ship_mass: Some(130e3), ..o }, 126e3) == Verdict::BothStops)
    };
    for passes in [&[(1.0, 0.0), (0.3, 180.0), (1.0, 0.0)][..], &[(1.0, 0.0), (0.998, 180.0)], &[(0.9, 0.0), (1.0, 180.0)], &[(1.0, 20.0), (1.0, 60.0), (1.0, -25.0), (1.0, 40.0)]] {
        assert_eq!(both(passes), (false, false), "{passes:?}");
    }
    // straight across, slowly round, and across from the end of the arc that was first
    for fails in [&[(1.0, 0.0), (0.0, 0.0), (1.0, 180.0)][..], &[(1.0, 0.0), (1.0, 50.0), (1.0, 89.0), (1.0, 91.0)], &[(1.0, 10.0), (1.0, 50.0), (1.0, -45.0)], &[(0.999, -90.0), (1.0, 90.0), (1.0, 90.0)]] {
        assert_eq!(both(fails), (true, true), "{fails:?}");
    }
}

#[test]
fn the_time_at_the_rate_limit_is_counted() {
    let at = |x: f64| Cycle { t: 0.0, height: 200.0, drift: 0.0, mach: 0.5, dynamic_pressure: 1e4, alpha: Vector2::zeros(), error: Vector2::zeros(), rate: Vector2::zeros(), deflection: Vector2::new(0.0, x * RAD), roll: 0.0, trim: Vector2::zeros(), region: Region::Main, aero_share: 0.0, offset_side: 0.0, gains: [Gains { proportional: 1.0, derivative: 1.0 }; 2], told: Vector3::x(), wanted: Vector3::x() };
    // 0.1 deg in a cycle is the limit: two of these four changes reach it
    let o = [0.0, 0.1, 0.0, 0.05, 0.1].iter().fold(blank(), |o, x| add(o, &at(*x), &LIMITS));
    assert!((o.at_rate_limit - 0.04).abs() < 1e-12, "{}", o.at_rate_limit);
    assert!(o.roll_at_rate_limit == 0.0 && (o.swing_rate_share - 1.0).abs() < 1e-12, "{o:?}");
    // the roll alone, and both together on the engine at the worst place
    let turned = |x: f64, roll: f64| Cycle { roll: roll * RAD, ..at(x) };
    let o = [(0.0, 0.0), (0.06, -0.1), (0.0, 0.0)].iter().fold(blank(), |o, (x, roll)| add(o, &turned(*x, *roll), &LIMITS));
    assert!((o.roll_at_rate_limit - 0.04).abs() < 1e-12 && o.at_rate_limit == 0.0 && (o.swing_rate_share - 1.6).abs() < 1e-12, "{o:?}");
}

#[test]
fn the_path_aside_is_across_the_one_without_wind() {
    let staged = |place: [f64; 3], speed: [f64; 3]| Outcome { staging: Some([Vector3::from(place), Vector3::from(speed)]), ..blank() };
    let calm = staged([10.0, 20.0, 30.0], [0.0, 1500.0, 0.0]);
    // 700 m further on does not count, 30 and 40 m across make 50; of the speed 6 and 8 make 10
    let blown = staged([40.0, 720.0, 70.0], [6.0, 1400.0, -8.0]);
    assert_eq!(aside(&blown, &calm), Some([50.0, 10.0]));
    assert_eq!((aside(&calm, &calm), aside(&blank(), &calm), aside(&blown, &blank())), (Some([0.0, 0.0]), None, None));
}

fn gusty(slope: f64) -> Setup {
    let gust = GustShape { speed: CoeffTable::new(vec![vec![3000.0, 3100.0, 4000.0, 4100.0]], vec![0.0, 20.0, 20.0, 0.0]), direction: Vector3::x() };
    Setup { gusts: vec![gust], ..setup(slope, TURN) }
}

fn fly(s: Setup) -> Outcome {
    try_fly(&mut AttitudeFlight::try_new(s, FULL).unwrap(), &LIMITS, &ship_start(), SHIP, 400.0).unwrap()
}

#[test]
fn made_up_flights_get_the_verdict_they_should() {
    let sound = fly(gusty(SLOPE));
    let left = sound.ship_mass.expect("a way to the orbit");
    assert_eq!((verdict(&sound, 0.9 * left), verdict(&sound, 1.1 * left)), (Verdict::Passed, Verdict::NoOrbit));
    assert_eq!(verdict(&fly(gusty(40.0 * SLOPE)), 0.0), Verdict::TrimExhausted);
    let mut narrow = gusty(SLOPE);
    narrow.truth.aero = aero(SLOPE, 0.5);
    assert_eq!(verdict(&fly(narrow), 0.0), Verdict::OutsideTables);
    let early = try_fly(&mut AttitudeFlight::try_new(gusty(SLOPE), FULL).unwrap(), &LIMITS, &ship_start(), SHIP, 10.0);
    assert_eq!(early.err(), Some(InputError::OutOfDomain("the flight does not end")));
}
