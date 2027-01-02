//! C111 part 11: the program of stage 2 and of the checks that follow the main
//! calculation (docs/findings/C111_ascent_control_method.md, sections 5.2 and
//! 5.3; rulings 103, 109, 110). Made-up stack only.
//!
//! Pass (fixed before the first run; 3 to 5 and 8 to 10 after ruling 111):
//!  1. the winds of stage 2 are four days, none of them held out, and four sides;
//!     each side blows where its name says; every label is read back;
//!  2. a run that was stopped and completed gives the same rows as one run in one
//!     go; a file of another run, a job twice or a missing job is refused, a last
//!     line cut off is flown again;
//!  3. draws are different, never a gust that was flown, the same for the same
//!     seed, half thick ones of groups without all heights, half thin ones; the
//!     near misses are the thin gust at the worst height and the first height left
//!     out, of the base cases that pass with least room;
//!  4. hand-written rows: a gust that fails where the chosen ones pass voids the
//!     choice, one that fails where a chosen one fails does not;
//!  5. hand-written rows: one end is named only when every score, every margin
//!     and all that fail lie at it, a tie at the last place counts, without margins
//!     never, and a formal run may not use it; a flight that failed takes no place
//!     in any ranking; the other end is held against its twin;
//!  6. a worst flight flown again is the same; the made-up mass table, a straight
//!     line, changes nothing when made finer (1e-9), and another table is seen;
//!  7. the made-up plan runs through: rows, draws, reported winds;
//!  8. all other heights are flown exactly when the chosen four pass and a share
//!     reaches 0.4;
//!  9. the case the rule of ruling 103 missed is not missed;
//! 10. a result file of another plan, commit or number, a stage missing or twice,
//!     and a file that lacks a row or has one too many are refused;
//! 11. the formal plan does not fly stage 2 without the file of stage 1, with one of
//!     another commit, with a flight that did not pass or without the release (ruling 157).
//! `every_gust_flown` (ignored) flies all 44 gusts for the table in section 5.3.
//! NOT covered: Starship (no gains yet), linear margins (D-116).

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_checks.rs"]
mod ascent_checks;
#[path = "../support/ascent_formal_plan.rs"]
mod ascent_formal_plan;
#[path = "../support/ascent_made_up_plan.rs"]
mod ascent_made_up_plan;
#[path = "../support/ascent_outcome.rs"]
mod ascent_outcome;
#[path = "../support/ascent_permit.rs"]
mod ascent_permit;
#[path = "../support/ascent_rows.rs"]
mod ascent_rows;
#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
#[path = "../support/ascent_turns.rs"]
mod ascent_turns;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/ascent_work.rs"]
mod ascent_work;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_checks::*;
use ascent_formal_plan::base_cases;
use ascent_made_up_plan::MadeUp;
use ascent_permit::{count_of, stage_one, Permit, FORMAL};
use ascent_rows::{extends, gust_cases, passed, score, share_of, thick_gusts, tightness, try_rows, try_severities, Plan, EXTEND_FROM};
use ascent_screen::{choose, try_path};
use ascent_wind::{blows_towards, stage_two_winds, Wind};
use ascent_work::{run, try_all, try_kept, Done, MOST_HOURS, MOST_THREADS};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::BufReader;
use std::time::{Duration, SystemTime};

/// Flights nothing may be taken from.
const HELD_OUT: [u32; 5] = [8, 11, 13, 15, 16];

#[test]
fn winds_of_stage_two() {
    let winds = stage_two_winds();
    let days: Vec<u32> = winds.iter().filter_map(|w| if let Wind::Day(d) = w { Some(*d) } else { None }).collect();
    assert_eq!((winds.len(), days.as_slice()), (8, [9, 10, 12, 14].as_slice()));
    assert!(days.iter().all(|d| !HELD_OUT.contains(d)));
    let plan = MadeUp::load();
    let along = plan.airs().towards(Wind::None, 0.0);
    for (side, degrees) in [(0, 0.0f64), (1, 180.0), (2, -90.0), (3, 90.0)] {
        for (wind, height) in [(Wind::Side(side), 500.0), (Wind::Strong(side), 9000.0)] {
            // the air itself, not only the number handed on; without rounding by turns
            let (blown, wanted) = (blows_towards(plan.airs().of(wind), height), along + degrees.to_radians());
            assert!((blown - wanted).sin().abs() < 1e-9 && (blown - wanted).cos() > 0.0, "{wind:?}");
            assert!((plan.airs().towards(wind, height) - wanted).sin().abs() < 1e-12);
        }
    }
    let speed = |w: Wind| plan.airs().of(w).try_at(9000.0).unwrap().wind.u.hypot(plan.airs().of(w).try_at(9000.0).unwrap().wind.v);
    assert!(speed(Wind::Strong(0)) > speed(Wind::Side(0)) && speed(Wind::Side(0)) > 30.0 && speed(Wind::None) == 0.0);
    for w in winds.into_iter().chain(reported_winds(2)).chain([Wind::None]) {
        assert_eq!(Wind::read(&w.label()), Some(w));
    }
}

#[test]
fn a_stopped_run_can_be_completed() {
    let load = || -> Box<dyn Plan> { Box::new(MadeUp::load()) };
    let one = |plan: &dyn Plan, base: usize| try_rows(plan, base, &[Wind::Side(2)]);
    let (jobs, head) = ([0, 1, 2, 3], json!({ "plan": "made-up" }));
    let mut whole = Vec::new();
    let all = run(&load, &jobs, Done::new(), 4, None, &head, &mut whole, &one);
    let whole = String::from_utf8(whole).unwrap();
    // stopped: the last line was not finished
    let cut = &whole[..whole.len() - 10];
    let before = try_kept(cut, &head).unwrap();
    assert_eq!(before.len(), 3);
    assert_eq!(try_all(&jobs, &before).err(), Some("1 of 4 jobs are missing".into()));
    let mut again = Vec::new();
    let completed = run(&load, &jobs, before.clone(), 2, None, &head, &mut again, &one);
    assert!(completed == all && try_kept(&String::from_utf8(again).unwrap(), &head).unwrap() == all);
    // the time is over: nothing new is started, what was there is kept
    assert!(run(&load, &jobs, before.clone(), 2, Some(SystemTime::UNIX_EPOCH), &head, std::io::sink(), &one) == before);
    assert_eq!(try_kept(&whole, &json!({ "plan": "formal" })).err(), Some("the file belongs to another run".into()));
    let line = whole.lines().nth(1).unwrap();
    assert!(try_kept(&format!("{whole}{line}\n"), &head).err().unwrap().ends_with("there twice"));
    assert!(try_kept(&whole.replacen("\"rows\"", "\"raws\"", 1), &head).is_err());
}

fn flight(base: usize, wind: Wind, gust: usize, verdict: &str, scores: [f64; 3]) -> Value {
    let (mut r, g) = (wind.label(), gust_cases()[gust]);
    (r["base"], r["gust_base_m"], r["thickness_m"], r["tail"]) = (json!(base), json!(g.base), json!(g.thickness), json!(false));
    r["result"] = json!({ "verdict": verdict });
    SCORES.iter().zip(scores).for_each(|(s, v)| r["result"][s] = json!(v));
    r
}

/// Rows of one group with four thick gusts chosen and a fifth the next.
fn group(base: usize, wind: Wind, verdict: &str, worst: f64) -> Vec<Value> {
    let (list, thick) = (gust_cases(), thick_gusts());
    let gust = |k: usize| json!({ "gust_base_m": list[thick[k]].base, "thickness_m": list[thick[k]].thickness, "trim_share": 0.1 });
    let mut choice = wind.label();
    (choice["base"], choice["chosen"], choice["next"], choice["extended"]) = (json!(base), json!([gust(0), gust(1), gust(2), gust(3)]), gust(4), json!(false));
    let flown = (0..4).map(|k| flight(base, wind, thick[k], if k == 2 { verdict } else { "Passed" }, [if k == 2 { worst } else { 0.1 }; 3]));
    std::iter::once(choice).chain(flown).collect()
}

/// The same with all heights flown.
fn whole_group(base: usize, wind: Wind, worst: f64) -> Vec<Value> {
    let mut rows = group(base, wind, "Passed", worst);
    rows[0]["extended"] = json!(true);
    rows.extend(thick_gusts()[4..].iter().map(|i| flight(base, wind, *i, "Passed", [0.1; 3])));
    rows
}

#[test]
fn draws_leave_out_what_was_flown() {
    let (list, thick) = (gust_cases(), thick_gusts());
    assert!(thick.len() == 22 && thick.iter().all(|i| list[*i].thickness == 300.0));
    let rows: Vec<Value> = (0..30).flat_map(|b| [(Wind::Day(9), 0.0), (Wind::Side(1), 0.005)].map(|(w, more)| group(b, w, if b == 7 { "NoOrbit" } else { "Passed" }, 0.2 + 0.01 * b as f64 + more)).concat()).chain(whole_group(30, Wind::Day(9), 0.7)).collect();
    let g = groups(&rows);
    assert_eq!((g.len(), g[0].chosen.as_slice(), g[0].next, g[60].extended, g[60].flown.len()), (61, &thick[..4], Some(thick[4]), true, 22));
    let drawn = not_chosen(&g, 1, 600);
    assert_eq!(drawn.iter().map(|d| format!("{d:?}")).collect::<BTreeSet<_>>().len(), 600);
    assert_eq!(drawn.iter().filter(|d| thick.contains(&d.2)).count(), 300);
    assert!(drawn.iter().all(|d| !g.iter().any(|g| (g.base, g.wind) == (d.0, d.1) && g.flown.contains(&d.2))));
    assert!(drawn == not_chosen(&g, 1, 600) && drawn != not_chosen(&g, 2, 600));
    // everything there is: 18 heights left of 60 groups, 22 thin ones of 61
    assert_eq!(not_chosen(&g, 1, 100_000).len(), 60 * 18 + 61 * 22);
    // the report counts what was really drawn, not what was asked for
    let told = power(&not_chosen(&g, 1, 100_000));
    let kinds = told["kinds"].as_array().unwrap();
    let drawn_of = |thickness: f64| kinds.iter().filter(|k| k["thickness_m"] == thickness).map(|k| k["drawn"].as_u64().unwrap()).sum::<u64>();
    assert_eq!((drawn_of(300.0), drawn_of(60.0)), (60 * 18, 61 * 22));
    let full: Vec<Draw> = vec![(0, Wind::Day(7), thick_gusts()[0]); 1500];
    let first = &power(&full)["kinds"][0];
    assert_eq!((first["missed_flights_below"].as_f64().unwrap(), first["affected_groups_below"].as_f64().unwrap()), (0.002, 0.002 * 18.0));
    let thin = thick[2] - 1;
    assert_eq!((list[thin].base, list[thin].thickness), (list[thick[2]].base, 60.0));
    let s = Wind::Side(1);
    assert_eq!(just_missed(&g, 2), [(30, Wind::Day(9), thin), (29, s, thin), (29, s, thick[4]), (28, s, thick[4])]);
    // base case 7 fails already
    let near = just_missed(&g, 500);
    assert!(near.len() == 30 + 29 && near.iter().all(|d| d.0 != 7));
    assert_eq!(tightest_sides(&g, 2), [(29, 1), (28, 1)]);
    let other = unflown(&[3, 5], &[Wind::Day(9), Wind::Side(0)], 1, 1000);
    assert_eq!(other.len(), 4 * list.len());
    assert!(other.iter().all(|d| [3, 5].contains(&d.0)));
}

#[test]
fn other_heights_are_flown_when_the_room_is_small() {
    let f = |verdict: &str, scores: [f64; 3]| flight(0, Wind::Day(9), 1, verdict, scores);
    let calm = f("Passed", [0.39, 0.39, 9.0]);
    assert!(!extends(0.39, &[calm.clone(), calm.clone()]));
    for (trim, row) in [(EXTEND_FROM, calm.clone()), (0.1, f("Passed", [EXTEND_FROM, 0.1, 0.0])), (0.1, f("Passed", [0.1, EXTEND_FROM, 0.0]))] {
        assert!(extends(trim, &[calm.clone(), row.clone()]));
        assert!(!extends(trim, &[row, f("NoOrbit", [0.9; 3])]));
    }
    assert_eq!(EXTEND_FROM, 0.4);
}

#[test]
fn a_failure_among_passes_voids_the_choice() {
    let w = Wind::Side(1);
    let g = groups(&[group(1, w, "Passed", 0.5), group(2, w, "NoOrbit", 0.6)].concat());
    assert!(g[0].passed && !g[1].passed);
    let same = judge(&g, &[flight(1, w, 9, "Passed", [0.4; 3]), flight(2, w, 9, "NoOrbit", [0.9; 3])]);
    assert_eq!(same, Judged { void: vec![], worse_by: [0.0; 3] });
    let bad = judge(&g, &[flight(1, w, 9, "TrimExhausted", [0.75, 0.4, 0.5]), flight(1, w, 10, "NoOrbit", [0.1; 3])]);
    assert_eq!(bad, Judged { void: vec![(1, w)], worse_by: [0.25, 0.0, 0.0] });
}

#[test]
fn the_other_end_is_held_against_its_twin() {
    let w = Wind::Side(1);
    // even base cases flown; 0 passes, 2 tumbles with scores nothing can beat
    let flown = [group(0, w, "Passed", 0.5), group(2, w, "TrimExhausted", 30.0)].concat();
    let seen = |r: Value| against_the_flown_end(&flown, &[r], |b| b - 1);
    assert!(seen(flight(1, w, 9, "Passed", [0.5; 3])).is_empty());
    // worse than all that passed, although a flight that failed has more
    assert_eq!(seen(flight(1, w, 9, "Passed", [0.4, 0.6, 0.5])), ["deflection_share"]);
    // its twin passed, although another base case failed
    assert_eq!(seen(flight(1, w, 9, "HitGround", [0.4; 3])), ["ending"]);
    assert!(seen(flight(3, w, 9, "HitGround", [0.4; 3])).is_empty());
}

#[test]
fn a_failed_flight_takes_no_place_in_a_ranking() {
    let w = Wind::Side(1);
    let rows = [group(1, w, "Passed", 0.5), group(2, w, "TrimExhausted", 30.0), group(3, w, "TrimExhausted", 1.2)].concat();
    let worst = worst_flights(&rows);
    // of equal ones the last that passed and the first that failed
    let equal = [flight(1, w, 1, "Passed", [0.5; 3]), flight(2, w, 1, "Passed", [0.5; 3]), flight(3, w, 1, "NoOrbit", [1.5; 3]), flight(4, w, 1, "NoOrbit", [1.5; 3])];
    assert_eq!(worst_flights(&equal), [equal[1].clone(), equal[2].clone()]);
    // the worst that passed, and the failed one that asked for least
    assert_eq!(worst.iter().map(|r| (base_of(r), score(r, SCORES[0]))).collect::<Vec<_>>(), [(1, 0.5), (3, 1.2)]);
}

#[test]
fn one_end_only_when_everything_agrees() {
    let w = Wind::Day(7);
    let end = |base: usize| base % 2;
    // odd base cases are worse in everything
    let row = |b: usize, verdict: &str| flight(b, w, 0, verdict, [if b % 2 == 1 { 0.5 } else { 0.2 } + 1e-3 * b as f64; 3]);
    let rows = |failing: &[usize]| -> Vec<Value> { (0..20).map(|b| row(b, if failing.contains(&b) { "NoOrbit" } else { "Passed" })).collect() };
    let margin = |f: fn(usize) -> f64| [("high-frequency gain margin", (0..20).map(|b| (b, f(b))).collect::<BTreeMap<_, _>>())];
    let agree = margin(|b| if b % 2 == 1 { -7.0 } else { -9.0 });
    assert_eq!(one_end(&rows(&[]), &agree, 5, end), Ok(1));
    assert_eq!(one_end(&rows(&[3]), &agree, 5, end), Ok(1));
    // an even base case that tumbled does not hide that the odd ones are worst
    let tumbled = |b: usize| flight(b, w, 0, "TrimExhausted", [30.0; 3]);
    let all_odd: Vec<Value> = rows(&[]).into_iter().filter(|r| base_of(r) != 3).chain([tumbled(3)]).collect();
    assert_eq!(one_end(&all_odd, &agree, 5, end), Ok(1));
    assert_eq!(may_fly_one_end(&rows(&[]), &agree, end), Err("the end left out would not be checked".into()));
    let refused = |r: Result<usize, String>| r.err().unwrap();
    assert_eq!(refused(one_end(&rows(&[]), &[], 5, end)), "no linear margins yet (D-116)");
    assert_eq!(refused(one_end(&rows(&[4]), &agree, 5, end)), "ending: the other end");
    assert_eq!(refused(one_end(&rows(&[3, 4]), &agree, 5, end)), "ending: both ends");
    assert_eq!(refused(one_end(&rows(&[]), &agree, 11, end)), "trim_share: both ends");
    assert_eq!(refused(one_end(&rows(&[]), &margin(|b| if b % 2 == 1 { -9.0 } else { -7.0 }), 5, end)), "high-frequency gain margin: the other end");
    // all equal: the tie at the last place counts
    assert_eq!(refused(one_end(&rows(&[]), &margin(|_| -7.0), 5, end)), "high-frequency gain margin: both ends");
    // in the formal plan the two ends are the two shares
    let cases = base_cases();
    assert!((0..2).all(|s| share_of(cases.len(), s, 2).iter().all(|b| cases[*b].heavy_swing == (s == 1))));
}

#[test]
fn made_up_plan_runs_through() {
    let plan = MadeUp::load();
    let rows = try_rows(&plan, 2, &stage_two_winds()).unwrap();
    let g = groups(&rows);
    assert_eq!((g.len(), g.iter().map(|g| g.wind).collect::<Vec<_>>()), (8, stage_two_winds()));
    // the same wind alone gives the same rows
    let alone = try_rows(&plan, 2, &[Wind::Side(3)]).unwrap();
    assert!(alone[1..].iter().all(|r| rows.contains(r)) && alone[0] == rows[0]);
    let checked: Vec<Value> = not_chosen(&g, 5, 4).into_iter().chain(just_missed(&g, 1)).flat_map(|d| try_draw(&plan, d).unwrap()).collect();
    assert!(judge(&g, &checked).void.is_empty());
    // a chosen gust flown as a draw is the flight of the row
    let chosen = try_draw(&plan, (g[0].base, g[0].wind, g[0].chosen[0])).unwrap();
    assert!(rows.iter().any(|r| Wind::read(r) == Some(g[0].wind) && r["result"].is_object() && SCORES.iter().all(|s| score(r, s) == score(&chosen[0], s))));
    let reported = try_rows(&plan, 2, &[Wind::Strong(0), Wind::Rough(0, 1), Wind::Rough(0, 2)]).unwrap();
    // standing in the wind at 90 deg is not a reason for a second flight, past it is
    let twice = |r: &&Value| r["tail"] == true;
    assert_eq!((rows.iter().filter(twice).count(), rows.len()), (0, 1 + 8 * 5));
    let rough: Vec<&Value> = reported.iter().filter(|r| r["wind"] == "W4" && r["tail"] == false).collect();
    assert_eq!((reported.iter().filter(|r| !twice(r)).count(), rough.len()), (1 + 5 + 2, 2));
    assert!(reported.iter().filter(twice).all(|r| r["wind"] == "W4" && r["result"]["largest_alpha_deg"].as_f64().unwrap() > 91.0));
    assert!(score(rough[0], SCORES[1]) != score(rough[1], SCORES[1]));
    assert!(groups(&reported).is_empty());
    for row in worst_flights(&rows).iter().chain([rough[1]]) {
        let (steps, mass) = (try_finer(&plan, row, Finer::Steps).unwrap(), try_finer(&plan, row, Finer::Mass).unwrap());
        println!("steps {} mass {}", steps["changes"], mass["changes"]);
        assert!(steps["same_as_the_row"] == true && mass["same_as_the_row"] == true);
        assert!(mass["changes"].as_array().unwrap().iter().all(|c| c.as_f64().unwrap() < 1e-9) && mass["send_first"] == false);
        assert!(steps["changes"].as_array().unwrap().iter().any(|c| c.as_f64().unwrap() > 0.0));
        // a flight that is not the one of the row
        let mut other = row.clone();
        other["base"] = json!(4);
        let seen = try_finer(&plan, &other, Finer::Mass).unwrap();
        assert!(seen["same_as_the_row"] == false && seen["send_first"] == true);
    }
}

/// All 44 gusts of one group: (static picture, passes) in the order of the list.
fn all_gusts(plan: &MadeUp, base: usize, wind: Wind) -> (Vec<ascent_screen::Severity>, Vec<Vec<Value>>) {
    let along = plan.airs().towards(Wind::None, 0.0);
    let path = try_path(&plan.setup(base, Wind::None, along, Vec::new(), false), plan.propellant(base), 0.1).unwrap();
    let places: Vec<usize> = (0..gust_cases().len()).collect();
    (try_severities(plan, base, wind, &path, &places).unwrap(), places.iter().map(|i| try_draw(plan, (base, wind, *i)).unwrap()).collect())
}

/// Gusts flown by the rule of ruling 103, by both thicknesses at the heights it
/// takes from the thick ones, and by ruling 111.
fn three_rules(severity: &[ascent_screen::Severity], flights: &[Vec<Value>]) -> [Vec<usize>; 3] {
    let thick = thick_gusts();
    let heights: Vec<usize> = choose(&thick.iter().map(|i| severity[*i]).collect::<Vec<_>>()).0.into_iter().map(|k| thick[k]).collect();
    let flown = heights.iter().flat_map(|i| flights[*i].clone()).collect::<Vec<_>>();
    let all = extends(heights.iter().map(|i| severity[*i].trim).fold(0.0, f64::max), &flown);
    [choose(severity).0, heights.iter().flat_map(|i| [*i - 1, *i]).collect(), if all { thick } else { heights }]
}

fn misses(flown: &[usize], flights: &[Vec<Value>]) -> bool {
    let passes = |i: usize| flights[i].iter().all(passed);
    flown.iter().all(|i| passes(*i)) && !(0..flights.len()).all(passes)
}

#[test]
fn the_case_missed_before_is_not_missed() {
    let plan = MadeUp::load();
    let (severity, flights) = all_gusts(&plan, 6, Wind::Day(10));
    let rules = three_rules(&severity, &flights);
    assert_eq!([0, 2].map(|k| misses(&rules[k], &flights)), [true, false], "{rules:?}");
    // and the rows that are written hold the flights the rule asks for
    let g = groups(&try_rows(&plan, 6, &[Wind::Day(10)]).unwrap());
    let flown = |g: &Group| g.flown.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!((g.len(), flown(&g[0])), (1, rules[2].iter().copied().collect()));
    // one that passes everywhere close to the limit flies every height
    let near = (4..8).flat_map(|b| groups(&try_rows(&plan, b, &stage_two_winds()).unwrap())).find(|g| g.passed && g.tightest >= EXTEND_FROM).expect("no made-up group close to the limit");
    assert_eq!((near.extended, flown(&near)), (true, thick_gusts().into_iter().collect()));
}

/// Every made-up base case in nine winds with three control frequencies, all 44
/// gusts flown (ruling 111, section 7). C111_OUT: a table.
#[test]
#[ignore]
fn every_gust_flown() {
    let winds: Vec<Wind> = std::iter::once(Wind::Day(7)).chain(stage_two_winds()).collect();
    let mut lines = vec!["| ω (rad/s) | 組數 | 有沒通過的 | 裁定 103：漏掉（平均次數） | 甲 | 裁定 111 | 44 個都通過的組裡，沒選到的比選到的最多差 |\n|---|---|---|---|---|---|---|".to_string()];
    for omega in [0.4, 0.8, 1.1] {
        let jobs: Vec<usize> = (0..MadeUp::load().count() * winds.len()).collect();
        let done = std::sync::Mutex::new(Vec::new());
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..MOST_THREADS {
                scope.spawn(|| {
                    let plan = MadeUp::load().with_omega(omega);
                    while let Some(job) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let (severity, flights) = all_gusts(&plan, job / winds.len(), winds[job % winds.len()]);
                        let rules = three_rules(&severity, &flights);
                        let most = |i: &mut dyn Iterator<Item = usize>| i.flat_map(|i| flights[i].iter().filter(|r| passed(r)).map(tightness)).fold(0.0, f64::max);
                        let fails = !flights.iter().flatten().all(passed);
                        let worse = if fails { 0.0 } else { most(&mut (0..flights.len())) - most(&mut rules[2].iter().copied()) };
                        done.lock().unwrap().push((rules.clone().map(|r| (misses(&r, &flights), r.len())), fails, worse));
                    }
                });
            }
        });
        let done = done.into_inner().unwrap();
        let of = |k: usize| (done.iter().filter(|d| d.0[k].0).count(), done.iter().map(|d| d.0[k].1).sum::<usize>() as f64 / done.len() as f64);
        let shown = |k: usize| format!("{}（{:.1}）", of(k).0, of(k).1);
        lines.push(format!("| {omega} | {} | {} | {} | {} | {} | {:.3} |", done.len(), done.iter().filter(|d| d.1).count(), shown(0), shown(1), shown(2), done.iter().map(|d| d.2).fold(0.0, f64::max)));
        println!("{}", lines.last().unwrap());
    }
    std::fs::write(text("C111_OUT"), lines.join("\n") + "\n").unwrap();
}

fn file(text: &str) -> File<'_> {
    File { name: "f", text: Box::new(text.as_bytes()) }
}

/// A joined file of made-up rows.
fn joined(stage: u64, commit: &str, rows: &[Value]) -> String {
    let head = json!({ "plan": "made-up", "commit": commit, "stage": stage, "count": 2 });
    std::iter::once(&head).chain(rows).map(|r| format!("{r}\n")).collect()
}

#[test]
fn only_whole_results_of_this_run_are_read() {
    let calm = |b: usize| {
        flight(b, Wind::None, 0, "Passed", [0.1; 3])
    };
    let stages = [(1, vec![Wind::Day(7)]), (2, vec![Wind::Day(9), Wind::Side(0)])];
    let rows = |winds: &[Wind]| -> Vec<Value> { (0..2).flat_map(|b| std::iter::once(calm(b)).chain(winds.iter().flat_map(move |w| if b == 1 { whole_group(b, *w, 0.5) } else { group(b, *w, "Passed", 0.2) }))).collect() };
    let (one, two) = (rows(&stages[0].1), rows(&stages[1].1));
    let read = |files: &[String]| try_results(files.iter().map(|t| file(t)).collect(), "made-up", "abc", 2, &stages);
    let (first, second) = (joined(1, "abc", &one), joined(2, "abc", &two));
    for (files, rows) in [([first.clone(), second.clone()], [one.clone(), two.clone()].concat()), ([second.clone(), first.clone()], [two.clone(), one.clone()].concat())] {
        let all = read(&files).unwrap();
        assert_eq!((all.rows, all.not_passed.len()), (rows.len(), 0));
        assert!(all.groups == groups(&rows) && all.worst.flights() == worst_flights(&rows));
    }
    let fails = second.replacen("\"Passed\"", "\"NoOrbit\"", 1);
    assert_eq!(read(&[first.clone(), fails]).unwrap().not_passed, [0]);
    let refused = |files: &[String], why: &str| {
        let e = read(files).err().unwrap_or_else(|| panic!("not refused: {why}"));
        assert!(e.contains(why), "{e}");
    };
    refused(&[first.clone()], "1 files for 2 stages");
    refused(&[first.clone(), first.clone()], "stage 1 is there twice");
    refused(&[first.clone(), joined(3, "abc", &two)], "not a stage");
    refused(&[first.clone(), joined(2, "abd", &two)], "another plan, commit");
    refused(&[first.clone(), second.replacen("made-up", "formal", 1)], "another plan, commit");
    refused(&[first.clone(), second.replacen("\"count\":2", "\"count\":3", 1)], "another plan, commit");
    // a flight, a whole wind and a calm row missing; a flight twice
    let without = |i: usize| two.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, r)| r.clone()).collect::<Vec<_>>();
    refused(&[first.clone(), joined(2, "abc", &without(two.len() - 1))], "missing or too many");
    refused(&[first.clone(), joined(2, "abc", &two[..6])], "without wind");
    refused(&[first.clone(), joined(2, "abc", &without(0))], "without wind");
    let short: Vec<Value> = two[..6].iter().chain(&two[11..]).cloned().collect();
    refused(&[first.clone(), joined(2, "abc", &short)], "in every wind");
    let double: Vec<Value> = two.iter().chain(two.last()).cloned().collect();
    refused(&[first, joined(2, "abc", &double)], "missing or too many");
}

#[test]
fn stage_two_of_the_formal_plan_waits_for_stage_one_and_its_release() {
    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
    let other = COMMIT.replacen('0', "1", 1);
    let day = stage_one().1[0];
    let rows: Vec<Value> = (0..2).flat_map(|b| std::iter::once(flight(b, Wind::None, 0, "Passed", [0.1; 3])).chain(group(b, day, "Passed", 0.2))).collect();
    let good = joined(1, COMMIT, &rows).replacen("made-up", FORMAL, 1);
    let released = format!("# review\n第二階段放行：{COMMIT}\n");
    let ask = |first: Option<&str>, release: &str| Permit::try_stage_two(FORMAL, 2, COMMIT, first.map(file), release);
    assert!(matches!(ask(Some(&good), &released), Ok(Permit::Formal(_))));
    let refused = |first: Option<&str>, release: &str, why: &str| {
        let e = ask(first, release).err().unwrap_or_else(|| panic!("not refused: {why}"));
        assert!(e.contains(why), "{e}");
    };
    refused(None, &released, "needs the file of stage 1");
    refused(Some(&good.replacen(COMMIT, &other, 1)), &released, "another plan, commit");
    refused(Some(&good.replacen(FORMAL, "made-up", 1)), &released, "another plan, commit");
    let one_fails = good.replacen("\"verdict\":\"Passed\"", "\"verdict\":\"NoOrbit\"", 1);
    refused(Some(&one_fails), &released, "1 flights of stage 1 did not pass, the first of base case 0");
    let lacks_one = &good[..good[..good.len() - 1].rfind('\n').unwrap() + 1];
    refused(Some(lacks_one), &released, "missing or too many");
    for release in ["", &released.replace(COMMIT, &other), &released.replace("第二階段放行", "放行提交"), &released.replace("第二", "還沒：第二"), &released[..released.len() - 2]] {
        refused(Some(&good), release, "is not released");
    }
    // the made-up plan needs none of it, and the results of the checks are enough for them
    assert_eq!(Permit::try_stage_two("made-up", 2, COMMIT, None, ""), Ok(Permit::MadeUp));
    let results = |first: &str| try_results(vec![file(first)], FORMAL, COMMIT, 2, &[stage_one()]);
    assert!(matches!(Permit::of_checks(FORMAL, &results(&good).unwrap()), Permit::Formal(_)));
    assert!(results(lacks_one).is_err() && results(&good.replacen(COMMIT, &other, 1)).is_err());
    assert_eq!((count_of(FORMAL), count_of("made-up")), (18_432, 10));
}

fn text(k: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"))
}

/// Runs `jobs` under the limits of one session and keeps them: C111_HOURS,
/// C111_KEEP (a NEW file), C111_STORED (optional, a session that was stopped).
fn session(permit: Permit, jobs: &[usize], head: &Value, one: &ascent_work::Work) -> Vec<Value> {
    let hours: f64 = text("C111_HOURS").parse().unwrap();
    assert!(hours > 0.0 && hours <= MOST_HOURS, "{hours} h");
    let until = SystemTime::now() + Duration::from_secs_f64(3600.0 * hours);
    let before = std::env::var("C111_STORED").map_or_else(|_| Done::new(), |p| try_kept(&std::fs::read_to_string(p).unwrap(), head).unwrap());
    let keep = std::fs::File::create_new(text("C111_KEEP")).unwrap();
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(MOST_THREADS);
    println!("{} of {} jobs were there, {threads} threads", before.len(), jobs.len());
    let done = run(&|| permit.load(), jobs, before, threads, Some(until), head, keep, one);
    println!("{} of {} jobs done", done.len(), jobs.len());
    try_all(jobs, &done).expect("run again with C111_STORED")
}

/// A file that is read line by line.
fn opened(path: &str) -> File<'_> {
    File { name: path, text: Box::new(BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}")))) }
}

/// One session of stage 2. C111_PLAN, C111_SHARE of C111_SHARES, C111_COMMIT, C111_OUT
/// (raw share, only written when nothing is missing), and those of `session`. Formal
/// plan: C111_ROWS (the joined file of stage 1) and C111_RELEASE (what
/// `tools/c111_release.mjs` wrote).
#[test]
#[ignore]
fn write_a_session() {
    let number = |k: &str| text(k).parse::<usize>().unwrap_or_else(|_| panic!("{k} is not a number"));
    let (share, shares, name) = (number("C111_SHARE"), number("C111_SHARES"), text("C111_PLAN"));
    assert!(share < shares, "share {share} of {shares}");
    let (count, commit) = (count_of(&name), text("C111_COMMIT"));
    let (first, release) = (std::env::var("C111_ROWS").ok(), std::env::var("C111_RELEASE").map(|p| std::fs::read_to_string(p).unwrap()).unwrap_or_default());
    let permit = Permit::try_stage_two(&name, count, &commit, first.as_deref().map(opened), &release).unwrap();
    let raw = json!({ "plan": name, "stage": 2, "count": count, "share": share, "shares": shares });
    let winds = stage_two_winds();
    let head = json!({ "commit": commit, "run": raw });
    let rows = session(permit, &share_of(count, share, shares), &head, &|plan, base| try_rows(plan, base, &winds));
    let rows: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(text("C111_OUT"), format!("{raw}\n{rows}")).unwrap();
}

/// Seeds of the draws and their numbers (ruling 103), fixed before any result.
const SEED_DAYS: u64 = 1031;
const SEED_SIDES: u64 = 1032;
const SEED_STAGE_ONE: u64 = 1033;
const DRAWS: usize = 3000;
const JUST_MISSED: usize = 500;

fn sha256(path: &str) -> String {
    let out = std::process::Command::new("shasum").args(["-a", "256", path]).output().unwrap();
    assert!(out.status.success(), "shasum {path}");
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().into()
}

/// The checks after stage 1 (one file: the day of Flight 7 only) or after both
/// stages. C111_PLAN, C111_COMMIT, C111_ROWS (joined files, separated by commas),
/// C111_OUT (a report), and those of `session`. Formal plan: C111_FINE_MASS.
#[test]
#[ignore]
fn write_the_checks() {
    enum Job {
        Draw(Draw),
        Reported(usize, usize),
        Finer(Value, Finer),
    }
    let (name, files) = (text("C111_PLAN"), text("C111_ROWS"));
    let paths: Vec<&str> = files.split(',').collect();
    let after_stage_one = paths.len() == 1;
    let stages: Vec<(u64, Vec<Wind>)> = [stage_one(), (2, stage_two_winds())].into_iter().take(if after_stage_one { 1 } else { 2 }).collect();
    let results = try_results(paths.iter().map(|p| opened(p)).collect(), &name, &text("C111_COMMIT"), count_of(&name), &stages).unwrap();
    let permit = Permit::of_checks(&name, &results);
    println!("{} rows, {} flights did not pass", results.rows, results.not_passed.len());
    let Results { groups: g, worst, .. } = results;
    let (days, sides): (Vec<Group>, Vec<Group>) = g.iter().cloned().partition(|g| matches!(g.wind, Wind::Day(_)));
    let (left_out, reported) = if after_stage_one {
        (not_chosen(&days, SEED_STAGE_ONE, DRAWS), Vec::new())
    } else {
        (not_chosen(&days, SEED_DAYS, DRAWS).into_iter().chain(not_chosen(&sides, SEED_SIDES, DRAWS)).collect(), tightest_sides(&g, WORST))
    };
    let told = power(&left_out);
    let draws = left_out.into_iter().chain(just_missed(&g, JUST_MISSED));
    let finer = worst.flights().into_iter().flat_map(|r| [Finer::Steps, Finer::Mass].map(|how| Job::Finer(r.clone(), how)));
    let jobs: Vec<Job> = draws.map(Job::Draw).chain(reported.into_iter().map(|(b, s)| Job::Reported(b, s))).chain(finer).collect();
    let head = json!({ "commit": text("C111_COMMIT"), "checks": name, "rows": paths.iter().map(|p| json!([p, sha256(p)])).collect::<Vec<_>>(), "jobs": jobs.len() });
    let work = |plan: &dyn Plan, i: usize| match &jobs[i] {
        Job::Draw(d) => try_draw(plan, *d),
        Job::Reported(base, side) => try_rows(plan, *base, &reported_winds(*side)),
        Job::Finer(row, how) => Ok(vec![json!({ "finer": try_finer(plan, row, *how)? })]),
    };
    let numbers: Vec<usize> = (0..jobs.len()).collect();
    let made = session(permit, &numbers, &head, &work);
    let of = |w: fn(Wind) -> bool| -> Vec<Value> { made.iter().filter(|r| Wind::read(r).is_some_and(w)).cloned().collect() };
    let judged = judge(&g, &of(|w| matches!(w, Wind::Day(_) | Wind::Side(_))));
    let report = json!({
        "flag": "未審查、未驗證 (not reviewed, not validated)", "head": head,
        "power": told,
        "groups_with_all_heights": [g.iter().filter(|g| g.extended).count(), g.len()],
        "void": judged.void.iter().map(|(b, w)| json!({ "base": b, "wind": w.label() })).collect::<Vec<_>>(),
        "worse_by": SCORES.iter().zip(judged.worse_by).map(|(s, v)| json!([s, v])).collect::<Vec<_>>(),
        "finer": made.iter().filter_map(|r| r.get("finer")).collect::<Vec<_>>(),
        "reported_only": of(|w| matches!(w, Wind::Strong(_) | Wind::Rough(..))),
    });
    std::fs::write(text("C111_OUT"), format!("{report:#}\n")).unwrap();
}
