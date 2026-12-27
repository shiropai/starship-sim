// The booster's return from the repository's data (C135 part 1): the air table
// of tools/c135_return_tables.py, the 14 hot-staging points of C112 and the
// order of the engines of Flight 7 (V2, analog). Simulated, not validated.
#![allow(dead_code)]

use super::booster_stage::{ascent, booster_cases, engine_count, largest_ship_dry_mass, masses, node, pad2, read, report, ship_start, six_engines_dry, val, vehicle};
use nalgebra::Vector3;
use serde_json::Value;
use starship_core::mission::booster::{BoosterFlight, Phase};
use starship_core::mission::booster_air::{AirLeg, Crossflow, Curve, FinCase, ReturnAir};
use starship_core::mission::return_solve::{Order, Site};
use starship_core::mission::return_world::Earth;

const KMH: f64 = 1.0 / 3.6;
/// The two ends of the throttle; the lower one is unofficial (Raptor 1 era).
pub const THROTTLES: [f64; 2] = [1.0, 0.4];

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn list<const N: usize>(v: &Value) -> [f64; N] {
    let a = v.as_array().unwrap();
    assert_eq!(a.len(), N);
    core::array::from_fn(|i| num(&a[i]))
}

fn lists<const N: usize>(v: &Value) -> Vec<[f64; N]> {
    v.as_array().unwrap().iter().map(list).collect()
}

fn curve(v: &Value) -> Curve {
    let (x, y) = (v[0].as_array().unwrap(), v[1].as_array().unwrap());
    x.iter().zip(y).map(|(x, y)| [num(x), num(y)]).collect()
}

fn fin(v: &Value) -> FinCase {
    FinCase {
        width: num(&v["width"]),
        height: num(&v["height"]),
        chord: num(&v["chord"]),
        whole: num(&v["whole"]),
        still: [num(&v["still"]), num(&v["still on its side"])],
        sides: lists(&v["sides"]),
        floors: lists(&v["floors"]),
        dip: num(&v["dip"]),
        dipped: v["dipped"] == true,
        facing: list(&v["facing"]),
    }
}

pub fn return_air() -> ReturnAir {
    let t = report("data/reference/c135/return_air.json");
    let c = |k: &str| curve(&t["curves"][k]);
    let leg = |l: &Value| AirLeg {
        mach: list(&l["mach"]),
        body: lists(&l["body C_A"]),
        plates: lists(&l["fins, solid plates"]),
        inner: (!l["fins C_A, inner"].is_null()).then(|| list(&l["fins C_A, inner"])),
        ratios: list(&l["ratios"]),
        fins: l["fins"].as_array().unwrap().iter().map(|a| a.as_array().unwrap().iter().map(fin).collect()).collect(),
    };
    ReturnAir {
        area: num(&t["area_m2"]),
        diameter: num(&t["diameter_m"]),
        plan_over_area: num(&t["plan_over_area"]),
        fineness: num(&t["fineness"]),
        angles: t["angles_deg"].as_array().unwrap().iter().map(num).collect(),
        slow_below: num(&t["slow_below_mach"]),
        gamma: num(&t["gamma"]),
        plates_up_to: num(&t["plates_up_to_mach"]),
        crossflow: Crossflow { down: c("down"), symbols: c("symbols"), flight: c("flight"), eta: c("eta"), eta_10: c("eta10"), eta_12: c("eta12"), still: c("fig4"), critical_log_re: num(&t["critical_log_reynolds"]), least: num(&t["crossflow at any Reynolds number, least"]) },
        legs: t["legs"].as_array().unwrap().iter().map(leg).collect(),
        measured: report("data/reference/c135/return_moments.json")["C8"].as_array().unwrap().iter().map(|m| (num(&m[0]), lists(&m[1]))).collect(),
    }
}

pub fn earth() -> Earth {
    Earth { ascent: ascent(), target: pad2() }
}

/// The state of the booster at hot staging of one C112 run.
#[derive(Clone, Debug)]
pub struct Staging {
    pub name: String,
    pub ship_dry: f64,
    pub t: f64,
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
    /// Booster alone [kg].
    pub mass: f64,
    /// Direction the vehicle still has from the ascent.
    pub along: Vector3<f64>,
    pub azimuth: f64,
}

/// The 14 runs of data/reports/c112_ascent.json, flown again with its step: the
/// states are those of the program, not the rounded ones of the report.
pub fn stagings() -> Vec<Staging> {
    const STEP: f64 = 0.01;
    let earth = earth();
    let one = |name: &str, programme: &starship_core::mission::programme::Programme, ship_dry: f64| {
        let m = masses(Some(ship_dry));
        let mut f = BoosterFlight::try_new(ascent(), programme.clone(), engine_count(), pad2(), &m, ship_start(), -60.0, STEP).unwrap();
        while !f.finished() {
            f.try_step().unwrap();
        }
        assert_eq!(f.phase, Phase::HotStaging);
        let (s, pitch, az) = (f.state, f.try_sample().unwrap().pitch, programme.azimuth);
        let along = earth.try_axes(f.time(), &s.r).unwrap() * Vector3::new(pitch.cos() * az.sin(), pitch.cos() * az.cos(), pitch.sin());
        Staging { name: name.into(), ship_dry, t: f.time(), r: s.r, v: s.v, mass: s.m - m.try_ship().unwrap(), along, azimuth: az }
    };
    [false, true].iter().flat_map(|upper| booster_cases().into_iter().map(|(name, p)| one(&name, &p, if *upper { largest_ship_dry_mass(&name) } else { six_engines_dry() })).collect::<Vec<_>>()).collect()
}

/// Super Heavy, V3 [m].
pub fn booster_length() -> f64 {
    val(&vehicle(), "super_heavy.height_block3")
}

pub fn dry_mass() -> f64 {
    masses(None).booster_dry
}

/// Speed over the ground when Flight 7 goes from 13 to 3 engines: median of the
/// overlay readings within half a second [m/s].
pub fn switch_speed() -> f64 {
    let overlay = report("data/reference/webcast/f7_catch_speed_overlay.json");
    let at = event("f7_catch_1080.mp4", 13, 3) - num(&overlay["offset_s"]);
    let mut near: Vec<f64> = overlay["rows"].as_array().unwrap().iter().filter(|r| (num(&r["t_video"]) - at).abs() <= 0.5).map(|r| num(&r["speed_kmh"])).collect();
    near.sort_by(f64::total_cmp);
    assert!(near.len() > 20);
    near[near.len() / 2] * KMH
}

fn event(video: &str, from: u32, to: u32) -> f64 {
    let d = report("data/reports/f7_engine_events.json");
    let all = d["videos"][video]["booster"].as_array().unwrap().clone();
    let e = all.iter().find(|e| e["from"] == from && e["to"] == to).unwrap();
    assert_eq!(e["accepted"], true);
    num(&e["t_plus_s"])
}

/// Highest engine end at the catch above the pad [m]: tower height less the
/// station of the grid fins, an upper bound 【推導】.
pub fn highest_catch() -> f64 {
    val(&vehicle(), "tower.height") - num(&report("data/reference/c107/booster/superheavy_table.json")["fins"]["station"])
}

/// Order of the engines of Flight 7. `catch` is above the pad [m].
pub fn order(start: &Staging, burn_throttle: f64, landing_throttle: f64, catch: f64, turn_at_staging: bool) -> Order {
    let tower: serde_yaml::Value = serde_yaml::from_str(&read("data/tower.yaml")).unwrap();
    let of = |k: &str| node(&tower, &format!("measured.{k}"))["value"].as_f64().unwrap();
    let v = "f7_ascent_1080.mp4";
    Order {
        wait: event(v, 3, 12) - val(&vehicle(), "flights.flight7.events.hot_staging"),
        wait_engines: 3,
        wait_along: (!turn_at_staging).then_some(start.along),
        burn_engines: [13, 3],
        last: event(v, 3, 0) - event(v, 12, 3),
        burn_throttle,
        landing_engines: [13, 3],
        landing_throttle,
        landing_least_mass: 0.0,
        switch_speed: switch_speed(),
        decelerations: [of("flight7_decel_3_engine"), of("flight7_decel_final")],
        slow_speed: 16.0 * KMH,
        end_speed: of("flight7_final_approach_speed"),
        catch_height: pad2().h + catch,
        burn_jets: [1.0, 1.0],
        landing_jets: [1.0, 1.0],
    }
}
