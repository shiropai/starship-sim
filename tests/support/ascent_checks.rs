// What is flown and judged after the main calculation of C111 (method, sections
// 5.2 and 5.3; rulings 103, 109, 110): gusts that were not chosen, one end of
// the engines' inertia instead of both, finer steps and a finer mass table.
#![allow(dead_code)]

use super::ascent_rows::{gust_cases, outcome_json, passed, score, thick_gusts, tightness, try_flown, try_gust, GustCase, Plan};
use super::ascent_wind::{gust, turbulence, Wind};
use super::booster_stage::ground_height;
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead;

/// What a flight is ranked by, larger is worse.
pub const SCORES: [&str; 3] = ["trim_share", "deflection_share", "largest_error_rad"];

pub fn base_of(row: &Value) -> usize {
    row["base"].as_u64().unwrap() as usize
}

fn gust_of(v: &Value) -> Option<GustCase> {
    Some(GustCase { base: v["gust_base_m"].as_f64()?, thickness: v["thickness_m"].as_f64()? })
}

fn flights(rows: &[Value]) -> impl Iterator<Item = &Value> {
    rows.iter().filter(|r| r["result"].is_object())
}

/// Flights that passed. What a flight does once it failed has no meaning, so
/// only these are ranked (ruling 111, section 5).
fn sound(rows: &[Value]) -> impl Iterator<Item = &Value> {
    flights(rows).filter(|r| passed(r))
}

/// One base case in one wind: the gusts chosen and how the flights went.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub base: usize,
    pub wind: Wind,
    /// Places in the list of gusts: chosen, first one left out, and all flown.
    pub chosen: Vec<usize>,
    pub next: Option<usize>,
    pub flown: Vec<usize>,
    pub extended: bool,
    pub passed: bool,
    /// Largest value of every score.
    pub worst: [f64; SCORES.len()],
    /// What decides on the other heights, and the gust of the tightest flight.
    pub tightest: f64,
    pub worst_gust: Option<(f64, usize)>,
}

/// The groups of the rows of W1 and W2.
pub fn groups(rows: &[Value]) -> Vec<Group> {
    let list = gust_cases();
    rows.iter().fold(Vec::new(), |mut out, r| {
        put_in_group(&mut out, r, &list);
        out
    })
}

/// The next row of the file, into the last of the groups or a new one. `list`: every gust.
fn put_in_group(out: &mut Vec<Group>, r: &Value, list: &[GustCase]) {
    let place = |v: &Value| gust_of(v).and_then(|g| list.iter().position(|c| *c == g));
    let Some(wind @ (Wind::Day(_) | Wind::Side(_))) = Wind::read(r) else { return };
    if let Some(chosen) = r["chosen"].as_array() {
        let tightest = chosen.iter().map(|c| c["trim_share"].as_f64().unwrap()).fold(0.0, f64::max);
        out.push(Group {
            base: base_of(r), wind, chosen: chosen.iter().map(|c| place(c).unwrap()).collect(), next: place(&r["next"]), flown: Vec::new(), extended: r["extended"] == true,
            passed: true, worst: [0.0; SCORES.len()], tightest, worst_gust: None,
        });
        return;
    }
    let g = out.last_mut().filter(|g| (g.base, g.wind) == (base_of(r), wind)).expect("a flight without its choice");
    let (i, tight) = (place(r).unwrap(), tightness(r));
    if r["tail"] == false {
        g.flown.push(i);
    }
    g.passed &= passed(r);
    g.worst = std::array::from_fn(|k| g.worst[k].max(score(r, SCORES[k])));
    g.tightest = g.tightest.max(tight);
    g.worst_gust = g.worst_gust.filter(|w| w.0 >= tight).or(Some((tight, i)));
}

/// A gust to fly: (base case, wind, place in the list of gusts).
pub type Draw = (usize, Wind, usize);

/// `count` different numbers below `below`, ascending.
fn different(random: &mut SplitMix64, count: usize, below: usize) -> Vec<usize> {
    let mut out = BTreeSet::new();
    while out.len() < count.min(below) {
        out.insert((random.next_u64() % below as u64) as usize);
    }
    out.into_iter().collect()
}

/// The thin gust at the height of a thick one.
fn thin_of(thick: usize) -> usize {
    let list = gust_cases();
    (0..list.len()).find(|i| *i != thick && list[*i].base == list[thick].base).unwrap()
}

/// `count` gusts that were not flown: half thick ones of groups in which not all
/// heights were flown, half thin ones of any group, each equally likely.
pub fn not_chosen(groups: &[Group], seed: u64, count: usize) -> Vec<Draw> {
    let thick = thick_gusts();
    let left = |g: &Group| -> Vec<Draw> { thick.iter().filter(|i| !g.flown.contains(i)).map(|i| (g.base, g.wind, *i)).collect() };
    let thin = |g: &Group| -> Vec<Draw> { thick.iter().map(|i| (g.base, g.wind, thin_of(*i))).collect() };
    let mut random = SplitMix64(seed);
    let kinds: [Vec<Draw>; 2] = [groups.iter().filter(|g| !g.extended).flat_map(left).collect(), groups.iter().flat_map(thin).collect()];
    kinds.into_iter().flat_map(|all| different(&mut random, count / 2, all.len()).into_iter().map(|i| all[i]).collect::<Vec<_>>()).collect()
}

/// Heights chosen in a group before the rest are flown (method, section 5.2).
const CHOSEN_HEIGHTS: usize = 4;

/// What the draws of `not_chosen` can tell, by kind of wind and thickness: the
/// number really drawn n and, if none is a miss, the share of missed flights
/// they leave possible (95 % confidence, 3 / n). The missed flights could all
/// lie in different groups, so that share of groups is larger by the number
/// of gusts of the kind in a group.
pub fn power(draws: &[Draw]) -> Value {
    let list = gust_cases();
    let of = |thick: bool, day: bool| draws.iter().filter(|(_, w, i)| thick_gusts().contains(i) == thick && matches!(w, Wind::Day(_)) == day).count();
    let heights = thick_gusts().len();
    let kinds = [(true, heights - CHOSEN_HEIGHTS), (false, heights)];
    let rows = kinds.into_iter().flat_map(|(thick, in_a_group)| {
        let thickness = list.iter().enumerate().find(|(i, _)| thick_gusts().contains(i) == thick).unwrap().1.thickness;
        [("days", true), ("sides", false)].map(|(winds, day)| {
            let n = of(thick, day);
            let flights = (n > 0).then(|| (3.0 / n as f64).min(1.0));
            json!({ "winds": winds, "thickness_m": thickness, "drawn": n, "missed_flights_below": flights, "affected_groups_below": flights.map(|f| (f * in_a_group as f64).min(1.0)) })
        })
    });
    json!({ "note": "if none is a miss, 95 % confidence: rarer than this, not absent", "kinds": rows.collect::<Vec<_>>() })
}

/// Two kinds of near misses, `count` of each: the thin gust at the worst height
/// of the base cases that passed with the least room; and the first height left
/// out, where not all were flown, of those that came closest to flying them.
/// Every base case once per kind, in its worst wind. Where a flown gust already
/// fails, another one cannot change anything.
pub fn just_missed(groups: &[Group], count: usize) -> Vec<Draw> {
    let failing: BTreeSet<usize> = groups.iter().filter(|g| !g.passed).map(|g| g.base).collect();
    let mut order: Vec<&Group> = groups.iter().filter(|g| !failing.contains(&g.base)).collect();
    order.sort_by(|a, b| b.tightest.total_cmp(&a.tightest));
    let first = |of: &dyn Fn(&Group) -> Option<usize>| -> Vec<Draw> {
        let mut seen = BTreeSet::new();
        order.iter().filter_map(|g| Some((g.base, g.wind, of(g)?))).filter(|d| seen.insert(d.0)).take(count).collect()
    };
    let thin = first(&|g| g.worst_gust.map(|w| thin_of(w.1)));
    thin.into_iter().chain(first(&|g| g.next.filter(|_| !g.extended))).collect()
}

/// Gusts for base cases that were not flown at all, any gust of the list. NOT
/// used by a formal run yet, see `OTHER_END_IS_CHECKED`.
pub fn unflown(bases: &[usize], winds: &[Wind], seed: u64, count: usize) -> Vec<Draw> {
    let gusts = gust_cases().len();
    different(&mut SplitMix64(seed), count, bases.len() * winds.len() * gusts).into_iter().map(|i| (bases[i / gusts / winds.len()], winds[i / gusts % winds.len()], i % gusts)).collect()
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

/// What voids flying one end only (rulings 110 and 111): a flight of the other
/// end that fails where its `twin`, the same inputs and wind at the flown end,
/// passed; or one that passes with a worse score than any that passed.
pub fn against_the_flown_end(flown: &[Value], checked: &[Value], twin: impl Fn(usize) -> usize) -> Vec<&'static str> {
    let g = groups(flown);
    let twin_passed = |r: &Value| {
        let key = (twin(base_of(r)), Wind::read(r).unwrap());
        g.iter().find(|g| (g.base, g.wind) == key).expect("a check without its twin").passed
    };
    let ending = flights(checked).any(|r| !passed(r) && twin_passed(r)).then_some("ending");
    let most = |rows: &[Value], name: &str| sound(rows).map(|r| score(r, name)).fold(f64::MIN, f64::max);
    SCORES.into_iter().filter(|s| most(checked, s) > most(flown, s)).chain(ending).collect()
}

/// `against_the_flown_end` is not part of `write_the_checks`, so no formal run
/// may leave out an end (ruling 111, section 5).
pub const OTHER_END_IS_CHECKED: bool = false;

/// May stage 2 fly one end only? What `one_end` says, once the other is checked.
pub fn may_fly_one_end(rows: &[Value], margins: &[(&str, BTreeMap<usize, f64>)], end: impl Fn(usize) -> usize + Copy) -> Result<usize, String> {
    if !OTHER_END_IS_CHECKED {
        return Err("the end left out would not be checked".into());
    }
    one_end(rows, margins, WORST, end)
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

/// The end that has all the worst (ruling 110): Ok(end) only when the worst base
/// cases of every score, every linear margin (`margins`: name, base case → how
/// little is left, larger is worse) and all that fail lie at the same end.
pub fn one_end(rows: &[Value], margins: &[(&str, BTreeMap<usize, f64>)], count: usize, end: impl Fn(usize) -> usize + Copy) -> Result<usize, String> {
    if margins.is_empty() {
        return Err("no linear margins yet (D-116)".into());
    }
    let table = |name: &str| {
        sound(rows).fold(BTreeMap::new(), |mut m: BTreeMap<usize, f64>, r| {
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

/// The worst flight that passed of every score, and of those that failed the one
/// that asked for the least deflection.
#[derive(Clone, Debug, Default)]
pub struct Worst {
    passed: [Option<Value>; SCORES.len()],
    nearest: Option<Value>,
}

impl Worst {
    /// The next row; of equal ones that passed the last is kept, of those that failed
    /// the first.
    fn look_at(&mut self, r: &Value) {
        if !r["result"].is_object() {
            return;
        }
        if !passed(r) {
            if self.nearest.as_ref().is_none_or(|n| score(r, SCORES[0]).total_cmp(&score(n, SCORES[0])).is_lt()) {
                self.nearest = Some(r.clone());
            }
            return;
        }
        for (worst, s) in self.passed.iter_mut().zip(SCORES) {
            if worst.as_ref().is_none_or(|w| score(r, s).total_cmp(&score(w, s)).is_ge()) {
                *worst = Some(r.clone());
            }
        }
    }

    /// Each one once.
    pub fn flights(&self) -> Vec<Value> {
        self.passed.iter().chain([&self.nearest]).flatten().fold(Vec::new(), |mut out, r| {
            if !out.contains(r) {
                out.push(r.clone());
            }
            out
        })
    }
}

pub fn worst_flights(rows: &[Value]) -> Vec<Value> {
    rows.iter().fold(Worst::default(), |mut worst, r| {
        worst.look_at(r);
        worst
    }).flights()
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
        // of a flight that failed only the verdict has a meaning
        "send_first": !same || other_verdict || passed(row) && changes.iter().any(|c| !(*c <= TELL)),
    }))
}

/// One joined result file.
pub struct File<'a> {
    pub name: &'a str,
    pub text: Box<dyn BufRead + 'a>,
}

/// What the checks need of the rows. The rows themselves are not kept: those of stage 2
/// would take more memory than a machine of GitHub has (ruling 157, section 2).
#[derive(Default)]
pub struct Results {
    pub rows: usize,
    pub groups: Vec<Group>,
    pub worst: Worst,
    /// Base case of every flight that did not pass.
    pub not_passed: Vec<usize>,
}

/// The files of `stages` (number, its winds), exactly one file each, all of this plan
/// and commit and with every base case in every wind once; read line by line.
pub fn try_results(files: Vec<File>, plan: &str, commit: &str, count: usize, stages: &[(u64, Vec<Wind>)]) -> Result<Results, String> {
    if files.len() != stages.len() {
        return Err(format!("{} files for {} stages", files.len(), stages.len()));
    }
    let mut seen = BTreeSet::new();
    files.into_iter().try_fold(Results::default(), |mut all, f| {
        let wrong = |what: String| format!("{}: {what}", f.name);
        let mut lines = f.text.lines().map(|l| l.map_err(|e| wrong(e.to_string())).and_then(|l| serde_json::from_str::<Value>(&l).map_err(|e| wrong(e.to_string()))));
        let head = lines.next().ok_or_else(|| wrong("empty".into()))??;
        if head["plan"] != plan || head["commit"] != commit || head["count"] != count {
            return Err(wrong("another plan, commit or number of base cases".into()));
        }
        let (stage, winds) = stages.iter().find(|s| head["stage"] == s.0).ok_or_else(|| wrong("not a stage asked for".into()))?;
        if !seen.insert(*stage) {
            return Err(wrong(format!("stage {stage} is there twice")));
        }
        let list = gust_cases();
        let (mut calm, mut groups) = (Vec::new(), Vec::new());
        for r in lines {
            let r = r?;
            let flown = r["result"].is_object();
            if flown && r["wind"] == "W0" && r["tail"] == false {
                calm.push(base_of(&r));
            }
            if flown && !passed(&r) {
                all.not_passed.push(base_of(&r));
            }
            put_in_group(&mut groups, &r, &list);
            all.worst.look_at(&r);
            all.rows += 1;
        }
        try_whole(calm, &groups, count, winds).map_err(wrong)?;
        all.groups.extend(groups);
        Ok(all)
    })
}

/// Every base case once without wind (`calm`) and once, with all its flights, in every
/// one of `winds`, and nothing else.
fn try_whole(calm: Vec<usize>, g: &[Group], count: usize, winds: &[Wind]) -> Result<(), String> {
    let once = |mut found: Vec<usize>| {
        found.sort_unstable();
        found == (0..count).collect::<Vec<_>>()
    };
    if !once(calm) {
        return Err("not every base case once without wind".into());
    }
    if g.len() != count * winds.len() || !winds.iter().all(|w| once(g.iter().filter(|g| g.wind == *w).map(|g| g.base).collect())) {
        return Err("not every base case once in every wind".into());
    }
    let thick: BTreeSet<usize> = thick_gusts().into_iter().collect();
    let whole = |g: &Group| {
        let chosen = || g.chosen.iter().copied().collect::<BTreeSet<usize>>();
        let flown = g.flown.iter().copied().collect::<BTreeSet<_>>();
        flown.len() == g.flown.len() && if g.extended { flown == thick } else { flown == chosen() }
    };
    g.iter().find(|g| !whole(g)).map_or(Ok(()), |g| Err(format!("flights of base case {} in {:?} are missing or too many", g.base, g.wind)))
}
