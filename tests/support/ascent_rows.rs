// Rows of the C111 result file: one base case after the other, each in no wind
// and in given winds with the four gusts chosen for it (method, section 5.2). What is flown comes from a `Plan`, so the checks can run the
// same code on a made-up stack.
#![allow(dead_code)]

use super::ascent_outcome::{also, try_fly, verdict, Limits, Outcome};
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
        "trim_share": o.trim_share, "trim_mach": o.trim_mach, "exhausted_mach": o.exhausted_mach, "deflection_share": o.deflection_share, "at_limit_s": o.at_limit,
        "largest_q_alpha_pa_deg": o.largest_q_alpha, "largest_alpha_deg": o.largest_alpha,
        "wide_time_s": o.wide_time, "wide_alpha_deg": o.wide_alpha, "slow_share": o.slow_share,
        "drift_at_tower_m": o.drift_at_tower, "largest_error_rad": o.largest_error,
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
/// the case passes only when both do. `calm`: mass of the Ship in orbit without
/// wind [kg]; the propellant left and how much less it is are reported only.
fn try_both(plan: &dyn Plan, base: usize, wind: Wind, towards: f64, gusts: &[GustShape], label: &Value, calm: Option<f64>) -> Result<Vec<Value>, InputError> {
    let row = |tail: bool| -> Result<(Outcome, Value), InputError> {
        let o = try_flown(plan, plan.setup(base, wind, towards, gusts.to_vec(), tail), plan.propellant(base))?;
        let mut r = label.clone();
        r["tail"] = json!(tail);
        r["result"] = outcome_json(&o, plan.ship()[0]);
        r["result"]["propellant_left_kg"] = json!(o.ship_mass.map(|m| m - plan.ship()[0]));
        r["result"]["less_than_without_wind_kg"] = json!(calm.zip(o.ship_mass).map(|(c, m)| c - m));
        Ok((o, r))
    };
    let (o, first) = row(false)?;
    Ok(if o.largest_alpha > PAST { vec![first, row(true)?.1] } else { vec![first] })
}

/// `label` with the fields of `more` added.
fn with(label: &Value, more: Value) -> Value {
    let fields = |v: &Value| v.as_object().cloned().unwrap_or_default();
    Value::Object(fields(label).into_iter().chain(fields(&more)).collect())
}

/// The flights of one base case in one gust.
pub fn try_gust(plan: &dyn Plan, base: usize, wind: Wind, c: &GustCase, calm: Option<f64>) -> Result<Vec<Value>, InputError> {
    let towards = plan.airs().towards(wind, c.base);
    let label = with(&wind.label(), json!({ "base": base, "gust_base_m": c.base, "thickness_m": c.thickness }));
    try_both(plan, base, wind, towards, &[gust(c.base, c.thickness, ground_height(), towards)], &label, calm)
}

/// The rows of base case `base` without wind and in every one of `winds`.
pub fn try_rows(plan: &dyn Plan, base: usize, winds: &[Wind]) -> Result<Vec<Value>, InputError> {
    let along = plan.airs().towards(Wind::None, 0.0);
    let calm = plan.setup(base, Wind::None, along, Vec::new(), false);
    let path = try_path(&calm, plan.propellant(base), PATH_STEP)?;
    let first = try_both(plan, base, Wind::None, along, &[], &with(&Wind::None.label(), json!({ "base": base, "case": plan.describe(base) })), None)?;
    let calm_mass = first[0]["result"]["ship_mass_kg"].as_f64();
    winds.iter().try_fold(first, |mut out, wind| {
        out.extend(try_wind(plan, base, *wind, &path, calm_mass)?);
        Ok(out)
    })
}

/// The choice of gusts in one wind and the flights in them; in turbulence one
/// flight without a gust.
fn try_wind(plan: &dyn Plan, base: usize, wind: Wind, path: &[Point], calm: Option<f64>) -> Result<Vec<Value>, InputError> {
    let ground = ground_height();
    if let Wind::Rough(_, seed) = wind {
        let label = with(&wind.label(), json!({ "base": base }));
        return try_both(plan, base, wind, plan.airs().towards(wind, 0.0), &turbulence(seed, ground), &label, calm);
    }
    let cases = gust_cases();
    let severity: Vec<Severity> = cases
        .iter()
        .map(|c| {
            // the offsets lie in the plane of the wind at the height of the gust
            let towards = plan.airs().towards(wind, c.base);
            let setup = plan.setup(base, wind, towards, Vec::new(), false);
            let (limit, aero) = (plan.limits(&setup).deflection, setup.truth.aero.clone());
            try_severity(&mut AttitudeFlight::try_new(setup, plan.propellant(base))?, path, limit, |m| aero.widest(m), &gust(c.base, c.thickness, ground, towards))
        })
        .collect::<Result<_, _>>()?;
    let (chosen, next) = choose(&severity);
    let choice = json!({
        "base": base, "chosen": chosen.iter().map(|i| severity_json(&cases[*i], &severity[*i])).collect::<Vec<_>>(),
        "next": next.map(|i| severity_json(&cases[i], &severity[i])),
    });
    chosen.iter().try_fold(vec![with(&wind.label(), choice)], |mut out, i| {
        out.extend(try_gust(plan, base, wind, &cases[*i], calm)?);
        Ok(out)
    })
}

/// Base cases of one share out of `shares`.
pub fn share_of(count: usize, share: usize, shares: usize) -> Vec<usize> {
    (0..count).filter(|i| i % shares == share).collect()
}
