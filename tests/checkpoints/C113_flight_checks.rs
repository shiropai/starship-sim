//! C113 — illegal inputs to the ascent with its attitude computed
//! (`mission::attitude_flight`) and to the Ship's body of the entry
//! (`gnc::entry_body`).
//!
//! Pass (fixed before the first run), as in C113_input_checks.rs: every number
//! of the list is replaced in turn by NaN, ±∞, 0, −1, −10³⁰⁰ and 10³⁰⁰ and
//! the vehicle is built and used:
//!   - NaN and ±∞ must return Err; 0 where the number must be > 0; −1 and
//!     −10³⁰⁰ where it must be ≥ 0;
//!   - everything else returns Err, says that the flight left the tables, or
//!     gives finite numbers only; never a panic, never an endless run.
//! The flight is looked at in the static picture and for two control periods in
//! the climb, at a Mach number where the damping of the air acts; and again from
//! main engine cutoff to hot staging (added 2026-12-28 with the same rules).
//! NOT covered: the values inside the tables of coefficients and masses, which
//! are checked where the files are read.
//! All numbers are test inputs; the stack and the body are made up.

#[path = "../support/bad_inputs.rs"]
mod bad_inputs;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use bad_inputs::{scan, Dom::{Any, NonNeg, Pos}, Number};
use made_up_stack::{constant, setup, FULL, SLOPE, TURN};
use nalgebra::{Vector2, Vector3};
use starship_core::aero::belly_range::{BellyRange, Row};
use starship_core::check::InputError;
use starship_core::gnc::command_limit::CommandLimits;
use starship_core::gnc::rate_limit::Compensation;
use starship_core::gnc::entry_body::{Attitude, RangedBody};
use starship_core::gnc::entry_range::{try_search_bank, AirState, EntryAir, EntryBody, Leg};
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle, Damping, Ending, GustShape, Reference, Setup};
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::gravity_turn::try_follow;
use starship_core::mission::mass_flow::Outflow;
use starship_core::mission::programme::ThrottleLaw;
use starship_core::physics::BodyState;

/// Everything given to a flight, and the moment at which it is looked at.
#[derive(Clone)]
struct Case {
    setup: Setup,
    propellant: f64,
    t: f64,
    state: BodyState,
    axis: Vector3<f64>,
    command: Vector3<f64>,
}

fn climb() -> Case {
    let s = setup(SLOPE, TURN);
    let mut flight = AttitudeFlight::try_new(s.clone(), FULL).unwrap();
    while flight.try_cycle_step().unwrap().unwrap().mach < 0.8 {}
    disturbed(s, flight.time(), &flight.state)
}

/// Control periods between cutoff and hot staging in `cutoff`.
const AFTER: usize = 3;

/// The first moment of the climb at which the cutoff speed is reached.
fn cutoff() -> Case {
    let s = setup(SLOPE, TURN);
    let mut flight = AttitudeFlight::try_new(s.clone(), FULL).unwrap();
    let mut seen = vec![(flight.time(), flight.state)];
    while flight.try_cycle_step().unwrap().is_some() {
        seen.push((flight.time(), flight.state));
    }
    assert_eq!(flight.ending(), Some(Ending::HotStaging));
    let coast = s.programme.meco_to_staging;
    let (t, state) = seen.into_iter().find(|(t, _)| flight.time() - t <= coast + 0.5 * s.law.period).unwrap();
    let mut case = disturbed(s, t, &state);
    case.setup.programme.meco_to_staging = (AFTER as f64 - 0.5) * case.setup.law.period;
    case
}

/// Every kind of error switched on, at `state` of `flight`.
fn disturbed(s: Setup, t: f64, state: &BodyState) -> Case {
    let truth = starship_core::mission::attitude_flight::Truth {
        aero_offset: Vector2::new(0.01, 0.01),
        offset_direction: Vector2::new(0.6, 0.8),
        misalignment: Vector2::new(1e-3, 1e-3),
        damping: Damping { by_arm: Vector2::new(0.5, 0.5), by_length: Vector2::new(0.4, 0.4), ..s.truth.damping },
        gimbal: starship_core::mission::attitude_flight::Gimbal { engine: EngineSwing { mass: 1720.0, distance: 2.9, inertia: 100.0 }, ..s.truth.gimbal },
        outflow: Some(Outflow { exit: -1.0, spread: 9.0, spread_after_meco: 1.0 }),
        ..s.truth
    };
    let gusts = vec![GustShape { speed: constant(3.0), direction: Vector3::new(0.6, 0.8, 0.0) }];
    let q = nalgebra::UnitQuaternion::from_quaternion(state.q);
    Case { t, state: BodyState { w: Vector3::new(0.001, 0.002, 0.003), ..*state }, axis: q * Vector3::x(), setup: Setup { truth, gusts, command_limits: Some(CommandLimits { rate: 0.0175, acceleration: 0.02 }), compensation: Some(Compensation { gain: 7.5, time: 1.0, rate: 0.0873 }), ..s }, propellant: FULL, command: Vector3::new(0.01, -0.01, 0.001) }
}

fn flat(c: &Cycle) -> Vec<f64> {
    let gains = c.gains.iter().flat_map(|g| [g.proportional, g.derivative]);
    [c.t, c.height, c.drift, c.mach, c.dynamic_pressure, c.aero_share, c.offset_side].into_iter().chain([c.alpha, c.error, c.rate, c.deflection, c.trim].iter().flat_map(|v| [v.x, v.y])).chain(gains).collect()
}

fn fly(c: &Case) -> Result<Vec<f64>, InputError> {
    let mut flight = AttitudeFlight::try_new(c.setup.clone(), c.propellant)?;
    let still = flight.try_static(c.t, &c.state, &c.axis, c.setup.gusts.clone())?;
    flight.state.w = c.state.w;
    let cycles = [still, flight.try_commanded_step(&c.command)?, flight.try_cycle_step()?];
    let s = &flight.state;
    let end = s.r.iter().chain(s.v.iter()).chain(s.w.iter()).copied().chain([s.m]);
    let looked = [flight.try_height(c.t, &c.state)?, flight.try_speed_of_sound(c.t, &c.state)?, flight.try_throttle(c.t, &c.state)?];
    let over_ground = flight.try_over_ground(c.t, &c.state)?.into_iter().flat_map(|v| [v.x, v.y, v.z]);
    Ok(cycles.iter().flatten().flat_map(flat).chain(end).chain(looked).chain(over_ground).collect())
}

/// From cutoff to hot staging, and one period more than the case needs.
fn fly_on(c: &Case) -> Result<(Vec<f64>, Option<Ending>, usize), InputError> {
    let mut flight = AttitudeFlight::try_new(c.setup.clone(), c.propellant)?;
    flight.try_static(c.t, &c.state, &c.axis, c.setup.gusts.clone())?;
    flight.state.w = c.state.w;
    let mut out: Vec<f64> = flight.try_commanded_step(&c.command)?.iter().flat_map(flat).collect();
    let mut flown = 0;
    for _ in 0..=AFTER {
        let Some(cycle) = flight.try_cycle_step()? else { break };
        out.extend(flat(&cycle));
        flown += 1;
    }
    let s = &flight.state;
    out.extend(s.r.iter().chain(s.v.iter()).chain(s.w.iter()).chain([&s.m]));
    Ok((out, flight.ending(), flown))
}

fn turn(c: &mut Case) -> (&mut f64, &mut f64) {
    let Reference::GravityTurn { time, angle } = &mut c.setup.reference else { panic!("reference") };
    (time, angle)
}

fn flow(c: &mut Case) -> &mut Outflow {
    c.setup.truth.outflow.as_mut().unwrap()
}

fn numbers() -> Vec<Number<Case>> {
    vec![
        ("booster propellant", Pos, |c| &mut c.propellant),
        ("empty stack", Pos, |c| &mut c.setup.empty_stack),
        ("law.omega", Pos, |c| &mut c.setup.law.omega),
        ("law.zeta", Pos, |c| &mut c.setup.law.zeta),
        ("command_limits.rate", Pos, |c| &mut c.setup.command_limits.as_mut().unwrap().rate),
        ("command_limits.acceleration", Pos, |c| &mut c.setup.command_limits.as_mut().unwrap().acceleration),
        ("compensation.gain", Pos, |c| &mut c.setup.compensation.as_mut().unwrap().gain),
        ("compensation.time", Pos, |c| &mut c.setup.compensation.as_mut().unwrap().time),
        ("compensation.rate", Pos, |c| &mut c.setup.compensation.as_mut().unwrap().rate),
        ("law.load_relief", NonNeg, |c| &mut c.setup.law.load_relief),
        ("law.gain_factor.x", Any, |c| &mut c.setup.law.gain_factor.x),
        ("law.gain_factor.y", Any, |c| &mut c.setup.law.gain_factor.y),
        ("law.period", Pos, |c| &mut c.setup.law.period),
        ("turn time", Any, |c| turn(c).0),
        ("turn angle", Any, |c| turn(c).1),
        ("aero_offset.x", Any, |c| &mut c.setup.truth.aero_offset.x),
        ("aero_offset.y", Any, |c| &mut c.setup.truth.aero_offset.y),
        ("offset_direction.x", Any, |c| &mut c.setup.truth.offset_direction.x),
        ("offset_direction.y", Any, |c| &mut c.setup.truth.offset_direction.y),
        ("misalignment.x", Any, |c| &mut c.setup.truth.misalignment.x),
        ("misalignment.y", Any, |c| &mut c.setup.truth.misalignment.y),
        ("damping.by_arm.x", Any, |c| &mut c.setup.truth.damping.by_arm.x),
        ("damping.by_arm.y", Any, |c| &mut c.setup.truth.damping.by_arm.y),
        ("damping.by_length.x", Any, |c| &mut c.setup.truth.damping.by_length.x),
        ("damping.by_length.y", Any, |c| &mut c.setup.truth.damping.by_length.y),
        ("damping.length", NonNeg, |c| &mut c.setup.truth.damping.length),
        ("damping.mach.0", NonNeg, |c| &mut c.setup.truth.damping.mach[0]),
        ("damping.mach.1", NonNeg, |c| &mut c.setup.truth.damping.mach[1]),
        ("gimbal.roll_arm", Pos, |c| &mut c.setup.truth.gimbal.roll_arm),
        ("gimbal.roll_arm_after_meco", Pos, |c| &mut c.setup.truth.gimbal.roll_arm_after_meco),
        ("gimbal.pivot", Any, |c| &mut c.setup.truth.gimbal.pivot),
        ("actuator.frequency", Pos, |c| &mut c.setup.truth.gimbal.actuator.frequency),
        ("actuator.damping", Pos, |c| &mut c.setup.truth.gimbal.actuator.damping),
        ("actuator.rate_limit", Pos, |c| &mut c.setup.truth.gimbal.actuator.rate_limit),
        ("actuator.angle_limit", Pos, |c| &mut c.setup.truth.gimbal.actuator.angle_limit),
        ("engine.mass", NonNeg, |c| &mut c.setup.truth.gimbal.engine.mass),
        ("engine.distance", NonNeg, |c| &mut c.setup.truth.gimbal.engine.distance),
        ("engine.inertia", NonNeg, |c| &mut c.setup.truth.gimbal.engine.inertia),
        ("outflow.exit", Any, |c| &mut flow(c).exit),
        ("outflow.spread", NonNeg, |c| &mut flow(c).spread),
        ("outflow.spread_after_meco", NonNeg, |c| &mut flow(c).spread_after_meco),
        ("nominal.pivot", Any, |c| &mut c.setup.nominal.pivot),
        ("pad.lat", Any, |c| &mut c.setup.pad.lat),
        ("pad.lon", Any, |c| &mut c.setup.pad.lon),
        ("pad.h", Any, |c| &mut c.setup.pad.h),
        ("azimuth", Any, |c| &mut c.setup.programme.azimuth),
        ("tower_clear_height", NonNeg, |c| &mut c.setup.programme.tower_clear_height),
        ("meco_speed", Pos, |c| &mut c.setup.programme.meco_speed),
        ("meco_to_staging", NonNeg, |c| &mut c.setup.programme.meco_to_staging),
        ("held acceleration", Pos, |c| match &mut c.setup.programme.throttle {
            ThrottleLaw::HoldAcceleration(a) => a,
            _ => panic!("throttle"),
        }),
        ("gust.direction.x", Any, |c| &mut c.setup.gusts[0].direction.x),
        ("gust.direction.z", Any, |c| &mut c.setup.gusts[0].direction.z),
        ("t", NonNeg, |c| &mut c.t),
        ("state.r.x", Any, |c| &mut c.state.r.x),
        ("state.r.z", Any, |c| &mut c.state.r.z),
        ("state.v.x", Any, |c| &mut c.state.v.x),
        ("state.v.z", Any, |c| &mut c.state.v.z),
        ("state.w.x", Any, |c| &mut c.state.w.x),
        ("state.w.y", Any, |c| &mut c.state.w.y),
        ("state.m", Pos, |c| &mut c.state.m),
        ("axis.x", Any, |c| &mut c.axis.x),
        ("axis.z", Any, |c| &mut c.axis.z),
        ("command.x", Any, |c| &mut c.command.x),
        ("command.z", Any, |c| &mut c.command.z),
    ]
}

#[test]
fn from_cutoff_to_hot_staging_illegal_numbers_are_refused() {
    let case = cutoff();
    // the legal case is after cutoff from its first period, and ends as it should
    let (_, ending, flown) = fly_on(&case).unwrap();
    assert_eq!((ending, flown), (Some(Ending::HotStaging), AFTER));
    // and it is flown on the engines that burn after cutoff
    let with = |change: fn(&mut Case)| {
        let mut c = case.clone();
        change(&mut c);
        fly_on(&c).unwrap().0
    };
    let as_it_is = with(|_| {});
    assert_eq!(as_it_is, with(|c| c.setup.truth.gimbal.roll_arm *= 2.0));
    assert_ne!(as_it_is, with(|c| c.setup.truth.gimbal.roll_arm_after_meco *= 2.0));
    let failures = scan(&case, &numbers(), |c| fly_on(c).map(|x| x.0));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn ascent_refuses_illegal_numbers() {
    let numbers = numbers();
    let failures = scan(&climb(), &numbers, fly);
    println!("{} numbers, {} failures", numbers.len(), failures.len());
    // limits the wrong way round would switch the damping off without a word
    let mut turned = climb();
    turned.setup.truth.damping.mach.reverse();
    assert!(fly(&turned).is_err());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The body in one state of the air.
#[derive(Clone)]
struct Belly {
    body: RangedBody,
    h: f64,
    speed: f64,
    at: AirState,
    leg: Leg,
}

struct TestAir;

impl EntryAir for TestAir {
    fn try_air(&self, _: f64) -> Result<AirState, InputError> {
        Err(InputError::OutOfDomain("not used"))
    }
    fn try_cp_max(&self, _: f64, _: f64) -> Result<f64, InputError> {
        Ok(1.8)
    }
}

fn belly(above: bool) -> Belly {
    let rows = || -> Vec<Row> { (0..4).map(|k| Row::from(std::array::from_fn(|i| 0.5 + 0.1 * (i + k) as f64))).collect() };
    let table = BellyRange::try_new(vec![0.1, 5.0], vec![60.0, 90.0], [rows(), rows(), rows()]).unwrap();
    let attitude = |alpha: f64| Attitude { alpha, fast: [1.0, 0.3], slow: Some(table.try_slice(alpha).unwrap()) };
    let body = RangedBody {
        mass: 1.5e5, diameter: 9.0, areas: [468.0, 63.6], attitudes: [attitude(62.5), attitude(85.0)], belly_below: 1.2, upper: [false, true], axial_at_zero: constant(0.2), base_pressure: 0.1,
    };
    let speed = if above { 3000.0 } else { 400.0 };
    Belly { body, h: 40e3, speed, at: AirState { density: 0.01, speed_of_sound: 300.0, viscosity: 1.6e-5 }, leg: Leg { above, belly: false } }
}

fn coefficients(b: &Belly) -> Result<Vec<f64>, InputError> {
    let a = b.body.try_aero(b.leg, b.h, b.speed, &b.at, &TestAir)?;
    Ok([a.mass, a.sref, a.cl, a.cd].into_iter().chain(b.body.try_coefficients(b.leg, b.h, b.speed, &b.at, &TestAir)?).collect())
}

#[test]
fn body_of_the_entry_refuses_illegal_numbers() {
    let both: &[Number<Belly>] = &[
        ("mass", Pos, |b| &mut b.body.mass),
        ("diameter", Pos, |b| &mut b.body.diameter),
        ("alpha", Any, |b| &mut b.body.attitudes[0].alpha),
        ("base_pressure", Any, |b| &mut b.body.base_pressure),
        ("h", Any, |b| &mut b.h),
        ("speed", Pos, |b| &mut b.speed),
        ("density", NonNeg, |b| &mut b.at.density),
        ("speed_of_sound", Pos, |b| &mut b.at.speed_of_sound),
        ("viscosity", Pos, |b| &mut b.at.viscosity),
    ];
    let fast: &[Number<Belly>] = &[("fast C_N", Any, |b| &mut b.body.attitudes[0].fast[0]), ("fast C_A", Any, |b| &mut b.body.attitudes[0].fast[1]), ("area above", Pos, |b| &mut b.body.areas[0])];
    let slow: &[Number<Belly>] = &[("area below", Pos, |b| &mut b.body.areas[1])];
    let row: &[Number<Belly>] = &[("speed", Pos, |b| &mut b.speed), ("density", NonNeg, |b| &mut b.at.density), ("viscosity", Pos, |b| &mut b.at.viscosity), ("speed_of_sound", Pos, |b| &mut b.at.speed_of_sound)];
    let failures = [
        scan(&belly(true), &[both, fast].concat(), coefficients),
        scan(&belly(false), &[both, slow].concat(), coefficients),
        scan(&belly(false), row, |b| b.body.try_belly_row(b.leg, b.speed, &b.at).map(|r| r.to_vec())),
    ]
    .concat();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // no table at this angle
    let mut b = belly(false);
    b.body.attitudes[0].slow = None;
    assert!(coefficients(&b).is_err());
}

#[test]
fn previews_and_searches_refuse_illegal_numbers() {
    let s = setup(SLOPE, TURN);
    let follow = |propellant: f64, dt: f64| try_follow(&s, propellant, dt, |_, _, _| {});
    assert!(follow(FULL, 0.5).unwrap().is_some());
    let flight = AttitudeFlight::try_new(s.clone(), FULL).unwrap();
    let gust = GustShape { speed: constant(3.0), direction: Vector3::x() };
    // 1000 m · cos(bank)
    let search = |side: f64, target: f64| try_search_bank(side, target, &|b| Ok(1000.0 * b.cos()));
    assert!((search(-1.0, 500.0).unwrap().sigma + 60.0f64.to_radians()).abs() < 1e-9);
    let rows = |x: f64| vec![Row::from(std::array::from_fn(|_| x)); 4];
    let table = |x: f64, mach: f64, alpha: f64| BellyRange::try_new(vec![mach, 5.0], vec![alpha, 90.0], [rows(x), rows(0.5), rows(0.5)]);
    let belly = table(0.5, 0.1, 60.0).unwrap();
    let slice = belly.try_slice(70.0).unwrap();
    assert!(belly.try_at(70.0, 1.0, 1e6).is_ok() && slice.try_at(1.0, 1e6).is_ok());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(follow(bad, 0.5).is_err() && follow(FULL, bad).is_err(), "try_follow {bad}");
        assert!(flight.try_height(bad, &flight.state).is_err() && gust.try_at(bad).is_err(), "height {bad}");
        assert!(search(1.0, bad).is_err() && search(bad, 500.0).is_err(), "try_search_bank {bad}");
        assert!(try_search_bank(1.0, 500.0, &|b| Ok(if b == 0.0 { bad } else { 0.0 })).is_err(), "a predicted range of {bad}");
        assert!(table(bad, 0.1, 60.0).is_err() && table(0.5, bad, 60.0).is_err() && table(0.5, 0.1, bad).is_err());
        assert!(belly.try_at(bad, 1.0, 1e6).is_err() && belly.try_at(70.0, bad, 1e6).is_err() && belly.try_at(70.0, 1.0, bad).is_err());
        assert!(slice.try_at(bad, 1e6).is_err() && slice.try_at(1.0, bad).is_err());
    }
    let masses = &s.truth.mass;
    assert!(masses.try_centre(FULL, &Vector2::x()).is_ok());
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(masses.try_centre(bad, &Vector2::x()).is_err(), "try_centre {bad}");
    }
    // Outside the tables: None, for no number too.
    assert_eq!(s.truth.aero.widest(f64::NAN), None);
}
