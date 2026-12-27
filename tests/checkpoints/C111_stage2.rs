//! C111 part 11: the program of stage 2 and of the checks that follow the main
//! calculation (docs/findings/C111_ascent_control_method.md, sections 5.2 and
//! 5.3; rulings 103, 109, 110). Made-up stack only.
//!
//! Pass (fixed before the first run):
//!  1. the winds of stage 2 are four days, none of them held out, and four sides;
//!     each side blows where its name says; every label is read back;
//!  2. a run that was stopped and completed gives the same rows as one run in one
//!     go; a file of another run, a job twice or a missing job is refused, a last
//!     line cut off is flown again;
//!  3. draws are different, never a chosen gust, the same for the same seed, and
//!     reach every group; `just_missed` takes the first gust left out of the
//!     base cases that pass with least room;
//!  4. hand-written rows: a gust that fails where the chosen ones pass voids the
//!     choice, one that fails where a chosen one fails does not;
//!  5. hand-written rows: one end is allowed only when every score, every margin
//!     and all that fail lie at it, a tie at the last place counts, and without
//!     margins never;
//!  6. a worst flight flown again is the same; the made-up mass table, a straight
//!     line, changes nothing when made finer (1e-9), and another table is seen;
//!  7. the made-up plan runs through: rows, draws, reported winds.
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
#[path = "../support/ascent_rows.rs"]
mod ascent_rows;
#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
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
use ascent_formal_plan::{base_cases, Formal};
use ascent_made_up_plan::MadeUp;
use ascent_rows::{gust_cases, share_of, try_rows, Plan};
use ascent_wind::{blows_towards, stage_two_winds, Wind};
use ascent_work::{run, try_all, try_kept, Done, MOST_HOURS, MOST_THREADS};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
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
    (r["base"], r["gust_base_m"], r["thickness_m"]) = (json!(base), json!(g.base), json!(g.thickness));
    r["result"] = json!({ "verdict": verdict });
    SCORES.iter().zip(scores).for_each(|(s, v)| r["result"][s] = json!(v));
    r
}

/// Rows of one group with gusts 0 to 3 chosen and 4 the next.
fn group(base: usize, wind: Wind, verdict: &str, worst: f64) -> Vec<Value> {
    let gust = |i: usize| json!({ "gust_base_m": gust_cases()[i].base, "thickness_m": gust_cases()[i].thickness });
    let mut choice = wind.label();
    (choice["base"], choice["chosen"], choice["next"]) = (json!(base), json!([gust(0), gust(1), gust(2), gust(3)]), gust(4));
    let flown = (0..4).map(|i| flight(base, wind, i, if i == 2 { verdict } else { "Passed" }, [if i == 2 { worst } else { 0.1 }; 3]));
    std::iter::once(choice).chain(flown).collect()
}

#[test]
fn draws_leave_out_what_was_chosen() {
    let rows: Vec<Value> = (0..30).flat_map(|b| [(Wind::Day(9), 0.0), (Wind::Side(1), 0.005)].map(|(w, more)| group(b, w, if b == 7 { "NoOrbit" } else { "Passed" }, 0.2 + 0.01 * b as f64 + more)).concat()).collect();
    let g = groups(&rows);
    assert_eq!((g.len(), g[0].chosen.as_slice(), g[0].next), (60, [0, 1, 2, 3].as_slice(), Some(4)));
    let drawn = not_chosen(&g, 1, 600);
    assert_eq!(drawn.iter().map(|d| format!("{d:?}")).collect::<BTreeSet<_>>().len(), 600);
    assert!(drawn.iter().all(|d| d.2 > 3) && drawn == not_chosen(&g, 1, 600) && drawn != not_chosen(&g, 2, 600));
    assert!(g.iter().all(|g| drawn.iter().any(|d| (d.0, d.1) == (g.base, g.wind))));
    assert_eq!(not_chosen(&g, 1, 10_000).len(), 60 * (gust_cases().len() - 4));
    assert_eq!(just_missed(&g, 2), [(29, Wind::Side(1), 4), (28, Wind::Side(1), 4)]);
    // base case 7 fails already
    assert!(just_missed(&g, 500).len() == 29 && just_missed(&g, 500).iter().all(|d| d.0 != 7));
    assert_eq!(tightest_sides(&g, 2), [(29, 1), (28, 1)]);
    let other = unflown(&[3, 5], &[Wind::Day(9), Wind::Side(0)], 1, 1000);
    assert_eq!(other.len(), 4 * gust_cases().len());
    assert!(other.iter().all(|d| [3, 5].contains(&d.0)));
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
    let flown = group(1, w, "Passed", 0.5);
    assert!(worse_than_flown(&flown, &[flight(3, w, 9, "Passed", [0.5; 3])]).is_empty());
    assert_eq!(worse_than_flown(&flown, &[flight(3, w, 9, "HitGround", [0.4, 0.6, 0.5])]), ["deflection_share", "ending"]);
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
    for row in worst_flights(&rows).into_iter().chain([rough[1]]) {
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

#[test]
fn formal_plan_waits_for_the_gains() {
    assert!(Formal::try_load().is_err());
}

fn text(k: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"))
}

fn load_named(name: &str) -> Box<dyn Plan> {
    match name {
        "made-up" => Box::new(MadeUp::load()),
        "formal" => Box::new(Formal::try_load().unwrap()),
        other => panic!("unknown plan {other}"),
    }
}

/// Runs `jobs` under the limits of one session and keeps them: C111_HOURS,
/// C111_KEEP (a NEW file), C111_STORED (optional, a session that was stopped).
fn session(name: &str, jobs: &[usize], head: &Value, one: &ascent_work::Work) -> Vec<Value> {
    let hours: f64 = text("C111_HOURS").parse().unwrap();
    assert!(hours > 0.0 && hours <= MOST_HOURS, "{hours} h");
    let until = SystemTime::now() + Duration::from_secs_f64(3600.0 * hours);
    let before = std::env::var("C111_STORED").map_or_else(|_| Done::new(), |p| try_kept(&std::fs::read_to_string(p).unwrap(), head).unwrap());
    let keep = std::fs::File::create_new(text("C111_KEEP")).unwrap();
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(MOST_THREADS);
    println!("{} of {} jobs were there, {threads} threads", before.len(), jobs.len());
    let done = run(&|| load_named(name), jobs, before, threads, Some(until), head, keep, one);
    println!("{} of {} jobs done", done.len(), jobs.len());
    try_all(jobs, &done).expect("run again with C111_STORED")
}

/// One session of stage 2. C111_PLAN, C111_SHARE of C111_SHARES (2: the two ends
/// of the engines' inertia), C111_COMMIT, C111_OUT (raw share, only written when
/// nothing is missing), and those of `session`.
#[test]
#[ignore]
fn write_a_session() {
    let number = |k: &str| text(k).parse::<usize>().unwrap_or_else(|_| panic!("{k} is not a number"));
    let (share, shares, name) = (number("C111_SHARE"), number("C111_SHARES"), text("C111_PLAN"));
    assert!(share < shares, "share {share} of {shares}");
    let count = load_named(&name).count();
    let raw = json!({ "plan": name, "stage": 2, "count": count, "share": share, "shares": shares });
    let winds = stage_two_winds();
    let head = json!({ "commit": text("C111_COMMIT"), "run": raw });
    let rows = session(&name, &share_of(count, share, shares), &head, &|plan, base| try_rows(plan, base, &winds));
    let rows: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(text("C111_OUT"), format!("{raw}\n{rows}")).unwrap();
}

/// Seeds of the draws and their numbers (ruling 103), fixed before any result.
const SEED_DAYS: u64 = 1031;
const SEED_SIDES: u64 = 1032;
const DRAWS: usize = 3000;
const JUST_MISSED: usize = 500;

/// The checks after the main calculation. C111_PLAN, C111_COMMIT, C111_ROWS
/// (joined files of both stages, separated by commas), C111_OUT (a report), and
/// those of `session`. Formal plan: C111_FINE_MASS.
#[test]
#[ignore]
fn write_the_checks() {
    enum Job {
        Draw(Draw),
        Reported(usize, usize),
        Finer(Value, Finer),
    }
    let (name, files) = (text("C111_PLAN"), text("C111_ROWS"));
    let rows: Vec<Value> = files
        .split(',')
        .flat_map(|p| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}")).lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>())
        .collect();
    let g = groups(&rows);
    let (days, sides): (Vec<Group>, Vec<Group>) = g.iter().cloned().partition(|g| matches!(g.wind, Wind::Day(_)));
    let draws = not_chosen(&days, SEED_DAYS, DRAWS).into_iter().chain(not_chosen(&sides, SEED_SIDES, DRAWS)).chain(just_missed(&g, JUST_MISSED));
    let finer = worst_flights(&rows).into_iter().flat_map(|r| [Finer::Steps, Finer::Mass].map(|how| Job::Finer(r.clone(), how)));
    let jobs: Vec<Job> = draws.map(Job::Draw).chain(tightest_sides(&g, WORST).into_iter().map(|(b, s)| Job::Reported(b, s))).chain(finer).collect();
    let head = json!({ "commit": text("C111_COMMIT"), "checks": name, "rows": files, "jobs": jobs.len() });
    let work = |plan: &dyn Plan, i: usize| match &jobs[i] {
        Job::Draw(d) => try_draw(plan, *d),
        Job::Reported(base, side) => try_rows(plan, *base, &reported_winds(*side)),
        Job::Finer(row, how) => Ok(vec![json!({ "finer": try_finer(plan, row, *how)? })]),
    };
    let numbers: Vec<usize> = (0..jobs.len()).collect();
    let made = session(&name, &numbers, &head, &work);
    let of = |w: fn(Wind) -> bool| -> Vec<Value> { made.iter().filter(|r| Wind::read(r).is_some_and(w)).cloned().collect() };
    let judged = judge(&g, &of(|w| matches!(w, Wind::Day(_) | Wind::Side(_))));
    let report = json!({
        "flag": "未審查、未驗證 (not reviewed, not validated)", "head": head,
        "void": judged.void.iter().map(|(b, w)| json!({ "base": b, "wind": w.label() })).collect::<Vec<_>>(),
        "worse_by": SCORES.iter().zip(judged.worse_by).map(|(s, v)| json!([s, v])).collect::<Vec<_>>(),
        "finer": made.iter().filter_map(|r| r.get("finer")).collect::<Vec<_>>(),
        "reported_only": of(|w| matches!(w, Wind::Strong(_) | Wind::Rough(..))),
    });
    std::fs::write(text("C111_OUT"), format!("{report:#}\n")).unwrap();
}
