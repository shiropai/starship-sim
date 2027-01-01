//! C136 closed loop, program checks: guidance that does not know the
//! coefficients, flies to a point and turns with a limited acceleration
//! (docs/findings/C136_closed_loop_method.md, section 6; ruling 116).
//!
//! Pass (fixed in the method before the program was written; its numbers):
//!  1. κ = 1, δ = 0, perfect sensors, the guidance with the real coefficients,
//!     turns in no time and the old length of track: part 1 bit for bit, on
//!     every 97th of its first 970 cases (three here, all ten in the ignored
//!     test);
//!  2. κ = k + (1 − k)·βⁿ and δ = d·(1 − βⁿ) after n readings within 1e-12,
//!     also with C_A = 0 in the model and with the other sign; nothing is learned
//!     below the threshold or when either axis reads full scale;
//!  3. a turn lasts 2√(Δ ÷ a), its fastest rate is √(Δ·a), within 1e-9, and it
//!     ends at rest; with 10⁴ °/s² the flight ends within a tenth of χ_f of the
//!     one that turns in no time: this last part, as written, is NOT PASSED (two
//!     of four flights: 98 m of 355 m, 45 m of 204 m). A turn of 140° still lasts
//!     0.24 s there. What is asserted instead (ruling 119, written after a ratio
//!     of about 10 had been seen): with 10⁸ °/s² it holds, and every 100 times
//!     the acceleration the distance shrinks 8 to 12 times, where both are at
//!     least 1 m;
//!  3.1 (method, section 3.1) without a reversal to come the prediction and the
//!     flight are those of before, bit for bit; the planned times leave on the
//!     other side what the rule allows, and are the earliest that do;
//!  9. the moment is the derivative of the angular momentum within 1e-6; pure
//!     roll and pure pitch need I·a; at 0 deg turning about the velocity needs
//!     roll only; with a fixed attitude error e the real angle is the order + e
//!     and the accelerometers read the force at the real angle ÷ mass;
//! 10. the numbers drawn are the same with steps of 0.1 and 0.05 s.
//! 11. (review 2027-01-01-j, section 3, and ruling 153, section 5) from every state found
//!     at Mach 5 in which the Mach number falls with the table above and rises with the one
//!     below, a minute is flown to its end with the border back at 5.025, 5.05 and 5.10:
//!     the table below is never read past the border and the table changes at most ten
//!     times. With one border for both ways some of them stop with an error;
//! 12. between Mach 5 and the border the table below is held at Mach 5; a prediction that
//!     begins there goes on with the table in use; a flight that never met Mach 5 with the
//!     table below is the same bit for bit with every border;
//! 13. the flights for the comparison are batch 5 and number 192 of batch 6, and the usual
//!     border among the three gives the flight of the row.
//! The even cylinder of check 9 is in tools/c136_inertia.py. Checks 4 to 8 need
//! the flights and are not here. NOT covered: flaps, heat, wind, errors of the
//! air, whether the Ship can turn like this.

#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
#[path = "../support/entry_closed_batch.rs"]
mod entry_closed_batch;
#[path = "../support/entry_closed_border.rs"]
mod entry_closed_border;
#[path = "../support/entry_closed_cases.rs"]
mod entry_closed_cases;
#[path = "../support/entry_closed_causes.rs"]
mod entry_closed_causes;
#[path = "../support/entry_closed_judge.rs"]
mod entry_closed_judge;
#[path = "../support/entry_closed_moment.rs"]
mod entry_closed_moment;
#[path = "../support/entry_closed_past.rs"]
mod entry_closed_past;
#[path = "../support/entry_closed_same.rs"]
mod entry_closed_same;
#[path = "../support/entry_closed_nav.rs"]
mod entry_closed_nav;
#[path = "../support/entry_closed_room.rs"]
mod entry_closed_room;
#[path = "../support/entry_given.rs"]
mod entry_given;
#[path = "../support/entry_given_cases.rs"]
mod entry_given_cases;
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
mod entry_given_moment;

use entry_closed_room as room;
use entry_c50::{ENV, GUIDANCE_PERIOD};
use entry_closed_cases::{by_angle, by_mach, Case, ClosedWorld, Density, Errors, FILTER, FILTERED, JUDGED, LIMITS, PLANNING};
use entry_closed_judge::{Begin, Judge};
use entry_closed_past::{try_error, Past};
use entry_closed_moment::{rates, turning_moment};
use entry_given_flight::Version;
use nalgebra::{Matrix3, Rotation3, Vector3};
use starship_core::check::InputError;
use starship_core::env::earth::WGS84_A;
use starship_core::gnc::closed::ahead::{beyond, nearer_first, try_ahead, try_onward, AROUND, END, ONWARD, TARGET};
use starship_core::gnc::closed::flight::{Arrival, Given, Goal, Measured, Mission, Seen, Watch};
use starship_core::gnc::closed::nav::{self, angles_of, body_axes, fastest, Knot, Navigation, Navigator, Outage};
use starship_core::gnc::closed::orders::{Lateral, Order, MOST_RATIO};
use starship_core::gnc::closed::rules::{Draws, Drift, Last, Learning, Planning, Rules, Sensors, LAST};
use starship_core::gnc::closed::{reserve, trim, STEPS};
use starship_core::gnc::entry3d::{ellipsoid_height, FlipPoint, State3};
use starship_core::gnc::entry_any_angle::{AnyAngle, Place, Programme, Reading as Table, Shape};
use starship_core::gnc::entry_estimate::{Correction, Filter, Learned, Reader, Reading};
use starship_core::gnc::entry_body::{Border, BACK_ABOVE, TABLES_MEET};
use starship_core::gnc::entry_free::{Angles, AttitudeError, Instant, Limited, Motion, Pose};
use starship_core::gnc::entry_plan::{cycle, turns as plan_turns, From, Planner};
use starship_core::gnc::entry_room::{Moments, MOST_TRACKS};
use starship_core::gnc::entry_range::{try_search_bank, Corridor, Course, EntryAir, Reversals};
use starship_core::gnc::entry_turn::{Swing, Turn};
use std::sync::OnceLock;

fn world() -> &'static ClosedWorld {
    static WORLD: OnceLock<ClosedWorld> = OnceLock::new();
    WORLD.get_or_init(ClosedWorld::load)
}

/// The closed loop with turns in no time and everything known.
fn try_instant(mass: f64, a: &entry_given::Angles, place: Place, side: f64, goal: impl Fn(&Corridor) -> Goal, air: &dyn EntryAir) -> Result<Arrival, InputError> {
    try_instant_seen(mass, a, place, side, goal, air, STEPS, &mut ())
}

#[allow(clippy::too_many_arguments)]
fn try_instant_seen(mass: f64, a: &entry_given::Angles, place: Place, side: f64, goal: impl Fn(&Corridor) -> Goal, air: &dyn EntryAir, steps: u32, watch: &mut dyn Watch) -> Result<Arrival, InputError> {
    let (w, e) = (world(), &world().entries);
    let body = AnyAngle { tables: &w.tables, mass, place, shape: Shape::Fixed, base_pressure: 0.0, learned: Learned::NONE, border: Border::USUAL };
    let motion = |k: Learned, air| {
        let programme = Programme { body: AnyAngle { learned: k, ..body }, angles: [a.first, a.belly], belly_below: a.belly_below };
        Instant { programme, course: Course { body: &UNUSED, air, env: ENV, h_flip: e.h_flip }, room: room::instant() }
    };
    let corridor = Corridor::try_new(&e.start.r, &e.landing)?;
    let onboard = |k: Learned| motion(k, &e.nominal as &dyn EntryAir);
    let goal = goal(&corridor);
    Mission {
        onboard, model: body, model_air: &e.nominal, truth: motion(Learned::NONE, air), truth_body: body, truth_air: air, h_flip: e.h_flip, start: e.start,
        goal, corridor, side, lateral: Lateral::Smith, learning: Learning::Off, filter: FILTER, sensors: Sensors::PERFECT, seed: 1, steps, fixed_drift: None, rules: Rules::Ruling127, navigation: None, reserve: None, planning: if matches!(goal, Goal::Track(_)) { Planning::Apart } else { PLANNING },
    }
    .try_fly(watch)
}

/// `Instant` never asks it.
static UNUSED: starship_core::gnc::entry3d::Aero3 = starship_core::gnc::entry3d::Aero3 { mass: 1.0, sref: 1.0, cl: 0.0, cd: 1.0 };

fn compare_with_part_1(numbers: impl Iterator<Item = usize>) {
    let e = &world().entries;
    let cases = e.main_cases();
    std::thread::scope(|scope| {
        for i in numbers {
            let c = entry_given_cases::Case { version: Version::Second, ..cases[i * 97] };
            scope.spawn(move || {
                let old = e.try_fly(&c, &mut |_| {}).unwrap();
                let place = c.upper.map(|u| if u { 1.0 } else { 0.0 });
                let new = try_instant(e.masses[c.mass].entry, &e.programmes[c.angles], Place { above: place, below: place }, c.side, |_| Goal::Track(e.target), &e.truth).unwrap();
                assert!(new.state.r == old.state.r && new.state.v == old.state.v && new.t == old.t && new.reach == old.reach && new.reach_truth == old.reach_truth, "{c:?}");
                assert_eq!(new.reversals, old.reversals.iter().map(|r| r.t).collect::<Vec<_>>());
                assert_eq!((new.held, new.replanned, new.without_lift, new.allowed), (old.held, old.replanned, old.without_lift, old.allowed));
            });
        }
    });
}

#[test]
fn check_1_part_1_comes_back_bit_for_bit() {
    compare_with_part_1([0, 4, 9].into_iter());
}

#[test]
#[ignore = "about 3 CPU minutes; run once with the program"]
fn check_1_all_ten() {
    compare_with_part_1(0..10);
}

#[test]
fn check_2_the_estimator_follows_the_closed_form() {
    let keep = (-GUIDANCE_PERIOD / FILTER.time_constant).exp();
    // k and d with models whose axial force is small, 0 and of the other sign
    for (k, d, axial) in [(1.4, 0.2, 3.0), (0.6, -0.3, 0.0), (1.0, 0.5, -2.0), (0.75, -0.4, 1.0)] {
        let model = [20.0, axial];
        let real = [k * model[0], axial + d * model[0]];
        let mut c = Correction::NONE;
        for n in 1..=40 {
            c = FILTER.try_learn(c, GUIDANCE_PERIOD, &Reading { load: real, full: false }, model).unwrap().unwrap();
            let left = keep.powi(n);
            assert!((c.normal - (k + (1.0 - k) * left)).abs() < 1e-12 && (c.axial - d * (1.0 - left)).abs() < 1e-12, "{n}: {c:?}");
        }
        // and the corrected model is the real force
        let [cn, ca] = Correction { normal: k, axial: d, place: None }.apply(model);
        assert!((cn - real[0]).abs() < 1e-12 && (ca - real[1]).abs() < 1e-12);
    }
    let learn = |f: &Filter, r: &Reading| f.try_learn(Correction::NONE, 2.0, r, [1.0, 0.0]).unwrap();
    assert_eq!(learn(&FILTER, &Reading { load: [0.5, 0.8], full: false }), None);
    assert!(learn(&FILTER, &Reading { load: [0.6, 0.8], full: false }).is_some());
    // one axis at full scale is enough for both, judged by the reading
    let reader = Reader { quantum: 0.0, full_scale: 98.0 };
    for (real, full) in [([97.9, 1.0], false), ([98.1, 1.0], true), ([1.0, -98.1], true), ([97.9, 1.0 - 99.5], true)] {
        let reading = reader.try_read(real, [0.0; 2]).unwrap();
        assert_eq!((reading.full, learn(&FILTER, &reading).is_none()), (full, full), "{real:?}");
        assert!(reading.load.iter().all(|x| x.abs() <= 98.0));
    }
    // the error can push a reading to full scale or away from it
    assert!(reader.try_read([97.9, 0.0], [0.2, 0.0]).unwrap().full && !reader.try_read([98.1, 0.0], [-0.2, 0.0]).unwrap().full);
    assert_eq!(Reader { quantum: 0.5, ..reader }.try_read([1.2, 0.0], [0.0; 2]).unwrap().load[0], 1.0);
    assert!(FILTER.try_learn(Correction::NONE, 2.0, &Reading { load: [5.0, 0.0], full: false }, [0.0, 1.0]).is_err());
    // numbers that are none (C113)
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(reader.try_read([bad, 0.0], [0.0; 2]).is_err() && reader.try_read([1.0, 0.0], [0.0, bad]).is_err());
    }
    let turn = Turn::try_new(rest(0.0), 1.0, 0.0, 0.1).unwrap();
    assert!(turn.at(f64::NAN).angle.is_nan(), "shown, not hidden");
}

fn rest(angle: f64) -> Swing {
    Swing { angle, rate: 0.0, acceleration: 0.0 }
}

#[test]
fn check_3_a_turn_is_the_shortest_one() {
    for limit in LIMITS {
        for (from, to) in [(28.0, 90.0), (70.0, -70.0), (64.0, 62.5)] {
            let (t, way) = (Turn::try_new(rest(from), to, 10.0, limit).unwrap(), f64::abs(to - from));
            let length = 2.0 * (way / limit).sqrt();
            assert!(((t.end() - 10.0) / length - 1.0).abs() < 1e-9);
            assert!((t.at(10.0 + 0.5 * length).rate.abs() / (way * limit).sqrt() - 1.0).abs() < 1e-9);
            assert!((t.at(10.0 + 0.5 * length).angle - 0.5 * (from + to)).abs() < 1e-9);
            assert_eq!((t.at(t.end()), t.at(0.0).angle), (rest(to), from));
        }
        // from a turn that is still going on: angle and rate go on without a jump,
        // both ways, past the target, and it ends at rest
        for (rate, to) in [(1.0, 5.0), (-1.0, 5.0), (3.0, 0.1), (-2.0, -40.0), (0.5, 0.0), (0.0, 0.0)] {
            let t = Turn::try_new(Swing { angle: 0.0, rate, acceleration: 0.0 }, to, 3.0, limit).unwrap();
            assert!((t.at(3.0).rate - rate).abs() < 1e-9 && t.at(3.0).angle.abs() < 1e-9 && t.at(t.end()) == rest(to));
            let step = (t.end() - 3.0) / 1_000.0;
            for i in 0..1_000 {
                let (a, b) = (t.at(3.0 + step * f64::from(i)), t.at(3.0 + step * f64::from(i + 1)));
                let mean = 0.5 * (a.rate + b.rate);
                assert!((b.rate - a.rate).abs() <= limit * step * 1.000_001 + 1e-9, "{limit} {rate} {to}");
                assert!((b.angle - a.angle - mean * step).abs() <= limit * step * step + 1e-9, "{limit} {rate} {to}");
            }
        }
    }
    assert!(Turn::try_new(rest(0.0), 1.0, 0.0, 0.0).is_err() && Turn::try_new(rest(f64::NAN), 1.0, 0.0, 1.0).is_err());
}

fn known(c: &Case) -> Case {
    Case { onboard: c.truth, errors: Errors::None, learning: Learning::Off, ..c.clone() }
}

/// One case per programme: truth and mass change along.
fn ten() -> Vec<Case> {
    world().development().into_iter().step_by(182).collect()
}

fn across(cases: &[Case], check: impl Fn(&Case) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| while let Some(c) = cases.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                check(c);
            });
        }
    });
}

/// Flies the same orders of bank with either motion, everything known.
fn follow<M: Motion>(m: &M, start: State3, orders: &[(f64, f64)], h_flip: f64, step: f64) -> FlipPoint {
    let (mut s, mut pose, mut t) = (start, m.try_start(&start, orders[0].1).unwrap(), 0.0);
    for (i, (at, sigma)) in orders.iter().enumerate() {
        assert_eq!(t, *at);
        pose = m.try_order(pose, t, *sigma).unwrap();
        let Some((until, _)) = orders.get(i + 1) else { return m.try_predict(&s, pose, t).unwrap() };
        pose = m.try_plan_angle(&s, pose, t, GUIDANCE_PERIOD, &[]).unwrap();
        // the replay may come down before the last orders are given
        let end = m.try_predict(&s, pose, t).unwrap();
        if end.time <= until - t {
            return end;
        }
        while t < *until {
            let dt = (until - t).min(step);
            (s, pose) = m.try_step(&s, pose, t, dt, AttitudeError::default()).unwrap();
            t = if dt == until - t { *until } else { t + dt };
        }
        if ellipsoid_height(&s.r) <= h_flip {
            return end;
        }
    }
    unreachable!()
}

#[test]
fn check_3_very_fast_turns_are_turns_in_no_time() {
    let (w, e) = (world(), &world().entries);
    across(&ten(), |c| {
        let mut kept = Kept::default();
        let c = Case { limit: 1e4, ..known(c) };
        let fast = w.try_fly(&c, &mut kept).unwrap();
        let loops = try_instant(c.mass, &c.angles, c.truth, c.side, |k| Goal::Point(k.along(&e.landing)), &e.truth).unwrap();
        let body = w.body(&c, c.truth, Learned::NONE, true);
        let course = Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip };
        let (angles, belly_below) = ([c.angles.first, c.angles.belly], c.angles.belly_below);
        let mut orders = kept.orders.clone();
        orders.dedup_by_key(|o| o.0);
        let none = follow(&Instant { programme: Programme { body, angles, belly_below }, course, room: room::instant() }, e.start, &orders, e.h_flip, 0.1);
        let apart = |a: &State3, b: &State3| (a.r.normalize() - b.r.normalize()).norm() * WGS84_A;
        let gaps = [1e4, 1e6, 1e8].map(|limit| apart(&follow(&Limited { body, course, angles, belly_below, limit, room: room::limited() }, e.start, &orders, e.h_flip, 0.1).state, &none.state));
        println!("{}: same orders, 1e4, 1e6, 1e8 deg/s2: {gaps:.3?} m apart, allowed {:.1} m; 1e4 with its own guidance {:.2} m, {} and {} reversals", c.number, fast.allowed, apart(&fast.state, &loops.state), fast.reversals.len(), loops.reversals.len());
        assert!(gaps[2] < 0.1 * fast.allowed);
        // a turn lasts as 1 ÷ √a, and so goes the distance: a tenth for 100 times a.
        // Distances under 1 m are not judged by their ratio (ruling 119).
        assert!(gaps.windows(2).filter(|g| g[1] >= 1.0).all(|g| (8.0..=12.0).contains(&(g[0] / g[1]))), "{gaps:?}");
    });
}

/// Method, section 3.1, point 7: nothing planned, nothing changed.
#[test]
fn without_a_reversal_to_come_nothing_changes() {
    let (w, e) = (world(), &world().entries);
    across(&ten()[..4], |c| {
        let c = known(c);
        let body = w.body(&c, c.truth, Learned::NONE, true);
        let course = Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip };
        let (angles, belly_below) = ([c.angles.first, c.angles.belly], c.angles.belly_below);
        fn same<M: Motion>(m: &M, s: &State3, bank: f64) {
            let pose = m.try_start(s, bank).unwrap();
            let (old, new) = (m.try_predict(s, pose, 0.0).unwrap(), m.try_predict_turns(s, pose, 0.0, &[]).unwrap().flip);
            assert!(old.state.r == new.state.r && old.state.v == new.state.v && old.range == new.range && old.time == new.time);
        }
        for bank in [0.0, 0.7, -1.4] {
            same(&Limited { body, course, angles, belly_below, limit: JUDGED, room: room::limited() }, &e.start, bank);
            same(&Instant { programme: Programme { body, angles, belly_below }, course, room: room::instant() }, &e.start, bank);
        }
        // the whole flight: the same orders until neither end reaches the target any
        // more (ruling 120; the old way then orders 0 or 90 deg), or until a cycle
        // keeps the bank of the one before (ruling 121).
        let fly = |planning| {
            let mut kept = Kept::default();
            let a = w.try_fly(&Case { lateral: Lateral::NeverReverse, planning, ..c.clone() }, &mut kept).unwrap();
            assert!(a.reversals.is_empty());
            kept.orders
        };
        let (old, new) = (fly(Planning::Apart), fly(PLANNING));
        let at_an_end = |bank: f64| bank == 0.0 || bank.abs() == core::f64::consts::FRAC_PI_2;
        let ends = old.iter().position(|o| at_an_end(o.1)).unwrap_or(old.len());
        let stays = new.windows(2).position(|o| o[0].1 == o[1].1).map_or(new.len(), |i| i + 1);
        let same_until = ends.min(stays);
        println!("{}: {same_until} of {} orders the same; first at an end {ends}, first kept bank {stays}", c.number, old.len());
        assert!(old[..same_until] == new[..same_until], "{}", c.number);
        assert!(ends > 500 || c.number == 0);
    });
}

/// Method, section 3.1, point 2, on the first plan of four programmes.
#[test]
fn the_planned_times_do_what_the_rule_says() {
    let (w, e) = (world(), &world().entries);
    let corridor = Corridor::try_new(&e.start.r, &e.landing).unwrap();
    across(&ten()[..4], |c| {
        let c = known(c);
        let m = Limited { body: w.body(&c, c.truth, Learned::NONE, true), course: Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip }, angles: [c.angles.first, c.angles.belly], belly_below: c.angles.belly_below, limit: JUDGED, room: room::limited() };
        let (sigma, allowed) = (c.side * 0.9, 300.0);
        let pose = m.try_start(&e.start, sigma).unwrap();
        let plan = Reversals { allowed, left: 0 };
        let planner = Planner { motion: &m, corridor: &corridor, most: MOST_RATIO };
        let found = planner.try_times(From { state: &e.start, pose, t: 0.0, sigma, free: 0.0 }, plan, &[]).unwrap();
        let cross = |times: &[f64]| corridor.crossrange(&m.try_predict_turns(&e.start, pose, 0.0, &plan_turns(times, sigma).unwrap()).unwrap().flip.state.r);
        let (mut chi, mut left) = (cross(&[]), found.plan.unwrap().left);
        // fewer when the last ones have no time left or are no longer needed
        assert!(!found.times.is_empty() && found.times.len() <= left as usize);
        // ruling 120: when fewer were found, the last of them leaves nothing
        let cut_short = found.times.len() < left as usize;
        for i in 1..=found.times.len() {
            left = if chi.abs() < allowed || cut_short && i == found.times.len() { 1 } else { left };
            let limit = if left == 1 { 0.0 } else { chi.abs() / Reversals { allowed, left }.ratio(chi).unwrap() };
            let mut times = found.times[..i].to_vec();
            let on_the_other_side = |times: &[f64]| -cross(times) * chi.signum();
            let after = on_the_other_side(&times);
            // the search ends at 0.1 m or 1 ms, and a prediction that starts at
            // another step of its own differs by less than a metre
            assert!((after - limit).abs() < 1.0, "{} {i}: {after} m, allowed {limit} m", c.number);
            times[i - 1] -= 1.0;
            assert!(on_the_other_side(&times) > limit, "{} {i}: not the earliest", c.number);
            times[i - 1] += 1.0;
            chi = cross(&times);
            left -= 1;
        }
        // the search from an old plan finds the same
        let again = planner.try_times(From { state: &e.start, pose, t: 0.0, sigma, free: 0.0 }, plan, &found.times.iter().map(|t| t + 3.0).collect::<Vec<_>>()).unwrap();
        assert!(again.times.iter().zip(&found.times).all(|(a, b)| (a - b).abs() < 0.05), "{:?} {:?}", again.times, found.times);
    });
}

/// Ruling 120: a cycle flies one reversal; a second one before its end is planned
/// again, because the prediction refuses times that are over.
#[test]
fn two_reversals_in_one_cycle_do_not_end_the_flight() {
    let (w, e) = (world(), &world().entries);
    let corridor = Corridor::try_new(&e.start.r, &e.landing).unwrap();
    let c = known(&w.development()[560]);
    let m = Limited { body: w.body(&c, c.truth, Learned::NONE, true), course: Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip }, angles: [c.angles.first, c.angles.belly], belly_below: c.angles.belly_below, limit: JUDGED, room: room::limited() };
    let planner = Planner { motion: &m, corridor: &corridor, most: MOST_RATIO };
    let plan = |sigma: f64, times: &[f64]| planner.try_times(From { state: &e.start, pose: m.try_start(&e.start, sigma).unwrap(), t: 0.0, sigma, free: 0.0 }, Reversals { allowed: 1.0, left: 0 }, times).unwrap();
    assert!(plan(0.0, &[]).times.is_empty(), "no reversal without a bank");
    // 1 deg to the other side takes 1.6 s: two of them fit into a cycle
    let sigma = 1f64.to_radians();
    assert!(m.try_turn_time(2.0 * sigma).unwrap() < GUIDANCE_PERIOD);
    let both = [0.1, 1.8, 30.0];
    let (now, later) = cycle(&both, GUIDANCE_PERIOD).unwrap();
    assert_eq!((now, &later[..]), (Some(0.1), &both[2..]));
    let (s, pose) = m.try_step(&e.start, m.try_start(&e.start, sigma).unwrap(), 0.0, GUIDANCE_PERIOD, AttitudeError::default()).unwrap();
    assert!(m.try_predict_turns(&s, pose, GUIDANCE_PERIOD, &plan_turns(&both[1..], -sigma).unwrap()).is_err());
    assert!(m.try_predict_turns(&s, pose, GUIDANCE_PERIOD, &plan_turns(&later, -sigma).unwrap()).is_ok());
    assert_eq!(cycle(&both[2..], GUIDANCE_PERIOD).unwrap(), (None, Moments::try_from_all([30.0]).unwrap()));
    let a = w.try_fly(&c, &mut ()).unwrap();
    assert!(a.reversals.windows(2).all(|x| x[1] > x[0]), "{:?}", a.reversals);
}

/// Rulings 120 and 121: 59 development cases that were seen while the rules were
/// made, 49 flown once with the rules of ruling 120 (3 missed; seen since then), and
/// 49 more flown once after those of ruling 121 are committed. Everything known.
fn seen() -> Vec<usize> {
    let mut all: Vec<usize> = (0..1800).step_by(182).chain((5..1800).step_by(37)).collect();
    all.sort_unstable();
    all
}

fn once() -> Vec<usize> {
    (23..1800).step_by(37).collect()
}

fn once_more() -> Vec<usize> {
    (11..1800).step_by(37).collect()
}

#[test]
fn the_cases_flown_once_are_not_among_those_seen() {
    let (a, b, c) = (seen(), once(), once_more());
    assert_eq!((a.len(), b.len(), c.len()), (59, 49, 49));
    assert!(a.windows(2).all(|x| x[0] < x[1]) && b.iter().all(|n| !a.contains(n)));
    assert!(c.iter().all(|n| !a.contains(n) && !b.contains(n)));
}

/// Missed before ruling 121: the bank jumped to another one that carries as far
/// (430, 615, 1337), or a last reversal could only help and not end it (578).
#[test]
fn the_four_missed_before_ruling_121_arrive() {
    let (w, all) = (world(), world().development());
    across(&[430, 578, 615, 1337].map(|n| known(&all[n])), |c| {
        let r = w.row(c);
        let [far, allowed] = ["distance_m", "allowed_m"].map(|k| r["result"][k].as_f64().unwrap());
        assert!(far < allowed, "{}: {far} m, allowed {allowed} m", c.number);
    });
}

/// Ruling 127, section 4 item 1: with everything known, 55 and 1254 had a good plan
/// and gave it away when the reversal times were worked out anew. So did 352, which
/// batch 4 showed; it had arrived in batch 1.
#[test]
fn those_that_gave_a_good_plan_away_arrive() {
    let all = world().development();
    across(&[55, 352, 1254].map(|n| known(&all[n])), |c| {
        let far = |rules: Rules| {
            let r = world().row(&Case { rules, ..c.clone() });
            r["result"]["distance_m"].as_f64().unwrap() / r["result"]["allowed_m"].as_f64().unwrap()
        };
        let (before, now) = (far(Rules::Batch1), far(Rules::Ruling127));
        println!("{}: {before} then, {now} now (distance / allowed)", c.number);
        assert!(before > 1.0 && now < 1.0);
    });
}

/// Ruling 127, section 4 item 2: the coefficients are right above Mach 5 and at one
/// end below it. What is learned above stays there; below starts at 1 and 0.
#[test]
fn each_table_learns_its_own_correction() {
    let c = Case { errors: Errors::None, truth: Place { below: [1.0, 0.0], ..entry_closed_cases::MIDDLE }, ..world().development()[0].clone() };
    struct All(Vec<Correction>);
    impl Watch for All {
        fn measured(&mut self, m: &Measured) {
            self.0.push(m.correction);
        }
    }
    let learned = |rules: Rules| {
        let mut all = All(Vec::new());
        world().try_fly(&Case { rules, ..c.clone() }, &mut all).unwrap();
        all.0
    };
    let (then, now) = (learned(Rules::Batch1), learned(Rules::Ruling127));
    let first_below = now.iter().position(|k| (k.normal - 1.0).abs() > 0.02).unwrap();
    println!("above {:?}, first below {:?}, last {:?}, then {:?}", now[first_below - 1], now[first_below], now.last(), then.last());
    // the air of the truth is another one, so above it is not exactly 1
    assert!(now[..first_below].iter().all(|k| (k.normal - 1.0).abs() < 0.02));
    assert!((now.last().unwrap().normal - 1.0).abs() > 0.05);

    // the body reads each with its own table
    let ends = |l: Learned| {
        let body = world().body(&c, c.onboard, l, false);
        let air = &world().entries.nominal;
        let at = air.try_air(60_000.0).unwrap();
        [true, false].map(|above| body.try_coefficients(above, 70.0, 60_000.0, 5.0 * at.speed_of_sound, &at, air).unwrap())
    };
    let half = Correction { normal: 0.5, axial: 0.0, place: None };
    let (none, above, below) = (ends(Learned::NONE), ends(Learned::NONE.with(true, half)), ends(Learned::NONE.with(false, half)));
    assert!(above[0][0] == 0.5 * none[0][0] && above[1] == none[1]);
    assert!(below[1][0] == 0.5 * none[1][0] && below[0] == none[0]);
}

/// Cycles of one flight: the start of each and the end of every step of it.
struct Knots(Vec<Vec<Knot>>);
impl Knots {
    fn fly(c: &Case) -> Self {
        let mut all = Self(vec![vec![Knot { t: 0.0, state: world().entries.start, alpha: c.angles.first, bank: 0.0 }]]);
        world().try_fly(c, &mut all).unwrap();
        // the bank at the start is that of the first order; the last cycle is cut at the flip
        all.0[0][0].bank = all.0[0][1].bank;
        all.0.pop();
        all
    }
    /// (time, errors [deg] and [m], NEES) at the end of every cycle.
    fn run(&self, n: &Navigation, seed: u64) -> Vec<(f64, [f64; 5], f64)> {
        let mut nav = Navigator::try_new(n, &self.0[0][0], seed).unwrap();
        self.0.iter().map(|knots| {
            let off = nav.off(&knots[0]);
            nav.try_advance(knots, &off).unwrap();
            let last = knots.last().unwrap();
            let then = nav.off(last);
            (last.t, [then.error.alpha, then.error.bank.to_degrees(), then.sideslip.to_degrees(), (nav.seen(last.t).r - last.state.r).norm(), nav.position_sigma()], nav.nees(last).unwrap_or(0.0))
        }).collect()
    }
}
impl Watch for Knots {
    fn seen(&mut self, s: &Seen) {
        let k = Knot { t: s.t, state: s.state, alpha: s.angles.alpha.angle, bank: s.angles.bank.angle };
        self.0.last_mut().unwrap().push(k);
        if (s.t / GUIDANCE_PERIOD).fract().min(1.0 - (s.t / GUIDANCE_PERIOD).fract()) < 1e-9 {
            self.0.push(vec![k]);
        }
    }
}

/// Ruling 127, section 3: axes of the body there and back, and those of the moments.
#[test]
fn the_axes_of_the_body_are_those_of_the_moments() {
    let s = world().entries.start;
    for (alpha, bank, sideslip) in [(0.7f64, 0.4f64, 0.0f64), (1.5, -1.2, 0.02), (1.1, 1.5, -0.01)] {
        let q = body_axes(&s, alpha, bank, sideslip);
        assert!((q.to_rotation_matrix().matrix().determinant() - 1.0).abs() < 1e-12);
        for (x, y) in angles_of(&s, &q).iter().zip([alpha, bank, sideslip]) {
            assert!((x - y).abs() < 1e-12);
        }
        if sideslip == 0.0 {
            // `carried` gives the turning of the velocity on the axes of the body
            let pull = Vector3::new(3.0, -4.0, 5.0);
            let still = entry_closed_moment::carried(&s, &pull, alpha.to_degrees(), bank, 0.0);
            assert!((q.inverse() * (s.v.cross(&pull) / s.v.norm_squared()) - still).norm() < 1e-15);
        }
    }
}

/// Ruling 127, section 3: with nothing wrong the filter follows the whole flight,
/// without a fix; with the errors of the unit its errors are as large as it says
/// (NEES inside the interval of C137). With no fix from 81.4 to 21.3 km that is NOT
/// so: 25 at 800 s and 80 at 1,200 s where 17.3 is the limit. The line with a
/// hundredth of the errors was added after that was seen: with 0.1, 0.03 and 0.01 of
/// them it is 20.5, 15.5 and 14.9 at 1,200 s, so what is left out are the squares of
/// the errors, in a filter that is linear. The errors that fly are the real ones all
/// the same, and that outage is only reported.
#[test]
fn the_filter_follows_the_flight() {
    let c = known(&world().development()[143]);
    let path = Knots::fly(&c);
    let unit = world().unit;
    let still = path.run(&Navigation { unit: unit.times(0.0), attitude: 0.0, outage: Outage::RamC, fastest: fastest(JUDGED) }, 1);
    let worst = |i: usize| still.iter().map(|x| x.1[i].abs()).fold(0.0, f64::max);
    println!("nothing wrong: at most {} {} {} deg, {} m over {} s", worst(0), worst(1), worst(2), worst(3), still.last().unwrap().0);
    assert!((0..3).all(|i| worst(i) < 1e-3) && worst(3) < 5.0);

    for (name, outage, size) in [("EFT-1", Outage::Eft1, 1.0), ("RAM C", Outage::RamC, 1.0), ("RAM C, a hundredth of the errors", Outage::RamC, 0.01)] {
        const RUNS: u64 = 40;
        let next = std::sync::atomic::AtomicU64::new(0);
        let all = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= RUNS { return }
                    let one = path.run(&Navigation { unit: unit.times(size), attitude: size * nav::ATTITUDE, outage, fastest: fastest(JUDGED) }, 7_000 + i);
                    all.lock().unwrap().push(one);
                });
            }
        });
        let all = all.into_inner().unwrap();
        // five times: Bonferroni at 0.05 / 5 of the chi-square with 40 x 15, as in C137
        for t in [30.0, 186.0, 400.0, 800.0, 1_200.0] {
            let k = all[0].iter().position(|x| x.0 >= t).unwrap();
            let mean = all.iter().map(|x| x[k].2).sum::<f64>() / RUNS as f64;
            let sigma = |i: usize| (all.iter().map(|x| x[k].1[i].powi(2)).sum::<f64>() / RUNS as f64).sqrt();
            println!("{name} {t} s: NEES {mean:.2}, rms {:.3} {:.3} {:.3} deg, {:.1} m", sigma(0), sigma(1), sigma(2), sigma(3));
            assert!((12.86..17.32).contains(&mean) || name == "RAM C", "{name} {t} s: {mean}");
            // Ruling 129, section 3: NOT a pass of the filter, only against breaking it;
            // the range was set after 0.9 had been seen.
            if name == "RAM C" && t == 1_200.0 {
                let own = sigma(4);
                println!("{name} {t} s: the filter says {own:.0} m, ratio {:.3}", sigma(3) / own);
                assert!((0.7..1.4).contains(&(sigma(3) / own)), "{name}: {} m where the filter says {own}", sigma(3));
            }
        }
    }
}

/// Ruling 127, section 2: without an attitude error the new way of judging is the
/// old one; with one the end moves.
#[test]
fn the_reach_with_errors_is_the_old_one_without() {
    let w = world();
    let c = w.development()[704].clone();
    w.with_mission(&c, |m| {
        let a = m.try_fly(&mut ()).unwrap();
        let none = m.try_reach_flown(0.0, &[Past { speed: 0.0, error: AttitudeError::default() }], a.allowed).unwrap();
        let some = m.try_reach_flown(0.0, &[Past { speed: 0.0, error: AttitudeError { alpha: 1.0, bank: 0.0 } }], a.allowed).unwrap();
        println!("old {:?}, flown {none:?}, with 1 deg {some:?}, allowed {}", a.reach_truth, a.allowed);
        for i in 0..2 {
            assert!((none[i] - a.reach_truth[i]).abs() < 0.1 * a.allowed);
        }
        assert!((some[1] - none[1]).abs() > a.allowed);
    }).unwrap();
}

/// The rule of `try_error` on a flight made up by hand: faster for one cycle, slower
/// from then on.
#[test]
fn the_last_error_of_a_flight_is_not_held_for_ever() {
    let past: Vec<Past> = [100.0, 110.0, 90.0, 50.0, 10.0].iter().zip(0..).map(|(speed, i)| Past { speed: *speed, error: AttitudeError { alpha: f64::from(i), bank: 0.0 } }).collect();
    let taken = |cycle: usize, speed: f64| try_error(&past, cycle, speed).unwrap().alpha;
    // as long as there is one: the same cycle, whatever the speed
    assert_eq!([taken(0, 100.0), taken(1, 50.0), taken(3, 90.0), taken(4, 110.0)], [0.0, 1.0, 3.0, 4.0]);
    // then the last one that was as fast; and faster than all of it
    assert_eq!([taken(5, 110.0), taken(5, 90.1), taken(99, 20.0), taken(99, 5.0), taken(99, 200.0)], [1.0, 1.0, 3.0, 4.0, 1.0]);
    assert!(try_error(&[], 0, 1.0).is_err());
}

/// Two flights of batch 5 that ended without a value of cp_max on one machine and not on
/// the other, with the last bank errors that the supervisor found there (ruling 155,
/// section 2). What could be reached may not hang on that one number. In the last cycle
/// of the record it is still used, and moves the end by 24 and 39 km; held from then on,
/// as before, it moved it by 8,800 and 11,300 km. The far end of 2030 lies beyond the
/// other side of the Earth and is measured as such.
#[test]
fn what_can_be_reached_does_not_hang_on_the_last_error() {
    let all = entry_closed_border::flights(world());
    let reach = |number: usize, last: f64| {
        let (_, c) = all.iter().find(|(_, c)| c.number == number).unwrap();
        world().with_mission(c, |m| {
            let mut given = Vec::new();
            let a = m.try_fly_given(&mut (), &mut Draws::new(m.seed, false), &m.sensors, &mut given).unwrap();
            let mut past: Vec<Past> = given.iter().map(|g| Past { speed: g.speed, error: g.error }).collect();
            let seconds = GUIDANCE_PERIOD * past.len() as f64;
            [last.to_radians(), 0.0].map(|bank| {
                past.last_mut().unwrap().error.bank = bank;
                let held = try_error(&past, past.len(), 7_200.0).unwrap().bank;
                assert!(held.abs() < 2f64.to_radians(), "{number}: {held} at 7.2 km/s after {seconds} s");
                m.try_reach_flown(0.0, &past, a.allowed).unwrap()
            })
        }).unwrap()
    };
    std::thread::scope(|s| {
        for (number, last) in [(1_871, 168.0), (2_030, 120.0)] {
            let reach = &reach;
            s.spawn(move || {
                let [with, without] = reach(number, last);
                println!("{number}: {with:?}, {without:?}");
                assert!((0..2).all(|i| (with[i] - without[i]).abs() < LAST_MOVES), "{number}: {with:?} {without:?}");
                assert!(number != 2_030 || without[1] > 0.5 * AROUND, "{number}: {without:?}");
            });
        }
    });
}
const LAST_MOVES: f64 = 1e5;

/// The record of a flight holds the speed that the real Ship had at the start of every
/// cycle: by it the error is chosen once the cycles are used up (review 2027-01-02-g).
#[test]
fn the_speeds_of_the_record_are_those_of_the_ship() {
    let c = world().development()[704].clone();
    world().with_mission(&c, |m| {
        let (mut flown, mut given) = (Knots(vec![vec![]]), Vec::new());
        m.try_fly_given(&mut flown, &mut Draws::new(m.seed, false), &m.sensors, &mut given).unwrap();
        // every list but the first begins with the end of a cycle, where the next one starts
        let starts: Vec<f64> = std::iter::once(m.start.v.norm()).chain(flown.0[1..].iter().map(|k| k[0].state.v.norm())).collect();
        assert!(given.len() > 100 && starts.len() == given.len(), "{} and {}", given.len(), starts.len());
        for (k, (g, v)) in given.iter().zip(&starts).enumerate() {
            assert_eq!(g.speed.to_bits(), v.to_bits(), "cycle {k}");
        }
    }).unwrap();
}

/// Ruling 155, section 5 item 1, on a circle cut by hand: the two cuts, the target
/// that really is 10,200 km behind, and no number near a cut.
#[test]
fn an_end_beyond_the_other_side_of_the_earth_is_the_farther_one() {
    let at = |way: f64| nalgebra::Vector3::new((way / WGS84_A).cos(), (way / WGS84_A).sin(), 0.0);
    let line = Corridor::try_new(&at(0.0), &at(1e6)).unwrap();
    for way in [0.0, 5.0e6, 19.9e6, 20.1e6, 23.564e6, 36.9e6] {
        beyond();
        assert!((try_ahead(&line, &at(way), END).unwrap() - way).abs() < 0.01, "{way}");
        assert_eq!(beyond(), way > 0.5 * AROUND);
    }
    assert!((line.along(&at(23.564e6)) + 16.511e6).abs() < 1e3, "as before the repair");
    for way in [-10.2e6, 7.0e6, 21.0e6] {
        assert!((try_ahead(&line, &at(way), ONWARD).unwrap() - way).abs() < 0.01, "{way}");
    }
    for (way, behind) in [(-1.1e6, END), (-2.9e6, END), (37.5e6, END), (24.5e6, ONWARD), (-14.5e6, ONWARD)] {
        assert!(try_ahead(&line, &at(way), behind).is_err(), "{way}");
    }
    assert_eq!([nearer_first([7.0e6, 5.0e6]), nearer_first([6.1e6, 23.1e6])], [[5.0e6, 7.0e6], [6.1e6, 23.1e6]]);
}

/// Review 2027-01-02-m, section 3: seen from the Ship the target can be farther behind it
/// than any end, and an end beyond the other side is still one ahead.
#[test]
fn a_target_far_behind_the_ship_stays_behind_it() {
    let at = |way: f64| nalgebra::Vector3::new((way / WGS84_A).cos(), (way / WGS84_A).sin(), 0.0);
    let line = Corridor::try_new(&at(0.0), &at(1e6)).unwrap();
    for way in [-16.044e6, -15.6e6, -14.44e6, -10.2e6, 7.0e6, 17.9e6] {
        assert!((try_ahead(&line, &at(way), TARGET).unwrap() - way).abs() < 0.01, "{way}");
    }
    assert!(try_ahead(&line, &at(-18.1e6), TARGET).is_err());
    // with the cut of the ends: no number, and a wrong one
    assert!(try_ahead(&line, &at(-15.6e6), ONWARD).is_err());
    assert!(try_ahead(&line, &at(-16.044e6), ONWARD).unwrap() > 24.0e6);
}

/// Review 2027-01-02-n, section 4: one prediction more than there is room for is an error
/// with its name, in the guidance too; nothing is left out. With a place free again the
/// numbers are those of before.
#[test]
fn a_prediction_without_room_is_an_error() {
    let full = Err(InputError::OutOfDomain("room for another prediction"));
    let c = world().development()[704].clone();
    world().with_mission(&c, |m| {
        let pose = m.truth.try_start(&m.start, 0.5).unwrap();
        let one = || m.truth.try_predict_turns(&m.start, pose, 0.0, &[]);
        let first = one().unwrap();
        let mut kept: Vec<_> = (1..MOST_TRACKS).map(|_| one().unwrap()).collect();
        assert_eq!(one().map(|_| ()), full);
        assert_eq!(m.try_fly(&mut ()).map(|_| ()), full);
        kept.pop();
        let again = one().unwrap();
        assert!(again.flip.state.r == first.flip.state.r && again.track.len() == first.track.len());
    })
    .unwrap();
    assert_eq!(entry_closed_room::limited().left(), MOST_TRACKS);
}

/// The same through the reserve: number 8 kept at 0 deg of bank down to Mach 5 has flown
/// 14,440 km and more past the target (one of the starts of
/// `the_places_that_change_cover_the_common_range`).
#[test]
fn the_reserve_takes_a_target_far_behind_the_ship() {
    let (place, shape) = by_mach()[1].clone();
    let c = Case { truth: place, shape, errors: Errors::None, rules: LAST, ..world().development()[8].clone() };
    let [_, _, both, allowed] = world().with_mission(&c, |m| m.try_common_not_covered(0.0, Begin::Mach5, 0.0)).unwrap().unwrap();
    assert!(both <= 0.1 * allowed, "{both} of {allowed}");
}

/// Ruling 155, section 5 item 1: the bank for a target between the two ends when the
/// farther one is beyond the other side of the Earth, as the guidance looks for it. Taken
/// as `Corridor::along` gives it, there was none.
#[test]
fn the_guidance_finds_a_bank_when_an_end_is_beyond_the_other_side() {
    let at = |way: f64| nalgebra::Vector3::new((way / WGS84_A).cos(), (way / WGS84_A).sin(), 0.0);
    let line = Corridor::try_new(&at(0.0), &at(1e6)).unwrap();
    // 90 deg of bank carries 6,100 km, 0 deg 23,100 km (number 2,051)
    let way = |bank: f64| 6.1e6 + 17.0e6 * bank.cos();
    let target = 7.4e6;
    let before = try_search_bank(1.0, target, &|bank| Ok(line.along(&at(way(bank))))).unwrap();
    assert!(before.reach[1] < target && (way(before.sigma) - target).abs() > 1e6, "{before:?}");
    let now = try_search_bank(1.0, target, &|bank| try_ahead(&line, &at(way(bank)), END)).unwrap();
    assert!((way(now.sigma) - target).abs() < 1.0 && now.reach[0] < target && target < now.reach[1], "{now:?}");
}

/// The same in flight: a flight of batch 5 whose guidance looked beyond the other side
/// in some cycles counts them, arrives, and its target lies between the ends.
#[test]
fn a_flight_counts_the_cycles_that_look_beyond_the_other_side() {
    let all = entry_closed_border::flights(world());
    let flown = |number: usize| {
        let (_, c) = all.iter().find(|(set, c)| c.number == number && set == "new: changes with Mach").unwrap();
        world().arrival(&world().try_fly(c, &mut ()).unwrap())
    };
    let [some, none] = [3_348, 4_649].map(|n| flown(n));
    println!("{some}\n{none}");
    assert!(some["cycles_looking_beyond_half_the_earth"].as_u64().unwrap() > 0 && none["cycles_looking_beyond_half_the_earth"] == 0);
    assert!(some["distance_m"].as_f64().unwrap() < some["allowed_m"].as_f64().unwrap());
    for a in [some, none] {
        assert!(a["within_reach"] == "yes" && a["reach_m"]["truth"][1].as_f64().unwrap() > 0.5 * AROUND);
    }
}

/// Ruling 127, section 5 item 3 and section 6.
#[test]
fn the_new_batches_are_those_of_ruling_127() {
    let w = world();
    let opposite = w.opposite();
    assert!(opposite.len() == 800 && opposite.iter().enumerate().all(|(i, c)| c.number == 1_800 + i));
    assert!(opposite.iter().all(|c| (0..2).all(|k| c.truth.above[k] + c.truth.below[k] == 1.0 && c.truth.above[k].fract() == 0.0)));
    let [judged, reported] = entry_closed_batch::after_ruling_127(w);
    assert_eq!([judged.len(), reported.len()], [328 + 81 + 132 + 266 + 89 + 171 + 57 + 27 + 9, 5 * (164 + 89) + 4 * 81]);
    let keys: std::collections::BTreeSet<_> = judged.iter().chain(&reported).map(|(set, c)| (set.clone(), c.number)).collect();
    assert_eq!(keys.len(), judged.len() + reported.len());
    assert!(judged.iter().all(|x| x.1.errors == FILTERED && x.1.rules == LAST && x.1.limit == JUDGED && x.1.density == Density::Nominal));
    // the version that is not judged is only reported (ruling 135, section 3)
    assert!(reported.iter().all(|x| x.1.rules == Rules::Last(Last { place: !x.0.ends_with("learned the old way"), trim: x.0 != "new: without the trim", late: true })));
    // none of batch 1; fifteen were flown before with everything known
    let seen: Vec<usize> = entry_closed_batch::batches(w)[0].iter().map(|x| x.1.number).chain(seen()).chain(once()).chain(once_more()).collect();
    let again: std::collections::BTreeSet<_> = judged.iter().filter(|x| x.0 != "new: more of the product").map(|x| x.1.number).filter(|n| seen.contains(n)).collect();
    assert_eq!(again.into_iter().collect::<Vec<_>>(), [5, 60, 159, 412, 467, 566, 819, 874, 973, 1226, 1281, 1380, 1633, 1688, 1787]);
    let numbers = |set: &str| judged.iter().filter(|x| x.0 == set).map(|x| x.1.number).collect::<Vec<_>>();
    let more = numbers("new: more of the product");
    assert!(more.len() == 81 && more.iter().all(|n| n % 11 == 8));
    let again: Vec<usize> = more.iter().copied().filter(|n| seen.contains(n)).collect();
    assert_eq!(again, [85, 393, 492, 745, 800, 1152, 1713]);
    let more = numbers("new: more opposite of the product");
    assert!(more.len() == 132 && more.iter().all(|n| (n - 1_803) % 3 == 0));
    // five programmes are the product's (ruling 134, section 7)
    let product: Vec<bool> = (0..10).map(|p| entry_closed_batch::of_the_product(&w.development()[2 * p])).collect();
    assert_eq!(product, [true, false, true, false, true, false, true, false, true, false]);
    assert_eq!(["new: table", "new: more of the product", "new: opposite", "new: more opposite of the product"].map(|s| judged.iter().filter(|x| x.0 == s && entry_closed_batch::of_the_product(&x.1)).count()), [82, 81, 133, 132]);
    assert_eq!(numbers("new: table"), (5..1_800).step_by(11).collect::<Vec<_>>());
    assert_eq!(numbers("new: table, half step"), numbers("new: table"));
    assert_eq!(numbers("new: opposite"), (1_802..2_600).step_by(3).collect::<Vec<_>>());
    assert_eq!(numbers("new: opposite, half step"), (1_802..2_600).step_by(9).collect::<Vec<_>>());
    // all kinds are among them
    for set in ["new: table", "new: opposite"] {
        let some: Vec<&Case> = judged.iter().filter(|x| x.0 == set).map(|x| &x.1).collect();
        for (side, programme) in [1.0, -1.0].into_iter().flat_map(|s| (0..10).map(move |p| (s, p))) {
            assert!(some.iter().any(|c| c.side == side && c.angles == w.entries.programmes[programme]), "{set}");
        }
    }
}

/// Ruling 146, section 2, and C136_place_method.md, sections 3, 7 and 8.
#[test]
fn the_places_that_change_are_those_of_ruling_146() {
    let w = world();
    let (mach, angle) = (w.changing_with_mach(), w.changing_with_angle());
    assert!(mach.len() == 2_400 && mach.iter().enumerate().all(|(i, c)| c.number == 2_600 + i));
    assert!(angle.len() == 80 && angle.iter().enumerate().all(|(i, c)| c.number == 5_000 + i));
    assert!(angle.iter().all(|c| (c.angles.first, c.angles.belly, c.angles.belly_below) == (38.0, 62.5, 1.2)));
    let [judged, _] = entry_closed_batch::after_ruling_127(w);
    let numbers = |set: &str| judged.iter().filter(|x| x.0 == set).map(|x| x.1.number).collect::<Vec<_>>();
    let product: Vec<usize> = mach.iter().filter(|c| entry_closed_batch::of_the_product(c)).map(|c| c.number).collect();
    assert_eq!(numbers("new: changes with Mach"), product.iter().copied().skip(3).step_by(7).collect::<Vec<_>>());
    assert_eq!(numbers("new: changes with the angle"), (5_000..5_080).step_by(3).collect::<Vec<_>>());
    assert_eq!(["new: changes with Mach", "new: changes with Mach, half step", "new: changes with the angle", "new: changes with the angle, half step"].map(|s| numbers(s).len()), [171, 57, 27, 9]);
    let faults = entry_closed_batch::changing_for_faults(w);
    assert_eq!(faults.len(), 25 + 6);
    assert!(faults.iter().all(|c| judged.iter().all(|x| x.1.number != c.number)));
    println!("{:?}", faults.iter().map(|c| c.number).collect::<Vec<_>>());
    // every shape, mass, programme and side is among the judged
    let some: Vec<&Case> = judged.iter().filter(|x| x.0 == "new: changes with Mach").map(|x| &x.1).collect();
    assert!(by_mach().iter().all(|(_, s)| some.iter().any(|c| c.shape == *s)));
    assert!(w.masses().iter().all(|m| some.iter().any(|c| c.mass == *m)) && [1.0, -1.0].iter().all(|s| some.iter().any(|c| c.side == *s)));
}

/// Check 2: with sensors without errors the place learned is the real one.
#[test]
fn the_place_learned_is_the_real_one() {
    struct Places(Vec<(f64, [f64; 2])>);
    impl Watch for Places {
        fn measured(&mut self, m: &Measured) {
            if m.learned {
                self.0.push((m.t, m.correction.place.unwrap()));
            }
        }
    }
    let all = world().development();
    let cases: Vec<Case> = [0usize, 440, 704, 781].iter().map(|n| Case { errors: Errors::None, rules: LAST, ..all[*n].clone() }).collect();
    across(&cases, |c| {
        let mut seen = Places(Vec::new());
        world().try_fly(c, &mut seen).unwrap();
        // ten time constants of learning above Mach 5, and the last reading under it
        for (at, real) in [(25, c.truth.above), (seen.0.len() - 1, c.truth.below)] {
            let (t, place) = seen.0[at];
            assert!((0..2).all(|k| (place[k] - real[k]).abs() < 1e-3), "{} at {t} s: {place:?} {real:?}", c.number);
        }
    });
}

/// Check 3: what lies past an end comes back at the point of the reading; the sign of
/// the axial force counts; no width is an error.
#[test]
fn past_an_end_the_reading_itself_comes_back() {
    let at_once = Filter { time_constant: 1e-3, threshold: 0.0 };
    let ends = [[6.0, 10.0], [-0.5, 1.5]];
    for load in [[7.0, 0.25], [12.0, 2.5], [5.0, -1.0], [12.0, -0.4], [5.0, 3.0]] {
        let c = at_once.try_learn_place(Correction::NONE, [0.5; 2], 2.0, &Reading { load, full: false }, ends).unwrap().unwrap();
        let place = c.place_or([0.5; 2]);
        let model: [f64; 2] = std::array::from_fn(|k| ends[k][0] + place[k] * (ends[k][1] - ends[k][0]));
        let back = c.apply(model);
        assert!((0..2).all(|k| (back[k] - load[k]).abs() <= 1e-9 * load[k].abs()), "{load:?}: {back:?}");
        assert!(place.iter().all(|p| (0.0..=1.0).contains(p)));
    }
    let learn = |ends, load| FILTER.try_learn_place(Correction::NONE, [0.5; 2], 2.0, &Reading { load, full: false }, ends);
    // one reading of the filter: its share of the way from the middle
    let keep = (-2.0f64 / 5.0).exp();
    let place = learn(ends, [6.0, 1.5]).unwrap().unwrap().place.unwrap();
    assert!((place[0] - 0.5 * keep).abs() < 1e-12 && (place[1] - (0.5 * keep + 1.0 - keep)).abs() < 1e-12);
    assert!(learn([[6.0, 6.0], [0.0, 1.0]], [6.0, 0.0]).is_err() && learn([[6.0, 7.0], [1.0, 1.0]], [6.0, 0.0]).is_err());
    assert!(learn([[f64::NAN, 7.0], [0.0, 1.0]], [6.0, 0.0]).is_err() && learn(ends, [f64::NAN, 0.0]).is_err());
    assert_eq!(learn(ends, [0.5, 0.5]).unwrap(), None);
}

/// Check 4: every shape stays between the ends, has its nodes where it says, and goes on.
#[test]
fn the_places_that_change_stay_in_the_table() {
    let angles = entry_given::Angles { first: 38.0, belly: 62.5, belly_below: 1.2 };
    for (place, shape) in by_mach().into_iter().chain(by_angle(&angles)) {
        let at = |mach: f64, alpha: f64| shape.place(place.below, mach, alpha);
        for i in 0..=480 {
            let (mach, alpha) = (0.2 + 0.01 * f64::from(i), 30.0 + 0.125 * f64::from(i));
            assert!(at(mach, 62.5).iter().chain(&at(1.0, alpha)).all(|x| (0.0..=1.0).contains(x)), "{shape:?} {mach} {alpha}");
        }
        match shape {
            Shape::ByMach(nodes) => {
                assert_eq!([at(5.0, 62.5), at(1.2, 62.5), at(0.4, 62.5), at(0.2, 62.5)], [nodes[0], nodes[1], nodes[2], nodes[2]]);
                let middle = at((5.0f64 * 1.2).sqrt(), 38.0);
                assert!((0..2).all(|k| (middle[k] - 0.5 * (nodes[0][k] + nodes[1][k])).abs() < 1e-12));
                assert_eq!(place.above, nodes[0].map(|x| 1.0 - x));
            }
            Shape::ByAngle([(_, first), (_, belly)]) => {
                assert_eq!([at(3.0, 38.0), at(0.5, 62.5), at(3.0, 35.0), at(0.5, 65.5)], [first, belly, first, belly]);
                assert!(place.above == belly && (0..2).all(|k| first[k] + belly[k] == 1.0));
            }
            Shape::Fixed | Shape::OnceAt(..) => panic!("not a real place that changes"),
        }
    }
}

/// Check 6: the trim stays on its side, also over a 0, unless the other one is clearly better.
#[test]
fn the_trim_stays_on_its_side() {
    use trim::{try_staying, Stay, MOST};
    // the end at 90 deg of bank lies `far` past the target; each side brings it nearer by its own share
    let from = |last: f64, side: f64, [minus, plus]: [f64; 2], far: f64| {
        let past = |by: f64, bank: f64| Ok(if bank == 0.0 { 900.0 } else { far - if by < 0.0 { -by / MOST * minus } else { by / MOST * plus } });
        try_staying(last, Stay { side, unless: 30.0 }, &past).unwrap()
    };
    // both as good: the side of before, whichever it was, and with a 0 in between
    for side in [-1.0, 1.0] {
        assert_eq!([from(side * MOST, side, [20.0, 20.0], 80.0), from(0.0, side, [20.0, 20.0], 80.0)], [side * MOST; 2]);
        assert!(from(0.0, side, [100.0, 100.0], 80.0) * side > 2.0);
    }
    // better by 25 m of the 30: stays; by 60 m: changes
    assert_eq!([from(0.0, 1.0, [45.0, 20.0], 80.0), from(0.0, 1.0, [80.0, 20.0], 90.0)], [MOST, -MOST]);
    // no side yet: the free choice; the target between the ends: none at all
    assert_eq!([from(0.0, 0.0, [45.0, 20.0], 80.0), from(0.0, 1.0, [20.0, 20.0], -10.0)], [-MOST, 0.0]);
    // +3, 0, -3 in the log is one change
    let log = [3.0, 0.0, 3.0, 0.0, -3.0, 0.0].iter().fold(trim::Log::default(), |l, by| l.with(*by));
    assert_eq!((log.side, log.changes, log.cycles), (-1.0, 1, 3));
}

/// Check 1: with a table that changes neither with the Mach number nor with the angle of
/// attack the place and the two corrections say the same. With the angle left in, 297 (38
/// to 62.5 deg) ends 0.71 of the allowed distance apart: what is learned at 38 deg is
/// carried to the belly in another way.
#[test]
#[ignore = "twenty-four flights: with the seen ones on GitHub"]
fn without_a_change_of_the_table_both_ways_to_learn_arrive_together() {
    use starship_core::aero::belly_range::{BellyRange, Row};
    use starship_core::aero::table::CoeffTable;
    const MACHS: [f64; 2] = [0.2, 5.0];
    let angles: Vec<f64> = (0..=24).map(|i| 30.0 + 2.5 * f64::from(i)).collect();
    let axial = world().tables.axial_at_zero.eval(&[2.0]).unwrap();
    let without = |angle_too: bool| {
        let mut flat = ClosedWorld::load();
        let row = |alpha: &f64| world().tables.belly.try_at(if angle_too { 62.5 } else { *alpha }, 2.0, 1e7).unwrap();
        let rows: Vec<Row> = MACHS.iter().flat_map(|_| angles.iter().map(row)).collect();
        flat.tables.belly = BellyRange::try_new(MACHS.to_vec(), angles.clone(), [rows.clone(), rows.clone(), rows]).unwrap();
        flat.tables.axial_at_zero = CoeffTable::new(vec![MACHS.to_vec()], vec![axial; 2]);
        flat
    };
    let (flat, flat_in_mach) = (without(true), without(false));
    let all = world().development();
    let cases: Vec<Case> = [253usize, 440, 704, 1540, 1441, 297].iter().map(|n| Case { errors: FILTERED, ..all[*n].clone() }).collect();
    across(&cases, |c| {
        let fly = |w: &ClosedWorld, place: bool| {
            let a = w.try_fly(&Case { rules: Rules::Last(Last { place, trim: true, late: true }), ..c.clone() }, &mut ()).unwrap();
            (a.state.r, a.allowed)
        };
        // only listed (ruling 147, section 4): the table still changes with the angle
        let ((new, allowed), (old, _)) = (fly(&flat_in_mach, true), fly(&flat_in_mach, false));
        println!("{} ({:?} deg / {}): {:.3} of the allowed distance apart, the table still changes with the angle", c.number, c.angles.first, c.angles.belly_below, (new - old).norm() / allowed);
        let ((new, allowed), (old, _)) = (fly(&flat, true), fly(&flat, false));
        println!("{}: {:.3} of the allowed distance apart", c.number, (new - old).norm() / allowed);
        assert!((new - old).norm() < 0.1 * allowed, "{}", c.number);
    });
}

/// Check 5 (rulings 146, section 3 item 1, and 147): the supervisor had worked numbers out
/// before this way of asking was fixed, and M was put right after it had failed here.
#[test]
#[ignore = "thousands of places to start from: with the seen flights on GitHub"]
fn the_places_that_change_cover_the_common_range() {
    let w = world();
    let plain: Vec<Case> = w.development().into_iter().take(200).filter(|c| c.side > 0.0 && entry_closed_batch::of_the_product(c)).collect();
    assert_eq!(plain.len(), 50);
    let most = std::sync::Mutex::new(std::collections::BTreeMap::new());
    across(&plain, |c| {
        let late = c.angles.belly_below < 5.0;
        let mut shapes: Vec<(&str, Place, Shape)> = by_mach().into_iter().map(|(p, s)| ("Mach", p, s)).collect();
        if late && c.angles.first == 38.0 {
            shapes.extend(by_angle(&c.angles).into_iter().map(|(p, s)| ("angle", p, s)));
        }
        for (kind, place, shape) in shapes {
            // above Mach 5 what the shape says, and only listed both ends
            let above = [("its own", place.above), ("lower", [0.0; 2]), ("upper", [1.0; 2])];
            for ((name, above), bank) in above.into_iter().flat_map(|u| [0.0f64, 45.0, 90.0].map(|b| (u, b))) {
                let real = Case { truth: Place { above, ..place }, shape, errors: Errors::None, rules: LAST, ..c.clone() };
                for (begin, wait) in if late { vec![(Begin::Turn, 0.0), (Begin::Turn, 15.0), (Begin::Belly, 0.0), (Begin::Mach5, 0.0)] } else { vec![(Begin::Mach5, 0.0)] } {
                    let [early, last, both, allowed] = w.with_mission(&real, |m| m.try_common_not_covered(bank.to_radians(), begin, wait)).unwrap().unwrap();
                    let judged = name == "its own" && wait == 0.0 && begin == if late { Begin::Turn } else { Begin::Mach5 };
                    let key = format!("{}/{} {kind} from {begin:?} after {wait} s, above {name}", c.angles.first, c.angles.belly_below);
                    let mut all = most.lock().unwrap();
                    let worst = all.entry((!judged, key)).or_insert([f64::NEG_INFINITY; 3]);
                    *worst = [early, last, both].map(|x| x / allowed).iter().zip(*worst).map(|(a, b)| a.max(b)).collect::<Vec<_>>().try_into().unwrap();
                }
            }
        }
    });
    let most = most.into_inner().unwrap();
    for ((listed, key), [early, last, both]) in &most {
        println!("{} {key}: {both:.3} of the allowed distance (early {early:.3}, late {last:.3})", if *listed { "only listed" } else { "judged" });
    }
    assert!(most.iter().all(|((listed, _), worst)| *listed || worst[2] <= 0.1));
}

/// Ruling 147, section 4: where the belly is turned to at Mach 5 the reserve for the change
/// is never asked, so the flight is the same bit for bit; and when what was learned is
/// just one of the corners, that corner is the same early and late.
#[test]
#[ignore = "six flights and eight sets of landings: with the seen flights on GitHub"]
fn the_late_change_only_counts_where_there_is_one() {
    let (w, all) = (world(), world().development());
    let early = Rules::Last(Last { place: true, trim: true, late: false });
    let cases: Vec<Case> = [440usize, 1540, 253].iter().map(|n| Case { errors: FILTERED, rules: LAST, ..all[*n].clone() }).collect();
    assert!(cases.iter().all(|c| c.angles.belly_below == 5.0));
    across(&cases, |c| {
        let [a, b] = [LAST, early].map(|rules| w.try_fly(&Case { rules, ..c.clone() }, &mut ()).unwrap());
        assert!(a.state.r == b.state.r && a.state.v == b.state.v && a.t == b.t && a.reversals == b.reversals, "{}", c.number);
    });
    let ends = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
    for (number, place) in [297usize, 704].into_iter().flat_map(|n| ends.map(|p| (n, p))) {
        let c = Case { truth: Place { above: place, below: place }, errors: Errors::None, rules: LAST, ..all[number].clone() };
        assert_eq!(c.angles.belly_below, 1.2);
        let spans = w.with_mission(&c, |m| m.try_spans_before_the_turn(0.5)).unwrap().unwrap();
        let i = ends.iter().position(|e| *e == place).unwrap();
        assert!(spans.len() == 8 && spans[i] == spans[4 + i], "{number} {place:?}: {:?} {:?}", spans[i], spans[4 + i]);
        assert!((0..4).any(|k| k != i && spans[k] != spans[4 + k]));
    }
}

/// Another density is another air for the real Ship only.
#[test]
fn the_real_density_changes_by_the_registered_sigma() {
    use starship_core::gnc::entry_range::EntryAir;
    let usual = &world().entries.truth;
    let [less, more] = [-1.0, 1.0].map(entry_given_cases::real_air);
    for h in [1_000.0, 20_000.0, 60_000.0] {
        let [l, u, m] = [&less, usual, &more].map(|a| a.try_air(h).unwrap());
        assert!(l.density < u.density && u.density < m.density && ((l.density + m.density) / u.density - 2.0).abs() < 1e-9);
        assert_eq!([l.speed_of_sound, m.speed_of_sound], [u.speed_of_sound; 2]);
        println!("{h} m: {:+.2} %", 100.0 * (m.density / u.density - 1.0));
    }
}

/// C136_LIST is `seen`, `once` or `once_more`; C136_OUT must be a new file.
#[test]
#[ignore = "writes a file for the review; `once_more` only after the commit of the rules"]
fn flights_with_everything_known() {
    let (out, list) = (from_environment("C136_OUT"), from_environment("C136_LIST"));
    assert!(!std::path::Path::new(&out).exists(), "{out} exists: not overwritten");
    let numbers = match list.as_str() { "seen" => seen(), "once" => once(), "once_more" => once_more(), _ => panic!("C136_LIST: {list}") };
    let (w, all) = (world(), world().development());
    let cases: Vec<Case> = numbers.iter().map(|n| known(&all[*n])).collect();
    let rows = std::sync::Mutex::new(Vec::new());
    across(&cases, |c| {
        let begun = std::time::Instant::now();
        let mut row = w.row(c);
        row["seconds"] = begun.elapsed().as_secs_f64().into();
        row["number"] = c.number.into();
        rows.lock().unwrap().push(row);
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| r["number"].as_u64());
    let file = serde_json::json!({ "label": "simulated, not validated; everything known to the guidance", "commit": from_environment("C136_COMMIT"), "list": list, "rows": rows });
    std::fs::write(out, serde_json::to_string(&file).unwrap()).unwrap();
}

/// The turn of the bank that starts with every order: [from, to, seconds].
fn turns(orders: &[(f64, f64)], limit: f64) -> Vec<[f64; 3]> {
    let mut now = Turn::try_still(orders[0].1).unwrap();
    orders.iter().map(|(t, sigma)| {
        let from = now.at(*t);
        now = Turn::try_new(from, *sigma, *t, limit.to_radians()).unwrap();
        [from.angle, *sigma, now.end() - t]
    }).collect()
}

/// For the supervisor (12/28-a): the ten flights of check 3 in detail, with the
/// step halved. C136_OUT must be a new file.
#[test]
#[ignore = "writes a file for the review"]
fn check_3_in_detail() {
    const FAST: f64 = 1e4;
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    assert!(!std::path::Path::new(&out).exists(), "{out} exists: not overwritten");
    let (w, e) = (world(), &world().entries);
    let rows = std::sync::Mutex::new(Vec::new());
    across(&ten(), |c| {
        let fly = |fast: bool, steps: u32| {
            let mut kept = Kept::default();
            let c = Case { limit: FAST, steps, ..known(c) };
            let a = if fast { w.try_fly(&c, &mut kept) } else { try_instant_seen(c.mass, &c.angles, c.truth, c.side, |k| Goal::Point(k.along(&e.landing)), &e.truth, steps, &mut kept) }.unwrap();
            (a, kept.orders)
        };
        let body = w.body(c, c.truth, Learned::NONE, true);
        let course = Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip };
        let (angles, belly_below) = ([c.angles.first, c.angles.belly], c.angles.belly_below);
        let apart = |a: &State3, b: &State3| (a.r.normalize() - b.r.normalize()).norm() * WGS84_A;
        let flown = [(true, STEPS), (true, 2 * STEPS), (false, STEPS), (false, 2 * STEPS)].map(|(f, n)| fly(f, n));
        let mut same = flown[0].1.clone();
        same.dedup_by_key(|o| o.0);
        let again = |fast: bool, step: f64| if fast { follow(&Limited { body, course, angles, belly_below, limit: FAST, room: room::limited() }, e.start, &same, e.h_flip, step) } else { follow(&Instant { programme: Programme { body, angles, belly_below }, course, room: room::instant() }, e.start, &same, e.h_flip, step) }.state;
        let replay = [again(true, 0.1), again(true, 0.05), again(false, 0.1), again(false, 0.05)];
        let ends = [&flown[0].0.state, &flown[1].0.state, &flown[2].0.state, &flown[3].0.state];
        let pairs = |s: [&State3; 4]| serde_json::json!({ "fast_minus_instant": apart(s[0], s[2]), "fast_minus_instant_half_step": apart(s[1], s[3]), "fast_step_halved": apart(s[0], s[1]), "instant_step_halved": apart(s[2], s[3]) });
        let row = serde_json::json!({
            "number": c.number, "angles": format!("{:?}", c.angles), "mass_kg": c.mass, "ends": flown.iter().map(|f| w.arrival(&f.0)).collect::<Vec<_>>(), "allowed_m": flown[0].0.allowed, "order_of_flights": ["fast", "fast, half step", "instant", "instant, half step"],
            "own_guidance_m": pairs(ends), "same_orders_m": pairs([&replay[0], &replay[1], &replay[2], &replay[3]]),
            "orders_t_s_bank_rad": flown.iter().map(|f| &f.1).collect::<Vec<_>>(), "reversals_s": flown.iter().map(|f| &f.0.reversals).collect::<Vec<_>>(),
            "fast_turns_from_to_rad_seconds": turns(&same, FAST),
        });
        rows.lock().unwrap().push(row);
    });
    std::fs::write(out, serde_json::to_string(&*rows.lock().unwrap()).unwrap()).unwrap();
}

/// Ruling 117: a trial never ends the flight, and only trials read a table where
/// it does not hold.
#[test]
fn the_first_prediction_has_a_result_for_every_programme() {
    let (w, e) = (world(), &world().entries);
    let cells: Vec<(Case, f64, f64)> = w.development()[..20].iter().step_by(2)
        .flat_map(|c| LIMITS.into_iter().flat_map(move |limit| [0.0, 45.0, 90.0].map(|bank| (c.clone(), limit, bank)))).collect();
    let late = std::sync::Mutex::new(Vec::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| while let Some((c, limit, bank)) = cells.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let body = w.body(c, c.truth, Learned::NONE, true);
                let m = Limited { body, course: Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip }, angles: [c.angles.first, c.angles.belly], belly_below: c.angles.belly_below, limit: *limit, room: room::limited() };
                let pose = m.try_start(&e.start, bank.to_radians()).unwrap();
                let flip = m.try_predict(&e.start, pose, 0.0).unwrap_or_else(|x| panic!("{:?} {limit} {bank}: {x:?}", c.angles));
                assert!((ellipsoid_height(&flip.state.r) - e.h_flip).abs() < 1.0);
                if m.try_too_late(&e.start, pose, 0.0).unwrap() {
                    late.lock().unwrap().push(format!("{:?}, {limit} deg/s2, bank {bank}", c.angles));
                }
            });
        }
    });
    let late = late.into_inner().unwrap();
    println!("{} cells, too late to turn before Mach 5: {late:?}", cells.len());
    assert!(cells.len() == 180 && late.is_empty(), "{late:?}");
}

#[test]
fn only_trials_read_a_table_where_it_does_not_hold() {
    let (w, e) = (world(), &world().entries);
    let c = &w.development()[0];
    let body = w.body(c, c.truth, Learned::NONE, true);
    let air: &dyn EntryAir = &e.truth;
    let (h, at) = (40e3, air.try_air(40e3).unwrap());
    let read = |r, above, alpha, mach: f64| body.try_read(r, above, alpha, h, mach * at.speed_of_sound, &at, air);
    // below Mach 5 at 28 deg: an error in flight, the first angle in a trial
    assert!(read(Table::Strict, false, 28.0, 4.9).is_err() && read(Table::Trial, false, 28.0, 4.9).is_ok());
    for alpha in [30.0, 45.0, 90.0] {
        let (a, b) = (read(Table::Strict, false, alpha, 3.0).unwrap(), read(Table::Trial, false, alpha, 3.0).unwrap());
        assert!(a.cl == b.cl && a.cd == b.cd);
    }
    // numbers that are none (C113)
    let speed = 3.0 * at.speed_of_sound;
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for reading in [Table::Strict, Table::Trial, Table::Held] {
            for above in [false, true] {
                assert!(body.try_read(reading, above, bad, h, speed, &at, air).is_err() && body.try_read(reading, above, 45.0, h, bad, &at, air).is_err());
            }
        }
        for (alpha, height, v) in [(bad, h, speed), (45.0, bad, speed), (45.0, h, bad)] {
            assert!(body.try_coefficients(false, alpha, height, v, &at, air).is_err());
            assert!(body.try_ends(false, alpha, height, v, &at, air).is_err());
        }
    }
    // the table above Mach 5: held only while looking for the time, never otherwise
    assert!(read(Table::Held, true, 64.0, 3.0).is_ok() && read(Table::Strict, true, 64.0, 3.0).is_err() && read(Table::Trial, true, 64.0, 3.0).is_err());
    let (a, b) = (read(Table::Strict, true, 64.0, 7.0).unwrap(), read(Table::Held, true, 64.0, 7.0).unwrap());
    assert!(a.cl == b.cl && a.cd == b.cd);
    // past 90 deg: held for 10 deg, then nothing
    assert!(read(Table::Strict, true, 100.0, 7.0).is_ok() && read(Table::Strict, true, 100.1, 7.0).is_err() && read(Table::Trial, false, 100.1, 3.0).is_err());
    // a real step across Mach 5 that is still at 28 deg is an error
    let slow = State3 { v: e.start.v.normalize() * (5.001 * at.speed_of_sound), r: e.start.r.normalize() * (e.start.r.norm() - ellipsoid_height(&e.start.r) + h) };
    let m = Limited { body, course: Course { body: &UNUSED, air, env: ENV, h_flip: e.h_flip }, angles: [28.0, 90.0], belly_below: 5.0, limit: 0.01, room: room::limited() };
    let pose = m.try_start(&slow, 0.0).unwrap();
    assert!(pose.above && m.try_step(&slow, pose, 0.0, 1.0, AttitudeError::default()).is_err() && m.try_predict(&slow, pose, 0.0).is_ok() && m.try_too_late(&slow, pose, 0.0).unwrap());
}

#[test]
fn the_lists_of_flights_are_those_of_the_method() {
    let w = world();
    let (development, check) = (entry_closed_batch::development(w), entry_closed_batch::check(w));
    let count = |all: &[entry_closed_batch::Listed], set: &str| all.iter().filter(|x| x.0 == set).count();
    assert_eq!((development.len(), check.len()), (7_564, 5_200));
    assert_eq!([("main", 1_800), ("0.01 deg/s2", 800), ("no attitude error", 800), ("everything known", 800), ("half step", 164)].map(|x| count(&development, &format!("development: {}", x.0)) - x.1), [0; 5]);
    let sets: std::collections::BTreeSet<_> = check.iter().map(|x| x.0.clone()).collect();
    assert!(sets.len() == 13 && sets.iter().all(|s| count(&check, s) == 400));
    assert!(entry_closed_batch::starts_right(&development) && entry_closed_batch::starts_right(&check));
    // no two of the same name; the seeds of the check are its own
    for all in [&development, &check] {
        assert_eq!(all.iter().map(|x| (x.0.clone(), x.1.number)).collect::<std::collections::BTreeSet<_>>().len(), all.len());
    }
    assert!(development.iter().all(|x| x.1.development && x.1.number < 1_800) && check.iter().all(|x| !x.1.development && (2_000..2_400).contains(&x.1.number)));
    // inside the ranges, and from 28 deg only a change at Mach 5
    for (c, parts) in &w.check {
        let a = c.angles;
        assert!([64.0, 28.0, 38.0].contains(&a.first) && (62.5..=90.0).contains(&a.belly) && (a.belly_below == 5.0 || (a.belly_below == 1.2 && a.first != 28.0)));
        assert!([c.truth.above, c.truth.below].concat().iter().all(|p| (0.0..1.0).contains(p)) && c.side.abs() == 1.0 && parts.len() == 5);
    }
}

#[test]
fn a_file_of_another_program_is_refused() {
    let (mine, other) = (entry_closed_batch::header(&"a".repeat(40)), entry_closed_batch::header(&"b".repeat(40)));
    let row = serde_json::json!({ "set": "development: main", "number": 3, "seconds": 1.0, "rows": {} });
    assert!(entry_closed_batch::kept("", &mine).unwrap().is_empty());
    assert_eq!(entry_closed_batch::kept(&format!("{mine}\n{row}\n"), &mine).unwrap().len(), 1);
    assert!(entry_closed_batch::kept(&format!("{other}\n{row}\n"), &mine).is_err());
}

fn from_environment(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name}"))
}

const THREADS: usize = 8;
/// 12 h: a longer run has to be shown to the supervisor first (ruling 117).
const LONGEST: u64 = 12 * 3600;

/// Of one machine of GitHub: its processors, and 5.5 h of its 6.
const SHARE_THREADS: usize = 4;
const SHARE_LONGEST: u64 = 5 * 3600 + 1800;

fn fly_list(flights: &[entry_closed_batch::Listed]) {
    let begun = std::time::Instant::now();
    let missing = entry_closed_batch::run(&from_environment("C136_RUN"), &entry_closed_batch::header(&from_environment("C136_COMMIT")), flights, THREADS, LONGEST, &|_, c| world().row(c));
    println!("{} flights asked for, {missing} missing, {:?}", flights.len(), begun.elapsed());
    assert_eq!(missing, 0, "the list is not finished");
}

/// 20 flights for the time only: every 91st of the first line.
#[test]
#[ignore = "timing: after the review of the program, or when allowed"]
fn twenty_flights_for_the_time() {
    fly_list(&entry_closed_batch::development(world())[..1_800].iter().step_by(91).cloned().collect::<Vec<_>>());
}

#[test]
#[ignore = "development flights: only after the review of the program"]
fn all_development_flights() {
    fly_list(&entry_closed_batch::development(world()));
}

/// The reserve is what the worst corner leaves on its worse side; the bank nearest
/// to the own one that leaves enough is found, and else the one that leaves the most.
#[test]
fn the_reserve_finds_the_nearest_bank_or_the_best() {
    let spans = [[-10.0, 30.0], [-5.0, 40.0], [-20.0, 8.0], [-7.0, 9.0]];
    assert_eq!(reserve::margin(&spans), 5.0);
    assert_eq!(reserve::margin(&spans.map(|[a, b]| [a + 6.0, b + 6.0])), -1.0);
    let find = |own: f64, grid: f64, left: &dyn Fn(f64) -> f64| {
        reserve::try_bank(own.to_radians(), grid, false, &|b| Ok(left(b.to_degrees()))).unwrap().to_degrees()
    };
    // enough from 20.33 to 40.66 deg
    let hill = |b: f64| (b - 20.33).min(40.66 - b);
    for grid in [5.0, 2.5] {
        for (own, edge) in [(3.0, 20.33), (20.0, 20.33), (41.0, 40.66), (88.0, 40.66)] {
            let bank = find(own, grid, &hill);
            assert!((bank - edge).abs() <= 0.1 && hill(bank) >= 0.0, "{own} {grid}: {bank}");
        }
        // two places: the nearer one
        let two = |b: f64| (4.0 - (b - 12.0).abs()).max(4.0 - (b - 60.0).abs());
        assert!((find(30.0, grid, &two) - 16.0).abs() <= 0.1 && (find(45.0, grid, &two) - 56.0).abs() <= 0.1);
        // enough only between two banks of the grid
        let narrow = |b: f64| 0.4 - (b - 27.7).abs();
        assert!((find(10.0, grid, &narrow) - 27.3).abs() <= 0.1 && (find(80.0, grid, &narrow) - 28.1).abs() <= 0.1);
        // nowhere enough: the top, also at the ends
        for top in [0.0, 33.3, 90.0] {
            assert!((find(50.0, grid, &|b| -1.0 - (b - top).abs()) - top).abs() < 0.1, "{top} {grid}");
        }
    }
}

/// The trim is 0 while the bank reaches the target; else it brings the nearer end
/// there, or goes to the limit that ends nearest.
#[test]
fn the_trim_brings_the_nearer_end_to_the_target() {
    // 90 deg of bank ends 10 km short of 0; a degree less carries 1 km farther
    let from = |last: f64, target: f64| trim::try_by(last, &|by, bank| Ok(100.0 - by - 10.0 * bank / core::f64::consts::FRAC_PI_2 - target)).unwrap();
    let find = |target: f64| from(0.0, target);
    // the last trim stays while the target is between its ends (ruling 135, section 3)
    assert_eq!([from(-2.0, 95.0), from(-2.0, 101.5), from(3.0, 95.0)], [-2.0, -2.0, 3.0]);
    assert!((from(3.0, 99.0) - find(99.0)).abs() <= 0.01 && (from(-1.0, 102.0) + 2.0).abs() <= 0.01);
    assert_eq!([find(95.0), find(100.0), find(90.0)], [0.0; 3]);
    for (target, by) in [(101.0, -1.0), (102.9, -2.9), (110.0, -3.0), (88.5, 1.5), (80.0, 3.0)] {
        assert!((find(target) - by).abs() <= 0.01, "{target}: {}", find(target));
    }
}

/// Orders stay within 3 deg and the table, and only under Mach 5 after the change.
#[test]
fn the_trim_stays_within_its_limits() {
    let first = world().tables.belly.first_angle();
    println!("the lower table begins at {first}");
    for (number, rules) in [(99, Rules::Trimmed), (781, Rules::Trimmed)] {
        let c = Case { errors: Errors::None, rules, ..world().development()[number].clone() };
        let mut kept = Kept::default();
        let a = world().try_fly(&c, &mut kept).unwrap();
        println!("{number} {:?} {:?} errors none, {:.0} m", c.angles, a.trim, world().arrival(&a)["distance_m"].as_f64().unwrap());
        let (low, high) = ((c.angles.belly - 3.0).max(first), (c.angles.belly + 3.0).min(90.0));
        let mut there = false;
        for s in &kept.seen {
            let alpha = s.angles.alpha;
            there |= !s.angles.above && alpha.angle == c.angles.belly;
            assert!(alpha.acceleration.abs() <= c.limit * (1.0 + 1e-12));
            assert!(!there || (alpha.angle >= low - 1e-9 && alpha.angle <= high + 1e-9), "{alpha:?}");
        }
        assert!(there);
    }
}

/// Method of the reserve, section 4: a flight whose plans always leave enough is the
/// same bit for bit, and half the grid finds the same edge within the 0.1 deg of the
/// search (cases 99 and 704, both seen).
#[test]
fn enough_reserve_changes_nothing_and_the_grid_does_not_matter() {
    let all = world().development();
    let fly = |rules: Rules| world().try_fly(&Case { errors: FILTERED, rules, ..all[99].clone() }, &mut ()).unwrap();
    let (without, with) = std::thread::scope(|s| {
        let other = s.spawn(|| fly(Rules::Ruling127));
        (fly(Rules::Ruling130), other.join().unwrap())
    });
    assert!(without.reserve.short == 0 && without.reserve.first.is_some() && with.reserve.first.is_none());
    assert!(without.t.to_bits() == with.t.to_bits() && without.state.r == with.state.r && without.state.v == with.state.v);
    for own in [10.0f64, 45.0, 80.0] {
        let c = Case { rules: Rules::Ruling130, ..all[704].clone() };
        let found = [5.0, 2.5].map(|grid| world().with_mission(&c, |m| m.try_first_search(own.to_radians(), grid)).unwrap().unwrap());
        println!("{own}: {found:?} allowed {}", without.allowed);
        assert!(found.iter().all(|x| x.1 >= 0.0) && (found[0].0 - found[1].0).abs().to_degrees() <= 0.1, "{own}: {found:?}");
    }
}

/// Ruling 122: one share of a batch, for GitHub Actions. C136_EVERY takes only every
/// n-th flight and is written down: tools/c136_shards.py then joins no result of it.
/// Batch 4 is that of ruling 127, section 5: the causes of what batch 1 missed.
/// Cases of batch 1 with the rules of today and the filter, for finding faults only:
/// they were seen, so this is no evidence. C136_NUMBERS: `0,11,22`.
#[test]
#[ignore = "seen cases, for finding faults only"]
fn seen_cases_with_the_new_rules() {
    let all = world().development();
    let numbers: Vec<usize> = from_environment("C136_NUMBERS").split(',').map(|n| n.trim().parse().unwrap()).collect();
    let faults = entry_closed_batch::changing_for_faults(world());
    assert!(numbers.iter().all(|n| n % 11 == 0 && *n < all.len() || faults.iter().any(|c| c.number == *n)), "only cases of batch 1 and those for faults");
    let rules = match from_environment("C136_RULES").as_str() {
        "127" => Rules::Ruling127,
        "130" => Rules::Ruling130,
        "134" => Rules::Ruling134,
        "135" => Rules::Ruling135,
        "most" => Rules::ReserveMost,
        "trim" => Rules::Trimmed,
        "trim backwards" => Rules::TrimBackwards,
        "place" | "place off" | "place backwards" => LAST,
        "old place" => Rules::Last(Last { place: false, trim: true, late: true }),
        "backwards" => Rules::ReserveBackwards,
        other => panic!("C136_RULES: {other}"),
    };
    // broken on purpose (check 7): the middle for ever, and the wrong way round
    let learning = match from_environment("C136_RULES").as_str() {
        "place off" => Learning::Off,
        "place backwards" => Learning::Backwards,
        _ => Learning::On,
    };
    across(&numbers.iter().map(|n| Case { errors: FILTERED, rules, learning, ..all.get(*n).unwrap_or_else(|| faults.iter().find(|c| c.number == *n).unwrap()).clone() }).collect::<Vec<_>>(), |c| {
        let begun = std::time::Instant::now();
        let row = world().row_judged(c);
        let r = &row["result"];
        let share = r["distance_m"].as_f64().unwrap_or(f64::NAN) / r["allowed_m"].as_f64().unwrap_or(f64::NAN);
        println!("{} {share:.3} reach {} {} arrives {} errors {} {} m, {:.0} s {}", c.number, r["within_reach"], r["within_reach_flown"], r["steady_flights_flown"]["one_arrives"],
            row["along"]["largest_attitude_error_while_learning_deg"], row["along"]["largest_position_error_m"], begun.elapsed().as_secs_f64(), row["error"]);
        println!("   {} {} {:?} along {} across {} reserve {} trim {} change {} learning {}", c.number, c.angles.belly, (c.angles.first, c.angles.belly_below), r["along_m"], r["across_m"], r["reserve"], r["trim"], r["reserve_for_the_change"], r["reserve_before_learning"]);
    });
}

/// For the method of trimming (C136_reserve_and_trim_method.md): how far the end
/// moves when the angle below the change is 3 deg less or more, the real
/// coefficients at one end of the tables or in the middle, at both ends of the bank.
#[test]
#[ignore = "numbers for a method"]
fn three_degrees_move_the_end() {
    let all = world().development();
    for programme in 0..10 {
        for (name, place) in [("low", Place { above: [0.5; 2], below: [0.0, 0.5] }), ("middle", entry_closed_cases::MIDDLE), ("high", Place { above: [0.5; 2], below: [1.0, 0.5] })] {
            let c = Case { truth: place, ..known(&all[2 * programme]) };
            let ends = |by: f64| {
                let c = Case { angles: entry_given::Angles { belly: c.angles.belly + by, ..c.angles }, ..c.clone() };
                world().with_mission(&c, |m| m.try_reach_of_truth()).unwrap().unwrap().map(|x| x / 1e3)
            };
            let [none, less] = [ends(0.0), ends(-3.0)];
            // the tables end at 90 deg
            let more = (c.angles.belly + 3.0 <= 90.0).then(|| ends(3.0)).map(|e| [e[0] - none[0], e[1] - none[1]]);
            println!("{} / {} below {} C_N {name}: 3 deg less {:.1} {:.1} km, more {more:.1?}", c.angles.first, c.angles.belly, c.angles.belly_below, less[0] - none[0], less[1] - none[1]);
        }
    }
}

/// Ruling 130, section 2: ends 10 km apart on the way the Ship flies are 10 km apart
/// wherever the target is; along the way to a target 60 deg aside they were 5.
#[test]
fn distances_on_the_way_flown_do_not_depend_on_the_target() {
    let r = Vector3::new(4.0e6, 4.0e6, 3.0e6);
    let (east, up) = (Vector3::z().cross(&r).normalize(), r.normalize());
    let turned = |deg: f64| east * f64::to_radians(deg).cos() + up.cross(&east) * f64::to_radians(deg).sin();
    let s = State3 { r, v: turned(60.0) * 1500.0 - up * 300.0 };
    let place = |km: f64| r + turned(60.0) * km * 1e3;
    let apart = |c: &Corridor| (c.along(&place(60.0)) - c.along(&place(50.0))) / 1e3 * r.norm() / starship_core::env::earth::WGS84_A;
    assert!((apart(&try_onward(&s).unwrap()) - 10.0).abs() < 1e-2);
    for (aside, seen) in [(0.0, 5.0), (30.0, 8.66), (60.0, 10.0)] {
        let to_target = Corridor::try_new(&r, &(r + turned(aside) * 3.0e5)).unwrap();
        assert!((apart(&to_target) - seen).abs() < 2e-2, "{aside}: {}", apart(&to_target));
    }
}

/// Ruling 129, section 6: from Mach 5 on, how wide is what all four corners of the
/// lower table can reach together, without and with 3 deg of trim? One line of
/// JSON for each programme, mass and way of getting to Mach 5.
#[test]
#[ignore = "table for the supervisor"]
fn common_range_of_the_four_corners() {
    let all = world().development();
    let banks: Vec<f64> = (0..=6).map(|i| 15f64.to_radians() * f64::from(i)).collect();
    let uppers = [(0.5, 0.0), (0.5, 45.0), (0.5, 90.0), (0.0, 45.0), (1.0, 45.0)];
    let cases: Vec<Case> = (0..100).map(|i| all[2 * i].clone()).collect();
    across(&cases, |plain| {
        for (upper, bank) in uppers {
            let mut states: Vec<(f64, State3)> = Vec::new();
            // [without, with trim][corner] = [near, far] in km
            let mut spans = [[[f64::INFINITY, f64::NEG_INFINITY]; 4]; 2];
            for (corner, below) in [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]].into_iter().enumerate() {
                for by in [0.0, -3.0, 3.0] {
                    let belly = plain.angles.belly + by;
                    // the tables end at 90 deg
                    if belly > 90.0 {
                        continue;
                    }
                    let c = Case { truth: Place { above: [upper; 2], below }, angles: entry_given::Angles { belly, ..plain.angles }, ..known(plain) };
                    let (s, ends) = world().with_mission(&c, |m| m.try_ends_from_the_change(f64::to_radians(bank), &banks)).unwrap().unwrap();
                    states.push((by, s));
                    // one way for all of them, that of the first flight at Mach 5
                    let onward = try_onward(&states[0].1).unwrap();
                    for trimmed in [false, true] {
                        if trimmed || by == 0.0 {
                            let span = &mut spans[usize::from(trimmed)][corner];
                            *span = ends.iter().map(|r| onward.along(r) / 1e3).fold(*span, |[a, b], x| [a.min(x), b.max(x)]);
                        }
                    }
                }
            }
            // the turn to the belly may begin above Mach 5, and earlier for a larger one
            let parted = |only: bool| states.iter().filter(|(by, _)| !only || *by == 0.0).map(|(_, s)| (s.r - states[0].1.r).norm()).fold(0.0, f64::max);
            let common = spans.map(|s| s.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min) - s.iter().map(|x| x[0]).fold(f64::NEG_INFINITY, f64::max));
            let s = &states[0].1;
            let level = |x: Vector3<f64>| x - s.r * (x.dot(&s.r) / s.r.norm_squared());
            // against the way from the entry to the target, as the old table measured
            let e = &world().entries;
            let aside = level(s.v).angle(&s.r.cross(&e.landing.cross(&e.start.r))).to_degrees();
            println!("{}", serde_json::json!({ "aside_deg": aside, "programme": [plain.angles.first, plain.angles.belly, plain.angles.belly_below], "number": plain.number, "upper": [upper, bank], "parted_m": [parted(true), parted(false)], "common_km": common, "near_far_km": spans }));
        }
    });
}

/// One flight of batch 4 by its set and number, printed: `C136_ONE="causes: everything known/935"`.
#[test]
#[ignore = "one flight for a closer look"]
fn one_flight_for_the_causes() {
    let wanted = from_environment("C136_ONE");
    let begun = std::time::Instant::now();
    let all = entry_closed_causes::flights(world());
    let (set, c) = all.iter().find(|(set, c)| format!("{set}/{}", c.number) == wanted).unwrap_or_else(|| panic!("{wanted}"));
    let mut row = entry_closed_causes::row(world(), set, c);
    if let Some(r) = row.as_object_mut() {
        r.remove("along");
    }
    println!("{row}\n{:?}", begun.elapsed());
}

#[test]
#[ignore = "development flights in shares: ruling 122"]
fn a_share_of_a_batch() {
    let number = |name: &str| from_environment(name).parse::<usize>().unwrap_or_else(|e| panic!("{name}: {e}"));
    let (batch, share, shares, every) = (number("C136_BATCH"), number("C136_SHARE"), number("C136_SHARES"), number("C136_EVERY"));
    let whole = match batch {
        1..=3 => entry_closed_batch::batches(world())[batch - 1].clone(),
        4 => entry_closed_causes::flights(world()),
        5 | 6 => entry_closed_batch::after_ruling_127(world())[batch - 5].clone(),
        7 => entry_closed_border::flights(world()),
        8 => entry_closed_same::flights(world()),
        _ => panic!("no batch {batch}"),
    };
    let row = |set: &str, c: &Case| match batch {
        4 => entry_closed_causes::row(world(), set, c),
        5 | 6 | 8 => world().row_judged(c),
        7 => entry_closed_border::row(world(), c),
        _ => world().row(c),
    };
    // C136_ONLY: `390,2049`, for a few flights of a batch flown again
    let only: Option<Vec<usize>> = std::env::var("C136_ONLY").ok().map(|x| x.split(',').map(|n| n.trim().parse().unwrap()).collect());
    let some: Vec<_> = whole.iter().filter(|x| only.as_ref().is_none_or(|n| n.contains(&x.1.number))).step_by(every).cloned().collect();
    let mine = entry_closed_batch::part(&some, share, shares);
    let mut header = entry_closed_batch::header(&from_environment("C136_COMMIT"));
    for (name, value) in [("batch", batch), ("share", share), ("shares", shares), ("every", every), ("flights_of_all_shares", some.len()), ("flights", mine.len())] {
        header[name] = value.into();
    }
    header["label"] = "not reviewed, not validated".into();
    if batch == 7 {
        header["only_for"] = "修正後比較用：第五批的判定不變".into();
    }
    header["rustc"] = from_environment("C136_RUSTC").into();
    if let Some(only) = only {
        header["only"] = only.into();
    }
    let missing = entry_closed_batch::run(&from_environment("C136_RUN"), &header, &mine, SHARE_THREADS, SHARE_LONGEST, &row);
    assert_eq!(missing, 0, "the share is not finished");
}

/// Review 2027-01-02-h, section 1: 24 that missed, 30 near the allowed distance, 16 and one
/// of batch 6, 31 for faults; every one only once.
#[test]
fn the_flights_that_must_stay_the_same() {
    let all = entry_closed_same::flights(world());
    assert_eq!(all.len(), 102);
    let keys: std::collections::BTreeSet<_> = all.iter().map(|(set, c)| (set.clone(), c.number)).collect();
    assert_eq!(keys.len(), all.len());
}

/// Spec §5: a number that is none is refused by every part that flies or plans; what only
/// keeps a number keeps it for all to see.
#[test]
fn the_parts_of_the_closed_loop_refuse_what_is_no_number() {
    let c = Case { errors: FILTERED, rules: LAST, ..world().development()[0].clone() };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        world().with_mission(&c, |m| {
            let (truth, r, n) = (&m.truth, m.reserve.as_ref().unwrap(), m.navigation.as_ref().unwrap());
            assert!(m.try_ship(bad).is_err() && m.try_steady(truth, bad, 1e3).is_err(), "{bad}");
            let pose = truth.try_start(&m.start, 0.5).unwrap();
            let given = Given { order: Order { before: 0.5, turn: None }, ordered: pose, error: AttitudeError::default(), speed: 7e3 };
            assert!(m.try_cycle(&mut m.try_ship(0.5).unwrap(), bad, &given, STEPS, None, &mut ()).is_err(), "{bad}");
            let wrong = AttitudeError { alpha: bad, bank: 0.0 };
            assert!(m.try_cycle(&mut m.try_ship(0.5).unwrap(), 0.0, &Given { error: wrong, ..given }, STEPS, None, &mut ()).is_err(), "{bad}");
            assert!(r.try_left(std::slice::from_ref(truth), 1.0, (bad, &m.start, pose)).is_err(), "{bad}");
            let mut flight = m.try_load_flight().unwrap();
            flight.ship.s.v.x = bad;
            assert!(m.try_next(&mut flight, &mut (), &mut Draws::new(m.seed, false), &m.sensors).is_err(), "{bad}");
            let knot = Knot { t: bad, state: m.start, alpha: 62.5, bank: 0.5 };
            assert!(Navigator::try_new(n, &knot, 1).is_err(), "{bad}");
        }).unwrap();
        assert!(world().with_mission(&Case { mass: bad, ..c.clone() }, |m| m.try_first(&m.truth).is_err()).unwrap(), "{bad}");
        assert!(reserve::try_bank(bad, reserve::GRID, false, &|_| Ok(1.0)).is_err() && reserve::try_bank(0.5, bad, false, &|_| Ok(1.0)).is_err(), "{bad}");
        let wrong = Correction { normal: bad, ..Correction::NONE };
        assert!(!Learned::NONE.with(true, wrong).above.normal.is_finite() && !trim::Log::default().with(bad).last.is_finite(), "{bad}");
    }
}

#[test]
fn the_batches_are_those_of_ruling_122() {
    let (w, all) = (world(), entry_closed_batch::development(world()));
    let batches = entry_closed_batch::batches(w);
    assert_eq!(batches.each_ref().map(Vec::len), [328, 2_436, 4_800]);
    let key = |x: &entry_closed_batch::Listed| (x.0.clone(), x.1.number);
    let sorted = |x: Vec<(String, usize)>| { let mut x = x; x.sort(); x };
    assert_eq!(sorted(batches.concat().iter().map(key).collect()), sorted(all.iter().map(key).collect()));
    // the same 164 with both steps, and every kind among them
    let numbers = |set: &str| batches[0].iter().filter(|x| x.0 == set).map(|x| x.1.number).collect::<Vec<_>>();
    assert_eq!(numbers("development: main"), numbers("development: half step"));
    let kinds = |f: &dyn Fn(&Case) -> String| [&batches[0], &all].map(|b| b.iter().map(|x| f(&x.1)).collect::<std::collections::BTreeSet<_>>());
    for [some, every] in [kinds(&|c| format!("{:?}", c.truth)), kinds(&|c| format!("{}", c.mass)), kinds(&|c| format!("{:?}", c.angles)), kinds(&|c| format!("{}", c.side))] {
        assert_eq!(some, every);
    }
    // twelve shares hold every flight once
    for b in &batches {
        let parts: Vec<_> = (0..12).flat_map(|i| entry_closed_batch::part(b, i, 12)).collect();
        assert_eq!(sorted(parts.iter().map(key).collect()), sorted(b.iter().map(key).collect()));
    }
}

#[test]
fn the_flights_for_the_causes_are_those_of_ruling_127() {
    let (all, reached) = (entry_closed_causes::flights(world()), entry_closed_causes::reached());
    assert!(reached.len() == 119 && reached.windows(2).all(|n| n[0] < n[1]) && reached.iter().all(|n| n % 11 == 0));
    // those that ruling 127 names are among them
    assert!([11, 55, 704, 935, 1254, 1441, 1771, 187, 1782].iter().all(|n| reached.contains(n)));
    assert_eq!(all.len(), 3 * 119 + 3);
    let of = |set: &str| all.iter().filter(|x| x.0 == set).map(|x| &x.1).collect::<Vec<_>>();
    for (set, errors) in [(entry_closed_causes::NO_ATTITUDE, Errors::NoAttitude), (entry_closed_causes::NO_SENSORS, Errors::None), (entry_closed_causes::KNOWN, Errors::None)] {
        let some = of(set);
        assert_eq!(some.iter().map(|c| c.number).collect::<Vec<_>>(), reached);
        assert!(some.iter().all(|c| c.errors == errors && (c.onboard == c.truth) == (set == entry_closed_causes::KNOWN || c.truth == entry_closed_cases::MIDDLE)));
    }
    assert!(all.iter().all(|x| x.1.development && x.1.rules == Rules::Batch1 && x.1.steps == STEPS && x.1.limit == JUDGED));
    assert!(entry_closed_causes::row(world(), "another", &all[0].1)["error"].is_string());
}

/// Ruling 127, section 5 item 2: the orders of a flight given again with the same
/// step are that flight bit for bit; with half the step the end moves a little.
#[test]
fn the_same_orders_are_the_same_flight() {
    let mut c = world().development()[704].clone();
    c.errors = Errors::All;
    let again = world().orders_again(&c);
    println!("{again}");
    assert_eq!(again["same_step_is_the_flight"], true);
    let moved = again["end_moves_over_allowed"].as_f64().unwrap();
    assert!(moved > 0.0 && moved < 0.1);
}

/// Watching how far the true coefficients still carry changes nothing, and at the
/// start the target is within it: 704 was within reach.
#[test]
fn watching_the_range_changes_nothing() {
    let c = &Case { rules: Rules::Batch1, ..world().development()[704].clone() };
    let (plain, seen) = (world().row(c), world().row_with_range(c));
    assert_eq!(plain["result"], seen["result"]);
    assert_eq!(plain["along"], seen["along"]);
    let stored = entry_given::json("reports/c136_batch1_reached.json")["cases"].as_array().unwrap().iter().find(|x| x["number"] == 704).unwrap()["distance_m"].as_f64().unwrap();
    println!("{} m, stored {stored} m, {}", plain["result"]["distance_m"], seen["range_left"]);
    // lost for good some time before the end
    let (leaves, end) = (seen["range_left"]["leaves_s"].as_f64().unwrap(), seen["range_left"]["last_cycle_s"].as_f64().unwrap());
    assert!(leaves > 0.0 && leaves < end);
    let first = &seen["range_left"]["t_s_nearer_and_farther_past_the_target_m"][0];
    assert!(first[1].as_f64().unwrap() < 0.0 && first[2].as_f64().unwrap() > 0.0);
    // the way of flying is still that of batch 1, on another machine too; batch 1 flew with
    // the sine and cosine of the machine (review 2027-01-02-h, section 1)
    let now = plain["result"]["distance_m"].as_f64().unwrap();
    assert!(now == 233_590.916_080_601_37 && (now - stored).abs() < OTHER_FUNCTIONS, "{now}");
}

/// [m], how far these two flights may end from where they ended with the functions of the
/// machine 【本專案自訂】; they moved by 2e-8 and 6e-9 m.
const OTHER_FUNCTIONS: f64 = 1e-6;

/// Once, when the rules are final.
#[test]
#[ignore = "formal run: only once the rules are final"]
fn all_check_flights() {
    assert!(entry_closed_cases::RULES_ARE_FINAL, "the rules are not final");
    fly_list(&entry_closed_batch::check(world()));
}

fn swinging(t: f64) -> Angles {
    // α and bank turn at once, both with an acceleration that changes
    let swing = |a: f64, b: f64, w: f64, p: f64| Swing { angle: a + b * (w * t + p).sin(), rate: b * w * (w * t + p).cos(), acceleration: -b * w * w * (w * t + p).sin() };
    Angles { above: true, alpha: swing(60.0, 25.0, 0.7, 0.3), bank: swing(0.2, 1.1, 0.5, 1.0) }
}

/// The moment against the numerical derivative of the angular momentum, with the
/// velocity turning at a fixed rate in space [rad/s].
fn moment_is_the_derivative(turning: Vector3<f64>) {
    let inertia = Matrix3::new(2.4e6, 0.0, 6.5e5, 0.0, 6.5e7, 0.0, 6.5e5, 0.0, 6.4e7);
    // Body axes in space: the velocity begins along X, the bank turns about it,
    // the angle of attack about the body's own y.
    let body = |t: f64| {
        let a = swinging(t);
        Rotation3::new(turning * t) * Rotation3::from_axis_angle(&Vector3::x_axis(), a.bank.angle) * Rotation3::from_axis_angle(&Vector3::y_axis(), a.alpha.angle.to_radians())
    };
    let carried = |t: f64| body(t).inverse() * turning;
    let momentum = |t: f64| body(t) * (inertia * rates(&swinging(t), &carried(t)).0);
    for i in 0..40 {
        let (t, d) = (0.37 * f64::from(i), 1e-4);
        // the velocity in the body
        let v = body(t).inverse() * (Rotation3::new(turning * t) * Vector3::x());
        let alpha = swinging(t).alpha.angle.to_radians();
        assert!((v - Vector3::new(alpha.cos(), 0.0, alpha.sin())).norm() < 1e-12);
        let slope = (momentum(t - 2.0 * d) - momentum(t + 2.0 * d) + (momentum(t + d) - momentum(t - d)) * 8.0) / (12.0 * d);
        let moment = turning_moment(&inertia, &swinging(t), &carried(t));
        assert!((body(t).inverse() * slope - moment).norm() / moment.norm() < 1e-6, "{t}");
    }
}

#[test]
fn check_9_the_moment_changes_the_angular_momentum() {
    moment_is_the_derivative(Vector3::zeros());
    moment_is_the_derivative(Vector3::new(0.02, -0.05, 0.03));
    let none = Vector3::zeros();
    let still = |alpha: f64| Angles { above: true, alpha: rest(alpha), bank: rest(0.4) };
    let diagonal = Matrix3::from_diagonal(&Vector3::new(2.0, 60.0, 61.0));
    let pitch = turning_moment(&diagonal, &Angles { alpha: Swing { acceleration: 3.0, ..rest(50.0) }, ..still(50.0) }, &none);
    assert!((pitch - Vector3::new(0.0, 60.0 * 3f64.to_radians(), 0.0)).norm() < 1e-12);
    let roll = turning_moment(&diagonal, &Angles { bank: Swing { angle: 0.4, rate: 0.5, acceleration: 0.1 }, ..still(0.0) }, &none);
    assert!((roll - Vector3::new(0.2, 0.0, 0.0)).norm() < 1e-12);
}

#[derive(Default)]
struct Kept {
    seen: Vec<Seen>,
    measured: Vec<Measured>,
    orders: Vec<(f64, f64)>,
}
impl Watch for Kept {
    fn seen(&mut self, s: &Seen) {
        self.seen.push(*s);
    }
    fn measured(&mut self, m: &Measured) {
        self.measured.push(*m);
    }
    fn ordered(&mut self, t: f64, sigma: f64) {
        self.orders.push((t, sigma));
    }
}

#[test]
fn check_9_a_fixed_attitude_error_is_flown_and_measured() {
    let w = world();
    let c = Case { errors: Errors::None, fixed_drift: Some(Drift([0.0, 1.5, 0.0])), ..ten()[2].clone() };
    let mut kept = Kept::default();
    w.try_fly(&c, &mut kept).unwrap();
    let body = w.body(&c, c.truth, Learned::NONE, true);
    let mut compared = 0;
    for m in &kept.measured {
        assert!((m.alpha_error - 1.5).abs() < 1e-12 && m.bank_error.abs() < 1e-12 && m.sideslip.abs() < 1e-12);
        let Some(s) = kept.seen.iter().find(|s| s.t == m.t) else { continue };
        let (h, speed) = (ellipsoid_height(&s.state.r), s.state.v.norm());
        let at = w.entries.truth.try_air(h).unwrap();
        let force = body.try_coefficients(s.angles.above, s.angles.alpha.angle + 1.5, h, speed, &at, &w.entries.truth).unwrap().map(|x| x * 0.5 * at.density * speed * speed * body.area(s.angles.above));
        for i in 0..2 {
            assert!((m.real[i] - force[i] / c.mass).abs() <= 1e-12 * force[0] / c.mass, "{}: {:?}", m.t, m.real);
        }
        compared += 1;
    }
    assert!(compared > 400, "{compared}");
    // roll and yaw errors: about the velocity they are bank, the rest is sideslip
    let [alpha, bank, slip] = Drift([1.0, 0.0, 1.0]).parts(45.0);
    assert!(alpha == 0.0 && (bank - 2f64.sqrt()).abs() < 1e-12 && slip.abs() < 1e-12);
}

#[test]
fn check_10_the_draws_do_not_depend_on_the_step() {
    let w = world();
    let c = ten()[1].clone();
    let drawn = |steps: u32| {
        let mut draws = Draws::new(ClosedWorld::seed(&c), true);
        let a = w.with_mission(&Case { steps, ..c.clone() }, |m| m.try_fly_with(&mut (), &mut draws, &m.sensors)).unwrap().unwrap();
        (draws.kept.unwrap(), a)
    };
    let ((coarse, a), (fine, b)) = (drawn(STEPS), drawn(2 * STEPS));
    println!("{} numbers drawn; flights end {:.3} m apart, allowed {:.1} m", coarse.len(), (a.state.r - b.state.r).norm(), a.allowed);
    let common = coarse.len().min(fine.len());
    assert!(common > 5_000 && coarse.len().abs_diff(fine.len()) <= 11 && coarse[..common] == fine[..common]);
    assert!(coarse.iter().any(|x| *x != coarse[0]));
}

#[test]
fn the_cases_are_those_of_the_method() {
    let w = world();
    let all = w.development();
    assert_eq!((all.len(), w.masses().len(), all.iter().step_by(11).count(), all.iter().step_by(91).count()), (1_800, 10, 164, 20));
    assert!(all.iter().enumerate().all(|(i, c)| c.number == i && c.limit == JUDGED));
    assert!(w.arrangements.len() == 12 && w.arrangements.iter().all(|a| a.1.len() == 5));
    // every programme and both sides are among the flights chosen by every 11th and every 91st
    for step in [11, 91] {
        for (side, programme) in [1.0, -1.0].into_iter().flat_map(|s| (0..10).map(move |p| (s, p))) {
            assert!(all.iter().step_by(step).any(|c| c.side == side && c.angles == w.entries.programmes[programme]), "{step}");
        }
    }
    let row = w.row(&known(&all[0]));
    assert!(row["error"].is_null() && row["result"]["distance_m"].is_f64() && row["along"]["bands"].as_array().unwrap().len() >= 3 && row["along"]["arrangements"] == 5, "{row:#}");
    // cases for the check may not fly yet
    assert!(w.try_fly(&Case { development: false, ..all[0].clone() }, &mut ()).is_err());
}

/// Ruling 134, section 3 item 4: without the wait a flight is the one of before that
/// ruling, bit for bit (case 1584, seen, its reserve too small in most cycles).
#[test]
fn without_the_wait_the_reserve_is_that_of_before() {
    let a = world().try_fly(&Case { errors: Errors::None, rules: Rules::Ruling130, ..world().development()[1584].clone() }, &mut ()).unwrap();
    assert_eq!((a.reserve.short, a.t.to_bits()), (579, 0x4094_d26d_2e3b_0346));
    assert_eq!(a.state.r.map(f64::to_bits), Vector3::new(0xc13a_e2c9_1689_10f8, 0x4155_fec4_a90d_263f, 0xc13f_adca_31af_f6a0));
    let before = Vector3::new(0xc13a_e2c9_1689_10e9_u64, 0x4155_fec4_a90d_2642, 0xc13f_adca_31af_f692).map(f64::from_bits);
    assert!((a.state.r - before).norm() < OTHER_FUNCTIONS);
}

/// Ruling 134, section 3: where the four corners reach together from the change at
/// Mach 1.2 on, as the supervisor's own program gives it [km], within 0.1.
#[test]
fn the_common_range_from_the_change_is_that_of_the_ruling() {
    let all = world().development();
    let table = [((38.0, 62.5), [1.9, 6.9]), ((64.0, 62.5), [3.6, 6.9]), ((38.0, 90.0), [-4.2, -1.5]), ((64.0, 90.0), [-2.3, -1.4])];
    let mut off = Vec::new();
    let truths = [[0.5, 0.5]].into_iter().chain(reserve::CORNERS);
    let truths: Vec<[f64; 2]> = truths.collect();
    for ((first, belly), expected) in table {
        let of: Vec<Case> = (0..100).map(|i| all[2 * i].clone()).filter(|c| (c.angles.first, c.angles.belly, c.angles.belly_below) == (first, belly, 1.2)).collect();
        assert_eq!(of.len(), 10);
        let range = std::sync::Mutex::new((0, [f64::INFINITY, f64::NEG_INFINITY]));
        across(&of, |c| {
            for (upper, bank, below) in [0.0, 0.5, 1.0].into_iter().flat_map(|u| [0.0f64, 45.0, 90.0].into_iter().map(move |b| (u, b))).flat_map(|(u, b)| truths.iter().map(move |t| (u, b, *t))) {
                let c = Case { truth: Place { above: [upper; 2], below }, rules: Rules::Ruling134, ..known(c) };
                let km = world().with_mission(&c, |m| m.try_common_from_the_change(bank.to_radians())).unwrap().unwrap() / 1e3;
                let mut r = range.lock().unwrap();
                *r = (r.0 + 1, [r.1[0].min(km), r.1[1].max(km)]);
            }
        });
        let (count, found) = *range.lock().unwrap();
        println!("{first} {belly}: {count} {found:.2?} {expected:?}");
        off.push((count, (0..2).map(|i| (found[i] - expected[i]).abs()).fold(0.0, f64::max)));
    }
    assert!(off.iter().all(|x| x.0 == 450 && x.1 <= 0.1), "{off:?}");
}

/// Ruling 135, section 2: a flight without what one of the parts is for is the one
/// without that part, bit for bit; with it the part changes the same flight.
#[test]
fn a_part_of_the_reserve_with_nothing_to_do_changes_nothing() {
    use reserve::Parts;
    let none = Parts::default();
    let fly = |c: &Case, parts: Parts| {
        let a = world().try_fly(&Case { rules: Rules::Partly(parts), ..c.clone() }, &mut ()).unwrap();
        (a.t.to_bits(), [a.state.r, a.state.v].map(|x| [x.x, x.y, x.z].map(f64::to_bits)))
    };
    let c = Case { errors: Errors::None, ..world().development()[1540].clone() };
    let (turn, learn) = (Parts { reversals: true, ..none }, Parts { learning: true, ..none });
    let never = Case { lateral: Lateral::NeverReverse, ..c.clone() };
    let knows = Case { onboard: Place { above: c.truth.above, ..c.onboard }, ..c.clone() };
    let found = std::thread::scope(|s| {
        [(&never, turn), (&c, turn), (&knows, learn), (&c, learn)].map(|(c, parts)| s.spawn(move || fly(c, none) == fly(c, parts))).map(|x| x.join().unwrap())
    });
    assert_eq!(found, [true, false, true, false]);
}

/// Ruling 135, section 2: without sensor errors and with the truth at the ends of the
/// table, a flight that never went on with too little left ends within the allowed
/// distance along the way it flies. What it misses to the side is only listed.
#[test]
#[ignore = "flights: C136_PART of C136_PARTS"]
fn enough_left_in_every_cycle_arrives_along() {
    let number = |name: &str| from_environment(name).parse::<usize>().unwrap();
    let (part, parts) = (number("C136_PART"), number("C136_PARTS"));
    let ends = reserve::CORNERS;
    let truths: Vec<Place> = ends.iter().flat_map(|above| ends.iter().map(move |below| Place { above: *above, below: *below })).collect();
    let all: Vec<Case> = ten().iter().flat_map(|c| truths.iter().map(move |truth| Case { truth: *truth, errors: Errors::None, rules: Rules::Ruling135, ..c.clone() })).collect();
    let cases: Vec<Case> = all.into_iter().enumerate().filter(|(i, _)| i % parts == part).map(|(_, c)| c).collect();
    let bad = std::sync::Mutex::new(Vec::new());
    across(&cases, |c| {
        let a = world().try_fly(c, &mut ()).unwrap();
        let r = world().arrival(&a);
        let short = [&a.reserve_before_learning, &a.reserve, &a.reserve_for_the_change].map(|x| x.below_zero);
        let [along, across] = ["along_m", "across_m"].map(|k| r[k].as_f64().unwrap() / a.allowed);
        let row = format!("CHECK {} {:?} {:?} {:?} reach {} too little in {short:?} along {along:.2} across {across:.2}", c.number, (c.angles.first, c.angles.belly, c.angles.belly_below), c.truth.above, c.truth.below, r["within_reach"]);
        println!("{row}");
        if short == [0; 3] && along.abs() > 1.0 {
            bad.lock().unwrap().push(row);
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Where the table above Mach 5 lets the Mach number fall and the one below lets it
/// rise: the Ship's state at Mach 5, its programme and the pose with the angle it
/// has there. With one border for both ways a flight never leaves such a place
/// (review 2027-01-01-j, section 3).
fn places_where_the_tables_disagree() -> Vec<(Case, State3)> {
    let e = &world().entries;
    let ground = e.start.r.normalize() * WGS84_A;
    let mut found = Vec::new();
    // the upper ends above Mach 5 and the lower ones below: of the opposite group
    let opposite = Place { above: [1.0; 2], below: [0.0; 2] };
    for c in ten().iter().map(|c| Case { truth: opposite, ..known(c) }) {
        let m = limited(&c);
        for (height, below_level) in (20..60).flat_map(|h| [0.0_f64, 2.0, 4.0, 6.0, 8.0, 10.0, 15.0, 20.0, 30.0, 45.0].map(|d| (f64::from(h) * 1e3, d.to_radians()))) {
            let (r, up) = (ground + ground.normalize() * height, ground.normalize());
            let along = (e.start.v - up * e.start.v.dot(&up)).normalize();
            let v = along * below_level.cos() - up * below_level.sin();
            let sound = e.truth.try_air(ellipsoid_height(&r)).unwrap().speed_of_sound;
            let at = |mach: f64| State3 { r, v: v * (mach * sound) };
            // a hair past 5, where a millisecond does not reach the other table
            let change = |above: bool, mach: f64| {
                let s = at(mach);
                let (n, then) = m.try_step(&s, pose_at(&m, above), 0.0, 1e-3, AttitudeError::default()).unwrap();
                assert_eq!(then.above, above);
                m.course.try_mach(&n).unwrap() - m.course.try_mach(&s).unwrap()
            };
            let s = at(5.0);
            if change(true, 5.01) < 0.0 && change(false, 4.99) > 0.0 {
                found.push((c.clone(), s));
            }
        }
    }
    found
}

fn limited(c: &Case) -> Limited<'static> {
    let (w, e) = (world(), &world().entries);
    let course = Course { body: &UNUSED, air: &e.truth, env: ENV, h_flip: e.h_flip };
    Limited { body: w.body(c, c.truth, Learned::NONE, true), course, angles: [c.angles.first, c.angles.belly], belly_below: c.angles.belly_below, limit: c.limit, room: room::limited() }
}

/// At rest at the angle flown at Mach 5, lift up.
fn pose_at(m: &Limited, above: bool) -> Pose {
    let alpha = (m.belly_below >= TABLES_MEET).then(|| Turn::try_still(m.angles[1]).unwrap());
    Pose { above, bank: Turn::try_still(0.0).unwrap(), alpha }
}

/// Borders that are compared (ruling 153, section 5).
const OTHER_BORDERS: [f64; 2] = [5.025, 5.10];

/// A minute from Mach 5 in steps of 0.1 s, or to 15 km: how often the table changes and
/// the highest Mach number with the table below.
fn try_minute(m: &Limited, from: &State3) -> Result<(u32, f64), InputError> {
    let (mut s, mut pose, mut changes, mut highest) = (*from, pose_at(m, true), 0, 0.0_f64);
    for i in 0..600 {
        let (n, then) = m.try_step(&s, pose, 0.1 * f64::from(i), 0.1, AttitudeError::default())?;
        changes += u32::from(then.above != pose.above);
        (s, pose) = (n, then);
        if !pose.above {
            highest = highest.max(m.course.try_mach(&s)?);
        }
        if ellipsoid_height(&s.r) < 15_000.0 {
            break;
        }
    }
    // one long step ends as well
    m.try_step(from, pose_at(m, true), 0.0, 2.0, AttitudeError::default())?;
    Ok((changes, highest))
}

/// The one border of before the repair ends in the error; the program of before had no
/// such error and went on without end.
#[test]
fn a_flight_gets_past_mach_5_where_the_tables_disagree() {
    let places = places_where_the_tables_disagree();
    assert_eq!(places.len(), 84);
    let old = places.iter().filter(|(c, from)| match try_minute(&limited(&Case { back_above: TABLES_MEET, ..c.clone() }), from) {
        Ok(_) => false,
        Err(e) => {
            assert_eq!(e, InputError::NonFiniteResult("entry: a step does not end"));
            true
        }
    });
    let old = old.count();
    println!("one border at Mach 5: {old} of {} do not end", places.len());
    assert!(old > 10, "{old}");
    for back_above in [OTHER_BORDERS[0], BACK_ABOVE, OTHER_BORDERS[1]] {
        let flown = |(c, from): &(Case, State3)| try_minute(&limited(&Case { back_above, ..c.clone() }), from).unwrap();
        let (all, tally) = entry_closed_cases::tallied(|| places.iter().map(flown).collect::<Vec<_>>());
        let (changes, highest) = all.iter().fold((0, 0.0_f64), |a, x| (a.0.max(x.0), a.1.max(x.1)));
        println!("border {back_above}: most changes of the table in a minute {changes}, highest Mach number with the table below {highest:.4}, most parts of a step {}", tally.most_parts());
        assert!(highest <= back_above + 1e-9 && highest > TABLES_MEET, "{highest}");
        assert!(changes <= 10 && tally.most_parts() <= 10 && tally.risen() > 0);
    }
}

/// Between Mach 5 and the border the table below is held at 5 (ruling 153, section 5).
#[test]
fn the_table_below_is_held_at_mach_5() {
    let c = &Case { shape: Shape::ByMach([[0.2, 0.7], [0.5, 0.5], [0.9, 0.1]]), base_pressure: true, ..known(&ten()[0]) };
    let body = world().body(c, c.truth, Learned::NONE, true);
    let air = &world().entries.truth;
    let at = air.try_air(40_000.0).unwrap();
    // the speed and the density stay, so that only the Mach number changes
    let read = |mach: f64| {
        let at = starship_core::gnc::entry_range::AirState { speed_of_sound: 1_500.0 / mach, ..at };
        body.try_coefficients(false, c.angles.belly, 40_000.0, 1_500.0, &at, air).unwrap()
    };
    for mach in [5.001, 5.025, BACK_ABOVE, 5.10] {
        assert_eq!(read(mach), read(TABLES_MEET), "Mach {mach}");
    }
    assert!(read(4.9) != read(TABLES_MEET));
}

/// Every digit: two numbers print the same only if they are the same.
fn bits(x: &impl core::fmt::Debug) -> String {
    format!("{x:?}")
}

/// A prediction from the middle of a flight goes on with the table in use, and so does
/// what the guidance believes: none of them picks the table anew (ruling 153, section 5).
#[test]
fn a_prediction_goes_on_with_the_table_in_use() {
    let places = places_where_the_tables_disagree();
    let mut between = 0;
    for (c, from) in &places {
        let m = limited(c);
        let (mut s, mut pose, mut t) = (*from, pose_at(&m, true), 0.0);
        for _ in 0..40 {
            let mach = m.course.try_mach(&s).unwrap();
            assert_eq!(m.try_seen(&s, pose, pose.above).unwrap().above, pose.above, "Mach {mach}");
            let flown = m.try_step(&s, pose, t, 1.0, AttitudeError::default()).unwrap();
            if !pose.above && mach >= TABLES_MEET {
                between += 1;
                // the other table would give another flight
                let anew = m.try_step(&s, Pose { above: true, ..pose }, t, 1.0, AttitudeError::default()).unwrap();
                assert!(anew.0.v != flown.0.v);
                let (_, n, then) = m.try_predict_turns(&s, pose, t, &[]).unwrap().track[1];
                assert_eq!(bits(&(n, then)), bits(&flown), "Mach {mach}");
                assert_eq!(bits(&m.try_after(&s, pose, t, 1.0).unwrap()), bits(&flown));
            }
            (s, pose, t) = (flown.0, flown.1, t + 1.0);
        }
    }
    println!("{between} predictions began between Mach 5 and the border with the table below");
    assert!(between > 50, "{between}");
    // the guidance: the same border as in flight, from the side it was on
    let (c, from) = &places[0];
    let m = limited(c);
    let sound = from.v.norm() / m.course.try_mach(from).unwrap();
    let sees = |above: bool, mach: f64| m.try_seen(&State3 { v: from.v * (mach * sound / from.v.norm()), ..*from }, pose_at(&m, !above), above).unwrap().above;
    assert!(sees(true, 5.001) && !sees(true, 4.999) && !sees(false, 5.049) && sees(false, 5.051));
}

/// A flight in which nothing ever asks at Mach 5 or more with the table below, neither
/// itself nor its predictions nor what its guidance believes, is the same with every
/// border, bit for bit.
#[test]
fn without_a_rise_past_mach_5_every_border_gives_the_same_flight() {
    let all = world().development();
    let cases: Vec<Case> = [440usize, 1540].iter().map(|n| Case { errors: FILTERED, rules: LAST, ..all[*n].clone() }).collect();
    let same = std::sync::atomic::AtomicU32::new(0);
    across(&cases, |c| {
        let fly = |back_above: f64| {
            let (a, tally) = entry_closed_cases::tallied(|| world().try_fly(&Case { back_above, ..c.clone() }, &mut ()).unwrap());
            (bits(&a), tally.risen(), tally.most_parts())
        };
        let [old, new] = [TABLES_MEET, BACK_ABOVE].map(fly);
        println!("number {}: asked {} and {} times at Mach 5 or more with the table below; most parts {}; same {}", c.number, old.1, new.1, new.2, old.0 == new.0);
        assert!(new.2 < 20, "{}", new.2);
        if old.1 == 0 {
            assert!(new.1 == 0 && old.0 == new.0, "number {}", c.number);
            same.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    assert!(same.into_inner() > 0, "nothing is shown");
}

/// The guidance carries over from the last cycle which table it uses (ruling 153, section
/// 5 (2)). Whole flights from the places above, begun a hair under Mach 5, everything
/// known: in every cycle in which that rule gives the table that the real Ship is on, the
/// load that the guidance expects is the real one. Between Mach 5 and the border that hangs
/// on the cycle before; with the table of the start, or chosen anew, it would read the
/// other one. (The guidance sees the Ship once per cycle only: when it dips under Mach 5 in
/// between, the two are on different tables for a while, and nothing is held against it.)
#[test]
fn the_guidance_remembers_which_table_it_uses() {
    fn mach_of(s: &State3) -> f64 {
        s.v.norm() / world().entries.truth.try_air(ellipsoid_height(&s.r)).unwrap().speed_of_sound
    }
    struct Loads {
        /// Mach number and table of the real Ship, and the table by the rule.
        real: (f64, bool),
        by_rule: bool,
        /// Cycles between Mach 5 and the border with the table below and above.
        between: [u32; 2],
        apart: f64,
    }
    impl Watch for Loads {
        fn seen(&mut self, s: &Seen) {
            self.real = (mach_of(&s.state), s.angles.above);
        }
        fn measured(&mut self, m: &Measured) {
            let (mach, above) = self.real;
            self.by_rule = mach >= if self.by_rule { TABLES_MEET } else { BACK_ABOVE };
            if self.by_rule != above {
                return;
            }
            self.between[usize::from(above)] += u32::from((TABLES_MEET..BACK_ABOVE).contains(&mach));
            self.apart = (0..2).map(|i| (m.real[i] / m.model[i] - 1.0).abs()).fold(self.apart, f64::max);
        }
    }
    let places = places_where_the_tables_disagree();
    let mut between = [0; 2];
    // a flight begins at rest at its first angle, which the table below has to hold
    let held = world().tables.belly.first_angle();
    for (c, at) in places.iter().filter(|(c, _)| c.angles.first >= held).step_by(5) {
        let from = &State3 { v: at.v * 0.998, ..*at };
        let above = mach_of(from) >= TABLES_MEET;
        let mut loads = Loads { real: (mach_of(from), above), by_rule: above, between: [0; 2], apart: 0.0 };
        world().with_mission(&known(c), |m| {
            let corridor = Corridor::try_new(&from.r, &world().entries.landing).unwrap();
            let near = Mission {
                onboard: |k| (m.onboard)(k), model: m.model, model_air: m.model_air, truth: m.truth, truth_body: m.truth_body, truth_air: m.truth_air,
                h_flip: m.h_flip, start: *from, goal: Goal::Point(corridor.along(&world().entries.landing)), corridor, side: m.side, lateral: m.lateral,
                learning: m.learning, filter: m.filter, sensors: m.sensors, seed: m.seed, steps: m.steps, fixed_drift: None, planning: m.planning,
                rules: m.rules, navigation: None, reserve: None,
            };
            near.try_fly(&mut loads).unwrap();
        }).unwrap();
        println!("number {}, {:.0} m: {:?} cycles between, loads apart by {:.1e}", c.number, ellipsoid_height(&from.r), loads.between, loads.apart);
        assert!(loads.apart < 1e-9, "{}", loads.apart);
        between = [0, 1].map(|i| between[i] + loads.between[i]);
    }
    assert!(between.iter().all(|n| *n > 5), "{between:?}");
}

/// Batch 7: the flights of batch 5 and number 192, with the row of batch 5 and what the
/// border met (ruling 153, section 5).
#[test]
fn batch_5_is_flown_again_with_what_the_border_met() {
    let all = entry_closed_border::flights(world());
    let [judged, _] = entry_closed_batch::after_ruling_127(world());
    let key = |x: &entry_closed_batch::Listed| (x.0.clone(), x.1.number);
    assert_eq!(all[..judged.len()].iter().map(key).collect::<Vec<_>>(), judged.iter().map(key).collect::<Vec<_>>());
    assert_eq!(all[judged.len()..].iter().map(key).collect::<Vec<_>>(), [("new: no fix from 81.4 to 21.3 km".to_string(), 192)]);
    assert!(all.iter().all(|x| x.1.back_above == BACK_ABOVE));
    // the usual border among the three gives the flight of the row, and the heat is that of an entry
    let c = &all[0].1;
    let row = entry_closed_border::row(world(), c);
    let ends = entry_closed_border::ends(world(), c, BACK_ABOVE);
    println!("{}\n{ends}", row["border"]);
    for k in ["end_position_m", "distance_m", "allowed_m"] {
        assert_eq!(ends[k], row["result"][k], "{k}");
    }
    assert_eq!(ends["peak_aerodynamic_acceleration_m_s2"], row["along"]["peak_aerodynamic_acceleration_m_s2"]);
    let heat = ends["peak_barrel_heat_flux_W_m2"].as_f64().unwrap();
    assert!((1e4..1e6).contains(&heat), "{heat}");
}
