//! C135 part 1: the booster from hot staging to the catch height, translation
//! only, attitude given (docs/findings/C135_booster_return_method.md,
//! supervisor ruling 113). Simulated, not validated; the order of the engines
//! is that of Flight 7 (V2, analog). C135 is NOT done with this.
//!
//! Pass (section 7 of the method, fixed before the program was written; checks
//! 1 to 10 here, 11 in C135_input_checks.rs):
//!   1. no air, round gravity, no rotation: 1 m and 1 mm/s from Kepler's orbit;
//!   2. rocket equation in the vacuum to 1e-9;
//!   3. way of a held deceleration within 0.1 % of v²/2a;
//!   4. the start is the hot staging of C112;
//!   5. miss below 1 m, height within 0.1 m, end speed 0.53 ± 0.01 m/s;
//!   6. half the step: propellant within 0.1 %, start of the landing burn
//!      within 1 m;
//!   7. flow integrated = mass lost, to 1e-9;
//!   8. Rust and Python agree to 1e-9 at 2,000 fixed points, and outside the
//!      table there is an error;
//!   9. counterexamples: burn turned round, landing burn 1 s late, drag with
//!      the other sign, lift to the other side;
//!  10. 1 deg to either side of the cheapest direction nothing is cheaper.
//!
//! `c135_group_a` (ignored) runs group A once; C135_RUN names the file that
//! keeps every finished case, so that a stopped run can go on, C135_COMMIT the
//! commit of the program, which has to be the same then. C135_EVERY=97
//! flies every 97th case only, to measure the time.

#[path = "../support/booster_return.rs"]
mod booster_return;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/return_cases.rs"]
mod return_cases;

use booster_return::{dry_mass, earth, return_air, stagings, Staging};
use booster_stage::{read, report};
use nalgebra::Vector3;
use return_cases::{case, choices, ends, errors, no_way, row, try_level, Choice, Variant, HEIGHT, MISS, SPEED, STEP};
use serde_json::Value;
use starship_core::check::InputError;
use starship_core::env::earth::{EGM2008_GM, WGS84_A};
use starship_core::gnc::ascent::State;
use starship_core::mission::booster_air::{End, Ends, ReturnAir};
use starship_core::mission::booster_return::{Around, Booster, Engines, Lean, Phase, Point, World, NO_JETS};
use starship_core::mission::return_solve::{used, Aim, Case, Flown, NoWay};
use starship_core::mission::return_world::Earth;
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// No air; gravity of a round Earth, constant, or none; nothing turns.
#[derive(Clone, Copy)]
enum Empty {
    Round,
    Flat(f64),
    Nothing,
}

impl World for Empty {
    fn try_around(&self, _: f64, r: &Vector3<f64>, v: &Vector3<f64>) -> Result<Around, InputError> {
        let (height, gravity) = match self {
            Empty::Round => (r.norm() - WGS84_A, -r * (EGM2008_GM / r.norm().powi(3))),
            Empty::Flat(g) => (r.z, Vector3::new(0.0, 0.0, -g)),
            Empty::Nothing => (r.z, Vector3::zeros()),
        };
        Ok(Around { height, density: 0.0, pressure: 0.0, speed_of_sound: 300.0, viscosity: 1.8e-5, air_velocity: *v, ground_velocity: *v, gravity, spin: Vector3::zeros() })
    }
}

const STRAIGHT: Lean = Lean { angle: 0, lift: Vector3::new(0.0, 0.0, 0.0) };

fn least() -> Ends {
    ends(End::Least, false, 0.0)
}

fn phase(engines: Engines) -> Phase {
    Phase { engines, lean: STRAIGHT, jets: NO_JETS }
}

/// Position and velocity after `t` seconds on Kepler's ellipse (f and g).
fn kepler(r: Vector3<f64>, v: Vector3<f64>, t: f64) -> (Vector3<f64>, Vector3<f64>) {
    let gm = EGM2008_GM;
    let a = 1.0 / (2.0 / r.norm() - v.norm_squared() / gm);
    let (n, sigma) = ((gm / a.powi(3)).sqrt(), r.dot(&v) / gm.sqrt());
    let part = |x: f64| x - (1.0 - r.norm() / a) * x.sin() + sigma / a.sqrt() * (1.0 - x.cos()) - n * t;
    let mut x = n * t;
    for _ in 0..50 {
        x -= part(x) / (1.0 - (1.0 - r.norm() / a) * x.cos() + sigma / a.sqrt() * x.sin());
    }
    let far = a + (r.norm() - a) * x.cos() + sigma * a.sqrt() * x.sin();
    let (f, g) = (1.0 - a / r.norm() * (1.0 - x.cos()), t + (x.sin() - x) / n);
    let (df, dg) = (-(gm * a).sqrt() / (far * r.norm()) * x.sin(), 1.0 - a / far * (1.0 - x.cos()));
    (r * f + v * g, r * df + v * dg)
}

#[test]
fn c135_1_to_3_exact_answers() {
    let (e, air) = (earth(), return_air());
    let engine = &e.ascent.stage.engine;
    let fly = |world: &Empty, s: State, duration: f64, p: &Phase| {
        let b = Booster { world, engine, air: &air, ends: least(), step: STEP, floor: -1e9 };
        b.try_for(b.try_start(0.0, s).unwrap(), duration, p, &mut |_, _| {}).unwrap().s
    };
    // 1. as fast and as long as the fall
    let s = State { r: Vector3::new(WGS84_A + 6e4, 0.0, 0.0), v: Vector3::new(900.0, -200.0, 100.0), m: 4e5 };
    let (n, (r, v)) = (fly(&Empty::Round, s, 200.0, &phase(Engines::Off)), kepler(s.r, s.v, 200.0));
    println!("C135 check 1: {:.1e} m, {:.1e} m/s", (n.r - r).norm(), (n.v - v).norm());
    assert!((n.r - r).norm() < 1.0 && (n.v - v).norm() < 1e-3 && n.m == s.m);
    // 2.
    let still = State { v: Vector3::zeros(), ..s };
    let along = Vector3::new(0.0, 0.6, 0.8);
    let n = fly(&Empty::Nothing, still, 20.0, &phase(Engines::Fixed { count: 13, throttle: 1.0, along }));
    let (thrust, flow) = engine.eval(1.0, 0.0).unwrap();
    let exact = thrust / flow * (still.m / (still.m - 13.0 * flow * 20.0)).ln();
    println!("C135 check 2: {} m/s, relative difference {:.1e}", n.v.norm(), n.v.norm() / exact - 1.0);
    assert!((n.v.norm() / exact - 1.0).abs() < 1e-9 && (n.v.normalize() - along).norm() < 1e-12);
    // 3. straight down, three engines from 72 m/s
    let (from, to, a) = (72.0, 0.53, 4.132);
    let world = Empty::Flat(9.79);
    let b = Booster { world: &world, engine, air: &air, ends: least(), step: STEP, floor: -1e9 };
    let start = b.try_start(0.0, State { r: Vector3::new(0.0, 0.0, 1000.0), v: Vector3::new(0.0, 0.0, -from), m: 2.8e5 }).unwrap();
    let end = b.try_to(start, &phase(Engines::Hold { count: 3, deceleration: a }), &|_, s| Ok(s.v.norm() - to), &mut |_, _| {}).unwrap();
    let way = 1000.0 - end.s.r.z;
    println!("C135 check 3: {way} m, relative difference {:.1e}", way / ((from * from - to * to) / (2.0 * a)) - 1.0);
    assert!((way / ((from * from - to * to) / (2.0 * a)) - 1.0).abs() < 1e-3);
}

fn choice(start: usize, drag: End) -> Choice {
    Choice { start, burn_throttle: 1.0, landing_throttle: 1.0, drag, jets: false, high_catch: false, variant: Variant::Main }
}

#[test]
fn c135_4_starts_are_the_hot_stagings_of_c112() {
    let (starts, stored) = (stagings(), report("data/reports/c112_ascent.json"));
    let e = earth();
    let runs = stored["runs"].as_array().unwrap();
    assert_eq!((starts.len(), runs.len()), (14, 14));
    for (s, run) in starts.iter().zip(runs) {
        let near = |k: &str, x: f64, within: f64| assert!((run["hot_staging"][k].as_f64().unwrap() - x).abs() <= within, "{} {k}: {x}", s.name);
        assert!(run["scenario"] == s.name.as_str() && (run["ship_dry_mass_kg"].as_f64().unwrap() - s.ship_dry).abs() < 1.0);
        let a = e.try_around(s.t, &s.r, &s.v).unwrap();
        near("propellant_left_kg", s.mass - dry_mass(), 51.0);
        near("ground_speed_mps", a.ground_velocity.norm(), 0.051);
        near("t_plus_s", s.t, 0.051);
        near("height_m", a.height - e.target.h, 40.0);
    }
    // The return starts from that very state.
    let (air, s) = (return_air(), &starts[0]);
    let c = case(&e, &air, s, &choice(0, End::Least), STEP);
    assert!(c.t == s.t && c.r == s.r && c.v == s.v);
}

fn speed(e: &Earth, p: &Point) -> f64 {
    e.try_around(p.t, &p.s.r, &p.s.v).unwrap().ground_velocity.norm()
}

#[test]
fn c135_5_6_9_10_solutions() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let mut turns = 0;
    for (start, drag) in [(0, End::Least), (0, End::Most), (10, End::Most)] {
        let (s, c) = (&starts[start], choice(start, drag));
        let coarse = case(&e, &air, s, &c, STEP);
        let f = try_level(&coarse, s).unwrap().unwrap();
        // 5.
        assert!(f.miss.norm() < MISS && f.above.abs() < HEIGHT && (speed(&e, &f.end) - coarse.order.end_speed).abs() < SPEED);
        assert!((f.end.s.m - coarse.dry).abs() < 1.0, "empty at the end");
        // 6.
        let fine = case(&e, &air, s, &c, 0.5 * STEP);
        let g = fine.try_solve(&f.aim).unwrap().unwrap();
        let height = |f: &Flown| e.try_around(f.ignition.t, &f.ignition.s.r, &f.ignition.s.v).unwrap().height;
        println!("C135 check 6: {} {drag:?}: {:.0} kg, half the step {:+.3} kg; start of the landing burn {:.0} m, {:+.4} m", s.name, used(&f), used(&g) - used(&f), height(&f), height(&g) - height(&f));
        assert!((used(&g) / used(&f) - 1.0).abs() < 1e-3 && (height(&g) - height(&f)).abs() < 1.0);
        // 9a, 9b.
        let round = coarse.try_burn(&Aim { azimuth: f.aim.azimuth + std::f64::consts::PI, pitch: -f.aim.pitch, ..f.aim }, &mut |_, _| {}).unwrap().unwrap().1;
        let fall = coarse.try_fall(round, STRAIGHT).unwrap();
        let there = fall[fall.len() - 1];
        assert!(starship_core::mission::return_solve::Site::try_miss(&e, there.t, &there.s.r).unwrap().norm() > 1e4);
        let late = coarse.try_on(&f.fall, f.ignition.t + 1.0, STRAIGHT).unwrap();
        let mut last = late;
        let (_, above) = coarse.try_landing(late, STRAIGHT, &mut |p, _| last = *p).unwrap();
        println!("C135 check 9b: 1 s late: {:.1} m/s at the catch height", speed(&e, &last));
        assert!(above < 0.0 && speed(&e, &last) > coarse.order.end_speed + SPEED);
        // 9c.
        let mut thrown = air.clone();
        thrown.legs.iter_mut().for_each(|l| l.body.iter_mut().flatten().for_each(|x| *x = -*x));
        let wrong = Case { booster: Booster { air: &thrown, ..case(&e, &air, s, &c, STEP).booster }, ..case(&e, &air, s, &c, STEP) };
        let fall = wrong.try_fall(f.burn_end, STRAIGHT).unwrap();
        let same_height = fall.iter().find(|p| e.try_around(p.t, &p.s.r, &p.s.v).unwrap().height < height(&f) && p.t > f.burn_end.t + 10.0).unwrap();
        assert!(speed(&e, same_height) > speed(&e, &f.ignition));
        // 10.
        if turns < 2 {
            turns += 1;
            let best = coarse.try_cheapest(&f).unwrap().unwrap();
            assert!(used(&best.flown) <= used(&f));
            assert_eq!(best.valleys.len(), 1, "{:?}", best.valleys);
            for way in [-1.0f64, 1.0] {
                let beside = coarse.try_solve(&Aim { pitch: best.flown.aim.pitch + way.to_radians(), ..best.flown.aim }).unwrap().unwrap();
                println!("C135 check 10: {:.2} deg {:.1} kg; {way:+} deg {:+.1} kg", best.flown.aim.pitch.to_degrees(), used(&best.flown), used(&beside) - used(&best.flown));
                assert!(used(&beside) >= used(&best.flown));
            }
        }
    }
}

#[test]
fn c135_7_mass_lost_is_the_flow() {
    const FINE: f64 = 0.01;
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = case(&e, &air, &starts[0], &choice(0, End::Most), FINE);
    let from = try_level(&case(&e, &air, &starts[0], &choice(0, End::Most), STEP), &starts[0]).unwrap().unwrap();
    let mut parts: Vec<(Phase, Vec<Point>)> = Vec::new();
    let staging = c.booster.try_start(c.t, State { r: c.r, v: c.v, m: from.aim.mass }).unwrap();
    let mut last = staging;
    let mut see = |p: &Point, phase: &Phase| {
        if parts.last().is_none_or(|x| x.0.engines != phase.engines) {
            parts.push((*phase, vec![last]));
        }
        parts.last_mut().unwrap().1.push(*p);
        last = *p;
    };
    c.try_burn(&from.aim, &mut see).unwrap().unwrap();
    let fall = c.try_fall(last_of(&c, &from), STRAIGHT).unwrap();
    let ignition = c.try_on(&fall, from.ignition.t, STRAIGHT).unwrap();
    see(&ignition, &phase(Engines::Off));
    c.try_landing(ignition, STRAIGHT, &mut see).unwrap();
    let burning: Vec<_> = parts.iter().filter(|p| p.0.engines != Engines::Off).collect();
    assert_eq!(burning.len(), 6, "wait, two parts of the burn, three of the landing");
    for (phase, points) in burning {
        let flow = |p: &Point| c.booster.try_motion(p.t, &p.s, p.leg, phase).unwrap().flow;
        // Simpson's rule on every step, the middle flown by the same program.
        let sum: f64 = points.windows(2).map(|w| {
            let h = w[1].t - w[0].t;
            let middle = c.booster.try_for(w[0], 0.5 * h, phase, &mut |_, _| {}).unwrap();
            h / 6.0 * (flow(&w[0]) + 4.0 * flow(&middle) + flow(&Point { leg: w[0].leg, ..w[1] }))
        }).sum();
        let lost = points[0].s.m - points[points.len() - 1].s.m;
        println!("C135 check 7: {lost:.1} kg, relative difference {:.1e}", sum / lost - 1.0);
        assert!((sum / lost - 1.0).abs() < 1e-9);
    }
}

fn last_of(c: &Case, f: &Flown) -> Point {
    c.try_burn(&f.aim, &mut |_, _| {}).unwrap().unwrap().1
}

#[test]
fn c135_8_table_agrees_with_python() {
    let air = return_air();
    air.check().unwrap();
    let points: Vec<Vec<Option<f64>>> = serde_json::from_str(&read("data/reference/c135/return_air_points.json")).unwrap();
    assert_eq!(points.len(), 2000);
    let mut worst = 0.0f64;
    for p in &points {
        let x = |i: usize| p[i].unwrap();
        let angle = air.angles.iter().position(|a| *a == x(2)).unwrap();
        let leg = air.try_leg(x(0)).unwrap();
        let get = |e: Ends| air.try_at(leg, x(0), x(1), angle, &e).unwrap();
        let mut same = |got: f64, want: f64| {
            worst = worst.max((got - want).abs());
            assert!((got - want).abs() < 1e-9, "Mach {} angle {}: {got} {want}", x(0), x(2));
        };
        let low = least();
        let (fins, body) = ([x(9), x(10)], [x(7), x(8)]);
        for (i, end) in [End::Least, End::Most].into_iter().enumerate() {
            same(get(Ends { body_axial: end, ..low }).axial, body[i] + x(11));
            same(get(Ends { fins_axial: end, ..low }).axial, body[0] + x(11 + i));
            if let Some(inner) = p[13 + i] {
                same(get(Ends { fins_axial: end, fins_inner: true, ..low }).axial, body[0] + inner);
            } else {
                same(get(Ends { fins_axial: end, fins_inner: true, ..low }).axial, body[0] + x(11 + i));
            }
            same(get(Ends { fins_normal: end, ..low }).normal, x(3) + fins[i]);
        }
        for (i, (engine_end, crossflow)) in [(false, End::Least), (false, End::Most), (true, End::Least), (true, End::Most)].into_iter().enumerate() {
            same(get(Ends { engine_end, crossflow, ..low }).normal, x(3 + i) + fins[0]);
        }
    }
    println!("C135 check 8: largest difference {worst:.1e}");
    assert_eq!(air.try_leg(5.0).unwrap(), air.legs.len());
    assert!(air.try_at(0, 0.3, 1e7, 3, &least()).is_err() && air.try_leg(-0.1).is_err() && air.try_at(0, 0.3, -1.0, 0, &least()).is_err());
}

#[test]
fn c135_9d_lift_to_the_other_side() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = choice(0, End::Least);
    let f = try_level(&case(&e, &air, &starts[0], &c, STEP), &starts[0]).unwrap().unwrap();
    let mut lifted = case(&e, &air, &starts[0], &c, STEP);
    lifted.booster.ends = Ends { engine_end: true, crossflow: End::Most, fins_normal: End::Most, ..lifted.booster.ends };
    let site: &dyn starship_core::mission::return_solve::Site = &e;
    let axes = site.try_axes(f.burn_end.t, &f.burn_end.s.r).unwrap();
    let left = axes * Vector3::new(-starts[0].azimuth.cos(), starts[0].azimuth.sin(), 0.0);
    let miss = |lean: Lean| {
        let fall = lifted.try_fall(f.burn_end, lean).unwrap();
        let end = fall[fall.len() - 1];
        let m = site.try_miss(end.t, &end.s.r).unwrap();
        -m.x * starts[0].azimuth.cos() + m.y * starts[0].azimuth.sin()
    };
    let straight = miss(STRAIGHT);
    for angle in [1, 2] {
        let (a, b) = (miss(Lean { angle, lift: left }) - straight, miss(Lean { angle, lift: -left }) - straight);
        println!("C135 check 9d: {} deg: {a:.0} m to the left, {b:.0} m", air.angles[angle]);
        assert!(a > 0.0 && b < 0.0);
    }
}

/// Ruling 115, section 3, points 1 and 2: the burn may take all the propellant,
/// and where there is no answer the reason and the gap are given.
#[test]
fn c135_no_answer_has_a_reason() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let left = |start: usize, drag: End| Choice { burn_throttle: 0.4, variant: Variant::PropellantLeft, ..choice(start, drag) };
    for drag in [End::Least, End::Most] {
        let c = case(&e, &air, &starts[5], &left(5, drag), STEP);
        let f = try_level(&c, &starts[5]).unwrap().expect("needs more than 115 s");
        println!("C135 long burn: {drag:?} {:.1} s, miss {:.3} m", f.aim.burn, f.miss.norm());
        assert!(f.aim.burn > 100.0 && f.miss.norm() < MISS);
    }
    // Too little propellant.
    let poor = Staging { mass: dry_mass() + 100_000.0, name: "poor".into(), ..starts[5].clone() };
    let c = case(&e, &air, &poor, &left(5, End::Least), STEP);
    let why = try_level(&c, &poor).unwrap().unwrap_err();
    println!("C135 too little propellant: {}", no_way(&why));
    let NoWay::OutOfPropellant { nearest, burn } = why else { panic!("{why:?}") };
    let end = c.try_burn(&Aim { azimuth: poor.azimuth, pitch: 0.0, burn, mass: poor.mass }, &mut |_, _| {}).unwrap().unwrap().1;
    assert!(nearest > 0.0 && (end.s.m - c.dry).abs() < 1.0, "tried until it is empty");
    // One engine cannot stop the vehicle.
    let mut weak = case(&e, &air, &starts[0], &choice(0, End::Least), STEP);
    weak.order.landing_engines = [1, 1];
    let why = try_level(&weak, &starts[0]).unwrap().unwrap_err();
    println!("C135 one engine: {}", no_way(&why));
    assert!(matches!(why, NoWay::NotConverged { short_by: Some(way), .. } if way > 0.0));
    let heavy = Aim { azimuth: 4.81, pitch: 0.1, burn: 12.5, mass: dry_mass() + 400e3 };
    let jump = weak.try_fly(&heavy, None).unwrap().unwrap_err();
    println!("C135 one engine, heavy: {}", no_way(&jump));
    assert!(matches!(jump, NoWay::NoIgnition { above, short_by } if above > 0.0 && short_by > 0.0));
    let start = weak.try_burn(&heavy, &mut |_, _| {}).unwrap().unwrap().1;
    let fall = weak.try_fall(start, STRAIGHT).unwrap();
    let low = fall.partition_point(|p| speed(&e, p) > 0.0 && p.t < fall[fall.len() - 1].t - 3.0);
    assert!(matches!(weak.try_ignition(&fall[low..], None, STRAIGHT).unwrap(), Err(NoWay::CannotStop { short_by }) if short_by > 0.0));
    // A search that starts nowhere near.
    let level = try_level(&c_main(&e, &air, &starts), &starts[0]).unwrap().unwrap();
    let why = c_main(&e, &air, &starts).try_solve(&Aim { burn: 0.0, azimuth: level.aim.azimuth + 1.5, ..level.aim });
    assert!(!matches!(why, Ok(Err(NoWay::OutOfPropellant { .. }))));
}

fn c_main<'a>(e: &'a Earth, air: &'a ReturnAir, starts: &[Staging]) -> Case<'a> {
    case(e, air, &starts[0], &choice(0, End::Least), STEP)
}

/// Point 3: a case that fails is written down as an error, and counted.
#[test]
fn c135_an_error_stays_in_its_case() {
    let (e, mut air, starts) = (earth(), return_air(), stagings());
    air.area = f64::NAN;
    let r = row(&e, &air, &starts, &choice(0, End::Least));
    assert!(errors(&r) == 1 && r["level"]["error"].is_string() && r["case"]["start"].is_string(), "{r}");
}

/// C113: a number that is none is an error, not an answer.
#[test]
fn c135_refuses_bad_numbers() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = c_main(&e, &air, &starts);
    let s = State { r: c.r, v: c.v, m: dry_mass() + 100e3 };
    let aim = Aim { azimuth: 4.81, pitch: 0.1, burn: 12.5, mass: s.m };
    assert!(air.try_at(0, 0.3, 1e7, 3, &least()).is_err() && air.try_at(0, 0.3, 1e7, 0, &least()).is_ok() && c.booster.try_mach(c.t, &s).is_ok());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(air.try_at(0, bad, 1e7, 0, &least()).is_err() && air.try_at(0, 0.3, bad, 0, &least()).is_err());
        assert!(c.booster.try_mach(bad, &s).is_err() && c.booster.try_mach(c.t, &State { r: s.r * bad, ..s }).is_err(), "try_mach {bad}");
        assert!(c.try_guess(bad, 0.1, s.m).is_err() && c.try_guess(4.81, bad, s.m).is_err() && c.try_guess(4.81, 0.1, bad).is_err(), "try_guess {bad}");
        for from in [Aim { azimuth: bad, ..aim }, Aim { pitch: bad, ..aim }, Aim { burn: bad, ..aim }, Aim { mass: bad, ..aim }] {
            assert!(c.try_solve(&from).is_err(), "try_solve {from:?}");
        }
    }
}

/// Point 5: the state in which a part begins counts for the largest values.
#[test]
fn c135_the_begin_of_a_part_is_seen() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = c_main(&e, &air, &starts);
    let f = try_level(&c, &starts[0]).unwrap().unwrap();
    let mut first: Option<f64> = None;
    c.try_landing(f.ignition, STRAIGHT, &mut |p, phase| {
        if let Engines::Hold { .. } = phase.engines {
            first.get_or_insert(p.t);
        }
    }).unwrap();
    assert_eq!(first, Some(f.switch.t), "three engines are seen from where they take over");
    let mut burn = Vec::new();
    c.try_burn(&f.aim, &mut |p, _| burn.push(p.t)).unwrap().unwrap();
    assert!(burn[0] == starts[0].t && burn.contains(&f.burn_start.t));
}

/// SHA-256 of a file of the repository.
fn sha256(path: &str) -> String {
    let file = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    let out = std::process::Command::new("shasum").args(["-a", "256", &file]).output().expect("shasum");
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()[..64].to_string()
}

const THREADS: usize = 8;

/// First line of the file: which program and which table made it (point 4).
fn header() -> Value {
    let commit = std::env::var("C135_COMMIT").expect("C135_COMMIT: commit of the program");
    assert!(commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()), "C135_COMMIT: the whole hash");
    serde_json::json!({ "commit": commit, "return_air_sha256": sha256("data/reference/c135/return_air.json") })
}

/// The finished cases of a file that this program and this table made.
fn kept(whole: &str, header: &Value) -> Result<BTreeMap<usize, Value>, String> {
    let mut lines = whole.lines().map(|l| serde_json::from_str::<Value>(l).map_err(|e| e.to_string()));
    match lines.next() {
        None => return Ok(BTreeMap::new()),
        Some(first) if first.as_ref() == Ok(header) => {}
        Some(first) => return Err(format!("made by another program or table: {first:?}")),
    }
    lines.map(|l| l.map(|v| (v["job"].as_u64().unwrap() as usize, v["rows"].clone()))).collect()
}

#[test]
fn c135_a_file_of_another_program_is_refused() {
    let line = |v: Value| format!("{v}\n");
    let mine = serde_json::json!({ "commit": "a", "return_air_sha256": sha256("data/reference/c135/return_air.json") });
    let other = serde_json::json!({ "commit": "b", "return_air_sha256": mine["return_air_sha256"] });
    let job = serde_json::json!({ "job": 3, "seconds": 1.0, "rows": { "level": null } });
    assert!(kept("", &mine).unwrap().is_empty());
    assert_eq!(kept(&(line(mine.clone()) + &line(job.clone())), &mine).unwrap().len(), 1);
    assert!(kept(&(line(other) + &line(job.clone())), &mine).is_err() && kept(&line(job), &mine).is_err());
}

/// Flies `choices` on `threads` threads and keeps every line in `file`.
fn run(file: &str, header: &Value, jobs: &[usize], choices: &[Choice], threads: usize, starts: &[Staging], air: &ReturnAir) -> BTreeMap<usize, Value> {
    let old = std::fs::read_to_string(file).unwrap_or_default();
    let whole = &old[..old.rfind('\n').map_or(0, |i| i + 1)];
    let before = kept(whole, header).unwrap_or_else(|e| panic!("{file}: {e}"));
    let open: Vec<usize> = jobs.iter().copied().filter(|j| !before.contains_key(j)).collect();
    std::fs::write(file, if whole.is_empty() { format!("{header}\n") } else { whole.into() }).unwrap();
    let keep = std::fs::OpenOptions::new().append(true).open(file).unwrap();
    let (next, state) = (AtomicUsize::new(0), Mutex::new((before, keep)));
    let work = || {
        let e = earth();
        while let Some(job) = open.get(next.fetch_add(1, Ordering::Relaxed)) {
            let begun = Instant::now();
            let rows = row(&e, air, starts, &choices[*job]);
            let (done, keep) = &mut *state.lock().unwrap();
            writeln!(keep, "{}", serde_json::json!({ "job": job, "seconds": begun.elapsed().as_secs_f64(), "rows": rows })).unwrap();
            done.insert(*job, rows);
        }
    };
    std::thread::scope(|s| (0..threads).for_each(|_| drop(s.spawn(work))));
    state.into_inner().unwrap().0
}

#[test]
#[ignore = "group A: run once, after the checks and the commit"]
fn c135_group_a() {
    let file = std::env::var("C135_RUN").expect("C135_RUN: where the cases are kept");
    let (starts, air) = (stagings(), return_air());
    let all = choices(starts.len());
    let begun = Instant::now();
    let every: usize = std::env::var("C135_EVERY").map_or(1, |v| v.parse().unwrap());
    let jobs: Vec<usize> = (0..all.len()).step_by(every).collect();
    let done = run(&file, &header(), &jobs, &all, THREADS, &starts, &air);
    let wrong = done.values().filter(|r| errors(r) > 0).count();
    println!("C135 group A: {} of {} cases in {:?}, {wrong} with an error", done.len(), all.len(), begun.elapsed());
    assert_eq!(wrong, 0, "group A is not finished: send it as it is");
}

/// Ruling 118: a trial that hits the ground in the return burn is no error. The
/// kind of case that failed in group A: nearly the lightest propellant left at
/// 40 % throttle.
#[test]
fn c135_a_trial_may_hit_the_ground() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = &choices(starts.len())[GROUND_CASE];
    let k = case(&e, &air, &starts[c.start], c, STEP);
    let level = try_level(&k, &starts[c.start]).unwrap().unwrap();
    // down to -30 deg as the scan goes: each angle begins at the last solution
    let (mut from, mut last) = (level.clone(), None);
    for deg in [-5.0f64, -10.0, -15.0, -20.0, -25.0, -30.0] {
        let found = k.try_solve(&Aim { pitch: deg.to_radians(), ..from.aim }).unwrap();
        println!("C135 case {GROUND_CASE}, {deg} deg: {:?}", found.as_ref().map(used));
        last = found.as_ref().err().copied();
        from = found.unwrap_or(from);
    }
    assert!(matches!(last, Some(NoWay::TrialHitsGround { .. })), "{last:?}");
    let aim = Aim { pitch: (-30f64).to_radians(), ..from.aim };
    let Err(NoWay::TrialHitsGround { t, height, pitch, .. }) = k.try_burn(&aim, &mut |_, _| {}).unwrap() else { panic!("does not hit the ground") };
    println!("C135 trial at -30 deg: ground at T+{t:.1} s, {height:.1} m above the catch height");
    assert!(height <= 0.0 && height > -500.0 && pitch == aim.pitch && t < from.burn_end.t);
    // the same burn without looking at the ground leaves the data
    let start = k.try_burn(&Aim { burn: 0.0, ..aim }, &mut |_, _| {}).unwrap().unwrap().0;
    let along = k.site.try_axes(start.t, &start.s.r).unwrap() * Vector3::new(aim.pitch.cos() * aim.azimuth.sin(), aim.pitch.cos() * aim.azimuth.cos(), aim.pitch.sin());
    let phase = Phase { engines: Engines::Fixed { count: k.order.burn_engines[0], throttle: k.order.burn_throttle, along }, lean: STRAIGHT, jets: k.order.burn_jets };
    assert_eq!(k.booster.try_for(start, aim.burn, &phase, &mut |_, _| {}).unwrap_err(), InputError::OutOfDomain("z"));
    // high up an error stays an error
    let refuse = |t: f64, _: &State| if t > start.t + 5.0 { Err(InputError::OutOfDomain("test")) } else { Ok(1e5) };
    assert!(k.booster.try_for_above(start, aim.burn, &phase, &refuse, &mut |_, _| {}).is_err());
    let best = k.try_cheapest(&level).unwrap().unwrap();
    let ground = best.scan.iter().filter(|(_, u)| matches!(u, Err(NoWay::TrialHitsGround { .. }))).count();
    println!("C135 case {GROUND_CASE}: cheapest at {:.2} deg, {ground} angles of the scan hit the ground", best.flown.aim.pitch.to_degrees());
    assert!(ground > 0 && used(&best.flown) <= used(&level) && best.flown.miss.norm() < MISS);
}

/// Case 1270 at -30 deg: 27 m are left when the last three engines take over, so
/// the first step of that part already leaves the data.
#[test]
fn c135_the_ground_may_come_in_the_first_step_of_a_part() {
    let (e, air, starts) = (earth(), return_air(), stagings());
    let c = &choices(starts.len())[LAST_PART_CASE];
    let k = case(&e, &air, &starts[c.start], c, STEP);
    let mut from = try_level(&k, &starts[c.start]).unwrap().unwrap();
    let mut last = None;
    for deg in [-5.0f64, -10.0, -15.0, -20.0, -25.0, -30.0] {
        let found = k.try_solve(&Aim { pitch: deg.to_radians(), ..from.aim }).unwrap();
        last = found.as_ref().err().copied();
        from = found.unwrap_or(from);
    }
    assert!(matches!(last, Some(NoWay::TrialHitsGround { .. })), "{last:?}");
}
const GROUND_CASE: usize = 983;
const LAST_PART_CASE: usize = 1270;

/// Every how many of the cases without an error one is flown again (ruling 118).
const CONTROL_EVERY: usize = 29;

/// What may differ in a control case: in the list of the scan "cannot be
/// stopped" and "did not converge" may have become "hits the ground".
fn same_but_for_the_ground(old: &Value, new: &Value) -> bool {
    let list = |v: &Value| v["cheapest"]["scan_without_answer"].as_array().cloned().unwrap_or_default();
    let rest = |v: &Value| {
        let mut v = v.clone();
        if let Some(c) = v["cheapest"].as_object_mut() {
            c.remove("scan_without_answer");
        }
        v
    };
    let (a, b) = (list(old), list(new));
    let allowed = |x: &Value| ["cannot be stopped at the catch height", "the solver did not converge"].contains(&x["none"].as_str().unwrap());
    rest(old) == rest(new) && a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y || (x[0] == y[0] && y[1]["none"] == return_cases::GROUND && allowed(&x[1])))
}

#[test]
fn c135_the_control_sees_a_difference() {
    let row = |used: f64, none: &str| serde_json::json!({ "level": { "used_kg": 1.0 }, "cheapest": { "used_kg": used, "scan_without_answer": [[-30.0, { "none": none }]] } });
    let old = row(2.0, "the solver did not converge");
    assert!(same_but_for_the_ground(&old, &old) && same_but_for_the_ground(&old, &row(2.0, return_cases::GROUND)));
    assert!(!same_but_for_the_ground(&old, &row(2.0 + 1e-15, "the solver did not converge")));
    assert!(!same_but_for_the_ground(&row(2.0, "the solver found no start of the landing burn"), &row(2.0, return_cases::GROUND)));
    assert!(!same_but_for_the_ground(&old, &row(2.0, "cannot be stopped at the catch height")));
}

/// Ruling 118: the cases of group A with an error once more, and a control.
/// C135_OLD is the old file, which stays as it is; C135_RUN the new one.
#[test]
#[ignore = "once, after ruling 118"]
fn c135_group_a_again() {
    let path = std::env::var("C135_OLD").expect("C135_OLD: the file of group A");
    let whole = std::fs::read_to_string(&path).unwrap();
    let first: Value = serde_json::from_str(whole.lines().next().unwrap()).unwrap();
    let old = kept(&whole, &first).unwrap();
    let (starts, air) = (stagings(), return_air());
    let all = choices(starts.len());
    assert_eq!(old.len(), all.len(), "the old file is not whole");
    let (wrong, right): (Vec<usize>, Vec<usize>) = (0..all.len()).partition(|j| errors(&old[j]) > 0);
    let control: Vec<usize> = right.into_iter().step_by(CONTROL_EVERY).collect();
    let sum = std::process::Command::new("shasum").args(["-a", "256", &path]).output().unwrap();
    let mut header = header();
    assert_eq!(header["return_air_sha256"], first["return_air_sha256"], "another table");
    header["old_commit"] = first["commit"].clone();
    header["old_file_sha256"] = String::from_utf8(sum.stdout).unwrap()[..64].into();
    (header["again"], header["control"]) = (serde_json::json!(wrong), serde_json::json!(control));
    let begun = Instant::now();
    let done = run(&std::env::var("C135_RUN").expect("C135_RUN: the new file"), &header, &[wrong.clone(), control.clone()].concat(), &all, THREADS, &starts, &air);
    // through the text, as the old ones came
    let read = |v: &Value| serde_json::from_str::<Value>(&v.to_string()).unwrap();
    let differ: Vec<usize> = control.iter().copied().filter(|j| !same_but_for_the_ground(&old[j], &read(&done[j]))).collect();
    let still: Vec<usize> = wrong.iter().copied().filter(|j| errors(&done[j]) > 0).collect();
    println!("C135 again: {} with an error before, {} still; control {}, differ {differ:?}; {:?}", wrong.len(), still.len(), control.len(), begun.elapsed());
    assert!(differ.is_empty(), "the control differs: all of group A has to be flown again");
    assert!(still.is_empty(), "still with an error: {still:?}");
}

/// The side force of every solution of a file in two columns; flown again from
/// the stored aim, no solving. C135_RUN: the file, C135_SIDE: where to.
#[test]
#[ignore = "report only, after the runs"]
fn c135_side_force() {
    let whole = std::fs::read_to_string(std::env::var("C135_RUN").unwrap()).unwrap();
    let first: Value = serde_json::from_str(whole.lines().next().unwrap()).unwrap();
    let (rows, starts, air) = (kept(&whole, &first).unwrap(), stagings(), return_air());
    let (all, next, out) = (choices(starts.len()), AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    let jobs: Vec<_> = rows.iter().collect();
    let work = || {
        let e = earth();
        while let Some((job, row)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let c = &all[**job];
            let k = case(&e, &air, &starts[c.start], c, STEP);
            let of = |way: &str| {
                let n = |key: &str| row[way][key].as_f64();
                let aim = Aim { azimuth: n("azimuth_deg")?.to_radians(), pitch: n("pitch_deg")?.to_radians(), burn: n("burn_first_s")?, mass: n("staging_mass_kg")? };
                let share = return_cases::try_side_shares(&k, &aim).unwrap();
                let before = n("max_side_force_over_thrust_boostback").unwrap();
                assert!((share[0].max(share[1]) - before).abs() < 1e-9, "{job} {way}: {share:?} is not {before}");
                Some(share)
            };
            let found = serde_json::json!({ "level": of("level"), "cheapest": of("cheapest") });
            out.lock().unwrap().insert(**job, found);
        }
    };
    std::thread::scope(|s| (0..THREADS).for_each(|_| drop(s.spawn(work))));
    std::fs::write(std::env::var("C135_SIDE").unwrap(), serde_json::json!(out.into_inner().unwrap()).to_string()).unwrap();
}
