// Rows of the C111 result file: one base case after the other, each in no wind
// and in given winds with the four gusts chosen for it (method, section 5.2). What is flown comes from a `Plan`, so the checks can run the
// same code on a made-up stack.
#![allow(dead_code)]

use super::ascent_outcome::{aside, also, try_fly, verdict, Limits, Outcome};
use super::ascent_screen::{choose, try_path, try_severity, Point, Severity};
use super::ascent_wind::{gust, gust_bases, turbulence, Airs, Wind, THICKNESSES};
use super::booster_stage::{ground_height, ship_start};
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::mission::attitude_flight::{AttitudeFlight, GustShape, MassProperties, Setup};

pub trait Plan {
    fn name(&self) -> &'static str;
    /// Number of base cases.
    fn count(&self) -> usize;
    fn describe(&self, base: usize) -> Value;
    /// The flight of a base case; `towards` [rad from north, east positive] is
    /// the plane of its offsets. `tail`: past 90 deg the slender-body term acts at
    /// the tail instead of being gone (ruling 102).
    fn setup(&self, base: usize, wind: Wind, towards: f64, gusts: Vec<GustShape>, tail: bool) -> Setup;
    fn airs(&self) -> &Airs;
    /// Mass properties of the case from a table with twice as many steps.
    fn fine_mass(&self, base: usize) -> MassProperties;
    fn propellant(&self, base: usize) -> f64;
    fn limits(&self, setup: &Setup) -> Limits;
    /// Dry mass and propellant [kg] of the Ship that has to reach the orbit.
    fn ship(&self) -> [f64; 2];
}

/// Step of the path the gusts are chosen on [s], and the longest flight [s].
const PATH_STEP: f64 = 0.1;
const LATEST: f64 = 400.0;

/// One gust of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GustCase {
    pub base: f64,
    pub thickness: f64,
}

pub fn gust_cases() -> Vec<GustCase> {
    gust_bases().into_iter().flat_map(|base| THICKNESSES.map(|thickness| GustCase { base, thickness })).collect()
}

pub fn outcome_json(o: &Outcome, dry: f64) -> Value {
    json!({
        "verdict": format!("{:?}", verdict(o, dry)),
        "also": also(o).map(|e| format!("{e:?}")),
        "ending": o.ending.map(|e| format!("{e:?}")),
        "trim_share": o.trim_share, "trim_mach": o.trim_mach, "exhausted_mach": o.exhausted_mach, "deflection_share": o.deflection_share, "reach_share": o.reach_share, "at_limit_s": o.at_limit, "both_stops": o.both_stops, "at_rate_limit_s": o.at_rate_limit,
        "roll_at_rate_limit_s": o.roll_at_rate_limit, "swing_rate_share": o.swing_rate_share,
        "largest_q_alpha_pa_deg": o.largest_q_alpha, "largest_alpha_deg": o.largest_alpha,
        "alpha_above_1_kpa_deg_mach": { "below_mach_0_4": o.loaded_alpha[0], "from_mach_0_4": o.loaded_alpha[1] },
        "wide_time_s": o.wide_time, "wide_alpha_deg": o.wide_alpha, "slow_share": o.slow_share,
        "drift_at_tower_m": o.drift_at_tower, "offset_side_changes": o.side_changes, "largest_error_rad": o.largest_error,
        "last_error_rad": o.last_error, "last_rate_rad_s": o.last_rate, "ship_mass_kg": o.ship_mass,
    })
}

fn severity_json(c: &GustCase, s: &Severity) -> Value {
    json!({ "gust_base_m": c.base, "thickness_m": c.thickness, "trim_share": s.trim, "edge_share": if s.edge.is_finite() { json!(s.edge) } else { json!("outside") } })
}

pub fn try_flown(plan: &dyn Plan, setup: Setup, propellant: f64) -> Result<Outcome, InputError> {
    let limits = plan.limits(&setup);
    let [dry, load] = plan.ship();
    try_fly(&mut AttitudeFlight::try_new(setup, propellant)?, &limits, &ship_start(), dry + load, LATEST)
}

/// Angle of attack [deg] past which the place of the slender-body term matters.
/// In a level wind a vehicle at rest stands at exactly 90 deg, where the term is
/// zero; without the small room its rounding would decide on a second flight.
const PAST: f64 = 90.0 + 1e-6;

/// One flight and, when it passed 90 deg, the same with the term at the tail;
/// the case passes only when both do. `calm`: the flight of the same case without
/// wind; the propellant left, how much less it is, and how far aside the path went
/// by hot staging are reported only.
fn try_both(plan: &dyn Plan, base: usize, wind: Wind, towards: f64, gusts: &[GustShape], label: &Value, calm: Option<&Outcome>) -> Result<(Outcome, Vec<Value>), InputError> {
    let row = |tail: bool| -> Result<(Outcome, Value), InputError> {
        let o = try_flown(plan, plan.setup(base, wind, towards, gusts.to_vec(), tail), plan.propellant(base))?;
        let mut r = label.clone();
        r["tail"] = json!(tail);
        r["result"] = outcome_json(&o, plan.ship()[0]);
        r["result"]["propellant_left_kg"] = json!(o.ship_mass.map(|m| m - plan.ship()[0]));
        r["result"]["less_than_without_wind_kg"] = json!(calm.and_then(|c| c.ship_mass).zip(o.ship_mass).map(|(c, m)| c - m));
        let moved = calm.and_then(|c| aside(&o, c));
        r["result"]["aside_of_without_wind_m"] = json!(moved.map(|a| a[0]));
        r["result"]["aside_speed_m_s"] = json!(moved.map(|a| a[1]));
        Ok((o, r))
    };
    let (o, first) = row(false)?;
    let rows = if o.largest_alpha > PAST { vec![first, row(true)?.1] } else { vec![first] };
    Ok((o, rows))
}

/// `label` with the fields of `more` added.
fn with(label: &Value, more: Value) -> Value {
    let fields = |v: &Value| v.as_object().cloned().unwrap_or_default();
    Value::Object(fields(label).into_iter().chain(fields(&more)).collect())
}

/// The flights of one base case in one gust.
pub fn try_gust(plan: &dyn Plan, base: usize, wind: Wind, c: &GustCase, calm: Option<&Outcome>) -> Result<Vec<Value>, InputError> {
    let towards = plan.airs().towards(wind, c.base);
    let label = with(&wind.label(), json!({ "base": base, "gust_base_m": c.base, "thickness_m": c.thickness }));
    Ok(try_both(plan, base, wind, towards, &[gust(c.base, c.thickness, ground_height(), towards)], &label, calm)?.1)
}

/// The flight in a gust of a row of stage 1 again, with the constant offset of the body
/// held on `side` (None: as flown; ruling 133, section 7). Reported only.
pub fn try_held_side(plan: &dyn Plan, row: &Value, wind: Wind, side: Option<f64>) -> Result<Value, InputError> {
    let again = try_again(plan, row, wind, &|s| s.truth.offset_side = side)?;
    Ok(with(&again, json!({ "side": side })))
}

/// The flight of a row of stage 1 again with what `change` does to it, and how far aside
/// it goes of the same without wind.
pub fn try_again(plan: &dyn Plan, row: &Value, wind: Wind, change: &dyn Fn(&mut Setup)) -> Result<Value, InputError> {
    let (base, tail) = (row["base"].as_u64().unwrap() as usize, row["tail"].as_bool().unwrap());
    let fly = |wind: Wind, towards: f64, gusts: Vec<GustShape>, tail: bool| {
        let mut s = plan.setup(base, wind, towards, gusts, tail);
        change(&mut s);
        try_flown(plan, s, plan.propellant(base))
    };
    let along = plan.airs().towards(Wind::None, 0.0);
    if row["gust_base_m"].is_null() {
        let o = fly(Wind::None, along, Vec::new(), tail)?;
        return Ok(json!({ "base": base, "gust_base_m": null, "thickness_m": null, "tail": tail, "result": outcome_json(&o, plan.ship()[0]) }));
    }
    let (bottom, thickness) = (score_of(row, "gust_base_m"), score_of(row, "thickness_m"));
    let calm = fly(Wind::None, along, Vec::new(), false)?;
    let towards = plan.airs().towards(wind, bottom);
    let o = fly(wind, towards, vec![gust(bottom, thickness, ground_height(), towards)], tail)?;
    let mut result = outcome_json(&o, plan.ship()[0]);
    let moved = aside(&o, &calm);
    result["aside_of_without_wind_m"] = json!(moved.map(|a| a[0]));
    result["aside_speed_m_s"] = json!(moved.map(|a| a[1]));
    Ok(json!({ "base": base, "gust_base_m": bottom, "thickness_m": thickness, "tail": tail, "result": result }))
}

fn score_of(row: &Value, name: &str) -> f64 {
    row[name].as_f64().unwrap_or_else(|| panic!("{name} is missing"))
}

/// The rows of base case `base` without wind and in every one of `winds`.
pub fn try_rows(plan: &dyn Plan, base: usize, winds: &[Wind]) -> Result<Vec<Value>, InputError> {
    let along = plan.airs().towards(Wind::None, 0.0);
    let calm = plan.setup(base, Wind::None, along, Vec::new(), false);
    let path = try_path(&calm, plan.propellant(base), PATH_STEP)?;
    let (without, first) = try_both(plan, base, Wind::None, along, &[], &with(&Wind::None.label(), json!({ "base": base, "case": plan.describe(base) })), None)?;
    winds.iter().try_fold(first, |mut out, wind| {
        out.extend(try_wind(plan, base, *wind, &path, Some(&without))?);
        Ok(out)
    })
}

/// The choice of gusts in one wind and the flights in them; in turbulence one
/// flight without a gust.
fn try_wind(plan: &dyn Plan, base: usize, wind: Wind, path: &[Point], calm: Option<&Outcome>) -> Result<Vec<Value>, InputError> {
    if let Wind::Rough(_, seed) = wind {
        let label = with(&wind.label(), json!({ "base": base }));
        return Ok(try_both(plan, base, wind, plan.airs().towards(wind, 0.0), &turbulence(seed, ground_height()), &label, calm)?.1);
    }
    let thick = thick_gusts();
    let severity = try_severities(plan, base, wind, path, &thick)?;
    let (picked, next) = choose(&severity);
    let cases = gust_cases();
    let shown = |i: &usize| severity_json(&cases[thick[*i]], &severity[*i]);
    let fly = |places: &[usize]| {
        places.iter().try_fold(Vec::new(), |mut out, i| {
            out.extend(try_gust(plan, base, wind, &cases[*i], calm)?);
            Ok::<_, InputError>(out)
        })
    };
    let first: Vec<usize> = picked.iter().map(|i| thick[*i]).collect();
    let mut flights = fly(&first)?;
    let extended = extends(picked.iter().map(|i| severity[*i].trim).fold(0.0, f64::max), &flights);
    if extended {
        let others: Vec<usize> = thick.iter().copied().filter(|i| !first.contains(i)).collect();
        flights.extend(fly(&others)?);
    }
    let choice = json!({ "base": base, "chosen": picked.iter().map(shown).collect::<Vec<_>>(), "next": next.as_ref().map(shown), "extended": extended });
    Ok(std::iter::once(with(&wind.label(), choice)).chain(flights).collect())
}

/// Places of the thick gusts in the list; the choice is made among them only
/// (ruling 111): flown, the thick gust of a height is the worse one.
pub fn thick_gusts() -> Vec<usize> {
    let thickest = THICKNESSES.into_iter().fold(0.0, f64::max);
    gust_cases().iter().enumerate().filter(|(_, c)| c.thickness == thickest).map(|(i, _)| i).collect()
}

/// The static picture of the gusts at `places` of the list.
pub fn try_severities(plan: &dyn Plan, base: usize, wind: Wind, path: &[Point], places: &[usize]) -> Result<Vec<Severity>, InputError> {
    let (ground, cases) = (ground_height(), gust_cases());
    places
        .iter()
        .map(|i| {
            // the offsets lie in the plane of the wind at the height of the gust
            let (c, towards) = (&cases[*i], plan.airs().towards(wind, cases[*i].base));
            let setup = plan.setup(base, wind, towards, Vec::new(), false);
            let (limit, aero) = (plan.limits(&setup).deflection, setup.truth.aero.clone());
            try_severity(&mut AttitudeFlight::try_new(setup, plan.propellant(base))?, path, limit, |m| aero.widest(m), &gust(c.base, c.thickness, ground, towards))
        })
        .collect()
}

/// Share of the limit from which all heights are flown 【project's own, ruling
/// 111】; not to be raised once a result of stage 1 has been seen.
pub const EXTEND_FROM: f64 = 0.4;

/// Are the other heights flown too? Only when all the chosen ones pass and one of
/// them is not far from the limit, flown or in the static picture.
pub fn extends(static_trim: f64, flights: &[Value]) -> bool {
    flights.iter().all(passed) && flights.iter().map(tightness).fold(static_trim, f64::max) >= EXTEND_FROM
}

pub fn passed(row: &Value) -> bool {
    row["result"]["verdict"] == "Passed"
}

pub fn score(row: &Value, name: &str) -> f64 {
    row["result"][name].as_f64().unwrap_or_else(|| panic!("{name} is missing"))
}

/// The larger share of the limit: deflection asked for by the steady moments, or
/// deflection flown.
pub fn tightness(row: &Value) -> f64 {
    score(row, "trim_share").max(score(row, "deflection_share"))
}

/// Base cases of one share out of `shares`.
pub fn share_of(count: usize, share: usize, shares: usize) -> Vec<usize> {
    (0..count).filter(|i| i % shares == share).collect()
}
