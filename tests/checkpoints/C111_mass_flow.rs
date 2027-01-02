//! C111 with the changing mass of C106 (Duet D-27, review 1 section 2): the
//! vehicle that loses propellant. Masses, sizes and rates are made up; NOTHING
//! here says anything about Starship.
//!
//! Pass (fixed before the first run):
//!  1. without thrust and air, momentum and angular momentum of the vehicle
//!     plus those of what has left stay the same: the error falls at fourth
//!     order and is below 1e-9 of the start at the finest step. "Without
//!     thrust": the propellant leaves without speed relative to the exit;
//!  2. leaving out the force, turning it round, or measuring the exit from the
//!     centre of mass of the start breaks that by more than 1e-4;
//!  3. the change of inertia read from the table is that of `try_composite`,
//!     moving centre of mass included: the difference falls at second order with
//!     the distance of the table's points;
//!  4. in the flight itself, engines still and no moment of the air, the pitch
//!     rate follows the closed form of Eke eq. (4.1) within 1e-6 (the roll rate
//!     is always held by the engines; it is part of check 1);
//!  5. in the flight itself the force of the first step is the one worked out
//!     by hand, within 1 %;
//!  6. impossible outflows are refused.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use made_up_stack::{constant, mass, setup, EMPTY, FULL, VERTICAL};
use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector2, Vector3};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::mission::attitude_flight::{AttitudeFlight, MassProperties};
use starship_core::mission::mass_flow::{Leaving, Outflow};
use starship_core::physics::structure::{try_composite, CompositeMass, MassPart};
use starship_core::physics::{try_rk4_step, BodyDeriv, BodyState};

type V3 = Vector3<f64>;

const OUTFLOW: Outflow = Outflow { exit: 0.0, spread: 11.0, spread_after_meco: 1.0 };
const LOSS: f64 = 2.0e4; // kg/s
const TIME: f64 = 100.0; // s

fn start() -> BodyState {
    let q = UnitQuaternion::from_euler_angles(0.4, -0.7, 1.1).into_inner();
    BodyState { r: V3::new(30.0, -20.0, 5.0), v: V3::new(3.0, -2.0, 1.0), q, w: V3::new(0.02, 0.03, -0.05), m: EMPTY + FULL }
}

fn leaving(s: &BodyState, m: &MassProperties, outflow: &Outflow) -> Leaving {
    outflow.try_leaving(s, m, &Vector2::zeros(), s.m - EMPTY, -LOSS, false, &V3::zeros()).unwrap()
}

/// The two tables this test needs, read without the program under test: the
/// made-up ones are straight lines between empty and full.
fn line(t: &CoeffTable, propellant: f64) -> (f64, f64) {
    let slope = (t.values[1] - t.values[0]) / FULL;
    (t.values[0] + slope * propellant, slope)
}

/// Momentum and angular momentum about the origin: of the vehicle, and of what
/// leaves it per second.
fn budget(s: &BodyState, m: &MassProperties) -> ([V3; 2], [V3; 2]) {
    let p = s.m - EMPTY;
    let ((height, rise), (across, _), (along, _)) = (line(&m.centre, p), line(&m.across, p), line(&m.along, p));
    let turn = UnitQuaternion::from_quaternion(s.q);
    let c = V3::new(OUTFLOW.exit - height, 0.0, 0.0);
    let inside = s.v * s.m + turn * c * LOSS;
    let spin = turn * V3::new(along, across, across).component_mul(&s.w);
    // the centre of mass moves by −LOSS × rise in the body
    let exit_speed = s.v + turn * (s.w.cross(&c) + V3::x() * (LOSS * rise));
    let disc = turn * V3::new(OUTFLOW.spread * s.w.x, 0.5 * OUTFLOW.spread * s.w.y, 0.5 * OUTFLOW.spread * s.w.z);
    ([inside, s.r.cross(&inside) + spin], [exit_speed * LOSS, ((s.r + turn * c).cross(&exit_speed) + disc) * LOSS])
}

/// Largest change of (momentum, angular momentum) with what has left added,
/// relative to the start, over `n` steps.
fn drift(n: usize, of: &dyn Fn(&BodyState, &MassProperties) -> Leaving) -> [f64; 2] {
    let (m, h) = (mass(0.0), TIME / n as f64);
    let mut states = vec![start()];
    for i in 0..n {
        let next = try_rk4_step(i as f64 * h, &states[i], h, |_, s| -> Result<BodyDeriv, InputError> {
            let l = of(s, &m);
            let turn = UnitQuaternion::from_quaternion(s.q);
            Ok(BodyDeriv { dr: s.v, dv: turn * l.force / s.m, dq: s.q * Quaternion::from_parts(0.0, s.w) * 0.5, dw: l.dw, dm: -LOSS })
        });
        states.push(next.unwrap());
    }
    let seen: Vec<_> = states.iter().map(|s| budget(s, &m)).collect();
    [0, 1].map(|k| {
        let (mut left, mut most) = (V3::zeros(), 0.0f64);
        for i in (0..n).step_by(2) {
            left += (seen[i].1[k] + seen[i + 1].1[k] * 4.0 + seen[i + 2].1[k]) * (h / 3.0);
            most = most.max((seen[i + 2].0[k] + left - seen[0].0[k]).norm());
        }
        most / seen[0].0[k].norm()
    })
}

#[test]
fn what_leaves_and_what_stays_keep_the_momentum() {
    let sound = |s: &BodyState, m: &MassProperties| leaving(s, m, &OUTFLOW);
    let errors: Vec<[f64; 2]> = [50, 100, 200, 400].iter().map(|n| drift(*n, &sound)).collect();
    println!("momentum, angular momentum: {errors:?}");
    for k in 0..2 {
        for pair in errors.windows(2).filter(|p| p[1][k] > 1e-12) {
            assert!((pair[0][k] / pair[1][k]).log2() >= 3.5, "{k}: {errors:?}");
        }
        assert!(errors[3][k] < 1e-9, "{k}: {errors:?}");
    }
}

#[test]
fn wrong_flows_do_not() {
    let without = |s: &BodyState, m: &MassProperties| Leaving { force: V3::zeros(), ..leaving(s, m, &OUTFLOW) };
    let round = |s: &BodyState, m: &MassProperties| {
        let l = leaving(s, m, &OUTFLOW);
        Leaving { force: -l.force, ..l }
    };
    // the exit stays where it was from the first centre of mass (48 m)
    let fixed = |s: &BodyState, m: &MassProperties| leaving(s, m, &Outflow { exit: line(&m.centre, s.m - EMPTY).0 - 48.0, ..OUTFLOW });
    for (name, d) in [("no force", drift(400, &without)), ("force turned round", drift(400, &round)), ("exit fixed", drift(400, &fixed))] {
        println!("{name}: {d:?}");
        assert!(d[0].max(d[1]) > 1e-4, "{name}: {d:?}");
    }
}

/// One tank draining from the top above a dry structure; x is the axis.
fn tank(propellant: f64) -> CompositeMass {
    let (radius, depth) = (4.5, 70.0 * propellant / FULL);
    let sink = -70.0 * LOSS / FULL;
    let slab = |m: f64| m * (3.0 * radius * radius + depth * depth) / 12.0;
    let across_dot = slab(-LOSS) + propellant * depth * sink / 6.0;
    let round = |along: f64, across: f64| Matrix3::from_diagonal(&V3::new(along, across, across));
    let liquid = MassPart { m: propellant, mdot: -LOSS, cm: V3::x() * (5.0 + 0.5 * depth), cm_dot: V3::x() * (0.5 * sink), inertia: round(0.5 * propellant * radius * radius, slab(propellant)), inertia_dot: round(-0.5 * LOSS * radius * radius, across_dot) };
    let dry = MassPart { m: EMPTY, mdot: 0.0, cm: V3::x() * 80.0, cm_dot: V3::zeros(), inertia: round(1.0e7, 1.2e9), inertia_dot: Matrix3::zeros() };
    try_composite(&[liquid, dry]).unwrap()
}

#[test]
fn table_changes_like_the_composite_body() {
    // seen through the program: a body turning about ŷ without torque
    let at = 0.375 * FULL;
    let exact = tank(at);
    let s = BodyState { w: V3::new(0.0, 0.1, 0.0), m: EMPTY + at, ..start() };
    let error = |parts: usize| {
        let points: Vec<f64> = (0..=parts).map(|i| FULL * i as f64 / parts as f64).collect();
        let table = |f: &dyn Fn(&CompositeMass) -> f64| CoeffTable::new(vec![points.clone()], points.iter().map(|p| f(&tank(*p))).collect());
        let m = MassProperties { centre: table(&|c| c.cm.x), across: table(&|c| c.inertia[(1, 1)]), along: table(&|c| c.inertia[(0, 0)]), offset: constant(0.0) };
        let still = Outflow { exit: tank(at).cm.x, spread: 0.0, spread_after_meco: 0.0 };
        let got = still.try_leaving(&s, &m, &Vector2::zeros(), at, -LOSS, false, &V3::zeros()).unwrap();
        let want = -exact.inertia_dot[(1, 1)] / exact.inertia[(1, 1)] * 0.1;
        (got.dw.y / want - 1.0).abs()
    };
    // `at` is the middle of a stretch for 4, 12, 36, 108 parts
    let e = [4, 12, 36, 108].map(error);
    println!("table against composite: {e:?}");
    assert!(e.windows(2).all(|p| p[0] / p[1] > 7.0) && e[3] < 1e-3, "{e:?}");
    // most of it is the moving centre of mass, so forgetting that would show
    let alone = -LOSS * exact.inertia[(1, 1)] / exact.m;
    assert!((alone / exact.inertia_dot[(1, 1)] - 1.0).abs() > 0.05);
}

/// ∫ (arm² + share × spread) / I dp from `p` to full, midpoint rule.
fn carried(p: f64, inertia: &CoeffTable, arm: Option<&CoeffTable>, share: f64) -> f64 {
    let n = 20_000;
    let h = (FULL - p) / f64::from(n);
    (0..n).map(|i| p + (f64::from(i) + 0.5) * h).map(|x| (arm.map_or(0.0, |a| line(a, x).0.powi(2)) + share * OUTFLOW.spread) / line(inertia, x).0 * h).sum()
}

#[test]
fn rates_in_the_flight_follow_the_closed_form() {
    let m = mass(0.0);
    let fly = |w: V3, outflow: Option<Outflow>| {
        let mut s = setup(0.0, VERTICAL);
        s.law.gain_factor = Vector2::zeros();
        s.truth.outflow = outflow;
        let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
        flight.state.w = w;
        flight
    };
    let mut pitch = fly(V3::new(0.0, 1e-3, 0.0), Some(OUTFLOW));
    while pitch.time() < 60.0 {
        pitch.try_cycle_step().unwrap().unwrap();
    }
    let p = pitch.propellant();
    let want = 1e-3 * line(&m.across, FULL).0 / line(&m.across, p).0 * (-carried(p, &m.across, Some(&m.centre), 0.5)).exp();
    println!("pitch rate {:.9e}, closed form {want:.9e}, propellant {p:.0}", pitch.state.w.y);
    assert!((pitch.state.w.y / want - 1.0).abs() < 1e-6 && (want / 1e-3 - 1.0).abs() > 0.05);
    let mut rigid = fly(V3::new(0.0, 1e-3, 0.0), None);
    while rigid.time() < 60.0 {
        rigid.try_cycle_step().unwrap().unwrap();
    }
    assert!((rigid.state.w.y / 1e-3 - 1.0).abs() < 1e-12, "without the outflow a rigid body");
}

#[test]
fn force_in_the_first_step_is_the_one_worked_out_by_hand() {
    let first = |outflow: Option<Outflow>| {
        let mut s = setup(0.0, VERTICAL);
        s.law.gain_factor = Vector2::zeros();
        s.truth.outflow = outflow;
        let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
        flight.state.w = V3::new(0.0, 0.05, 0.0);
        let q = UnitQuaternion::from_quaternion(flight.state.q);
        let before = flight.state.m;
        flight.try_cycle_step().unwrap().unwrap();
        (q.inverse() * flight.state.v, (before - flight.state.m) / 0.02)
    };
    let ((with, loss), (without, _)) = (first(Some(OUTFLOW)), first(None));
    let got = (with - without) * (EMPTY + FULL) / 0.02;
    // the exit 48 m below, nose turning about ŷ: ω × c = (0, 0.05, 0) × (−48, 0, 0) = (0, 0, 2.4);
    // the centre rises 32 m while 3,650 t leave
    let hand = V3::new(2.0 * loss * loss * 32.0 / FULL, 0.0, -2.0 * loss * 2.4);
    println!("force {got:.1?} N, by hand {hand:.1?} N, {loss:.0} kg/s");
    assert!((got - hand).norm() < 0.01 * hand.norm() && (got.x / hand.x - 1.0).abs() < 0.01);
}

#[test]
fn impossible_outflows_are_refused() {
    let refused = |o: Outflow| {
        let mut s = setup(0.0, VERTICAL);
        s.truth.outflow = Some(o);
        AttitudeFlight::try_new(s, FULL).err()
    };
    assert!(refused(OUTFLOW).is_none());
    assert_eq!(refused(Outflow { exit: f64::NAN, ..OUTFLOW }), Some(InputError::NotFinite("exit height")));
    assert_eq!(refused(Outflow { spread: -1.0, ..OUTFLOW }), Some(InputError::OutOfDomain("exhaust spread")));
    let coming_in = OUTFLOW.try_leaving(&start(), &mass(0.0), &Vector2::zeros(), FULL, 1.0, false, &V3::zeros());
    assert!(matches!(coming_in, Err(InputError::OutOfDomain(_))));
}
