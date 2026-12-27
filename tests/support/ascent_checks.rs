// What is flown and judged after the main calculation of C111 (method, sections
// 5.2 and 5.3; rulings 103, 109, 110): gusts that were not chosen, one end of
// the engines' inertia instead of both, finer steps and a finer mass table.
#![allow(dead_code)]

use super::ascent_rows::{gust_cases, outcome_json, try_flown, try_gust, GustCase, Plan};
use super::ascent_wind::{gust, turbulence, Wind};
use super::booster_stage::ground_height;
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use std::collections::{BTreeMap, BTreeSet};

/// What a flight is ranked by, larger is worse.
pub const SCORES: [&str; 3] = ["trim_share", "deflection_share", "largest_error_rad"];

pub fn base_of(row: &Value) -> usize {
    row["base"].as_u64().unwrap() as usize
}

pub fn score(row: &Value, name: &str) -> f64 {
    row["result"][name].as_f64().unwrap_or_else(|| panic!("{name} is missing"))
}

pub fn passed(row: &Value) -> bool {
    row["result"]["verdict"] == "Passed"
}

fn gust_of(v: &Value) -> Option<GustCase> {
    Some(GustCase { base: v["gust_base_m"].as_f64()?, thickness: v["thickness_m"].as_f64()? })
}

fn flights(rows: &[Value]) -> impl Iterator<Item = &Value> {
    rows.iter().filter(|r| r["result"].is_object())
}

/// One base case in one wind: the gusts chosen and how the flights went.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub base: usize,
    pub wind: Wind,
    /// Places in the list of gusts.
    pub chosen: Vec<usize>,
    pub next: Option<usize>,
    pub passed: bool,
    /// Largest value of every score.
    pub worst: [f64; SCORES.len()],
}

/// The groups of the rows of W1 and W2.
pub fn groups(rows: &[Value]) -> Vec<Group> {
    let list = gust_cases();
    let place = |v: &Value| gust_of(v).and_then(|g| list.iter().position(|c| *c == g));
    let mut out: Vec<Group> = Vec::new();
    for r in rows {
        let Some(wind @ (Wind::Day(_) | Wind::Side(_))) = Wind::read(r) else { continue };
        if let Some(chosen) = r["chosen"].as_array() {
            out.push(Group { base: base_of(r), wind, chosen: chosen.iter().map(|c| place(c).unwrap()).collect(), next: place(&r["next"]), passed: true, worst: [0.0; SCORES.len()] });
            continue;
        }
        let g = out.last_mut().filter(|g| (g.base, g.wind) == (base_of(r), wind)).expect("a flight without its choice");
        g.passed &= passed(r);
        g.worst = std::array::from_fn(|k| g.worst[k].max(score(r, SCORES[k])));
    }
    out
}

/// A gust to fly: (base case, wind, place in the list of gusts).
pub type Draw = (usize, Wind, usize);

/// `count` different numbers below `below`, ascending.
fn different(seed: u64, count: usize, below: usize) -> Vec<usize> {
    let (mut random, mut out) = (SplitMix64(seed), BTreeSet::new());
    while out.len() < count.min(below) {
        out.insert((random.next_u64() % below as u64) as usize);
    }
    out.into_iter().collect()
}

/// `count` gusts that were not chosen, each group and gust equally likely.
pub fn not_chosen(groups: &[Group], seed: u64, count: usize) -> Vec<Draw> {
    let all: Vec<Draw> = groups.iter().flat_map(|g| (0..gust_cases().len()).filter(|i| !g.chosen.contains(i)).map(|i| (g.base, g.wind, i))).collect();
    different(seed, count, all.len()).into_iter().map(|i| all[i]).collect()
}

/// The first gust left out by the choice, for the `count` base cases that passed
/// with the least room, each in its worst wind. Where a chosen gust already
/// fails, another one cannot change anything.
pub fn just_missed(groups: &[Group], count: usize) -> Vec<Draw> {
    let failing: BTreeSet<usize> = groups.iter().filter(|g| !g.passed).map(|g| g.base).collect();
    let mut order: Vec<&Group> = groups.iter().filter(|g| !failing.contains(&g.base)).collect();
    order.sort_by(|a, b| b.worst[0].total_cmp(&a.worst[0]));
    let mut seen = BTreeSet::new();
    order.into_iter().filter(|g| seen.insert(g.base)).filter_map(|g| Some((g.base, g.wind, g.next?))).take(count).collect()
}

/// Gusts for base cases that were not flown at all, any gust of the list.
pub fn unflown(bases: &[usize], winds: &[Wind], seed: u64, count: usize) -> Vec<Draw> {
    let gusts = gust_cases().len();
    different(seed, count, bases.len() * winds.len() * gusts).into_iter().map(|i| (bases[i / gusts / winds.len()], winds[i / gusts % winds.len()], i % gusts)).collect()
}

pub fn try_draw(plan: &dyn Plan, (base, wind, i): Draw) -> Result<Vec<Value>, InputError> {
    try_gust(plan, base, wind, &gust_cases()[i], None)
}

/// What the flights of gusts that were not chosen say about the choice.
#[derive(Clone, Debug, PartialEq)]
pub struct Judged {
    /// (base case, wind) of those that fail where all the chosen ones pass: any
    /// of them voids the choice.
    pub void: Vec<(usize, Wind)>,
    /// Most by which one is worse than the chosen ones of a group that passed,
    /// per score; to be taken off the room reported. What a flight does once its
    /// trim ran out has no meaning, so groups that fail do not count.
    pub worse_by: [f64; SCORES.len()],
}

pub fn judge(groups: &[Group], checked: &[Value]) -> Judged {
    let blank = Judged { void: Vec::new(), worse_by: [0.0; SCORES.len()] };
    flights(checked).fold(blank, |so_far, r| {
        let key = (base_of(r), Wind::read(r).unwrap());
        let g = groups.iter().find(|g| (g.base, g.wind) == key).expect("a check without its group");
        let fails = g.passed && !passed(r) && !so_far.void.contains(&key);
        Judged {
            void: so_far.void.into_iter().chain(fails.then_some(key)).collect(),
            worse_by: if g.passed { std::array::from_fn(|k| so_far.worse_by[k].max(score(r, SCORES[k]) - g.worst[k])) } else { so_far.worse_by },
        }
    })
}

/// Scores of the flights of an end that was not flown in full which are worse than
/// the worst one flown: any of them voids the reduction (ruling 110). So does a
/// flight that fails when none of the flown ones did.
pub fn worse_than_flown(flown: &[Value], checked: &[Value]) -> Vec<&'static str> {
    let most = |rows: &[Value], name: &str| flights(rows).map(|r| score(r, name)).fold(f64::MIN, f64::max);
    let failing = |rows: &[Value]| flights(rows).any(|r| !passed(r));
    let ending = (failing(checked) && !failing(flown)).then_some("ending");
    SCORES.into_iter().filter(|s| most(checked, s) > most(flown, s)).chain(ending).collect()
}

/// Base cases among the worst that have to share an end.
pub const WORST: usize = 100;

/// The end all of the `count` worst base cases lie at, None if they do not. Equal
/// values at the last place all count.
fn end_of_worst(scores: &BTreeMap<usize, f64>, count: usize, end: impl Fn(usize) -> usize) -> Option<usize> {
    let mut order: Vec<f64> = scores.values().copied().collect();
    order.sort_by(|a, b| b.total_cmp(a));
    let last = *order.get(count.min(order.len()).checked_sub(1)?)?;
    let ends: BTreeSet<usize> = scores.iter().filter(|(_, s)| **s >= last).map(|(b, _)| end(*b)).collect();
    (ends.len() == 1).then(|| ends.into_iter().next()).flatten()
}

/// May stage 2 fly one end only (ruling 110)? Ok(end) only when the worst base
/// cases of every score, every linear margin (`margins`: name, base case → how
/// little is left, larger is worse) and all that fail lie at the same end.
pub fn one_end(rows: &[Value], margins: &[(&str, BTreeMap<usize, f64>)], count: usize, end: impl Fn(usize) -> usize + Copy) -> Result<usize, String> {
    if margins.is_empty() {
        return Err("no linear margins yet (D-116)".into());
    }
    let table = |name: &str| {
        flights(rows).fold(BTreeMap::new(), |mut m: BTreeMap<usize, f64>, r| {
            let worst = m.entry(base_of(r)).or_insert(f64::MIN);
            *worst = worst.max(score(r, name));
            m
        })
    };
    let by_score = SCORES.into_iter().map(|s| (s, end_of_worst(&table(s), count, end)));
    let by_margin = margins.iter().map(|(name, m)| (*name, end_of_worst(m, count, end)));
    let failing: BTreeSet<usize> = flights(rows).filter(|r| !passed(r)).map(|r| end(base_of(r))).collect();
    let by_ending = (!failing.is_empty()).then(|| ("ending", (failing.len() == 1).then(|| *failing.first().unwrap())));
    let all: Vec<(&str, Option<usize>)> = by_score.chain(by_margin).chain(by_ending).collect();
    let first = all[0].1.ok_or_else(|| format!("{}: both ends", all[0].0))?;
    all.iter().find(|(_, e)| *e != Some(first)).map_or(Ok(first), |(name, e)| Err(format!("{name}: {}", if e.is_some() { "the other end" } else { "both ends" })))
}

/// The `count` base cases with the least room in W2, each with its worst side.
pub fn tightest_sides(groups: &[Group], count: usize) -> Vec<(usize, usize)> {
    let mut order: Vec<(&Group, usize)> = groups.iter().filter_map(|g| if let Wind::Side(s) = g.wind { Some((g, s)) } else { None }).collect();
    order.sort_by(|a, b| b.0.worst[0].total_cmp(&a.0.worst[0]));
    let mut seen = BTreeSet::new();
    order.into_iter().filter(|(g, _)| seen.insert(g.base)).map(|(g, s)| (g.base, s)).take(count).collect()
}

/// Winds that are only reported, for one of the tightest base cases.
pub const SEEDS: std::ops::Range<u64> = 1..11;
pub fn reported_winds(side: usize) -> Vec<Wind> {
    (0..4).map(Wind::Strong).chain(SEEDS.map(|seed| Wind::Rough(side, seed))).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finer {
    /// Steps of half the length, so twice as many points in a control period.
    Steps,
    /// Mass table with twice as many levels.
    Mass,
}

/// A change above this or another verdict is sent to the supervisor first.
pub const TELL: f64 = 0.01;

/// The worst flight of every score, each one once.
pub fn worst_flights(rows: &[Value]) -> Vec<&Value> {
    SCORES.iter().fold(Vec::new(), |out: Vec<&Value>, s| {
        let worst = flights(rows).max_by(|a, b| score(a, s).total_cmp(&score(b, s)));
        let new = worst.filter(|w| !out.iter().any(|o| o == w));
        out.into_iter().chain(new).collect()
    })
}

/// Flies the flight of `row` again as it was and finer: the largest relative
/// change over the scores, and whether it has to be sent first.
pub fn try_finer(plan: &dyn Plan, row: &Value, how: Finer) -> Result<Value, InputError> {
    let (base, wind) = (base_of(row), Wind::read(row).ok_or(InputError::OutOfDomain("wind of the row"))?);
    let picked = gust_of(row);
    let towards = plan.airs().towards(wind, picked.map_or(0.0, |g| g.base));
    let gusts = match (picked, wind) {
        (Some(g), _) => vec![gust(g.base, g.thickness, ground_height(), towards)],
        (None, Wind::Rough(_, seed)) => turbulence(seed, ground_height()),
        (None, _) => Vec::new(),
    };
    let mut setup = plan.setup(base, wind, towards, gusts, row["tail"] == true);
    let again = try_flown(plan, setup.clone(), plan.propellant(base))?;
    match how {
        Finer::Steps => setup.law.substeps *= 2,
        Finer::Mass => setup.truth.mass = plan.fine_mass(base),
    }
    let fine = try_flown(plan, setup, plan.propellant(base))?;
    let as_row = |o| json!({ "result": outcome_json(o, plan.ship()[0]) });
    let (before, after) = (as_row(&again), as_row(&fine));
    let same = SCORES.iter().all(|s| score(&before, s) == score(row, s));
    let changes: Vec<f64> = SCORES.iter().map(|s| (score(&after, s) / score(&before, s) - 1.0).abs()).collect();
    let other_verdict = before["result"]["verdict"] != after["result"]["verdict"];
    Ok(json!({
        "base": base, "flight": row, "how": format!("{how:?}"), "same_as_the_row": same, "finer": after["result"], "changes": changes,
        "send_first": !same || other_verdict || changes.iter().any(|c| !(*c <= TELL)),
    }))
}
