//! C135 part 1, groups B and C: the booster falls at 10 or 19 deg to the stream,
//! and the moments about its centre of mass (docs/findings/
//! C135_booster_return_method.md, section 13). Simulated, not validated; the
//! attitude is given, nothing here says that it can be held. C135 is NOT done
//! with this.
//!
//! Pass (fixed before the first flight of either group):
//!   1. the numbers of cases are those of section 6;
//!   2. centre of mass and body moment agree with the reviewed Python rules to
//!      1e-9 at 400 fixed places;
//!   3. the moment is that of r x F added up part by part, to 1e-9;
//!   4. at 0 deg, with the ends of group A, the landing burn is that of group A;
//!   5. counterexamples: lift to the other side moves the other way; the wake to
//!      the other side too; the turned-round jets turn the moment round;
//!   6. half the step: moved by less than 1 m or 0.1 % more, landing burn lit
//!      within 1 m;
//!   7. illegal numbers are refused;
//!   8. a trial of the landing burn that uses up everything is no error;
//!   9. three trials that ended high up at half the dry mass are no answer
//!      (ruling 121), and an answer ends at the catch height;
//!  10. the moment of the thrust is that of r x F; 19 deg is never "possible".
//!
//! `c135_groups_b_and_c` (ignored): C135_GROUP is B or C, C135_RUN a new file,
//! C135_COMMIT the program, C135_A the file of group A its burns are compared
//! with. C135_EVERY=n takes every n-th source and every n-th of its flights.

#[path = "../support/booster_return.rs"]
mod booster_return;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/return_cases.rs"]
mod return_cases;
#[path = "../support/return_lean.rs"]
mod return_lean;

use booster_return::{earth, return_air, stagings};
use booster_stage::report;
use nalgebra::Vector3;
use return_cases::{choices, STEP};
use return_lean::{case_of, falls, faults, gimbal_note, rows, sources, stations, try_down, try_fall_row, try_landing_row, try_lean, try_source, try_straight, Again, Fall, Seen, Source, JETS, WAYS};
use serde_json::{json, Value};
use starship_core::mission::booster_air::{Body, End, Ends};
use starship_core::mission::booster_moment::{Alone, Roll, Stations};
use starship_core::mission::booster_return::{Engines, Lean, Phase, NO_JETS};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

const ENDS: Ends = Ends { body_axial: End::Least, fins_axial: End::Least, fins_inner: false, engine_end: false, crossflow: End::Least, fins_normal: End::Least, above_table: 0.0, body: Body::Rule };
const FALL: Fall = Fall { angle: 2, way: 0, engine_end: true, crossflow: End::Most, fins_normal: End::Most, fins_axial: End::Most, again: Again::Outer };

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0), "{a} {b}");
}

#[test]
fn c135_b1_the_cases_are_those_of_the_method() {
    let (starts, all) = (stagings(), falls(true));
    assert_eq!((all.len(), falls(false).len()), (640, 384));
    assert_eq!(all[..384], falls(false));
    assert!(all.iter().enumerate().all(|(i, f)| !all[..i].contains(f)));
    let (b, c) = (sources(&starts, false), sources(&starts, true));
    assert_eq!((b.len(), c.len()), (64, 16));
    // two rolls; the first 128 falls count, the rest is comparison
    assert_eq!((b.len() * 128 * 2, c.len() * 128 * 2 * JETS.len()), (16_384, 2 * 6_144));
    assert!(all[..128].iter().all(|f| f.again == Again::Outer));
}

/// One booster whose centre of mass is at the engine end.
fn at_the_engine_end(s: &Stations) -> Stations {
    Stations { boosters: vec![Alone { dry_station: 0.0, ..s.boosters[0] }], ..s.clone() }
}

#[test]
fn c135_b2_agrees_with_python() {
    let (air, s) = (return_air(), stations());
    s.check().unwrap();
    let base = at_the_engine_end(&s);
    let points = report("data/reference/c135/return_moment_points.json");
    for p in points["rows"].as_array().unwrap() {
        let x = |i: usize| p[i].as_f64().unwrap();
        let angle = air.angles.iter().position(|a| *a == x(2)).unwrap();
        let leg = air.try_leg(x(0)).unwrap();
        let mut found = [f64::INFINITY, f64::NEG_INFINITY];
        for engine_end in [false, true] {
            for crossflow in [End::Least, End::Most] {
                let m = base.try_at(&air, leg, x(0), x(1), angle, &Ends { engine_end, crossflow, ..ENDS }, NO_JETS, base.boosters[0].dry, Roll::Windward).unwrap();
                found = [found[0].min(m.body[0]), found[1].max(m.body[1])];
            }
        }
        close(found[0], x(3));
        close(found[1], x(4));
        for (b, k) in s.boosters.iter().zip(6..) {
            close(b.try_centre(x(5)).unwrap(), x(k));
        }
    }
}

/// x to the nose, y the way the stream crosses the body: every force at its place.
#[test]
fn c135_b3_the_moment_is_r_cross_f() {
    let (air, s) = (return_air(), stations());
    let (mach, reynolds, mass) = (0.9, 2e8, 500_000.0);
    let leg = air.try_leg(mach).unwrap();
    for (roll, side) in [(Roll::Windward, -1.0), (Roll::Leeward, 1.0)] {
        for jets in JETS {
            let ends = Ends { engine_end: true, crossflow: End::Most, ..ENDS };
            let p = air.try_parts(leg, mach, reynolds, 1, &ends).unwrap();
            let shift = s.shifts.iter().find(|x| mach <= x[0]).unwrap()[1];
            let mut range = [f64::INFINITY, f64::NEG_INFINITY];
            for b in &s.boosters {
                let about = b.try_centre(mass).unwrap();
                let turn = |x: f64, y: f64, axial: f64, normal: f64| Vector3::new(x - about, y, 0.0).cross(&Vector3::new(axial * jets[1], normal * jets[0], 0.0)).z;
                for way in [-shift, shift] {
                    let body = turn(s.middle + way, 0.0, 0.0, p.crossflow) + turn(way, 0.0, 0.0, p.engine_end);
                    // eight pairs of ends of the axial force, eight of the normal force
                    for ends in 0..64usize {
                        let end = |i: usize| (ends >> i) & 1;
                        let fins: f64 = [side * s.arm, 0.0, 0.0].into_iter().enumerate().map(|(i, y)| turn(s.fins, y, p.fins_axial[end(i)] / 3.0, p.fins_normal[end(i + 3)] / 3.0)).sum();
                        range = [range[0].min(body + fins), range[1].max(body + fins)];
                    }
                }
            }
            let m = s.try_at(&air, leg, mach, reynolds, 1, &ends, jets, mass, roll).unwrap();
            close(m.pitch[0], range[0]);
            close(m.pitch[1], range[1]);
        }
    }
}

fn source(landing: bool) -> Source {
    sources(&stagings(), landing)[0]
}

#[test]
fn c135_b4_at_0_deg_it_is_group_a() {
    let (e, air, starts, s) = (earth(), return_air(), stagings(), source(true));
    let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
    let f = Fall { fins_axial: s.choice.drag, ..FALL };
    let c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
    let end = try_straight(&c, &flown, true).unwrap().unwrap();
    assert!((end.s.r - flown.end.s.r).norm() < 1.0 && (end.s.m - flown.end.s.m).abs() < 1.0, "{:?}", end.s.r - flown.end.s.r);
}

#[test]
fn c135_b5_the_other_side_is_the_other_way() {
    let (e, air, starts, places) = (earth(), return_air(), stagings(), stations());
    let s = source(false);
    let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
    let moved = |f: Fall| {
        let c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
        let straight = try_straight(&c, &flown, false).unwrap();
        let r = try_fall_row(&c, &places, &flown, &f, &straight).unwrap();
        [r["moved_m"][0].as_f64().unwrap(), r["moved_m"][1].as_f64().unwrap()]
    };
    let ways = [0, 1, 2, 3].map(|way| moved(Fall { way, ..FALL }));
    for (m, (name, _)) in ways.iter().zip(WAYS) {
        println!("C135 check b5: lift {name}: {:.0} m out, {:.0} m to the right", m[0], m[1]);
    }
    assert!(ways[0][0] < ways[1][0] && ways[2][1] < 0.0 && ways[3][1] > 0.0);
    // C8 only between Mach 1.5 and 2.86, the wake only below 0.6: group B ends above
    assert!(moved(Fall { again: Again::Measured, ..FALL }) != ways[0]);
    assert!(moved(Fall { again: Again::WakeAlong, ..FALL }) == ways[0]);
    let s = source(true);
    let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
    let to_the_right = [Again::WakeAlong, Again::WakeAgainst, Again::Outer].map(|again| {
        let f = Fall { again, ..FALL };
        let c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
        let straight = try_straight(&c, &flown, true).unwrap();
        try_landing_row(&c, &places, &flown, &f, &straight).unwrap()["moved_m"][1].as_f64().unwrap()
    });
    let [a, b, none] = to_the_right;
    println!("C135 check b5: wake {:.0} and {:.0} m to the right", a - none, b - none);
    assert!((a - none) * (b - none) < 0.0);
    let at = |jets| places.try_at(&air, air.try_leg(0.5).unwrap(), 0.5, 1e8, 1, &ENDS, jets, 4e5, Roll::Windward).unwrap();
    let (plain, round) = (at([1.0, 0.0]), at(JETS[2]));
    assert_eq!(plain.pitch, [-round.pitch[1], -round.pitch[0]]);
    assert_eq!(at(JETS[1]).pitch, [0.0, 0.0]);
}

#[test]
fn c135_b6_half_the_step() {
    let (e, air, starts, places) = (earth(), return_air(), stagings(), stations());
    for landing in [false, true] {
        let s = source(landing);
        let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
        for way in 0..WAYS.len() {
            let f = Fall { way, ..FALL };
            let at = |step: f64| {
                let mut c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
                c.booster.step = step;
                let straight = try_straight(&c, &flown, landing).unwrap();
                if landing { try_landing_row(&c, &places, &flown, &f, &straight) } else { try_fall_row(&c, &places, &flown, &f, &straight) }.unwrap()
            };
            let (a, b) = (at(STEP), at(0.5 * STEP));
            for i in 0..2 {
                let (x, y) = (a["moved_m"][i].as_f64().unwrap(), b["moved_m"][i].as_f64().unwrap());
                println!("C135 check b6: landing {landing}, {}: {x:.3} m, half the step {:+.4} m", WAYS[way].0, y - x);
                assert!((x - y).abs() < 1.0f64.max(1e-3 * x.abs()));
            }
            if landing {
                let height = |r: &Value| r["ignition_height_m"].as_f64().unwrap();
                assert!((height(&a) - height(&b)).abs() < 1.0);
            }
        }
    }
}

#[test]
fn c135_b7_illegal_numbers_are_refused() {
    let (air, s) = (return_air(), stations());
    let leg = air.try_leg(0.5).unwrap();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(Stations { arm: bad, ..s.clone() }.check().is_err() && Stations { shifts: vec![[1.0, f64::NAN]], ..s.clone() }.check().is_err());
        assert!(s.boosters[0].try_centre(bad).is_err());
        assert!(s.try_at(&air, leg, bad, 1e8, 1, &ENDS, NO_JETS, 4e5, Roll::Windward).is_err());
        assert!(s.try_at(&air, leg, 0.5, bad, 1, &ENDS, NO_JETS, 4e5, Roll::Windward).is_err());
    }
    assert!(s.try_at(&air, leg, 0.5, 1e8, 1, &ENDS, [f64::NAN, 1.0], 4e5, Roll::Windward).is_err());
    assert!(s.try_at(&air, leg, 0.5, 1e8, 3, &ENDS, NO_JETS, 4e5, Roll::Windward).is_err(), "30 deg is not in the table");
    let full: f64 = s.boosters[0].dry + s.boosters[0].liquids.iter().map(|l| l.full).sum::<f64>();
    assert!(s.boosters[0].try_centre(full).is_ok() && s.boosters[0].try_centre(1.001 * full).is_err());
    let (e, starts, src) = (earth(), stagings(), source(false));
    let flown = try_source(&e, &air, &starts, &src).unwrap().unwrap();
    let c = case_of(&e, &air, &starts[src.choice.start], &src, &FALL);
    assert!(try_down(&c, flown.burn_end, Lean { angle: 1, lift: Vector3::zeros() }, 1000.0, &mut |_, _| {}).is_err());
    assert!(try_lean(&e, &flown.burn_end, 1, 0).is_ok());
}

/// Too heavy for 40 % throttle, with the force turned round: trials of the landing
/// burn that begin early use up everything. That is an answer, not an error.
#[test]
fn c135_b8_a_trial_may_use_up_everything() {
    let (e, air, starts, places) = (earth(), return_air(), stagings(), stations());
    let s = sources(&starts, true)[14];
    let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
    for (way, crossflow, fins_normal) in [(0, End::Most, End::Least), (1, End::Least, End::Most)] {
        let f = Fall { way, crossflow, fins_normal, ..FALL };
        let mut c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
        c.order.landing_jets = JETS[2];
        let r = try_landing_row(&c, &places, &flown, &f, &Err(json!("not asked"))).unwrap();
        println!("C135 check b8: {}", r["none"]);
        assert!(r["possible"] == true || !r["reasons"].is_null() || !r["none"].is_null());
        c.order.landing_least_mass = 0.0;
        assert!(try_landing_row(&c, &places, &flown, &f, &Err(json!("not asked"))).is_err());
    }
}

/// Found by the supervisor: here the search took a trial that had become too light
/// 115, 7,363 and 2,588 m above the catch height for the end of a landing.
#[test]
fn c135_b9_too_light_high_up_is_no_landing() {
    let (e, air, starts, places) = (earth(), return_air(), stagings(), stations());
    let (all, down) = (sources(&starts, true), falls(true));
    for (job, falls_of) in [(6, &[66][..]), (15, &[93, 123][..])] {
        let s = all[job];
        let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
        for i in falls_of {
            let mut c = case_of(&e, &air, &starts[s.choice.start], &s, &down[*i]);
            c.order.landing_jets = JETS[2];
            let r = try_landing_row(&c, &places, &flown, &down[*i], &Err(json!("not asked"))).unwrap();
            println!("C135 check b9: {job} {i}: {} {} {}", r["none"], r["end_height_m"], r["reasons"]);
            // no answer, or one that really ends at the catch height
            assert!(!r["none"].is_null() || r["end_height_m"].as_f64().unwrap().abs() < return_cases::HEIGHT, "{r}");
        }
    }
}

#[test]
fn c135_b10_the_thrust_turns_too() {
    let (e, air, starts, places) = (earth(), return_air(), stagings(), stations());
    let s = source(true);
    let flown = try_source(&e, &air, &starts, &s).unwrap().unwrap();
    for angle in [1, 2] {
        let f = Fall { angle, ..FALL };
        let c = case_of(&e, &air, &starts[s.choice.start], &s, &f);
        let r = try_landing_row(&c, &places, &flown, &f, &Err(json!("not asked"))).unwrap();
        assert!(r["end_height_m"].as_f64().unwrap().abs() < return_cases::HEIGHT, "{r}");
        assert_eq!(r["possible"].is_null(), angle == 2);
        assert!(gimbal_note(air.angles[angle]).starts_with(if angle == 2 { "only compared" } else { "uses 95 %" }));
        // one step by hand: against the way over the ground, at the engine end
        let mut seen = Seen::new(&c, &places);
        let lean = try_lean(&e, &flown.burn_end, angle, f.way).unwrap();
        let phase = Phase { engines: Engines::Brake { count: c.order.landing_engines[0], throttle: c.order.landing_throttle }, lean, jets: NO_JETS };
        seen.see(&flown.ignition, &phase);
        let force = c.booster.try_motion(flown.ignition.t, &flown.ignition.s, flown.ignition.leg, &phase).unwrap().thrust;
        let (sin, cos) = air.angles[angle].to_radians().sin_cos();
        // x to the nose, y the way the stream crosses the body: the thrust points with
        // the stream, and the turn that makes the angle smaller is that of a force
        // across at the nose
        let by_hand = places.boosters.iter().map(|b| Vector3::new(-b.try_centre(flown.ignition.s.m).unwrap(), 0.0, 0.0).cross(&Vector3::new(force * cos, force * sin, 0.0)).z / 1e6);
        let (least, most) = by_hand.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), m| (a.min(m), b.max(m)));
        let rows = seen.try_rows().unwrap();
        println!("C135 check b10: {} deg, {:.1} MN: {least:.0} to {most:.0} MN m", air.angles[angle], force / 1e6);
        close(rows[0][7][0].as_f64().unwrap(), least);
        close(rows[0][7][1].as_f64().unwrap(), most);
        assert!(most < 0.0);
    }
}

/// The burn of a source as group A stored it: pitch, burn and mass.
fn stored(lines: &[Value], choices: &[return_cases::Choice], s: &Source) -> Option<[f64; 3]> {
    let job = choices.iter().position(|c| c == &s.choice).expect("a case of group A");
    let row = lines.iter().rev().find(|l| l["job"] == job)?;
    let r = &row["rows"][if s.cheapest { "cheapest" } else { "level" }];
    Some([r["pitch_deg"].as_f64()?, r["burn_first_s"].as_f64()?, r["staging_mass_kg"].as_f64()?])
}

#[test]
#[ignore = "groups B and C: only after the review of the program"]
fn c135_groups_b_and_c() {
    let of = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let (group, file, commit) = (of("C135_GROUP"), of("C135_RUN"), of("C135_COMMIT"));
    assert!(group == "B" || group == "C");
    assert!(commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()), "C135_COMMIT: the whole hash");
    let before: Vec<Value> = std::fs::read_to_string(of("C135_A")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let every: usize = std::env::var("C135_EVERY").map_or(1, |v| v.parse().unwrap());
    let (starts, air, places, landing) = (stagings(), return_air(), stations(), group == "C");
    places.check().unwrap();
    air.check().unwrap();
    let (all, known) = (sources(&starts, landing), choices(starts.len()));
    let jobs: Vec<usize> = (0..all.len()).step_by(every).collect();
    let keep = std::fs::OpenOptions::new().write(true).create_new(true).open(&file).expect("C135_RUN: a new file");
    let (next, keep) = (AtomicUsize::new(0), Mutex::new((keep, 0usize)));
    writeln!(keep.lock().unwrap().0, "{}", json!({ "label": "simulated, not validated; attitude given", "group": group, "commit": commit, "every": every, "angles": air.angles[1..3].iter().map(|a| gimbal_note(*a)).collect::<Vec<_>>() })).unwrap();
    let begun = Instant::now();
    let work = || {
        let e = earth();
        while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let at = Instant::now();
            let r = rows(&e, &air, &places, &starts, &all[*job], landing, every);
            // the same burn as in group A, or the row says so
            let old = stored(&before, &known, &all[*job]);
            let new = (!r["aim"].is_null()).then(|| ["pitch_deg", "burn_first_s", "staging_mass_kg"].map(|k| r["aim"][k].as_f64().unwrap()));
            let same = match (old, new) {
                (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-9 * x.abs().max(1.0)),
                (a, b) => a.is_none() && b.is_none(),
            };
            let mut keep = keep.lock().unwrap();
            keep.1 += faults(&r) + usize::from(!same);
            writeln!(keep.0, "{}", json!({ "job": job, "seconds": at.elapsed().as_secs_f64(), "burn_is_that_of_group_a": same, "rows": r })).unwrap();
        }
    };
    std::thread::scope(|s| (0..8).for_each(|_| drop(s.spawn(work))));
    let wrong = keep.into_inner().unwrap().1;
    println!("C135 group {group}: {} of {} sources in {:?}, {wrong} errors or other burns", jobs.len(), all.len(), begun.elapsed());
    assert_eq!(wrong, 0, "not finished: send it as it is");
}
