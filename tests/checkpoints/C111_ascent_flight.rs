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
//!     (wrong sign, half of the aerodynamic term, 0.1 deg/s) do not, or miss the
//!     attitude by more than ten times as much. Falling back to the height of
//!     the pad ends a flight as `HitGround` (added after the first run, in which
//!     a broken controller flew into the ground and the air model refused the
//!     height; the condition of this check is unchanged);
//!  5. halving the step changes the largest attitude error by less than 1 %;
//!  6. a stream outside the tables ends the flight as `OutsideTables`; a setup
//!     with impossible numbers is refused.
//! NOT covered: margins (D-116), changing inertia (D-27), wind envelopes, the
//! ranges of the method, any trajectory of the real vehicle.

#[path = "../support/booster_stage.rs"]
mod booster_stage;

use booster_stage::{ascent, engine_count, environment, pad2, programme, LIFTOFF_JD};
use nalgebra::{Vector2, Vector3};
use starship_core::aero::stack::{FlapPair, StackAero, StackSegment};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::attitude::Actuator;
use starship_core::mission::ascent::{Ascent, Command};
use starship_core::mission::attitude_flight::{AttitudeFlight, Cycle, Damping, Ending, Gimbal, GustShape, Law, MassProperties, Nominal, Reference, Setup, Truth};
use starship_core::mission::programme::{LowSpeed, ThrottleLaw};

const FULL: f64 = 3.65e6;
const EMPTY: f64 = 2.0e6;
const LENGTH: f64 = 124.0;
const STATION: f64 = 95.0;
const SLOPE: f64 = 4.0;
const RAD: f64 = std::f64::consts::PI / 180.0;

fn constant(v: f64) -> CoeffTable {
    CoeffTable::new(vec![vec![0.0, 1.0]], vec![v, v])
}

/// Force of `slope` per radian at STATION, up to `widest` deg.
fn aero(slope: f64, widest: f64) -> StackAero {
    let axes = || vec![vec![0.0, 6.0], vec![0.0, widest]];
    let line = |s: f64| CoeffTable::new(axes(), vec![0.0, s * widest * RAD, 0.0, s * widest * RAD]);
    let segment = StackSegment { body: line(slope), body_station: CoeffTable::new(axes(), vec![STATION; 4]), flaps: Vec::<FlapPair>::new() };
    StackAero { main: segment.clone(), wide: segment.clone(), slow: segment, slow_below: 0.3 }
}

fn mass(offset: f64) -> MassProperties {
    let line = |empty: f64, full: f64| CoeffTable::new(vec![vec![0.0, FULL]], vec![empty, full]);
    MassProperties { centre: line(80.0, 48.0), across: line(1.2e9, 6.0e9), along: line(1.0e7, 5.0e7), offset: constant(offset) }
}

/// A flight that rises straight up unless `reference` says otherwise.
fn setup(slope: f64, reference: Reference) -> Setup {
    let stage = ascent().stage.clone();
    let actuator = Actuator { frequency: 18.0, damping: 0.5, rate_limit: 5.0 * RAD, angle_limit: 10.5 * RAD };
    let slopes = |v: f64| [constant(v), constant(v)];
    Setup {
        ascent: Ascent::new(environment(7), stage, LIFTOFF_JD),
        programme: programme(ThrottleLaw::HoldAcceleration(18.0), LowSpeed::Vertical),
        reference,
        engine_count: engine_count(),
        pad: pad2(),
        empty_stack: EMPTY,
        truth: Truth {
            aero: aero(slope, 180.0),
            aero_offset: Vector2::zeros(),
            mass: mass(0.0),
            offset_direction: Vector2::zeros(),
            misalignment: Vector2::zeros(),
            damping: Damping { by_arm: Vector2::zeros(), by_length: Vector2::zeros(), length: LENGTH, mach: [0.3, 1.3] },
            gimbal: Gimbal { engines: 13, engines_after_meco: 3, roll_arm: 2.0, roll_arm_after_meco: 0.86, pivot: 1.5, actuator },
        },
        nominal: Nominal { slope: slopes(slope), slope_moment: slopes(slope * STATION), mass: mass(0.0), pivot: 1.5 },
        law: Law { omega: 0.8, zeta: 0.9, load_relief: 0.0, gain_factor: Vector2::new(1.0, 1.0), period: 0.02, substeps: 1 },
        gust: None,
    }
}

const VERTICAL: Reference = Reference::GravityTurn { time: 1e9, angle: 0.0 };
const TURN: Reference = Reference::GravityTurn { time: 12.0, angle: 0.03 };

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
                let throttle = same.stage.engine.throttle_for(thrust / f64::from(engine_count()), air.at.pressure);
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
        let (cycles, _) = fly(Setup { gust: g, ..setup(SLOPE, VERTICAL) }, 50.0);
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
    let base = || Setup { gust: Some(gust(1.0, 0.0)), ..setup(SLOPE, TURN) };
    let size = |c: &Cycle| c.error.norm();
    let (cycles, flight) = fly(base(), 400.0);
    assert_eq!(flight.ending(), Some(Ending::HotStaging));
    let sound = largest(&cycles, size);
    assert!(sound < 10.0 * RAD, "{}", sound / RAD);
    let late = |cycles: &[Cycle]| largest(&cycles[cycles.len() / 2..], size);
    let fails = |s: Setup, name: &str| {
        let (cycles, flight) = fly(s, 400.0);
        let missed = late(&cycles);
        assert!(flight.ending() != Some(Ending::HotStaging) || missed > 10.0 * sound, "{name}: {:?}, {} deg", flight.ending(), missed / RAD);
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
        let mut s = Setup { gust: Some(gust(1.0, 0.0)), ..setup(SLOPE, TURN) };
        s.law.substeps = substeps;
        largest(&fly(s, 60.0).0, |c| c.error.norm())
    };
    let (coarse, fine) = (run(1), run(2));
    assert!((coarse / fine - 1.0).abs() < 0.01, "{coarse} {fine}");
}

#[test]
fn outside_the_tables_and_impossible_setups() {
    let mut s = Setup { gust: Some(gust(1.0, 0.0)), ..setup(SLOPE, VERTICAL) };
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
