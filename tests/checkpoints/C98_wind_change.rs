//! C98 (ruling 151, section 3): what the wind between about 48 and 77 km, which was 0 until
//! the model levels of ERA5 were joined to it, changes in the flights of C112 and C111.
//! Pass, fixed before running:
//!  1. four booster flights of C112 (both throttle laws, both laws at low speed, air of
//!     Flight 13) and twenty flights of C111 (the four paths, the days of Flights 7, 9, 10,
//!     12 and 14, no gust), each with the whole wind and with the wind cut off at 1 hPa:
//!     as long as the vehicle is below 1 hPa both are the same, bit for bit;
//!  2. counterexample: some of them differ afterwards;
//!  3. the differences are those of `REPORT` (UPDATE_C98_WIND=1 writes it).
//! NOT covered: whether either is right. The differences are listed, nothing is required of
//! them. The envelopes of C111 (W2 to W4) do not use this wind.

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_formal_plan.rs"]
mod ascent_formal_plan;
#[path = "../support/ascent_outcome.rs"]
mod ascent_outcome;
#[path = "../support/ascent_rows.rs"]
mod ascent_rows;
#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
#[path = "../support/ascent_turns.rs"]
mod ascent_turns;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_formal_plan::Formal;
use ascent_outcome::{aside, verdict, Outcome};
use ascent_rows::{try_flown, Plan};
use ascent_wind::Wind;
use booster_stage::{ascent, engine_count, environment, main_cases, masses, pad2, parts, ship_dry_range, ship_start, FLIGHT};
use serde_json::{json, Value};
use starship_core::env::flight::FlightEnvironment;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{AttitudeFlight, Setup};
use starship_core::mission::booster::{BoosterFlight, Phase};
use starship_core::mission::programme::Programme;

const REPORT: &str = "data/reports/c98_wind_change.json";
/// Points of a flight's wind up to 1 hPa: the 10 m wind and the 37 pressure levels.
const UP_TO_1_HPA: usize = 38;
const START: f64 = -60.0;
const STEP: f64 = 0.01;
/// The four paths of C111: bits 2 and 3 of a base case are thrust and Ship.
const PATHS: [usize; 4] = [0, 4, 8, 12];
const DAYS: [u32; 5] = [7, 9, 10, 12, 14];

/// The air of a flight with the wind as it was, 0 above 1 hPa, and a geometric height [m]
/// that is surely below that level.
fn cut_off(flight: u32) -> (FlightEnvironment, f64) {
    let p = parts(flight);
    let wind = p.wind[..UP_TO_1_HPA].to_vec();
    // the geometric height is larger than the geopotential one at this latitude
    let joint = wind[UP_TO_1_HPA - 1].zh_m;
    (FlightEnvironment::try_new(p.atmosphere, p.profile, wind, p.flag, p.undulation_m).unwrap(), joint)
}

fn round(x: f64, digits: i32) -> f64 {
    (x * 10f64.powi(digits)).round() / 10f64.powi(digits)
}

fn booster(air: FlightEnvironment, p: &Programme) -> BoosterFlight {
    let a = ascent();
    BoosterFlight::try_new(Ascent::new(air, a.stage, a.liftoff_jd_ut1), p.clone(), engine_count(), pad2(), &masses(Some(ship_dry_range()[1])), ship_start(), START, STEP).unwrap()
}

fn staged(f: &BoosterFlight) -> Value {
    assert_eq!(f.phase, Phase::HotStaging);
    let s = f.try_sample().unwrap();
    json!({
        "t_s": round(s.t, 2), "height_m": round(s.height, 1), "ground_speed_m_s": round(s.ground_speed, 2), "flight_path_deg": round(s.flight_path.to_degrees(), 3),
        "propellant_left_kg": round(f.propellant(), 0), "ship_cutoff_mass_kg": f.ship_cutoff_mass().map(|m| round(m, 0)),
    })
}

fn booster_row(name: &str, p: &Programme) -> Value {
    let (air, joint) = cut_off(FLIGHT);
    let (mut now, mut before) = (booster(environment(FLIGHT), p), booster(air, p));
    while !now.finished() {
        now.try_step().unwrap();
        before.try_step().unwrap();
        if now.try_position().unwrap().h < joint {
            assert_eq!((now.state.r, now.state.v, now.state.m), (before.state.r, before.state.v, before.state.m), "{name} at {} s", now.time());
        } else {
            break;
        }
    }
    for f in [&mut now, &mut before] {
        while !f.finished() {
            f.try_step().unwrap();
        }
    }
    let changed = (now.state.r - before.state.r).norm();
    json!({ "flight": format!("C112, {name}"), "day": FLIGHT, "before": staged(&before), "now": staged(&now), "place_changes_by_m": round(changed, 2), "velocity_changes_by_m_s": round((now.state.v - before.state.v).norm(), 3) })
}

fn outcome(plan: &Formal, o: &Outcome) -> Value {
    json!({
        "verdict": format!("{:?}", verdict(o, plan.ship()[0])), "ship_mass_kg": o.ship_mass.map(|m| round(m, 0)),
        "deflection_share": round(o.deflection_share, 4), "trim_share": round(o.trim_share, 4), "at_rate_limit_s": round(o.at_rate_limit, 2), "largest_q_alpha_pa_deg": round(o.largest_q_alpha, 0),
        "largest_alpha_deg": round(o.largest_alpha, 2), "last_error_deg": round(o.last_error.to_degrees(), 4), "last_rate_deg_s": round(o.last_rate.to_degrees(), 4),
    })
}

fn attitude_row(plan: &Formal, base: usize, day: u32) -> Value {
    let (air, joint) = cut_off(day);
    let wind = Wind::Day(day);
    let now = plan.setup(base, wind, plan.airs().towards(wind, 0.0), Vec::new(), false);
    let before = Setup { ascent: Ascent::new(air, now.ascent.stage.clone(), now.ascent.liftoff_jd_ut1), ..now.clone() };
    let [mut a, mut b] = [&now, &before].map(|s| AttitudeFlight::try_new(s.clone(), plan.propellant(base)).unwrap());
    loop {
        let (x, y) = (a.try_cycle_step().unwrap(), b.try_cycle_step().unwrap());
        if a.try_height(a.time(), &a.state).unwrap() >= joint {
            break;
        }
        assert_eq!((a.state.r, a.state.v, a.state.w, a.state.m), (b.state.r, b.state.v, b.state.w, b.state.m), "case {base}, day {day}, {} s", a.time());
        assert!(x.is_some() && y.is_some(), "case {base}, day {day}: over before 1 hPa");
    }
    let [now, before] = [now, before].map(|s| try_flown(plan, s, plan.propellant(base)).unwrap());
    let moved = aside(&now, &before).unwrap();
    json!({ "flight": format!("C111, case {base}"), "day": day, "before": outcome(plan, &before), "now": outcome(plan, &now), "aside_by_m": round(moved[0], 2), "aside_speed_changes_by_m_s": round(moved[1], 3) })
}

/// The same but for the last digits.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() <= 1e-3 + 1e-5 * x.abs()
        }
        _ => a == b,
    }
}

#[test]
fn what_the_wind_above_1_hpa_changes() {
    let plan = Formal::try_load().unwrap();
    let rows: Vec<Value> = std::thread::scope(|s| {
        let plan = &plan;
        let boosters: Vec<_> = main_cases().into_iter().map(|(name, p)| s.spawn(move || booster_row(&name, &p))).collect();
        let others: Vec<_> = PATHS.into_iter().map(|base| s.spawn(move || DAYS.map(|day| attitude_row(plan, base, day)))).collect();
        boosters.into_iter().map(|t| t.join().unwrap()).chain(others.into_iter().flat_map(|t| t.join().unwrap())).collect()
    });
    for r in &rows {
        println!("{r}");
    }
    assert!(rows.iter().any(|r| r["before"] != r["now"]), "the wind above 1 hPa changes nothing: the comparison sees nothing");
    let now = json!({
        "provenance": { "kind": "generated", "generator": "tests/checkpoints/C98_wind_change.rs" },
        "flag": "未審查、未驗證 (not reviewed, not validated)",
        "note": "Flights at hot staging with the mean wind 0 above 1 hPa (before) and with the ERA5 model levels to about 77 km (now), ruling 151. Below 1 hPa both are the same, bit for bit. C111 without gusts, on the days of Flights 7, 9, 10, 12 and 14. Nothing is required of the differences.",
        "flights": rows,
    });
    let path = format!("{}/../{REPORT}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("UPDATE_C98_WIND").is_ok() {
        std::fs::write(&path, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
    }
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(same(&kept, &now), "{REPORT} is out of date (UPDATE_C98_WIND=1)");
}
