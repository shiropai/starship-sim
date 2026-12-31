//! C136 part 1: moment of the body and the ten flights that measure the time
//! (docs/findings/C136_entry_given_angle_method.md, sections 5 and 6).
//!
//! Pass (fixed before the program was written):
//!  7. moment 0 from C_N when the centre of mass is at the centre of pressure;
//!     less nose-up when it moves to the nose; nose down for C_N = 0, C_A > 0,
//!     z > 0.
//! Checks 2, 3 and 4 are judged by support/entry_given_checks.rs over all cases;
//! here their rules are tried on made-up flights.
//! The ignored tests write flights to C136_OUT.
//! NOT covered: flaps, turning, heat, whether the Ship can do any of it.

#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
#[path = "../support/entry_given.rs"]
mod entry_given;
#[path = "../support/entry_given_cases.rs"]
mod entry_given_cases;
#[path = "../support/entry_given_checks.rs"]
mod entry_given_checks;
#[path = "../support/entry_given_flaps.rs"]
mod entry_given_flaps;
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
mod entry_given_moment;

use entry_given::Stores;
use entry_c50::in_parallel_on;
use entry_given_cases::{Case, Entries, Reach, DEVELOPMENT, LENGTH, SECOND_IS_FINAL};
use entry_given_checks::{verdicts, Flown};
use entry_given_flight::{Lateral, Version};
use entry_given_moment::{moment, range};

#[test]
fn moment_has_the_signs_of_the_method() {
    assert_eq!(moment(1.3, 0.0, 25.0, 25.0, 1.0), 0.0);
    assert!(moment(1.3, 0.2, 25.0, 24.0, 0.0) > moment(1.3, 0.2, 25.0, 26.0, 0.0));
    assert!(moment(0.0, 0.2, 25.0, 20.0, 0.5) < 0.0);
    // every pairing of the ends: by hand
    assert_eq!(range([1.0, 2.0], [-0.5, 0.5], [20.0, 30.0], [24.0, 28.0], [-2.0, 1.0]), [-17.0, 13.0]);
}

#[test]
fn centre_of_part_2a_lies_in_the_body() {
    let s = Stores::load();
    for alpha in [28.0, 38.0, 64.0] {
        let c = s.fast_centre(alpha);
        assert!(c[0] > 0.0 && c[1] < 52.0 && c[1] - c[0] < 0.1 * 52.0, "{alpha}: {c:?}");
    }
}

#[test]
fn cases_are_those_of_the_method() {
    let w = Entries::load();
    let cases = w.main_cases();
    assert_eq!((w.masses.len(), w.programmes.len(), cases.len()), (12, 10, 960));
    assert!(cases.iter().enumerate().all(|(i, c)| !cases[..i].contains(c)));
}

/// Ten flights spread evenly over the list, fixed before any was flown, one
/// after the other on one core.
#[test]
#[ignore = "formal inputs: ten flights to measure the time (ruling 101)"]
fn ten_flights_for_the_time() {
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    let w = Entries::load();
    let cases = w.main_cases();
    let rows: Vec<_> = (0..10).map(|i| {
        let clock = std::time::Instant::now();
        let row = w.row(&cases[i * 97]);
        println!("flight {i}: {:.1} s", clock.elapsed().as_secs_f64());
        row
    }).collect();
    std::fs::write(out, serde_json::to_string_pretty(&serde_json::json!({ "note": "NOT REVIEWED, NOT VALIDATED: ten flights to measure the time", "rows": rows })).unwrap()).unwrap();
}

#[test]
fn rules_of_the_checks_find_what_they_should() {
    let good = Some(Flown { reach: Reach::Yes, range_error: 1.0, crossrange: 100.0, allowed: 300.0, speed: 90.0 });
    let stray = good.map(|f| Flown { crossrange: -400.0, ..f });
    let far = good.map(|f| Flown { reach: Reach::No, range_error: -2e5, ..f });
    let pass = |v: &serde_json::Value| ["check_2", "check_3", "check_4"].map(|k| v[k]["pass"].as_bool().unwrap());
    assert_eq!(pass(&verdicts(&[good, far], &[good, far], &[stray, far], &[stray, far])), [true; 3]);
    // a half step that ends 31 m or 0.2 % elsewhere
    for other in [good.map(|f| Flown { range_error: 32.0, ..f }), good.map(|f| Flown { speed: 90.2, ..f }), None] {
        assert!(!pass(&verdicts(&[good], &[other], &[stray], &[stray]))[0]);
    }
    assert!(!pass(&verdicts(&[good, stray], &[good, stray], &[stray, stray], &[stray, stray]))[1]);
    assert!(!pass(&verdicts(&[None], &[None], &[stray], &[stray]))[1]);
    // on the border: neither passed nor failed
    let border = stray.map(|f| Flown { reach: Reach::Border, ..f });
    let with_border = verdicts(&[good, border], &[good, border], &[stray, border], &[stray, border]);
    assert_eq!((pass(&with_border), &with_border["border"]), ([true; 3], &serde_json::json!([1])));
    assert_eq!([[0.0, 0.0], [0.0, 9.0], [9.0, 0.0], [9.0, 9.0]].map(Reach::of), [Reach::Yes, Reach::Border, Reach::Border, Reach::No]);
    // nothing within reach shows nothing
    assert_eq!(pass(&verdicts(&[far], &[far], &[far], &[far])), [true, false, false]);
    // broken logic that does as well as the right one
    assert!(!pass(&verdicts(&[good], &[good], &[good], &[stray]))[2] && !pass(&verdicts(&[good], &[good], &[stray], &[good]))[2]);
}

/// Until the second version is final only the development cases may fly with it.
#[test]
fn second_version_is_locked_to_the_development_cases() {
    let w = Entries::load();
    for (i, c) in w.main_cases().iter().enumerate() {
        assert_eq!(w.number(c), i);
    }
    let other = Case { version: Version::Second, ..w.main_cases()[DEVELOPMENT + 1] };
    assert!(SECOND_IS_FINAL || w.try_fly(&other, &mut |_| {}).is_err());
}

/// Every 97th row of `cases` is the stored one, to the last digit.
fn assert_unchanged(w: &Entries, cases: &[Case], stored: &serde_json::Value) {
    for i in (0..10).map(|i| i * 97) {
        assert!(through_text(&w.row(&cases[i])) == stored["sets"]["plain"][i], "case {i}");
    }
}

/// Both versions after a change of the program, against the result files of the
/// first round (C136_ROUND1) and of the second version (C136_STORED).
#[test]
#[ignore = "needs the result files"]
fn stored_flights_are_unchanged() {
    let w = Entries::load();
    assert_unchanged(&w, &w.main_cases(), &read_file("C136_ROUND1"));
    assert_unchanged(&w, &second_version(&w), &read_file("C136_STORED"));
}

/// Cores and longest time [s] of the full run (rulings 104 and 107).
const CORES: usize = 8;
const LONGEST: u64 = 4_500;

/// Longest time [s] of the completion and of the report-only sets (ruling 108).
const LONGEST_COMPLETION: u64 = 2_700;
const LONGEST_REPORT_ONLY: u64 = 5_400;
/// Longest time [s] of the run for moment ÷ (q S): below one hour.
const LONGEST_LENGTHS: u64 = 3_300;

type Change = fn(&Case) -> Case;
const KINDS: [(&str, Change); 4] = [("plain", |c| *c), ("half step", |c| Case { steps: 2 * c.steps, ..*c }), ("never reverses", |c| Case { lateral: Lateral::NeverReverse, ..*c }), ("wrong way", |c| Case { lateral: Lateral::WrongWay, ..*c })];

fn read_file(variable: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(std::env::var(variable).expect(variable)).unwrap()).unwrap()
}

/// The row as it reads back from a file written before moment ÷ (q S) was kept.
fn through_text(row: &serde_json::Value) -> serde_json::Value {
    let mut read: serde_json::Value = serde_json::from_str(&row.to_string()).unwrap();
    for band in read["along"]["bands"].as_array_mut().into_iter().flatten() {
        band.as_object_mut().unwrap().remove(LENGTH);
    }
    read
}

/// Flies `cases` four times (as they are, half step, two broken logics), judges
/// checks 2, 3 and 4 and stores all in C136_OUT. Rows that `stored` already holds
/// are taken from there and not flown. When the time is over no further flight
/// starts and what there is is stored without a verdict.
fn fly_and_judge(w: &Entries, cases: &[Case], stored: &serde_json::Value, longest: u64) {
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    let clock = std::time::Instant::now();
    let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
    let note = "NOT REVIEWED, NOT VALIDATED, simulated: bounds, not probabilities; body only, no flaps";
    let write = |v: serde_json::Value| std::fs::write(&out, serde_json::to_string(&v).unwrap()).unwrap();
    let mut sets = serde_json::Map::new();
    let mut read = Vec::new();
    for (name, change) in KINDS {
        let rows = in_parallel_on(CORES, &numbered, |(i, c)| {
            let known = &stored["sets"][name][*i];
            if !known.is_null() { return Some(known.clone()) }
            (clock.elapsed().as_secs() < longest).then(|| w.row(&change(c)))
        });
        let complete = rows.iter().all(Option::is_some);
        read.push(rows.iter().map(|r| r.as_ref().and_then(Flown::read)).collect::<Vec<_>>());
        sets.insert(name.into(), serde_json::json!(rows));
        write(serde_json::json!({ "note": note, "complete": false, "sets": sets }));
        println!("{name}: {} s, complete: {complete}", clock.elapsed().as_secs());
        assert!(complete, "the time is over: stored without a verdict");
    }
    let checks = verdicts(&read[0], &read[1], &read[2], &read[3]);
    write(serde_json::json!({ "note": note, "complete": true, "checks": checks, "sets": sets }));
    println!("{checks}");
    let missed = checks["check_3"]["cases_not_passing"].as_array().unwrap();
    let fresh = missed.iter().filter(|i| i.as_u64().unwrap() as usize % DEVELOPMENT != 0).count();
    println!("check 3: {} not passing, {fresh} of them outside every tenth case of this list", missed.len());
}

fn second_version(w: &Entries) -> Vec<Case> {
    w.main_cases().into_iter().map(|c| Case { version: Version::Second, ..c }).collect()
}

/// For each case the first one in the list with the same track: the track knows
/// the entry mass only, not the ship's name or centre of mass (ruling 108).
fn first_alike(w: &Entries, cases: &[Case]) -> Vec<usize> {
    let alike = |a: &Case, b: &Case| w.masses[a.mass].entry == w.masses[b.mass].entry && Case { mass: 0, ..*a } == Case { mass: 0, ..*b };
    cases.iter().map(|c| cases.iter().position(|d| alike(c, d)).unwrap()).collect()
}

#[test]
fn the_960_cases_are_800_tracks() {
    let w = Entries::load();
    let first = first_alike(&w, &w.main_cases());
    let twice: Vec<usize> = (0..first.len()).filter(|i| first[*i] != *i).collect();
    assert_eq!((first.len(), twice.len()), (960, 160));
    // both of a pair are development cases, or neither is
    assert!(twice.iter().all(|i| i - first[*i] == 480 && i % DEVELOPMENT == first[*i] % DEVELOPMENT));
}

/// Cases with the same track must have the same `result`, to the last digit.
fn assert_twins_agree(first: &[usize], rows: &serde_json::Value, name: &str) {
    for (i, j) in first.iter().enumerate().filter(|(i, j)| i != *j) {
        let both = [&rows[i], &rows[*j]];
        if both.iter().all(|r| !r.is_null()) {
            assert!(!both[0]["result"].is_null() && both[0]["result"] == both[1]["result"], "{name}: {i} and {j}");
        }
    }
}

/// Flies what the stopped run of the second version (C136_STORED) lacks and judges
/// all four sets together (ruling 108, section 3). First twelve stored flights are
/// flown again and must be the same to the last digit. C136_OUT must be a new file.
#[test]
#[ignore = "formal run: completes the stopped one (ruling 108)"]
fn complete_the_second_version() {
    assert!(SECOND_IS_FINAL, "the second version is not final");
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    assert!(!std::path::Path::new(&out).exists(), "{out} exists: not overwritten");
    let clock = std::time::Instant::now();
    let stored = read_file("C136_STORED");
    let w = Entries::load();
    let cases = second_version(&w);
    let never = stored["sets"]["never reverses"].as_array().unwrap();
    let flown = |i: &usize| !never[*i].is_null();
    let ends = [(0..never.len()).find(flown).unwrap(), (0..never.len()).rev().find(flown).unwrap()];
    let again: Vec<(usize, usize)> = (0..10).map(|i| (0, i * 97)).chain(ends.map(|i| (2, i))).collect();
    let same = in_parallel_on(CORES, &again, |(k, i)| through_text(&w.row(&KINDS[*k].1(&cases[*i]))) == stored["sets"][KINDS[*k].0][*i]);
    println!("flown again (set, case): {again:?}, the same: {same:?}, {} s", clock.elapsed().as_secs());
    assert!(same.iter().all(|s| *s), "not the stored flights");
    let first = first_alike(&w, &cases);
    for (name, _) in KINDS {
        assert_twins_agree(&first, &stored["sets"][name], name);
    }
    fly_and_judge(&w, &cases, &stored, LONGEST_COMPLETION - clock.elapsed().as_secs());
    let merged = read_file("C136_OUT");
    for (name, _) in KINDS {
        assert_twins_agree(&first, &merged["sets"][name], name);
    }
    println!("flights with the same track agree");
}

/// Report only: the main cases with the base pressure, and with the guidance using
/// the other end of both C_N and C_A than the simulation (method, sections 3, 4).
fn report_only_sets(w: &Entries) -> [(&'static str, Vec<Case>); 2] {
    let cases = second_version(w);
    [
        ("base pressure", cases.iter().map(|c| Case { base_pressure: true, ..*c }).collect()),
        ("crossed ends", cases.iter().map(|c| Case { onboard: c.upper.map(|u| !u), ..*c }).collect()),
    ]
}

#[test]
fn report_only_sets_differ_from_the_main_cases_as_written() {
    let w = Entries::load();
    let [(_, base), (_, crossed)] = report_only_sets(&w);
    assert!(base.len() == 960 && base.iter().all(|c| c.base_pressure && c.onboard == c.upper));
    assert!(crossed.len() == 960 && crossed.iter().all(|c| !c.base_pressure && c.onboard[0] != c.upper[0] && c.onboard[1] != c.upper[1]));
}

/// Flown once, no verdict, only when check 4 has passed in C136_STORED (ruling 108).
#[test]
#[ignore = "formal run, report only: after check 4 has passed (ruling 108)"]
fn base_pressure_and_crossed_ends() {
    let judged = read_file("C136_STORED");
    assert!(judged["complete"] == true && judged["checks"]["check_4"]["pass"] == true, "check 4 has not passed");
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    assert!(!std::path::Path::new(&out).exists(), "{out} exists: not overwritten");
    let clock = std::time::Instant::now();
    let w = Entries::load();
    let mut sets = serde_json::Map::new();
    let mut complete = true;
    for (name, cases) in report_only_sets(&w) {
        let rows = in_parallel_on(CORES, &cases, |c| (clock.elapsed().as_secs() < LONGEST_REPORT_ONLY).then(|| w.row(c)));
        complete &= rows.iter().all(Option::is_some);
        sets.insert(name.into(), serde_json::json!(rows));
        let note = "NOT REVIEWED, NOT VALIDATED, simulated, REPORT ONLY: bounds, not probabilities; body only, no flaps";
        std::fs::write(&out, serde_json::json!({ "note": note, "complete": complete && sets.len() == 2, "sets": sets }).to_string()).unwrap();
        println!("{name}: {} s, complete: {complete}", clock.elapsed().as_secs());
    }
    assert!(complete, "the time is over: stored as it is");
}

/// Moment ÷ (q S) of all three sets (ruling 112, section 3). The flights are the
/// stored ones (C136_STORED, C136_REPORT_ONLY): each must agree to the last digit,
/// so nothing but the new column can differ. C136_OUT must be a new file.
#[test]
#[ignore = "formal run: one more column for the stored flights (ruling 112)"]
fn moment_lengths_of_the_stored_flights() {
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    assert!(!std::path::Path::new(&out).exists(), "{out} exists: not overwritten");
    let (stored, report) = (read_file("C136_STORED"), read_file("C136_REPORT_ONLY"));
    let clock = std::time::Instant::now();
    let w = Entries::load();
    let [base, crossed] = report_only_sets(&w);
    let all = [("plain", second_version(&w), &stored), (base.0, base.1, &report), (crossed.0, crossed.1, &report)];
    let mut sets = serde_json::Map::new();
    for (name, cases, known) in all {
        let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
        let rows = in_parallel_on(CORES, &numbered, |(i, c)| {
            if clock.elapsed().as_secs() >= LONGEST_LENGTHS { return None }
            let row = w.row(c);
            assert!(through_text(&row) == known["sets"][name][*i], "{name} {i}: not the stored flight");
            Some(row["along"]["bands"].as_array().unwrap().iter().map(|b| serde_json::json!({ "band": b["band"], LENGTH: b[LENGTH] })).collect::<Vec<_>>())
        });
        println!("{name}: {} s", clock.elapsed().as_secs());
        assert!(rows.iter().all(Option::is_some), "the time is over: nothing stored");
        sets.insert(name.into(), serde_json::json!(rows));
    }
    let note = "NOT REVIEWED, NOT VALIDATED, simulated: bounds, not probabilities; body only, no flaps; same flights as stored, no new result";
    std::fs::write(&out, serde_json::json!({ "note": note, "complete": true, "sets": sets }).to_string()).unwrap();
}

/// All 960 main cases with checks 2, 3 and 4, first version.
#[test]
#[ignore = "formal run (ruling 104)"]
fn all_main_cases() {
    let w = Entries::load();
    fly_and_judge(&w, &w.main_cases(), &serde_json::Value::Null, LONGEST);
}

/// All 960 main cases with the second version; runs only when it is final. Check
/// 3 is also counted for the 864 cases not used in the development.
#[test]
#[ignore = "formal run: only after the review of the final program (ruling 106)"]
fn all_main_cases_second_version() {
    assert!(SECOND_IS_FINAL, "the second version is not final");
    let w = Entries::load();
    let cases = second_version(&w);
    fly_and_judge(&w, &cases, &serde_json::Value::Null, LONGEST);
}

/// The 96 development cases with the second version (ruling 105, section 4).
#[test]
#[ignore = "development of the second lateral logic"]
fn development_cases() {
    let w = Entries::load();
    let cases: Vec<Case> = w.main_cases().into_iter().step_by(DEVELOPMENT).map(|c| Case { version: Version::Second, ..c }).collect();
    assert_eq!(cases.len(), 96);
    fly_and_judge(&w, &cases, &serde_json::Value::Null, LONGEST);
}
