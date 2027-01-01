// The lists of flights of the closed loop and the run that keeps them
// (C136_closed_loop_method.md, section 8). Verdicts: tools/c136_closed_verdicts.py.
#![allow(dead_code)]

use super::entry_closed_cases::{truths, Case, ClosedWorld, Density, Errors, FILTERED, JUDGED, LIMITS, MIDDLE};
use starship_core::gnc::closed::rules::{Last, Learning, Rules, LAST};
use starship_core::gnc::closed::nav::Outage;
use starship_core::gnc::closed::orders::Lateral;
use starship_core::gnc::closed::STEPS;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// Every this many of the 1,800 also with half the step (check 4).
const HALF_STEP_EVERY: usize = 11;

pub type Listed = (String, Case);

fn list(name: &str, from: &[Case], change: impl Fn(&Case) -> Case) -> Vec<Listed> {
    from.iter().map(|c| (name.to_string(), change(c))).collect()
}

fn known(c: &Case) -> Case {
    Case { onboard: c.truth, errors: Errors::None, ..c.clone() }
}

/// 7,564 flights.
pub fn development(w: &ClosedWorld) -> Vec<Listed> {
    let all = w.development();
    // both coefficients wrong: the first four of the nine
    let both = &all[..4 * all.len() / truths().len()];
    let every: Vec<Case> = all.iter().step_by(HALF_STEP_EVERY).cloned().collect();
    [
        list("development: main", &all, Case::clone),
        LIMITS.iter().filter(|a| **a != JUDGED).flat_map(|a| list(&format!("development: {a} deg/s2"), both, |c| Case { limit: *a, ..c.clone() })).collect(),
        list("development: no attitude error", both, |c| Case { errors: Errors::NoAttitude, ..c.clone() }),
        list("development: everything known", both, known),
        list("development: half step", &every, |c| Case { steps: 2 * STEPS, ..c.clone() }),
    ]
    .concat()
}

/// The development flights in the order of ruling 122, fixed before any distance
/// was seen: 328 that show every truth, mass and programme, both steps; 2,436, the
/// rest of what is judged; 4,800 that are only reported.
pub fn batches(w: &ClosedWorld) -> [Vec<Listed>; 3] {
    let mut out = [vec![], vec![], vec![]];
    for (set, c) in development(w) {
        let i = match set.as_str() {
            "development: half step" => 0,
            "development: main" => usize::from(c.number % HALF_STEP_EVERY != 0),
            "development: everything known" => 1,
            _ => 2,
        };
        out[i].push((set, c));
    }
    out
}

/// Ruling 127, section 6: every 11th from the 5th on, of the table and of the four
/// opposite truths. Fifteen of the table were flown before with everything known
/// (rulings 119 to 121), none with an error of the sensors.
const NEW_FROM: usize = 5;

/// The opposite truths are judged on their own (ruling 129, section 4): every third
/// from 1,802 on. Every fifth would meet only 4 of the 20 pairs of programme and side.
const OPPOSITE_FROM: usize = 2;
const OPPOSITE_EVERY: usize = 3;
/// Of these, one in so many again with half the step.
const OPPOSITE_HALF_STEP: usize = 3;

/// First of the table and of the opposite truths that only the programmes of the
/// product fly, once: fewer than 100 cannot be judged (rulings 130 and 134, section 5).
const MORE_FROM: usize = 8;
const MORE_OPPOSITE_FROM: usize = 3;

/// Ruling 134, sections 3, 5 and 7: with the belly at 90 deg no landing place is common
/// to the coefficients that are not known at the change. These five programmes fly and
/// are listed, the other five are judged. Nicholas decided so before the batch flew;
/// no other programme may leave.
pub fn of_the_product(c: &Case) -> bool {
    c.angles.belly < 90.0
}

/// Which of the places that change are judged: first and every how many; only the
/// product's programmes (C136_place_method.md, sections 7 and 8; ruling 146, section 2).
const BY_MACH: (usize, usize) = (3, 7);
const BY_ANGLE: (usize, usize) = (0, 3);
/// And which are flown before the rules are locked, only to find faults.
const BY_MACH_FAULTS: (usize, usize) = (0, 49);
const BY_ANGLE_FAULTS: (usize, usize) = (1, 15);
const CHANGING_HALF_STEP: usize = 3;

fn changing(w: &ClosedWorld, mach: (usize, usize), angle: (usize, usize)) -> [Vec<Case>; 2] {
    let some = |all: Vec<Case>, (from, every): (usize, usize)| all.into_iter().filter(of_the_product).skip(from).step_by(every).map(|c| Case { errors: FILTERED, rules: LAST, ..c }).collect();
    [some(w.changing_with_mach(), mach), some(w.changing_with_angle(), angle)]
}

/// 25 and 6 flights of them that may be seen; never evidence.
pub fn changing_for_faults(w: &ClosedWorld) -> Vec<Case> {
    changing(w, BY_MACH_FAULTS, BY_ANGLE_FAULTS).concat()
}

/// Batch 5, judged: 164 of the table with both steps, 266 opposite truths and 89 of
/// them with half the step; of the product's programmes only, 81 more of the table and
/// 132 more opposite truths; since ruling 146 also 171 and 27 whose places change, 57 and
/// 9 of them with half the step. Batch 6, only reported: the 81 with less and more density,
/// each with the new and the old way to learn; 164 + 89 with other errors of the
/// navigation, and without the trim. Which of the two is judged follows from ruling 135,
/// section 3, not from how many missed: without the trim some of the product's
/// programmes still miss because the coefficients are known too late.
pub fn after_ruling_127(w: &ClosedWorld) -> [Vec<Listed>; 2] {
    let some = |all: Vec<Case>, from: usize, every: usize| all.into_iter().skip(from).step_by(every).map(|c| Case { errors: FILTERED, rules: LAST, ..c }).collect::<Vec<_>>();
    let [by_mach, by_angle] = changing(w, BY_MACH, BY_ANGLE);
    let third = |all: &[Case]| all.iter().step_by(CHANGING_HALF_STEP).cloned().collect::<Vec<_>>();
    let table = some(w.development(), NEW_FROM, HALF_STEP_EVERY);
    let opposite = some(w.opposite(), OPPOSITE_FROM, OPPOSITE_EVERY);
    let more: Vec<Case> = some(w.development(), MORE_FROM, HALF_STEP_EVERY).into_iter().filter(of_the_product).collect();
    let more_opposite: Vec<Case> = some(w.opposite(), MORE_OPPOSITE_FROM, OPPOSITE_EVERY).into_iter().filter(of_the_product).collect();
    let few = some(opposite.clone(), 0, OPPOSITE_HALF_STEP);
    let half = |c: &Case| Case { steps: 2 * STEPS, ..c.clone() };
    let both = [table.clone(), few.clone()].concat();
    let with = |name: &str, errors: Errors| list(name, &both, |c| Case { errors, ..c.clone() });
    let in_other_air = |name: &str, density: Density, place: bool| list(name, &more, |c| Case { density, rules: Rules::Last(Last { place, trim: true, late: true }), ..c.clone() });
    [
        [list("new: table", &table, Case::clone), list("new: table, half step", &table, half), list("new: more of the product", &more, Case::clone), list("new: more opposite of the product", &more_opposite, Case::clone), list("new: opposite", &opposite, Case::clone), list("new: opposite, half step", &few, half),
            list("new: changes with Mach", &by_mach, Case::clone), list("new: changes with Mach, half step", &third(&by_mach), half),
            list("new: changes with the angle", &by_angle, Case::clone), list("new: changes with the angle, half step", &third(&by_angle), half)].concat(),
        [
            with("new: drift never corrected", Errors::All),
            with("new: 0.4 deg at the entry", Errors::Filtered { loose: true, outage: Outage::Eft1 }),
            with("new: no outage", Errors::Filtered { loose: false, outage: Outage::Never }),
            with("new: no fix from 81.4 to 21.3 km", Errors::Filtered { loose: false, outage: Outage::RamC }),
            list("new: without the trim", &both, |c| Case { rules: Rules::Last(Last { place: true, trim: false, late: true }), ..c.clone() }),
            in_other_air("new: less density", Density::Less, true),
            in_other_air("new: less density, learned the old way", Density::Less, false),
            in_other_air("new: more density", Density::More, true),
            in_other_air("new: more density, learned the old way", Density::More, false),
        ].concat(),
    ]
}

/// The `share`-th of `shares` parts: every one of them has some of everything.
pub fn part(all: &[Listed], share: usize, shares: usize) -> Vec<Listed> {
    assert!(share < shares, "share {share} of {shares}");
    all.iter().skip(share).step_by(shares).cloned().collect()
}

/// 4,800 flights and 400 with base pressure, report only.
pub fn check(w: &ClosedWorld) -> Vec<Listed> {
    let all: Vec<Case> = w.check.iter().map(|c| c.0.clone()).collect();
    [
        list("check: main", &all, Case::clone),
        list("check: estimator off", &all, |c| Case { learning: Learning::Off, ..c.clone() }),
        list("check: correction backwards", &all, |c| Case { learning: Learning::Backwards, ..c.clone() }),
        list("check: never reverse", &all, |c| Case { lateral: Lateral::NeverReverse, ..c.clone() }),
        list("check: wrong way", &all, |c| Case { lateral: Lateral::WrongWay, ..c.clone() }),
        list("check: everything known", &all, known),
        LIMITS.iter().filter(|a| **a != JUDGED).flat_map(|a| list(&format!("check: {a} deg/s2"), &all, |c| Case { limit: *a, ..c.clone() })).collect(),
        list("check: no attitude error", &all, |c| Case { errors: Errors::NoAttitude, ..c.clone() }),
        list("check: base pressure", &all, |c| Case { base_pressure: true, ..c.clone() }),
    ]
    .concat()
}

/// First line of a file: which program and which tables made it.
pub fn header(commit: &str) -> Value {
    assert!(commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()), "C136_COMMIT: the whole hash");
    let sum = |path: &str| {
        let out = std::process::Command::new("shasum").args(["-a", "256", &format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))]).output().expect("shasum");
        assert!(out.status.success(), "{path}");
        String::from_utf8(out.stdout).unwrap()[..64].to_string()
    };
    json!({ "commit": commit, "inertia_sha256": sum("data/reference/c136/inertia.json"), "check_cases_sha256": sum("data/reference/c136/check_cases.json") })
}

/// (set, number) of what the file already holds; refuses a file of another program.
pub fn kept(whole: &str, header: &Value) -> Result<BTreeSet<(String, usize)>, String> {
    let mut lines = whole.lines().map(|l| serde_json::from_str::<Value>(l).map_err(|e| e.to_string()));
    match lines.next() {
        None => return Ok(BTreeSet::new()),
        Some(first) if first.as_ref() == Ok(header) => {}
        Some(first) => return Err(format!("made by another program or table: {first:?}")),
    }
    lines.map(|l| l.map(|v| (v["set"].as_str().unwrap().to_string(), v["number"].as_u64().unwrap() as usize))).collect()
}

/// Flies what is not in the file yet and appends every flight as it ends; stops
/// taking new ones after `longest` seconds. Returns how many are missing.
pub fn run(file: &str, header: &Value, flights: &[Listed], threads: usize, longest: u64, row: &(dyn Fn(&str, &Case) -> Value + Sync)) -> usize {
    let old = std::fs::read_to_string(file).unwrap_or_default();
    // a line that was cut off is flown again
    let whole = &old[..old.rfind('\n').map_or(0, |i| i + 1)];
    let done = kept(whole, header).unwrap_or_else(|e| panic!("{file}: {e}"));
    let open: Vec<&Listed> = flights.iter().filter(|(set, c)| !done.contains(&(set.clone(), c.number))).collect();
    std::fs::write(file, if whole.is_empty() { format!("{header}\n") } else { whole.into() }).unwrap();
    let keep = Mutex::new(std::fs::OpenOptions::new().append(true).open(file).unwrap());
    let (next, flown, begun) = (AtomicUsize::new(0), AtomicUsize::new(0), Instant::now());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while begun.elapsed().as_secs() < longest {
                    let Some((set, c)) = open.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                    let one = Instant::now();
                    let rows = row(set, c);
                    let line = json!({ "set": set, "number": c.number, "seconds": one.elapsed().as_secs_f64(), "rows": rows });
                    writeln!(keep.lock().unwrap(), "{line}").unwrap();
                    flown.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    open.len() - flown.into_inner()
}

/// The place in the middle stays the start of the guidance unless it knows all.
pub fn starts_right(flights: &[Listed]) -> bool {
    flights.iter().all(|(set, c)| if set.ends_with("everything known") { c.onboard == c.truth && c.errors == Errors::None } else { c.onboard == MIDDLE && c.errors != Errors::None })
}
