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
//!  7. The Ship's vacuum guidance is started once, at hot staging, not before.
//!  8. data/reports/c112_ascent.json is current (UPDATE_C112=1 rewrites it), and
//!     so is the largest Ship dry mass (UPDATE_C112_RANGE=1), found from this
//!     flight's own hot staging. Order: RANGE, then INPUTS (C112_sim_step), then
//!     the report.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
use booster_stage::{ascent, azimuth, booster_cases, engine_count, flight7, hold, largest_ship_dry_mass, main_cases, masses, pad2, programme, ship_cases, ship_dry_range, ship_start, six_engines_dry, vehicle, GUIDANCE_CYCLE, SHIP_RANGE_REPORT};
use nalgebra::Vector3;
use serde_json::{json, Value as Json};
use starship_core::env::earth::{geodetic_to_ecef, Geodetic, WGS84_A};
use starship_core::math::acos;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::booster::{BoosterFlight, Masses, Phase, Sample, ATTITUDE_FLAG};
use starship_core::mission::programme::{LowSpeed, Programme, ThrottleLaw};
use starship_core::mission::ship::{Drag, ShipPhase};
use starship_core::PHYSICS_DT;

const START: f64 = -60.0;
fn flight(a: Ascent, p: Programme, m: &Masses, dt: f64) -> BoosterFlight {
    BoosterFlight::try_new(a, p, engine_count(), pad2(), m, ship_start(), START, dt).unwrap()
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
                Phase::Pitching => assert!(f.try_position().unwrap().h - pad.h >= clear && s.flight_path > 1.5),
                Phase::AfterCutoff { since } => {
                    assert!(s.ground_speed >= cutoff && before.unwrap().ground_speed < cutoff);
                    cutoff_time = since;
                }
                _ => {}
            }
            last = f.phase;
        }
        match f.phase {
            Phase::Held => assert!(s.engines == 0 && s.ground_speed < 1e-6),
            Phase::Rising | Phase::Pitching => assert_eq!(s.engines, 33),
            Phase::AfterCutoff { .. } => assert_eq!(s.engines, 3),
            _ => {}
        }
        before = Some(*s);
    });
    assert_eq!(order.len(), 4, "{order:?}");
    assert_eq!(end.phase, Phase::HotStaging);
    assert!((end.time() - cutoff_time - wait).abs() < COARSE + 1e-9);
    assert!(end.propellant() > 0.0);
    // The last sample still carries the programme's angle, with the engines off.
    let (s, last) = (end.try_sample().unwrap(), flight7().pitch.values.last().copied().unwrap());
    assert!((s.pitch - last).abs() < 0.02 && s.alpha < 0.2 && s.throttle == 0.0 && s.thrust == 0.0, "{s:?}");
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
        assert!(s.engines == 0 || (range.0..=range.1).contains(&s.throttle));
        if f.phase == Phase::Pitching {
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
    let new = |m: &Masses, dt: f64, start: f64| BoosterFlight::try_new(ascent(), programme(ThrottleLaw::Full, LowSpeed::Linear), engine_count(), pad2(), m, ship_start(), start, dt).map(|_| ());
    assert!(new(&heavy(), COARSE, START).is_ok());
    assert!(new(&masses(None), COARSE, START).is_err());
    for bad in [0.0, -1.0, f64::NAN] {
        assert!(new(&masses(Some(bad)), COARSE, START).is_err());
        assert!(new(&heavy(), bad, START).is_err());
    }
    assert!(new(&heavy(), COARSE, 1.0).is_err());
    let (ship, r, v) = (ship_start(), Vector3::new(WGS84_A + 65e3, 0.0, 0.0), Vector3::new(500.0, 1800.0, 0.0));
    for bad in [f64::NAN, f64::INFINITY] {
        let off = Vector3::new(bad, 0.0, 0.0);
        assert!(ship.try_guidance(r + off, v, 1.5e6).is_err() && ship.try_guidance(r, v + off, 1.5e6).is_err() && ship.try_guidance(r, v, bad).is_err());
        assert!(!ship.cutoff_mass(bad, &nalgebra::Vector4::zeros()).is_finite(), "shown, not hidden");
    }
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
        if f.phase == Phase::Pitching {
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
    let margin = end.ship_cutoff_mass().map(|m| m - ship_dry);
    json!({
        "scenario": name, "ship_dry_mass_kg": ship_dry, "completed": end.phase == Phase::HotStaging,
        "max_q": {"t_plus_s": round(q_time, 1), "pressure_pa": round(max_q, -2), "mach": round(mach_q, 2)},
        "meco": cutoff,
        "hot_staging": {"t_plus_s": round(s.t, 1), "height_m": round(s.height, -1), "downrange_m": round(downrange, -1), "ground_speed_mps": round(s.ground_speed, 1), "flight_path_deg": round(s.flight_path.to_degrees(), 2), "propellant_left_kg": round(end.propellant(), -2)},
        "max_acceleration_mps2": round(top, 2), "lowest_throttle": round(low_throttle, 3),
        "max_command_minus_path_deg": round(lag.to_degrees(), 2), "max_q_alpha_pa_deg": round(q_alpha, -2),
        "max_left_out_normal_force_over_thrust": round(normal, 4),
        "ship_guidance_started": end.calls().ship_guidance == 1, "ship_time_to_go_s": end.ship_guidance().map(|g| round(g[3], 0)),
        "ship_cutoff_mass_minus_dry_mass_kg": margin.map(|x| round(x, -2)),
        "ship_reaches_target": match margin {
            Some(x) if x >= 0.0 => "到得了目標軌道",
            Some(_) => "這個情況到不了軌道",
            None => "導引沒有解",
        },
    })
}

#[test]
fn c112_guidance_starts_once_at_hot_staging() {
    let end = fly(flight(ascent(), programme(hold(), LowSpeed::Linear), &heavy(), COARSE), |f, _| {
        let staged = f.phase == Phase::HotStaging;
        assert_eq!((f.calls().ship_guidance, f.ship_guidance().is_some()), (u64::from(staged), staged));
    });
    assert_eq!(end.phase, Phase::HotStaging);
}

/// Whether a Ship of this dry mass, started from the hot staging of its own
/// flight, reaches the target in the full simulation (C138, `mission::ship`).
fn reaches(p: &Programme, drag: Drag, dry: f64) -> bool {
    let mut f = flight(ascent(), p.clone(), &masses(Some(dry)), COARSE);
    while !f.finished() {
        f.try_step().unwrap();
    }
    assert_eq!(f.phase, Phase::HotStaging);
    let mut ship = f.try_ship_flight(GUIDANCE_CYCLE, drag, RANGE_SHIP_STEP).unwrap();
    while !ship.finished() {
        ship.try_step().unwrap();
    }
    assert_ne!(ship.phase, ShipPhase::NoSolution, "the guidance must have a solution");
    ship.phase == ShipPhase::Cutoff
}

/// Bracket of the bisection [kg] (points of the C49 scan) and its width.
const SHIP_BRACKET: [f64; 2] = [160_000.0, 340_000.0];
const BISECTION_WIDTH: f64 = 100.0;
/// Step of the Ship's flight in the search [s]. C138_ship_ascent checks that
/// it leaves the propellant at cutoff unchanged to 1 kg.
const RANGE_SHIP_STEP: f64 = 0.1;

fn largest_dry_mass(p: &Programme, drag: Drag) -> f64 {
    let [mut lo, mut hi] = SHIP_BRACKET;
    assert!(reaches(p, drag, lo) && !reaches(p, drag, hi));
    while hi - lo > BISECTION_WIDTH {
        let mid = 0.5 * (lo + hi);
        if reaches(p, drag, mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo.round()
}

#[test]
fn c112_largest_ship_dry_mass_from_its_own_hot_staging() {
    // Ruling 29 section 3: found with the full simulation of the Ship to
    // engine cutoff; every trial mass flies its own ascent; the largest over
    // all scenarios counts, the sensitivity cases included.
    let cases = ship_cases();
    let found: Vec<f64> = std::thread::scope(|scope| {
        let runs: Vec<_> = cases.iter().map(|c| scope.spawn(|| largest_dry_mass(&c.programme, c.drag))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let top = found.iter().cloned().fold(f64::MIN, f64::max);
    for (c, m) in cases.iter().zip(&found) {
        println!("C112 largest Ship dry mass: {} {m}", c.name);
    }
    let text = serde_json::to_string_pretty(&json!({
        "note": "Written by C112_booster_flight.rs (UPDATE_C112_RANGE=1). Largest V3 Ship dry mass that still reaches the Flight 10 target from the hot staging of this simulated ascent, flown to engine cutoff at full thrust with the EGM2008 zonals (C138, mission::ship); upper end of a possible range, not an estimate. No Ship propellant used before separation.",
        "bisection_width_kg": BISECTION_WIDTH,
        "largest_dry_mass_kg": top,
        "cases": cases.iter().zip(&found).map(|(c, m)| json!({"scenario": c.name, "largest_dry_mass_kg": m})).collect::<Vec<_>>(),
    }))
    .unwrap()
        + "\n";
    let path = format!("{}/../{SHIP_RANGE_REPORT}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("UPDATE_C112_RANGE").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "{SHIP_RANGE_REPORT} is out of date (UPDATE_C112_RANGE=1)");
}

/// Whole flight, on the pad to hot staging: difference of the end states with
/// two steps. Phases end on whole steps, so the end times may differ.
fn step_difference(name: &str, p: &Programme, dry: f64, steps: [f64; 2]) -> Json {
    let [(a, pa), (b, pb)] = steps.map(|dt| {
        let mut f = flight(ascent(), p.clone(), &masses(Some(dry)), dt);
        while !f.finished() {
            f.try_step().unwrap();
        }
        (f.try_sample().unwrap(), f.propellant())
    });
    json!({
        "steps_s": steps, "scenario": name, "ship_dry_mass_kg": dry,
        "difference_at_hot_staging": {
            "time_s": round((a.t - b.t).abs(), 4), "height_m": round((a.height - b.height).abs(), 1),
            "ground_speed_mps": round((a.ground_speed - b.ground_speed).abs(), 3), "propellant_kg": round((pa - pb).abs(), 0),
        },
    })
}

/// The report's step against the simulator's, for the four main cases, and one
/// case with the simulator's step halved.
fn step_checks(dry: f64) -> Vec<Json> {
    let cases = main_cases();
    let coarse = cases.iter().map(|(name, p)| step_difference(name, p, dry, [COARSE, PHYSICS_DT]));
    let (name, p) = &cases[0];
    coarse.chain([step_difference(name, p, dry, [2.0 * PHYSICS_DT, PHYSICS_DT])]).collect()
}

#[test]
fn c112_report_is_current() {
    let f7 = flight7();
    let mut runs = Vec::new();
    // Each case at both ends of its own range (ruling 29 section 3).
    for upper in [false, true] {
        for (name, p) in booster_cases() {
            let dry = if upper { largest_ship_dry_mass(&name) } else { six_engines_dry() };
            runs.push(scenario(&name, dry, p));
        }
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
                "held acceleration m/s2": {"value": f7.plateau, "range of the C28 fits": f7.plateau_range, "note": "the C28 fit with the highest liftoff mass is left out: its best fit misses the Flight 7 speeds by 33 m/s per window; the other fits differ by less than 0.01 m/s2, so no separate run is made"},
                "cutoff speed m/s": round(f7.cutoff_speed, 1),
                "cutoff to hot staging s": {"value": round(f7.cutoff_to_staging, 2), "uncertainty": "-1.7 / +0.2 s (ruling 22 point 5)", "note": "an input here: A6 must not count it as a prediction"},
                "engines after cutoff": f7.engines_after_cutoff,
                "axial force": "Saturn V forebody and base pressure curves (ruling 17)",
            },
            "launch azimuth deg": {"value": (azimuth(&pad2()).to_degrees() * 1e3).round() / 1e3, "note": "azimuth used in these runs, from north, clockwise; side from ascent.yaml target.launch_azimuth"},
            "simulated": ["super_heavy.dry_mass_block3", "Raptor 3 thrust and flow (L1/L0 model)", "ascent.yaml vehicle_v3 (Ship engines)", "full throttle as the upper scenario"],
            "unofficial": ["launch_site.pad2_site_latitude and _longitude", "flights.flight10.orbit (launch azimuth and guidance target)"],
            "assumed": ["booster and Ship propellant tanks full (official capacities)", "launch mount height left out 【找不到】", "launch-site air profile along the whole path"],
            "ship dry mass kg": {"range": ship_dry_range(), "note": "not public; possible range, not an estimate: six engines (C49) with nothing else, a bound for the calculation and not a possible Ship, to the largest over all cases that reaches orbit from its own hot staging (c112_ship_dry_mass_range.json); each run below uses its own case's largest"},
        },
        "not_modelled": ["engine start and shutdown transients (C109)", "normal force", "inertia, aerodynamic moments and attitude control (C106, C107, C111)"],
        "step_s": COARSE,
        "step_checks": {"note": "the runs below use step_s; cutoff and staging fall on whole steps, which makes most of the difference", "pairs": step_checks(ship_dry_range()[1])},
        "pitch_note": "the pitch table's 1 sigma moves the hot-staging height more than the whole Ship dry-mass range does; peak q alpha follows from using a flight-path angle as thrust direction and must not be used as a V3 load",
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
