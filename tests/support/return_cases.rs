// The cases of group A of C135 part 1 and what is written down of a flight
// (docs/findings/C135_booster_return_method.md, sections 4 to 8).
#![allow(dead_code)]

use super::booster_return::{booster_length, dry_mass, highest_catch, order, Staging, THROTTLES};
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::mission::booster_air::{Body, End, Ends, ReturnAir};
use starship_core::mission::booster_return::{Booster, Engines, Lean, Phase, Point};
use starship_core::mission::return_solve::{used, Aim, Case, Flown, Found, NoWay};
use starship_core::mission::return_world::Earth;

/// Longest step of the flights [s]; check 6 halves it.
pub const STEP: f64 = 0.2;
/// First guesses of the propellant the return needs [kg]; the answer does not
/// depend on them. The next one is tried when the burn uses up the one before.
const FIRST_GUESSES: [f64; 4] = [250_000.0, 500_000.0, 1_000_000.0, 2_000_000.0];
/// Crossflow drag of the side force nobody has a table for: an upper end
/// (ruling 115, section 2), and the share of the thrust above which a case is listed.
const SIDE_DRAG: f64 = 1.3;
pub const SIDE_SHARE: f64 = 0.03;
/// Limits of check 5: miss [m], height [m], speed [m/s].
pub const MISS: f64 = 1.0;
pub const HEIGHT: f64 = 0.1;
pub const SPEED: f64 = 0.01;
/// Mach numbers between which the report keeps its ranges apart.
pub const BANDS: [f64; 7] = [0.0, 0.6, 1.2, 1.9, 3.48, 4.96, f64::INFINITY];
/// The steps stay above this far below the catch height [m].
const FLOOR_BELOW: f64 = 50.0;
/// Change of the dry mass for the derivative of the need [kg].
const DRY_STEP: f64 = 1000.0;

/// What differs from the main way of flying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Main,
    TurnedAtStaging,
    PropellantLeft,
    InnerFins,
    NoDragAboveTable,
}
pub const VARIANTS: [Variant; 5] = [Variant::Main, Variant::TurnedAtStaging, Variant::PropellantLeft, Variant::InnerFins, Variant::NoDragAboveTable];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub start: usize,
    pub burn_throttle: f64,
    pub landing_throttle: f64,
    pub drag: End,
    pub jets: bool,
    pub high_catch: bool,
    pub variant: Variant,
}

pub fn choices(starts: usize) -> Vec<Choice> {
    let mut out = Vec::new();
    for variant in VARIANTS {
        for start in 0..starts {
            for burn_throttle in THROTTLES {
                for landing_throttle in THROTTLES {
                    for drag in [End::Least, End::Most] {
                        for jets in [false, true] {
                            for high_catch in [false, true] {
                                // The least end has no drag above the table already.
                                if variant != Variant::NoDragAboveTable || drag == End::Most {
                                    out.push(Choice { start, burn_throttle, landing_throttle, drag, jets, high_catch, variant });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn ends(drag: End, inner: bool, above_table: f64) -> Ends {
    Ends { body_axial: drag, fins_axial: drag, fins_inner: inner, engine_end: false, crossflow: End::Least, fins_normal: End::Least, above_table, body: Body::Rule }
}

pub fn case<'a>(earth: &'a Earth, air: &'a ReturnAir, s: &Staging, c: &Choice, step: f64) -> Case<'a> {
    let above = if c.drag == End::Most && c.variant != Variant::NoDragAboveTable { 2.0 } else { 0.0 };
    let mut o = order(s, c.burn_throttle, c.landing_throttle, if c.high_catch { highest_catch() } else { 0.0 }, c.variant == Variant::TurnedAtStaging);
    if c.jets {
        (o.burn_jets, o.landing_jets) = ([0.0; 2], [0.0; 2]);
    }
    Case {
        booster: Booster { world: earth, engine: &earth.ascent.stage.engine, air, ends: ends(c.drag, c.variant == Variant::InnerFins, above), step, floor: o.catch_height - FLOOR_BELOW },
        site: earth,
        order: o,
        t: s.t,
        r: s.r,
        v: s.v,
        dry: dry_mass(),
        empty_at_end: c.variant != Variant::PropellantLeft,
    }
}

/// The solution with the thrust horizontal.
pub fn try_level(case: &Case, s: &Staging) -> Result<Found<Flown>, InputError> {
    let masses: Vec<f64> = if case.empty_at_end { FIRST_GUESSES.iter().map(|m| case.dry + m).collect() } else { vec![s.mass] };
    let mut answer = Err(NoWay::OutOfPropellant { nearest: f64::INFINITY, burn: 0.0 });
    for mass in masses {
        answer = match case.try_guess(s.azimuth, 0.0, mass)? {
            Ok(aim) => case.try_solve(&aim)?,
            Err(why) => Err(why),
        };
        if !matches!(answer, Err(NoWay::OutOfPropellant { .. } | NoWay::TrialHitsGround { .. })) {
            break;
        }
    }
    Ok(answer)
}

/// Ruling 118: not "this angle has no solution".
pub const GROUND: &str = "not found: a trial hits the ground during the return burn";

/// Why there is no solution, in words, with what is missing.
pub fn no_way(why: &NoWay) -> Value {
    match why {
        NoWay::OutOfPropellant { nearest, burn } => json!({ "none": "propellant used up before the flight comes back over the target", "nearest_m": nearest, "longest_burn_s": burn }),
        NoWay::CannotStop { short_by } => json!({ "none": "cannot be stopped at the catch height", "way_missing_m": short_by }),
        NoWay::NoIgnition { above, short_by } => json!({ "none": "the solver found no start of the landing burn", "above_m": above, "way_missing_m": short_by }),
        NoWay::NotConverged { miss, mass, short_by } => json!({ "none": "the solver did not converge", "miss_m": miss, "mass_kg": mass, "last_trial_cannot_stop_way_missing_m": short_by }),
        NoWay::TrialHitsGround { t, height, pitch, miss } => json!({ "none": GROUND, "t_plus_s": t, "height_m": height, "pitch_deg": pitch.to_degrees(), "miss_before_m": miss }),
    }
}

fn fault(e: &InputError) -> Value {
    json!({ "error": format!("{e:?}") })
}

/// How many errors a kept row holds.
pub fn errors(row: &Value) -> usize {
    match row {
        Value::Object(m) => usize::from(m.contains_key("error")) + m.values().map(errors).sum::<usize>(),
        Value::Array(a) => a.iter().map(errors).sum(),
        _ => 0,
    }
}

#[derive(Clone, Copy)]
struct Band {
    speed: [f64; 2],
    q: [f64; 2],
    impulse: f64,
}

/// Flies a solution again and writes down what section 8 asks for.
pub fn try_row(case: &Case, f: &Flown) -> Result<Value, InputError> {
    let empty = Band { speed: [f64::INFINITY, 0.0], q: [f64::INFINITY, 0.0], impulse: 0.0 };
    let mut bands = [empty; BANDS.len() - 1];
    let (mut felt, mut top, mut air_share) = ([0.0f64; 2], f64::NEG_INFINITY, 0.0f64);
    let mut needed = [f64::INFINITY, 0.0f64];
    let (mut side_share, side) = (0.0f64, case.booster.air.diameter * booster_length());
    let mut last: Option<(f64, f64)> = None;
    let mut error = None;
    let mut landing = false;
    let mut see = |p: &Point, phase: &Phase| {
        let m = match case.booster.try_motion(p.t, &p.s, p.leg, phase) {
            Ok(m) => m,
            Err(e) => return error = Some(e),
        };
        landing |= matches!(phase.engines, Engines::Brake { .. });
        felt[usize::from(landing)] = felt[usize::from(landing)].max(m.felt);
        top = top.max(m.around.height);
        if let Engines::Fixed { along, .. } = phase.engines {
            let speed = m.around.air_velocity.norm();
            let ahead = if speed > 0.0 { along.normalize().dot(&m.around.air_velocity) / speed } else { 1.0 };
            side_share = side_share.max(SIDE_DRAG * m.dynamic_pressure * side * (1.0 - ahead * ahead) / m.thrust);
            air_share = air_share.max(m.dynamic_pressure * case.booster.air.area / m.thrust);
        }
        if let Engines::Hold { .. } = phase.engines {
            needed = [needed[0].min(m.needed), needed[1].max(m.needed)];
        }
        let mach = m.around.air_velocity.norm() / m.around.speed_of_sound;
        let b = &mut bands[BANDS.partition_point(|x| *x <= mach) - 1];
        let speed = m.around.air_velocity.norm();
        b.speed = [b.speed[0].min(speed), b.speed[1].max(speed)];
        b.q = [b.q[0].min(m.dynamic_pressure), b.q[1].max(m.dynamic_pressure)];
        if let Some((t, q)) = last {
            b.impulse += 0.5 * (q + m.dynamic_pressure) * (p.t - t);
        }
        last = Some((p.t, m.dynamic_pressure));
    };
    let straight = Lean { angle: 0, lift: Default::default() };
    if case.try_burn(&f.aim, &mut see)?.is_err() {
        return Err(InputError::OutOfDomain("a solution that hits the ground"));
    }
    let off = Phase { engines: Engines::Off, lean: straight, jets: [1.0; 2] };
    f.fall.iter().filter(|p| p.t <= f.ignition.t).for_each(|p| see(p, &off));
    case.try_landing(f.ignition, straight, &mut see)?;
    if let Some(e) = error {
        return Err(e);
    }
    let at = |p: &Point| -> Result<Value, InputError> {
        let m = case.booster.try_motion(p.t, &p.s, p.leg, &off)?;
        Ok(json!({ "t_plus_s": p.t, "height_m": m.around.height - case.order.catch_height, "ground_speed_mps": m.around.ground_velocity.norm(), "mach": m.mach, "q_pa": m.dynamic_pressure, "mass_kg": p.s.m }))
    };
    let engine = case.booster.engine;
    let least = engine.thrust_vac[0] / engine.thrust_vac[engine.thrust_vac.len() - 1];
    let speed = case.booster.world.try_around(f.end.t, &f.end.s.r, &f.end.s.v)?.ground_velocity.norm();
    let mut reasons = Vec::new();
    if needed[1] > 1.0 {
        reasons.push("too heavy: more than full thrust needed");
    }
    if needed[0] < least {
        reasons.push("less than the least throttle needed");
    }
    if f.end.s.m < case.dry - 1.0 {
        reasons.push("propellant runs out");
    }
    if f.miss.norm() >= MISS || f.above.abs() >= HEIGHT || (speed - case.order.end_speed).abs() > SPEED {
        reasons.push("not converged");
    }
    let whole: f64 = bands.iter().map(|b| b.impulse).sum();
    let bands: Vec<Value> = bands.iter().zip(BANDS.windows(2)).filter(|(b, _)| b.speed[1] > 0.0).map(|(b, m)| json!({ "mach_from": m[0], "speed_mps": b.speed, "q_pa": b.q, "share_of_q_dt": b.impulse / whole })).collect();
    Ok(json!({
        "possible": reasons.is_empty(), "reasons": reasons,
        "pitch_deg": f.aim.pitch.to_degrees(), "azimuth_deg": f.aim.azimuth.to_degrees(), "burn_first_s": f.aim.burn,
        "staging_mass_kg": f.aim.mass, "used_kg": used(f), "used_boostback_kg": f.aim.mass - f.burn_end.s.m, "used_landing_kg": f.ignition.s.m - f.end.s.m, "left_at_end_kg": f.end.s.m - case.dry,
        "top_height_m": top, "burn_end": at(&f.burn_end)?, "ignition": at(&f.ignition)?, "switch": at(&f.switch)?, "end": { "t_plus_s": f.end.t, "speed_mps": speed, "miss_m": [f.miss.x, f.miss.y], "above_m": f.above },
        "needed_thrust_share": needed, "max_axial_mps2": { "boostback and fall": felt[0], "landing": felt[1] },
        "max_q_area_over_thrust_boostback": air_share, "max_side_force_over_thrust_boostback": side_share, "bands": bands,
    }))
}

/// Largest side force ÷ thrust of a flight, while it waits after hot staging
/// and while the return burn is on (ruling 118: two columns).
pub fn try_side_shares(case: &Case, aim: &Aim) -> Result<[f64; 2], InputError> {
    let (mut share, mut error, burn_from) = ([0.0f64; 2], None, case.t + case.order.wait);
    let side = case.booster.air.diameter * booster_length();
    let flown = case.try_burn(aim, &mut |p, phase| {
        let Engines::Fixed { count, along, .. } = phase.engines else { return };
        match case.booster.try_motion(p.t, &p.s, p.leg, phase) {
            Ok(m) => {
                let speed = m.around.air_velocity.norm();
                let ahead = if speed > 0.0 { along.normalize().dot(&m.around.air_velocity) / speed } else { 1.0 };
                let waits = p.t < burn_from + 1e-6 && count == case.order.wait_engines;
                let i = usize::from(!waits);
                share[i] = share[i].max(SIDE_DRAG * m.dynamic_pressure * side * (1.0 - ahead * ahead) / m.thrust);
            }
            Err(e) => error = Some(e),
        }
    })?;
    if let Some(e) = error {
        return Err(e);
    }
    flown.map(|_| share).map_err(|_| InputError::OutOfDomain("a solution that hits the ground"))
}

/// Miss when the burn was aimed with one end of the drag and the other is true.
fn try_misjudged(true_air: &Case, f: &Flown) -> Result<Value, InputError> {
    Ok(match true_air.try_fly(&f.aim, None)? {
        Ok(g) => json!([g.miss.x, g.miss.y]),
        Err(why) => no_way(&why),
    })
}

fn try_cheapest(case: &Case, level: &Flown) -> Result<Value, InputError> {
    let b = match case.try_cheapest(level)? {
        Ok(b) => b,
        Err(i) => return Ok(json!({ "none": "the solver failed between the angles of the scan", "pitch_deg": i.pitch.to_degrees(), "why": no_way(&i.why) })),
    };
    let mut r = try_row(case, &b.flown)?;
    r["valleys_deg"] = json!(b.valleys.iter().map(|v| v.to_degrees()).collect::<Vec<_>>());
    r["scan_deg_kg"] = json!(b.scan.iter().map(|(p, u)| json!([p.to_degrees().round(), u.ok().map(f64::round)])).collect::<Vec<_>>());
    let none: Vec<Value> = b.scan.iter().filter_map(|(p, u)| u.err().map(|w| json!([p.to_degrees().round(), no_way(&w)]))).collect();
    r["scan_without_answer"] = json!(none);
    Ok(r)
}

/// Everything about one choice: thrust horizontal, and the cheapest direction.
/// What fails is written in its place; the other cases go on.
pub fn row(earth: &Earth, air: &ReturnAir, starts: &[Staging], c: &Choice) -> Value {
    let s = &starts[c.start];
    let case_ = case(earth, air, s, c, STEP);
    let label = json!({ "start": s.name, "ship_dry_mass_kg": s.ship_dry, "propellant_left_kg": s.mass - case_.dry, "burn_throttle": c.burn_throttle, "landing_throttle": c.landing_throttle,
        "drag": format!("{:?}", c.drag), "jets_remove_air_force": c.jets, "catch_above_pad_m": case_.order.catch_height - earth.target.h, "variant": format!("{:?}", c.variant) });
    let level = match case_.check().and_then(|()| try_level(&case_, s)) {
        Ok(Ok(level)) => level,
        Ok(Err(why)) => return json!({ "case": label, "level": no_way(&why), "cheapest": null }),
        Err(e) => return json!({ "case": label, "level": fault(&e), "cheapest": null }),
    };
    let or_fault = |v: Result<Value, InputError>| v.unwrap_or_else(|e| fault(&e));
    let mut row = or_fault(try_row(&case_, &level));
    if c.variant == Variant::Main {
        let other = Choice { drag: if c.drag == End::Least { End::Most } else { End::Least }, ..*c };
        row["miss_if_the_other_drag_is_true_m"] = or_fault(try_misjudged(&case(earth, air, s, &other, STEP), &level));
        let heavier = Case { dry: case_.dry + DRY_STEP, ..case(earth, air, s, c, STEP) };
        let more = heavier.try_solve(&Aim { mass: level.aim.mass + DRY_STEP, ..level.aim });
        row["used_per_dry_mass"] = or_fault(more.map(|f| f.map_or_else(|why| no_way(&why), |f| json!((used(&f) - used(&level)) / DRY_STEP))));
    }
    json!({ "case": label, "level": row, "cheapest": or_fault(try_cheapest(&case_, &level)) })
}
