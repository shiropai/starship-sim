//! C112: the V3 booster stage from T−60 s to hot staging, report only
//! (core/src/mission/booster.rs, supervisor ruling 28).
//!
//! Pass conditions, fixed before the first run. None compares with a flight:
//!  1. Phases in order: held until T+0, released, tower cleared, pitch
//!     programme, cutoff at the set speed, hot staging the set time later with
//!     the set number of engines, propellant left.
//!  2. The pitch table is a command: 10 % more thrust changes the flight-path
//!     angle at 600 m/s by more than 0.1° and leaves the command unchanged.
//!  3. The held acceleration is kept within 1e-9 m/s² from the time it is
//!     reached until cutoff, with the throttle inside the engine table; with
//!     full throttle the acceleration goes above it (counterexample).
//!  4. A vehicle too heavy for its thrust stays on the pad.
//!  5. No Ship dry mass, no flight: an error, never a default.
//!  6. The state at T+100 s changes by less than 1 m and 0.01 m/s when the step
//!     is halved from 2 ms to 1 ms (the simulator's step).
//!  7. Vacuum guidance can be started only at hot staging.
//!  8. data/reports/c112_ascent.json is current (UPDATE_C112=1 rewrites it).

#[path = "../support/booster_stage.rs"]
mod booster_stage;
use booster_stage::{ascent, engine_count, pad2, read, val, vehicle};
use serde_json::{json, Value as Json};
use serde_yaml::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::env::constants::R_EARTH_EQ;
use starship_core::env::earth::{geodetic_to_ecef, Geodetic, WGS84_A};
use starship_core::gnc::ascent::{Target, Vehicle};
use starship_core::math::{acos, asin, cos};
use starship_core::mission::ascent::Ascent;
use starship_core::mission::booster::{BoosterFlight, Masses, Phase, Sample, ATTITUDE_FLAG};
use starship_core::mission::programme::{LowSpeed, Programme, ThrottleLaw};
use starship_core::PHYSICS_DT;

const START: f64 = -60.0;
/// Ruling 28 section 2: the true cutoff speed may be up to about 40 m/s above
/// the last common webcast reading; one run shows the effect.
const LATE_CUTOFF: f64 = 40.0;

fn report(path: &str) -> Json {
    serde_json::from_str(&read(path)).unwrap()
}

/// Flight 7 inputs, all read from the files that measure or fit them.
struct Flight7 {
    pitch: CoeffTable,
    cutoff_speed: f64,
    cutoff_to_staging: f64,
    engines_after_cutoff: u32,
    plateau: f64,
    plateau_range: [f64; 2],
}

fn flight7() -> Flight7 {
    let table = report("data/reference/webcast/f7_ascent_commands.json");
    let rows = table["rows"].as_array().unwrap();
    let col = |k: &str| rows.iter().map(|r| r[k].as_f64().unwrap()).collect::<Vec<_>>();
    let overlay = report("data/reference/webcast/f7_ascent_overlay.json");
    let cutoff = overlay["rows"].as_array().unwrap().iter().find(|r| r["T"] == 152.0).unwrap()["speed_kmh"].as_f64().unwrap() / 3.6;
    let f = vehicle();
    let event = |k: &str| val(&f, &format!("flights.flight7.events.{k}"));
    let c28 = report("data/reports/c28_calibration.json");
    let hold = |v: &Json| v["accel_hold_mps2"].as_f64().unwrap();
    let fits = [&c28["full_fit"]["nominal"], &c28["full_fit"]["cd_minus"], &c28["full_fit"]["cd_plus"], &c28["fallback"]["low"], &c28["fallback"]["high"]].map(hold);
    Flight7 {
        pitch: CoeffTable::new(vec![col("ground_speed_mps")], col("flight_path_deg").iter().map(|d| d.to_radians()).collect()),
        cutoff_speed: cutoff,
        cutoff_to_staging: event("hot_staging") - event("meco"),
        engines_after_cutoff: 3,
        plateau: fits[0],
        plateau_range: [fits.iter().cloned().fold(f64::MAX, f64::min), fits.iter().cloned().fold(f64::MIN, f64::max)],
    }
}

/// Launch azimuth from the Flight 11 inclination (unofficial guidance input):
/// sin A = cos i / cos φ, as in data/ascent.yaml.
fn azimuth(pad: &Geodetic) -> f64 {
    asin(cos(val(&vehicle(), "flights.flight11.orbit.inclination").to_radians()) / cos(pad.lat))
}

fn programme(throttle: ThrottleLaw, low_speed: LowSpeed) -> Programme {
    let f7 = flight7();
    Programme {
        pitch: f7.pitch,
        low_speed,
        azimuth: azimuth(&pad2()),
        throttle,
        tower_clear_height: val(&vehicle(), "tower.height"),
        meco_speed: f7.cutoff_speed,
        engines_after_meco: f7.engines_after_cutoff,
        meco_to_staging: f7.cutoff_to_staging,
    }
}

/// The two ends of the possible V3 Ship dry mass (C49).
fn ship_dry_range() -> [f64; 2] {
    let v3 = &report("data/reports/c49_dry_mass_range.json")["vehicles"]["vehicle_v3"];
    [v3["six_engines_dry_kg"].as_f64().unwrap(), v3["largest_dry_mass_kg"].as_f64().unwrap()]
}

/// Official propellant capacities, assumed full.
fn masses(ship_dry: Option<f64>) -> Masses {
    let v = vehicle();
    Masses {
        booster_dry: val(&v, "super_heavy.dry_mass_block3"),
        booster_propellant: val(&v, "super_heavy.propellant_mass_block3"),
        ship_propellant: val(&v, "ship.propellant_mass_block3"),
        ship_dry,
    }
}

fn hold() -> ThrottleLaw {
    ThrottleLaw::HoldAcceleration(flight7().plateau)
}

fn flight(a: Ascent, p: Programme, m: &Masses, dt: f64) -> BoosterFlight {
    BoosterFlight::try_new(a, p, engine_count(), pad2(), m, START, dt).unwrap()
}

fn heavy() -> Masses {
    masses(Some(ship_dry_range()[1]))
}

/// Fly to the end, calling `see` with every state.
fn fly(mut f: BoosterFlight, mut see: impl FnMut(&BoosterFlight, &Sample)) -> BoosterFlight {
    while !f.finished() {
        assert!(f.time() < 400.0, "no end: {:?}", f.phase);
        f.try_step().unwrap();
        see(&f, &f.try_sample().unwrap());
    }
    f
}

const COARSE: f64 = 0.01;

#[test]
fn c112_phases_follow_their_conditions() {
    let p = programme(hold(), LowSpeed::Linear);
    let (cutoff, wait, clear) = (p.meco_speed, p.meco_to_staging, p.tower_clear_height);
    let pad = pad2();
    let mut last = Phase::Held;
    let mut order = Vec::new();
    let mut cutoff_time = f64::NAN;
    let mut before = None::<Sample>;
    let end = fly(flight(ascent(), p, &heavy(), COARSE), |f, s| {
        if std::mem::discriminant(&last) != std::mem::discriminant(&f.phase) {
            order.push(f.phase);
            match f.phase {
                Phase::Rising => assert!((s.t - COARSE).abs() < 1e-9, "released at T{:+.2}", s.t),
                Phase::Pitching { clear_speed } => assert!(f.try_position().unwrap().h - pad.h >= clear && clear_speed == s.ground_speed && s.flight_path > 1.5),
                Phase::AfterCutoff { since, .. } => {
                    assert!(s.ground_speed >= cutoff && before.unwrap().ground_speed < cutoff);
                    cutoff_time = since;
                }
                _ => {}
            }
            last = f.phase;
        }
        match f.phase {
            Phase::Held => assert!(s.engines == 0 && s.ground_speed < 1e-6),
            Phase::Rising | Phase::Pitching { .. } => assert_eq!(s.engines, 33),
            Phase::AfterCutoff { .. } => assert_eq!(s.engines, 3),
            _ => {}
        }
        before = Some(*s);
    });
    assert_eq!(order.len(), 4, "{order:?}");
    assert_eq!(end.phase, Phase::HotStaging);
    assert!((end.time() - cutoff_time - wait).abs() < COARSE + 1e-9);
    assert!(end.propellant() > 0.0);
}

/// Flight-path angle and command when the Earth-relative speed passes `speed`.
fn at_speed(f: BoosterFlight, speed: f64) -> (f64, f64) {
    let mut found = None;
    fly(f, |_, s| {
        if found.is_none() && s.ground_speed >= speed {
            found = Some((s.flight_path.to_degrees(), s.pitch.to_degrees()));
        }
    });
    found.unwrap()
}

#[test]
fn c112_trajectory_follows_from_the_forces() {
    let p = || programme(ThrottleLaw::Full, LowSpeed::Linear);
    let mut strong = ascent();
    for x in strong.stage.engine.thrust_vac.iter_mut() {
        *x *= 1.1;
    }
    let (path, command) = at_speed(flight(ascent(), p(), &heavy(), COARSE), 600.0);
    let (path_strong, command_strong) = at_speed(flight(strong, p(), &heavy(), COARSE), 600.0);
    println!("C112 flight: at 600 m/s path {path:.2} deg, command {command:.2} deg; thrust +10 %: path {path_strong:.2} deg");
    assert!((path - path_strong).abs() > 0.1);
    assert!((command - command_strong).abs() < 0.05, "same table at the same speed (one step apart)");
}

#[test]
fn c112_held_acceleration() {
    let a = flight7().plateau;
    let (mut reached, mut worst) = (false, 0.0f64);
    let range = { let e = ascent().stage.engine.throttle; (e[0], e[e.len() - 1]) };
    fly(flight(ascent(), programme(hold(), LowSpeed::Linear), &heavy(), COARSE), |f, s| {
        assert!((range.0..=range.1).contains(&s.throttle));
        if matches!(f.phase, Phase::Pitching { .. }) {
            assert!(s.acceleration < a + 1e-9 || s.throttle == range.0);
            reached |= s.throttle < range.1;
            if reached && s.throttle > range.0 && s.throttle < range.1 {
                worst = worst.max((s.acceleration - a).abs());
            }
        }
    });
    let mut top = 0.0f64;
    fly(flight(ascent(), programme(ThrottleLaw::Full, LowSpeed::Linear), &heavy(), COARSE), |_, s| top = top.max(s.acceleration));
    println!("C112 flight: held {a} m/s2 within {worst:.1e}; full throttle reaches {top:.1} m/s2");
    assert!(reached && worst < 1e-9);
    assert!(top > a + 1.0);
}

#[test]
fn c112_heavy_vehicle_stays_on_the_pad() {
    let mut m = heavy();
    m.booster_dry *= 20.0;
    let mut f = flight(ascent(), programme(ThrottleLaw::Full, LowSpeed::Linear), &m, COARSE);
    while f.time() < 5.0 {
        f.try_step().unwrap();
    }
    assert_eq!(f.phase, Phase::Held);
    assert!(f.try_sample().unwrap().ground_speed < 1e-6);
}

#[test]
fn c112_ship_dry_mass_must_be_given() {
    let new = |m: &Masses, dt: f64, start: f64| BoosterFlight::try_new(ascent(), programme(ThrottleLaw::Full, LowSpeed::Linear), engine_count(), pad2(), m, start, dt).map(|_| ());
    assert!(new(&heavy(), COARSE, START).is_ok());
    assert!(new(&masses(None), COARSE, START).is_err());
    for bad in [0.0, -1.0, f64::NAN] {
        assert!(new(&masses(Some(bad)), COARSE, START).is_err());
        assert!(new(&heavy(), bad, START).is_err());
    }
    assert!(new(&heavy(), COARSE, 1.0).is_err());
    assert!(vehicle()["ship"]["dry_mass_block3"]["value"].is_null(), "ruling 28: the value stays null");
}

#[test]
fn c112_step_halving_over_the_flight() {
    let at_100 = |dt: f64| {
        let mut f = flight(ascent(), programme(hold(), LowSpeed::Linear), &heavy(), dt);
        while f.time() < 100.0 - 0.5 * dt {
            f.try_step().unwrap();
        }
        f.state
    };
    let (a, b) = (at_100(2.0 * PHYSICS_DT), at_100(PHYSICS_DT));
    let (dr, dv) = ((a.r - b.r).norm(), (a.v - b.v).norm());
    println!("C112 flight: 2 ms against 1 ms at T+100 s: {dr:.2e} m, {dv:.2e} m/s");
    assert!(dr < 1.0 && dv < 0.01);
}

/// Target orbit and Ship engines of the C49 V3 case (data/ascent.yaml).
fn ship_guidance_inputs() -> (Target, Vehicle) {
    let (v, a): (Value, Value) = (vehicle(), serde_yaml::from_str(&read("data/ascent.yaml")).unwrap());
    let thrust = val(&a, "vehicle_v3.thrust");
    let target = Target {
        r_apogee: R_EARTH_EQ + val(&v, "flights.flight11.orbit.apogee_altitude"),
        r_perigee: R_EARTH_EQ + val(&a, "target.perigee_altitude"),
        inclination: val(&v, "flights.flight11.orbit.inclination").to_radians(),
        r_cutoff: R_EARTH_EQ + val(&a, "target.cutoff_altitude"),
    };
    (target, Vehicle { thrust, mdot: thrust / (val(&a, "vehicle_v3.isp_vac") * starship_core::env::constants::G0) })
}

fn round(x: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (x * k).round() / k
}

/// One scenario as a report entry.
fn scenario(name: &str, ship_dry: f64, p: Programme) -> Json {
    let m = masses(Some(ship_dry));
    let first_speed = p.pitch.axes[0][0];
    let (mut max_q, mut q_time, mut mach_q) = (0.0f64, 0.0, 0.0);
    let (mut q_alpha, mut normal, mut lag, mut top) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut cutoff = Json::Null;
    let mut low_throttle = f64::MAX;
    let end = fly(flight(ascent(), p, &m, COARSE), |f, s| {
        if f.phase == Phase::Held {
            return;
        }
        if s.dynamic_pressure > max_q {
            (max_q, q_time, mach_q) = (s.dynamic_pressure, s.t, s.mach);
        }
        q_alpha = q_alpha.max(s.dynamic_pressure * s.alpha.to_degrees());
        top = top.max(s.acceleration);
        if matches!(f.phase, Phase::Pitching { .. }) {
            low_throttle = low_throttle.min(s.throttle);
            if s.ground_speed >= first_speed {
                lag = lag.max((s.pitch - s.flight_path).abs());
                normal = normal.max(s.normal_over_thrust);
            }
        }
        if cutoff.is_null() && matches!(f.phase, Phase::AfterCutoff { .. }) {
            cutoff = json!({"t_plus_s": round(s.t, 1), "height_m": round(s.height, -1), "ground_speed_mps": round(s.ground_speed, 1), "propellant_left_kg": round(f.propellant(), -2)});
        }
    });
    let s = end.try_sample().unwrap();
    let (here, pad) = (geodetic_to_ecef(&Geodetic { h: 0.0, ..end.try_position().unwrap() }).unwrap(), geodetic_to_ecef(&Geodetic { h: 0.0, ..pad2() }).unwrap());
    let downrange = WGS84_A * acos((here.dot(&pad) / here.norm() / pad.norm()).min(1.0));
    let (target, engines) = ship_guidance_inputs();
    let guidance = if end.phase == Phase::HotStaging { end.try_start_ship_guidance(m.try_ship().unwrap(), &target, &engines, 0.05).unwrap() } else { None };
    json!({
        "scenario": name, "ship_dry_mass_kg": ship_dry, "completed": end.phase == Phase::HotStaging,
        "max_q": {"t_plus_s": round(q_time, 1), "pressure_pa": round(max_q, -2), "mach": round(mach_q, 2)},
        "meco": cutoff,
        "hot_staging": {"t_plus_s": round(s.t, 1), "height_m": round(s.height, -1), "downrange_m": round(downrange, -1), "ground_speed_mps": round(s.ground_speed, 1), "flight_path_deg": round(s.flight_path.to_degrees(), 2), "propellant_left_kg": round(end.propellant(), -2)},
        "max_acceleration_mps2": round(top, 2), "lowest_throttle": round(low_throttle, 3),
        "max_command_minus_path_deg": round(lag.to_degrees(), 2), "max_q_alpha_pa_deg": round(q_alpha, -2),
        "max_left_out_normal_force_over_thrust": round(normal, 4),
        "ship_guidance_started": guidance.is_some(), "ship_time_to_go_s": guidance.map(|g| round(g[3], 0)),
    })
}

#[test]
fn c112_guidance_starts_only_at_hot_staging() {
    let f = flight(ascent(), programme(hold(), LowSpeed::Linear), &heavy(), COARSE);
    let (target, engines) = ship_guidance_inputs();
    assert!(f.try_start_ship_guidance(1.8e6, &target, &engines, 0.05).is_err());
}

/// Whole flight, on the pad to hot staging: the end state with steps of 2 ms
/// and 1 ms. Phases end on whole steps, so the end time may differ by a step.
fn whole_flight_halving(dry: f64) -> Json {
    let end = |dt: f64| {
        let f = fly(flight(ascent(), programme(hold(), LowSpeed::Linear), &masses(Some(dry)), dt), |_, _| {});
        (f.try_sample().unwrap(), f.propellant())
    };
    let ((a, pa), (b, pb)) = (end(2.0 * PHYSICS_DT), end(PHYSICS_DT));
    json!({
        "steps_s": [2.0 * PHYSICS_DT, PHYSICS_DT], "scenario": "hold, linear", "ship_dry_mass_kg": dry,
        "difference_at_hot_staging": {
            "time_s": round((a.t - b.t).abs(), 4), "height_m": round((a.height - b.height).abs(), 1),
            "ground_speed_mps": round((a.ground_speed - b.ground_speed).abs(), 3), "propellant_kg": round((pa - pb).abs(), 0),
        },
    })
}

#[test]
fn c112_report_is_current() {
    let f7 = flight7();
    let mut runs = Vec::new();
    for dry in ship_dry_range() {
        for (law, throttle) in [("hold", hold()), ("full", ThrottleLaw::Full)] {
            for (low, low_speed) in [("linear", LowSpeed::Linear), ("vertical", LowSpeed::Vertical)] {
                runs.push(scenario(&format!("{law}, {low}"), dry, programme(throttle, low_speed)));
            }
        }
        let late = Programme { meco_speed: f7.cutoff_speed + LATE_CUTOFF, ..programme(hold(), LowSpeed::Linear) };
        runs.push(scenario("hold, linear, cutoff 40 m/s later", dry, late));
        let highest = programme(ThrottleLaw::HoldAcceleration(f7.plateau_range[1]), LowSpeed::Linear);
        runs.push(scenario("hold at the highest C28 fit, linear", dry, highest));
    }
    for r in &runs {
        println!("C112 report: {r}");
    }
    let text = serde_json::to_string_pretty(&json!({
        "status": "report only: nothing here validates the model. Pitch table, held acceleration and cutoff speed come from Flight 7 (V2), so a hot-staging height near Flight 7 is an input coming back, not agreement.",
        "attitude": ATTITUDE_FLAG,
        "inputs": {
            "analog": {
                "pitch programme": "Flight 7 flight-path angle against Earth-relative speed (data/reference/webcast/f7_ascent_commands.json)",
                "held acceleration m/s2": {"value": f7.plateau, "range of the C28 fits": f7.plateau_range},
                "cutoff speed m/s": round(f7.cutoff_speed, 1),
                "cutoff to hot staging s": {"value": round(f7.cutoff_to_staging, 2), "uncertainty": "-1.7 / +0.2 s (ruling 22 point 5)", "note": "an input here: A6 must not count it as a prediction"},
                "engines after cutoff": f7.engines_after_cutoff,
                "axial force": "Saturn V forebody and base pressure curves (ruling 17)",
            },
            "simulated": ["super_heavy.dry_mass_block3", "Raptor 3 thrust and flow (L1/L0 model)", "ascent.yaml vehicle_v3 (Ship engines)", "full throttle as the upper scenario"],
            "unofficial": ["launch_site.pad2_site_latitude and _longitude", "flights.flight11.orbit (launch azimuth and guidance target)"],
            "assumed": ["booster and Ship propellant tanks full (official capacities)", "launch mount height left out 【找不到】", "launch-site air profile along the whole path"],
            "ship dry mass kg": {"range": ship_dry_range(), "note": "not public; possible range, not an estimate (C49)"},
        },
        "not_modelled": ["engine start and shutdown transients (C109)", "normal force", "inertia, aerodynamic moments and attitude control (C106, C107, C111)"],
        "step_s": COARSE,
        "step_halving": whole_flight_halving(ship_dry_range()[1]),
        "runs": runs,
    }))
    .unwrap()
        + "\n";
    let path = format!("{}/../data/reports/c112_ascent.json", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("UPDATE_C112").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "c112_ascent.json is out of date (UPDATE_C112=1)");
}
