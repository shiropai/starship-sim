// Rows of the C111 result file: one base case after the other, each in no wind
// and in the wind of one day with the four gusts chosen for it (method, section
// 5.2, stage 1). What is flown comes from a `Plan`, so the checks can run the
// same code on a made-up stack.
#![allow(dead_code)]

use super::ascent_outcome::{also, try_fly, verdict, Limits, Outcome};
use super::ascent_screen::{choose, try_path, try_severity, Severity};
use super::ascent_wind::{gust, gust_bases, THICKNESSES};
use super::booster_stage::{ground_height, ship_start};
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::mission::attitude_flight::{AttitudeFlight, GustShape, Setup};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    None,
    Day,
}

pub trait Plan {
    fn name(&self) -> &'static str;
    /// Number of base cases.
    fn count(&self) -> usize;
    fn describe(&self, base: usize) -> Value;
    /// The flight of a base case; `towards` [rad from north, east positive] is
    /// the plane of its offsets. `tail`: past 90 deg the slender-body term acts at
    /// the tail instead of being gone (ruling 102).
    fn setup(&self, base: usize, wind: Wind, towards: f64, gusts: Vec<GustShape>, tail: bool) -> Setup;
    /// Direction the wind of the day blows to at `height` above the ground [m].
    fn towards(&self, height: f64) -> f64;
    /// Plane of the offsets without wind.
    fn pitch_plane(&self) -> f64;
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

fn outcome_json(o: &Outcome, dry: f64) -> Value {
    json!({
        "verdict": format!("{:?}", verdict(o, dry)),
        "also": also(o).map(|e| format!("{e:?}")),
        "ending": o.ending.map(|e| format!("{e:?}")),
        "trim_share": o.trim_share, "trim_mach": o.trim_mach, "exhausted_mach": o.exhausted_mach, "at_limit_s": o.at_limit,
        "largest_q_alpha_pa_deg": o.largest_q_alpha, "largest_alpha_deg": o.largest_alpha,
        "wide_time_s": o.wide_time, "wide_alpha_deg": o.wide_alpha, "slow_share": o.slow_share,
        "drift_at_tower_m": o.drift_at_tower, "largest_error_rad": o.largest_error,
        "last_error_rad": o.last_error, "last_rate_rad_s": o.last_rate, "ship_mass_kg": o.ship_mass,
    })
}

fn severity_json(c: &GustCase, s: &Severity) -> Value {
    json!({ "gust_base_m": c.base, "thickness_m": c.thickness, "trim_share": s.trim, "edge_share": if s.edge.is_finite() { json!(s.edge) } else { json!("outside") } })
}

fn try_flown(plan: &dyn Plan, setup: Setup, propellant: f64) -> Result<Outcome, InputError> {
    let limits = plan.limits(&setup);
    let [dry, load] = plan.ship();
    try_fly(&mut AttitudeFlight::try_new(setup, propellant)?, &limits, &ship_start(), dry + load, LATEST)
}

/// Angle of attack [deg] past which the place of the slender-body term matters.
const PAST: f64 = 90.0;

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

/// The rows of base case `base`, as JSON.
pub fn try_rows(plan: &dyn Plan, base: usize) -> Result<Vec<Value>, InputError> {
    let (ground, propellant) = (ground_height(), plan.propellant(base));
    let calm = plan.setup(base, Wind::None, plan.pitch_plane(), Vec::new(), false);
    let path = try_path(&calm, propellant, PATH_STEP)?;
    let mut out = try_both(plan, base, Wind::None, plan.pitch_plane(), &[], &json!({ "base": base, "case": plan.describe(base), "wind": "W0" }), None)?;
    let calm_mass = out[0]["result"]["ship_mass_kg"].as_f64();
    let cases = gust_cases();
    // the offsets lie in the plane of the wind at the height of the gust
    let blown = |c: &GustCase| {
        let towards = plan.towards(c.base);
        (towards, gust(c.base, c.thickness, ground, towards))
    };
    let severity: Vec<Severity> = cases
        .iter()
        .map(|c| {
            let (towards, shape) = blown(c);
            let setup = plan.setup(base, Wind::Day, towards, Vec::new(), false);
            let (limit, aero) = (plan.limits(&setup).deflection, setup.truth.aero.clone());
            try_severity(&mut AttitudeFlight::try_new(setup, propellant)?, &path, limit, |m| aero.widest(m), &shape)
        })
        .collect::<Result<_, _>>()?;
    let (chosen, next) = choose(&severity);
    out.push(json!({
        "base": base, "wind": "W1", "chosen": chosen.iter().map(|i| severity_json(&cases[*i], &severity[*i])).collect::<Vec<_>>(),
        "next": next.map(|i| severity_json(&cases[i], &severity[i])),
    }));
    for i in chosen {
        let (towards, shape) = blown(&cases[i]);
        let label = json!({ "base": base, "wind": "W1", "gust_base_m": cases[i].base, "thickness_m": cases[i].thickness });
        out.extend(try_both(plan, base, Wind::Day, towards, &[shape], &label, calm_mass)?);
    }
    Ok(out)
}

/// Base cases of one share out of `shares`.
pub fn share_of(count: usize, share: usize, shares: usize) -> Vec<usize> {
    (0..count).filter(|i| i % shares == share).collect()
}
