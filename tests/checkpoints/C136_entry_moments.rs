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
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
mod entry_given_moment;

use entry_given::Stores;
use entry_c50::in_parallel_on;
use entry_given_cases::{Case, Entries, Reach, DEVELOPMENT, SECOND_IS_FINAL};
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

/// The first version after the change of the program: every 97th row is the one
/// stored in the first round (C136_ROUND1), to the last digit.
#[test]
#[ignore = "needs the result file of the first round"]
fn first_version_is_unchanged() {
    let text = std::fs::read_to_string(std::env::var("C136_ROUND1").expect("C136_ROUND1")).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    let w = Entries::load();
    let cases = w.main_cases();
    for i in (0..10).map(|i| i * 97) {
        // through text, as the stored one
        let row: serde_json::Value = serde_json::from_str(&w.row(&cases[i]).to_string()).unwrap();
        assert!(row == stored["sets"]["plain"][i], "case {i}");
    }
}

/// Cores and longest time [s] of the full run (rulings 104 and 107).
const CORES: usize = 8;
const LONGEST: u64 = 4_500;

/// Flies `cases` four times (as they are, half step, two broken logics), judges
/// checks 2, 3 and 4 and stores all in C136_OUT. When the time is over no further
/// flight starts and what there is is stored without a verdict.
fn fly_and_judge(w: &Entries, cases: &[Case]) {
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    let clock = std::time::Instant::now();
    let note = "NOT REVIEWED, NOT VALIDATED, simulated: bounds, not probabilities; body only, no flaps";
    let write = |v: serde_json::Value| std::fs::write(&out, serde_json::to_string(&v).unwrap()).unwrap();
    let kinds: [(&str, fn(&Case) -> Case); 4] = [("plain", |c| *c), ("half step", |c| Case { steps: 2 * c.steps, ..*c }), ("never reverses", |c| Case { lateral: Lateral::NeverReverse, ..*c }), ("wrong way", |c| Case { lateral: Lateral::WrongWay, ..*c })];
    let mut sets = serde_json::Map::new();
    let mut read = Vec::new();
    for (name, change) in kinds {
        let rows = in_parallel_on(CORES, cases, |c| (clock.elapsed().as_secs() < LONGEST).then(|| w.row(&change(c))));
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

/// All 960 main cases with checks 2, 3 and 4, first version.
#[test]
#[ignore = "formal run (ruling 104)"]
fn all_main_cases() {
    let w = Entries::load();
    fly_and_judge(&w, &w.main_cases());
}

/// All 960 main cases with the second version; runs only when it is final. Check
/// 3 is also counted for the 864 cases not used in the development.
#[test]
#[ignore = "formal run: only after the review of the final program (ruling 106)"]
fn all_main_cases_second_version() {
    assert!(SECOND_IS_FINAL, "the second version is not final");
    let w = Entries::load();
    let cases: Vec<Case> = w.main_cases().into_iter().map(|c| Case { version: Version::Second, ..c }).collect();
    fly_and_judge(&w, &cases);
}

/// The 96 development cases with the second version (ruling 105, section 4).
#[test]
#[ignore = "development of the second lateral logic"]
fn development_cases() {
    let w = Entries::load();
    let cases: Vec<Case> = w.main_cases().into_iter().step_by(DEVELOPMENT).map(|c| Case { version: Version::Second, ..c }).collect();
    assert_eq!(cases.len(), 96);
    fly_and_judge(&w, &cases);
}
