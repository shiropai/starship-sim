// The files between the steps of the search for the gains of C111: JSON lines, a
// head and then one line for each cell. Scores are kept bit for bit.
// Needs `ascent_gains` and `ascent_sweep` in the test that uses it.
#![allow(dead_code)]

use super::ascent_gains::{choose, join, ranked, tighter, Bound, Cell, Choice, PASSES};
use super::ascent_sweep::{Checked, Least, Place};
use serde_json::{json, Value};

/// Cells looked at whole in one round.
pub const AT_ONCE: usize = 3;

fn bits(x: f64) -> Value {
    json!(format!("{:016x}", x.to_bits()))
}

fn from_bits(v: &Value) -> Result<f64, String> {
    v.as_str().and_then(|s| u64::from_str_radix(s, 16).ok()).map(f64::from_bits).ok_or(format!("not a number: {v}"))
}

pub fn cell_json(c: &Cell) -> Value {
    json!([(c.hz * 100.0).round() as u32, (c.zeta * 10.0).round() as u32])
}

fn cell_of(v: &Value) -> Result<Cell, String> {
    let part = |i: usize| v[i].as_u64().ok_or(format!("not a cell: {v}"));
    Ok(Cell { hz: part(0)? as f64 / 100.0, zeta: part(1)? as f64 / 10.0 })
}

pub fn bound_json(b: &Bound) -> Value {
    json!({ "hundredths_hz_and_tenths": cell_json(&b.cell), "score": b.score, "score_bits": bits(b.score), "look": b.look, "place": place(b.look), "seen": b.seen, "whole": b.whole })
}

fn place(n: usize) -> Value {
    if n == usize::MAX {
        return Value::Null;
    }
    let p = Place::of(n);
    json!({ "member": p.member, "moment": p.moment, "angle": p.angle, "look": p.look })
}

fn bound_of(v: &Value) -> Result<Bound, String> {
    let whole_number = |k: &str| v[k].as_u64().map(|x| x as usize).ok_or(format!("{k} in {v}"));
    let score = from_bits(&v["score_bits"])?;
    if score.is_nan() {
        return Err(format!("score in {v}"));
    }
    Ok(Bound { cell: cell_of(&v["hundredths_hz_and_tenths"])?, score, look: whole_number("look")?, seen: whole_number("seen")?, whole: v["whole"].as_bool().ok_or("whole")? })
}

pub fn text(head: &Value, bounds: &[Bound]) -> String {
    std::iter::once(head.to_string()).chain(bounds.iter().map(|b| bound_json(b).to_string())).map(|l| l + "\n").collect()
}

pub fn try_read(text: &str) -> Result<(Value, Vec<Bound>), String> {
    let mut lines = text.lines().map(|l| serde_json::from_str::<Value>(l).map_err(|e| e.to_string()));
    let head = lines.next().ok_or("empty file")??;
    Ok((head, lines.map(|l| bound_of(&l?)).collect::<Result<_, _>>()?))
}

/// The shares of one step together. All must be there once, from the same program,
/// with the same cells in the same order, or it is refused.
pub fn try_joined(files: &[String], head: &Value) -> Result<Vec<Bound>, String> {
    let shares = head["shares"].as_u64().ok_or("shares")?;
    let mut parts = files.iter().map(|f| try_read(f)).collect::<Result<Vec<_>, _>>()?;
    parts.sort_by_key(|p| p.0["share"].as_u64());
    if parts.len() as u64 != shares {
        return Err(format!("{} files for {shares} shares", parts.len()));
    }
    for (i, (h, bounds)) in parts.iter().enumerate() {
        let mut wanted = head.clone();
        wanted["share"] = json!(i);
        if *h != wanted || bounds.len() != parts[0].1.len() {
            return Err(format!("share {i} is of another run: {h}"));
        }
    }
    (0..parts[0].1.len()).map(|k| join(&parts.iter().map(|p| p.1[k]).collect::<Vec<_>>()).ok_or("different cells".to_string())).collect()
}

/// What is known with the results of one more round.
pub fn renewed(state: &[Bound], round: &[Bound]) -> Vec<Bound> {
    state.iter().map(|b| round.iter().filter(|r| r.cell == b.cell).fold(*b, |b, r| tighter(&b, r))).collect()
}

/// The cells of the next round: those with the highest bounds that are not known
/// whole and could still win. Empty when it is settled.
pub fn next_cells(state: &[Bound]) -> Vec<Cell> {
    if !matches!(choose(state), Ok(Choice::Next(_))) {
        return Vec::new();
    }
    ranked(state).iter().take_while(|b| !b.whole && b.score >= PASSES).take(AT_ONCE).map(|b| b.cell).collect()
}

pub fn choice_json(state: &[Bound]) -> Value {
    match choose(state) {
        Ok(Choice::Settled(b)) => json!({ "settled": true, "chosen": bound_json(&b) }),
        Ok(Choice::NonePasses) => json!({ "settled": true, "chosen": null, "why": "no cell can pass: cannot be decided, to the review" }),
        Ok(Choice::Next(_)) => json!({ "settled": false, "next": next_cells(state).iter().map(cell_json).collect::<Vec<_>>() }),
        Err(e) => json!({ "settled": false, "error": format!("{e:?}") }),
    }
}

fn least(l: &Least) -> Value {
    json!({ "value": l.0, "bits": bits(l.0), "look": l.1 })
}

fn least_of(v: &Value) -> Result<Least, String> {
    Ok((from_bits(&v["bits"])?, v["look"].as_u64().ok_or("look")? as usize))
}

pub fn checked_json(c: &Checked) -> Value {
    json!({
        "looks": c.looks, "failed": [c.failed.0, c.failed.1], "sampled_not_held": [c.not_held.0, c.not_held.1],
        "margins_nominal_dispersed_by_all_and_coarse": c.margins.map(|m| m.map(|t| t.map(|l| least(&l)))),
        "slow_drifts": { "combinations": c.drifting.0, "looks": c.drifting.1 },
        "drift_just_held": { "combinations": c.just_held.0, "looks": c.just_held.1 }, "least_db_to_a_drift": least(&c.to_drift), "minus_fastest_drift": least(&c.fastest), "minus_growth_exponent": least(&c.growth),
        "slow_gain_crossovers": { "combinations": c.slow.0, "count": c.slow.1, "least_phase_deg": least(&c.slow_phase), "minus_highest_rad_s": least(&c.slow_highest) }, "attitude_without_a_crossover": [c.no_crossover.0, c.no_crossover.1],
    })
}

pub fn checked_of(v: &Value) -> Result<Checked, String> {
    let n = |v: &Value| v.as_u64().map(|x| x as usize).ok_or(format!("not a count: {v}"));
    let two = |k: &str| Ok::<_, String>((n(&v[k][0])?, n(&v[k][1])?));
    let slow = &v["slow_gain_crossovers"];
    let mut margins = Checked::NOTHING.margins;
    for (i, j, k) in (0..2).flat_map(|i| (0..2).flat_map(move |j| (0..3).map(move |k| (i, j, k)))) {
        margins[i][j][k] = least_of(&v["margins_nominal_dispersed_by_all_and_coarse"][i][j][k])?;
    }
    Ok(Checked { looks: n(&v["looks"])?, failed: two("failed")?, not_held: two("sampled_not_held")?, margins, drifting: (n(&v["slow_drifts"]["combinations"])?, n(&v["slow_drifts"]["looks"])?), just_held: (n(&v["drift_just_held"]["combinations"])?, n(&v["drift_just_held"]["looks"])?), to_drift: least_of(&v["least_db_to_a_drift"])?, fastest: least_of(&v["minus_fastest_drift"])?, growth: least_of(&v["minus_growth_exponent"])?,
        slow: (n(&slow["combinations"])?, n(&slow["count"])?), slow_phase: least_of(&slow["least_phase_deg"])?, slow_highest: least_of(&slow["minus_highest_rad_s"])?, no_crossover: two("attitude_without_a_crossover")? })
}

/// The last word on the chosen gains.
pub fn verdict_json(c: &Checked) -> Value {
    let verdict = if c.looks == 0 { "nothing chosen" } else if c.failed.0 > 0 || c.not_held.0 > 0 { "failed" } else if c.needs_finer() { "everything again with moments 1 s apart" } else { "passed" };
    json!({ "verdict": verdict, "growth_over_the_ascent": (-c.growth.0).exp(), "place_of_growth": place(c.growth.1), "fastest_drift_1_s": if c.drifting.1 > 0 { json!(-c.fastest.0) } else { Value::Null }, "checked": checked_json(c) })
}
