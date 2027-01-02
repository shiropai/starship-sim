//! C111 part 3: the ascent with its attitude computed (docs/findings/
//! C111_ascent_control_method.md, section 6, checks 5 to 7 in the flight).
//!
//! The normal force, the masses and the control numbers below are made up for
//! the checks; only engines, axial force and air are those of the repository
//! (air and wind of Flight 7). NOTHING here says anything about Starship.
//!
//! Pass (fixed before the first run):
//!  1. without normal force and without control the attitude stays as it was
//!     and position and speed equal those of the C112 step with the same fixed
//!     axis within 1e-6 m and 1e-9 m/s over 60 s;
//!  2. a gust from the left and from the right move the yaw error by the same
//!     amount in opposite directions, and the same gust in the pitch plane of a
//!     vertical flight moves the pitch error by that amount: within 2 % of the
//!     largest response;
//!  3. with the centre of mass off the axis the engines settle at the
//!     deflection called `trim`, within 2 %;
//!  4. the sound controller reaches hot staging in a gust; the three broken ones
//!     (wrong sign, half of the aerodynamic term, 0.1 deg/s) hit the ground or
//!     miss the attitude by more than ten times as much. `OutsideTables` does
//!     not count as broken: it means "not known" (tightened by the supervisor's
//!     review of 2026-12-25). Falling back to the height of
//!     the pad ends a flight as `HitGround` (added after the first run, in which
//!     a broken controller flew into the ground and the air model refused the
//!     height; this did not loosen the check);
//!  5. halving the step changes the largest attitude error by less than 1 %;
//!  6. a stream outside the tables ends the flight as `OutsideTables`; a setup
//!     with impossible numbers is refused;
//!  7. `aero_share` on the pad equals the ratio worked out by hand within 0.1 %;
//!  8. without normal force, with the programme and masses of C112, the Ship
//!     started at hot staging reaches the orbit with a mass within 1 % of the
//!     Ship's mass of what the C112 flight with a perfect attitude gives; before
//!     hot staging the question is an error;
//!  9. the offset of C_N turns the nose the same way whether the force of the
//!     body acts above or below the centre of mass, in the ratio of the two arms
//!     within 1e-9 (ruling 103);
//! 10. that offset changes its side once when the centre of mass passes the force,
//!     never when it is held (ruling 137).
//! NOT covered: margins (D-116), changing inertia (D-27), wind envelopes, the
//! ranges of the method, any trajectory of the real vehicle.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use booster_stage::{analog_ship_dry_mass, engine_count, masses, pad2, ship_start};
use made_up_stack::{aero, constant, mass, setup, FULL, RAD, SLOPE, STATION, TURN, VERTICAL};
use nalgebra::{Vector2, Vector3};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::mission::ascent::Command;
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle, Ending, GustShape, Setup};
use starship_core::mission::attitude_flight::Reference;
use starship_core::mission::booster::BoosterFlight;
use starship_core::mission::programme::ThrottleLaw;

/// 20 m/s over 1 km from 3 km on.
fn gust(east: f64, north: f64) -> GustShape {
    GustShape { speed: CoeffTable::new(vec![vec![3000.0, 3100.0, 4000.0, 4100.0]], vec![0.0, 20.0, 20.0, 0.0]), direction: Vector3::new(east, north, 0.0) }
}

fn fly(s: Setup, end: f64) -> (Vec<Cycle>, AttitudeFlight) {
    let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
    let mut seen = Vec::new();
    while flight.time() < end {
        let Some(c) = flight.try_cycle_step().unwrap_or_else(|e| panic!("{e:?} {:?}", seen.last())) else { break };
        seen.push(c);
    }
    (seen, flight)
}

fn largest(cycles: &[Cycle], f: impl Fn(&Cycle) -> f64) -> f64 {
    cycles.iter().map(|c| f(c).abs()).fold(0.0, f64::max)
}

#[test]
fn without_air_force_and_control_it_is_the_flight_of_c112() {
    let mut s = setup(0.0, VERTICAL);
    s.law.gain_factor = Vector2::zeros();
    let same = s.ascent.clone();
    let programme = s.programme.clone();
    let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
    flight.state.w = Vector3::zeros();
    let (q, mut plain) = (flight.state.q, flight.state);
    let axis = nalgebra::UnitQuaternion::from_quaternion(q) * Vector3::x();
    let ThrottleLaw::HoldAcceleration(held) = programme.throttle else { panic!() };
    while flight.time() < 60.0 {
        let t = flight.time();
        plain = same
            .try_step(t, &plain, 0.02, |_, s, air| {
                let thrust = held * s.m + same.stage.try_axial_force(air)?;
                let throttle = same.stage.engine.try_throttle_for(thrust / f64::from(engine_count()), air.at.pressure)?;
                Ok(Command { axis, throttle, engines: engine_count() })
            })
            .unwrap();
        flight.try_cycle_step().unwrap().unwrap();
    }
    assert!((flight.state.q - q).norm() < 1e-14);
    assert!((flight.state.r - plain.r).norm() < 1e-6, "{}", (flight.state.r - plain.r).norm());
    assert!((flight.state.v - plain.v).norm() < 1e-9 && (flight.state.m - plain.m).abs() < 1e-6);
    assert!(plain.v.norm() > 500.0);
}

#[test]
fn mirrored_and_exchanged_gusts_give_mirrored_and_exchanged_answers() {
    // the pitch plane is that of the launch azimuth
    let azimuth = setup(SLOPE, VERTICAL).programme.azimuth;
    let (e, n) = (azimuth.sin(), azimuth.cos());
    let run = |g: Option<GustShape>| {
        let (cycles, _) = fly(Setup { gusts: g.into_iter().collect(), ..setup(SLOPE, VERTICAL) }, 50.0);
        assert_eq!(cycles.len(), 2500);
        cycles
    };
    let calm = run(None);
    // ẑ = up × along
    let (left, right, along) = (run(Some(gust(-n, e))), run(Some(gust(n, -e))), run(Some(gust(e, n))));
    let change = |a: &[Cycle], k: usize| a.iter().zip(&calm).map(|(a, c)| a.error[k] - c.error[k]).collect::<Vec<_>>();
    let (l, r, p) = (change(&left, 1), change(&right, 1), change(&along, 0));
    let most = l.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    assert!(most > 0.05 * RAD, "the gust does something: {most}");
    let apart = |f: &dyn Fn(usize) -> f64| (0..l.len()).map(|i| f(i).abs()).fold(0.0, f64::max) / most;
    assert!(apart(&|i| l[i] + r[i]) < 0.02, "left and right: {}", apart(&|i| l[i] + r[i]));
    assert!(apart(&|i| l[i] - p[i]) < 0.02, "pitch and yaw: {}", apart(&|i| l[i] - p[i]));
}

#[test]
fn engines_settle_at_the_trim_deflection() {
    let mut s = setup(0.0, VERTICAL);
    s.truth.mass = mass(0.2);
    s.truth.offset_direction = Vector2::new(0.0, 1.0);
    s.truth.misalignment = Vector2::new(0.1 * RAD, 0.0);
    let (cycles, _) = fly(s, 30.0);
    let end = cycles.last().unwrap();
    for k in 0..2 {
        assert!(end.trim[k].abs() > 0.1 * RAD, "{:?}", end.trim);
        assert!((end.deflection[k] / end.trim[k] - 1.0).abs() < 0.02, "{k}: {:?} {:?}", end.deflection, end.trim);
    }
}

#[test]
fn sound_controller_arrives_and_broken_ones_do_not() {
    let base = || Setup { gusts: vec![gust(1.0, 0.0)], ..setup(SLOPE, TURN) };
    let size = |c: &Cycle| c.error.norm();
    let (cycles, flight) = fly(base(), 400.0);
    assert_eq!(flight.ending(), Some(Ending::HotStaging));
    let sound = largest(&cycles, size);
    assert!(sound < 10.0 * RAD, "{}", sound / RAD);
    let late = |cycles: &[Cycle]| largest(&cycles[cycles.len() / 2..], size);
    let fails = |s: Setup, name: &str| {
        let (cycles, flight) = fly(s, 400.0);
        let missed = late(&cycles);
        println!("{name}: {:?}, {} deg, sound {} deg", flight.ending(), missed / RAD, sound / RAD);
        assert!(flight.ending() == Some(Ending::HitGround) || missed > 10.0 * sound, "{name}: {:?}, {} deg", flight.ending(), missed / RAD);
    };
    let mut wrong = base();
    wrong.law.gain_factor.x = -1.0;
    fails(wrong, "wrong sign");
    let mut slow = base();
    slow.truth.gimbal.actuator.rate_limit = 0.1 * RAD;
    fails(slow, "0.1 deg/s");
    // the gain never reaches the aerodynamic term: half of what the air needs
    let mut half = base();
    half.nominal.slope = [constant(0.5 * SLOPE), constant(0.5 * SLOPE)];
    half.nominal.slope_moment = [constant(0.5 * SLOPE * STATION), constant(0.5 * SLOPE * STATION)];
    half.law.omega = 0.02;
    fails(half, "half of the aerodynamic term");
}

#[test]
fn half_the_step_gives_the_same_answer() {
    let run = |substeps: u32| {
        let mut s = Setup { gusts: vec![gust(1.0, 0.0)], ..setup(SLOPE, TURN) };
        s.law.substeps = substeps;
        largest(&fly(s, 60.0).0, |c| c.error.norm())
    };
    let (coarse, fine) = (run(1), run(2));
    assert!((coarse / fine - 1.0).abs() < 0.01, "{coarse} {fine}");
}

#[test]
fn outside_the_tables_and_impossible_setups() {
    let mut s = Setup { gusts: vec![gust(1.0, 0.0)], ..setup(SLOPE, VERTICAL) };
    s.truth.aero = aero(SLOPE, 0.5);
    assert_eq!(fly(s, 60.0).1.ending(), Some(Ending::OutsideTables));
    let refused = |change: &dyn Fn(&mut Setup)| {
        let mut s = setup(SLOPE, VERTICAL);
        change(&mut s);
        AttitudeFlight::try_new(s, FULL).err()
    };
    assert_eq!(refused(&|s| s.law.substeps = 0), Some(InputError::OutOfDomain("substeps")));
    assert_eq!(refused(&|s| s.law.period = 0.0), Some(InputError::OutOfDomain("control period")));
    assert_eq!(refused(&|s| s.empty_stack = -1.0), Some(InputError::OutOfDomain("empty_stack")));
    assert_eq!(refused(&|s| s.truth.gimbal.engines = 34), Some(InputError::OutOfDomain("engines that swing")));
    assert_eq!(refused(&|s| s.truth.gimbal.engines_after_meco = 4), Some(InputError::OutOfDomain("engines that swing")));
    assert_eq!(refused(&|s| s.truth.misalignment.x = f64::NAN), Some(InputError::NotFinite("misalignment")));
}

#[test]
fn share_of_the_air_is_the_one_worked_out_by_hand() {
    let mut s = setup(SLOPE, VERTICAL);
    s.programme.throttle = ThrottleLaw::HoldAcceleration(14.0);
    let area = s.ascent.stage.reference_area;
    let first = fly(s, 0.02).0.remove(0);
    // centre of mass 48 m, force at 95 m, pivot at 1.5 m; the wind alone blows
    let alpha = first.alpha.norm() * RAD;
    let air = SLOPE * alpha * first.dynamic_pressure * area * (95.0 - 48.0);
    // 14 m/s2 on 5,650 t; 13 of the engines swing by 10.5 deg. The axial force
    // of the wind (below 0.01 % of the thrust) is left out.
    let control = 14.0 * 5.65e6 * 13.0 / f64::from(engine_count()) * (48.0 - 1.5) * (10.5 * RAD).sin();
    assert!(alpha > 1.0 && first.dynamic_pressure > 0.1, "{first:?}");
    println!("share {} by hand {}", first.aero_share, air / control);
    assert!((first.aero_share / (air / control) - 1.0).abs() < 1e-3);
}

#[test]
fn ship_starts_from_hot_staging_as_in_c112() {
    let m = masses(Some(analog_ship_dry_mass()));
    let ship = m.try_ship().unwrap();
    let mut s = setup(0.0, Reference::Table);
    s.empty_stack = m.try_empty_stack().unwrap();
    let mut ideal = BoosterFlight::try_new(s.ascent.clone(), s.programme.clone(), engine_count(), pad2(), &m, ship_start(), 0.0, 0.02).unwrap();
    while !ideal.finished() {
        ideal.try_step().unwrap();
    }
    let mut flight = AttitudeFlight::try_new(s, m.booster_propellant).unwrap();
    assert_eq!(flight.try_ship_cutoff_mass(&ship_start(), ship).err(), Some(InputError::OutOfDomain("phase: no hot staging yet")));
    while flight.try_cycle_step().unwrap().is_some() {}
    let (wanted, got) = (ideal.ship_cutoff_mass().unwrap(), flight.try_ship_cutoff_mass(&ship_start(), ship).unwrap().unwrap());
    println!("difference {:.4} % of the Ship", 100.0 * (got - wanted) / ship);
    assert!((got - wanted).abs() < 0.01 * ship);
}

#[test]
fn zero_offset_keeps_the_sign_of_its_moment() {
    let trim = |station: f64| {
        let mut s = setup(0.0, VERTICAL);
        s.truth.aero_offset = Vector2::new(0.06, 0.0);
        for part in [&mut s.truth.aero.main, &mut s.truth.aero.wide, &mut s.truth.aero.slow] {
            part.body_station.values.fill(station);
        }
        fly(s, 0.02).0[0].trim
    };
    // centre of mass at 48 m
    let (above, below) = (trim(95.0), trim(20.0));
    assert!(above.x < 0.0 && above.y == 0.0, "{above:?}");
    assert!((above.x / below.x - (95.0 - 48.0) / (48.0 - 20.0)).abs() < 1e-9, "{above:?} {below:?}");
}

/// The centre of mass rises from 48 m past the force of the body at 60 m as the
/// propellant burns, so the offset that always turns the same way changes its side once.
#[test]
fn the_offset_changes_its_side_only_when_nothing_holds_it() {
    let sides = |held: Option<f64>| {
        let mut s = setup(0.0, TURN);
        (s.truth.aero_offset, s.truth.offset_side) = (Vector2::new(0.06, 0.0), held);
        for part in [&mut s.truth.aero.main, &mut s.truth.aero.wide, &mut s.truth.aero.slow] {
            part.body_station.values.fill(60.0);
        }
        let cycles = fly(s, 1e9).0;
        let changes = cycles.windows(2).filter(|w| w[0].offset_side * w[1].offset_side < 0.0).count();
        (changes, cycles[0].offset_side, cycles.last().unwrap().offset_side)
    };
    let (free, up, down) = (sides(None), sides(Some(1.0)), sides(Some(-1.0)));
    assert_eq!((free, up, down), ((1, 1.0, -1.0), (0, 1.0, 1.0), (0, -1.0, -1.0)));
    let mut s = setup(0.0, TURN);
    s.truth.offset_side = Some(0.5);
    assert!(AttitudeFlight::try_new(s, FULL).is_err());
}
