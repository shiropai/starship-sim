//! C138, first part: the report of the Ship's flight to engine cutoff, and the
//! same flight through `Sim::try_step` (supervisor ruling 29 sections 6 to 8).
//!
//! Pass conditions:
//!  1. data/reports/c138_ship_to_seco.json is what the simulation gives today
//!     (UPDATE_C138=1 rewrites it). Every case at both ends of its own dry-mass
//!     range and at the analog dry mass reaches cutoff within the C49 tolerances.
//!  2. `Sim` flies the same Ship, bit for bit, as the flight built directly
//!     from the booster's hot staging; the snapshot carries its phase, engines
//!     and propellant, and keeps the end once the engines have stopped.
//!  3. The flags name the full-thrust scenario.

#[path = "../support/booster_stage.rs"]
mod booster_stage;
use booster_stage::*;
use serde_json::{json, Value as Json};
use starship_core::env::earth::{ecef_to_geodetic, WGS84_A};
use starship_core::gnc::ascent::{try_orbit, State};
use starship_core::mission::ascent::Ascent;
use starship_core::mission::booster::{BoosterFlight, Phase, Sample, ATTITUDE_FLAG};
use starship_core::mission::ship::{Drag, ShipFlight, ShipPhase, THRUST_FLAG};
use starship_core::mission::v3;
use starship_core::{Sim, PHYSICS_DT, SNAPSHOT_LEN};

const REPORT: &str = "data/reports/c138_ship_to_seco.json";
const START: f64 = -60.0;
const STEP: f64 = 0.01;

fn round(x: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (x * k).round() / k
}

fn tolerance(name: &str) -> f64 {
    let doc: serde_yaml::Value = serde_yaml::from_str(&read("data/ascent.yaml")).unwrap();
    doc["tolerances"][name]["value"].as_f64().unwrap()
}

/// The booster's flight to hot staging and the sample at main engine cutoff.
fn staged(a: Ascent, c: &ShipCase, dry: f64) -> (BoosterFlight, Sample) {
    let mut b = BoosterFlight::try_new(a, c.programme.clone(), engine_count(), pad2(), &masses(Some(dry)), ship_start(), START, STEP).unwrap();
    let mut cutoff = None;
    while !b.finished() {
        b.try_step().unwrap();
        if cutoff.is_none() && matches!(b.phase, Phase::AfterCutoff { .. }) {
            cutoff = Some(b.try_sample().unwrap());
        }
    }
    (b, cutoff.unwrap())
}

/// Height above the ellipsoid [m]; it does not depend on the longitude, so
/// the inertial position serves.
fn height(s: &State) -> f64 {
    ecef_to_geodetic(&s.r).unwrap().h
}

fn run(c: &ShipCase, dry: f64, end: &str) -> Json {
    let (b, meco) = staged(ascent(), c, dry);
    let at_staging = b.try_sample().unwrap();
    let mut s = b.try_ship_flight(GUIDANCE_CYCLE, c.drag, STEP).unwrap();
    while !s.finished() {
        s.try_step().unwrap();
    }
    assert_eq!(s.phase, ShipPhase::Cutoff, "{} at {dry} kg", c.name);
    let (stop, state) = s.engine_stop.unwrap();
    let (ra, rp, i) = try_orbit(&state).unwrap();
    let target = s.plan().target;
    let errors = [ra - target.r_apogee, rp - target.r_perigee, (i - target.inclination).to_degrees()];
    for (e, name) in errors.iter().zip(["apogee", "perigee", "inclination"]) {
        assert!(e.abs() <= tolerance(name), "{}: {name} {e}", c.name);
    }
    let (at_apogee, top) = s.try_coast_to_apogee().unwrap().expect("an apogee");
    let lower = end == "lower";
    json!({
        "scenario": c.name, "dry_mass_end": end, "ship_dry_mass_kg": dry,
        "meco": {"t_plus_s": round(meco.t, 1), "height_m": round(meco.height, -1), "ground_speed_mps": round(meco.ground_speed, 1)},
        "hot_staging": {"t_plus_s": round(b.time(), 1), "height_m": round(at_staging.height, -1), "ground_speed_mps": round(at_staging.ground_speed, 1), "dynamic_pressure_pa": round(at_staging.dynamic_pressure, 0)},
        "cutoff": {
            "t_plus_s": round(stop, 1), "burn_s": round(stop - b.time(), 1), "height_m": round(height(&state), -1),
            "inertial_speed_mps": round(state.v.norm(), 1), "mass_kg": round(state.m, -1),
            "propellant_left_kg": if lower { Json::Null } else { json!(round(state.m - dry, -1)) },
        },
        "largest_acceleration_mps2": round(s.extremes.acceleration, 1),
        "largest_turn_rate_of_thrust_deg_per_s": round(s.extremes.turn_rate.to_degrees(), 3),
        "largest_turn_of_thrust_at_a_solution_deg": round(s.extremes.turn_at_solution.to_degrees(), 3),
        "guidance_solutions": s.calls().ship_guidance,
        "orbit_at_cutoff_minus_target": {"apogee_m": round(errors[0], 1), "perigee_m": round(errors[1], 1), "inclination_deg": round(errors[2], 6)},
        "coast_to_apogee": {
            "t_plus_s": round(at_apogee, 0), "height_above_ellipsoid_m": round(height(&top), -1), "radius_minus_equatorial_radius_m": round(top.r.norm() - WGS84_A, -1),
            "radius_minus_apogee_at_cutoff_m": round(top.r.norm() - ra, -1),
        },
        "dynamic_pressure_where_the_curve_ends_pa": if c.drag == Drag::StageCurve { json!(round(s.beyond_curve, 1)) } else { Json::Null },
    })
}

#[test]
fn c138_report_is_current() {
    let cases = ship_cases();
    let jobs: Vec<(&ShipCase, f64, &str)> = cases.iter().flat_map(|c| [(c, six_engines_dry(), "lower"), (c, analog_ship_dry_mass(), "analog"), (c, largest_ship_dry_mass(&c.name), "upper")]).collect();
    let runs: Vec<Json> = std::thread::scope(|scope| {
        let threads: Vec<_> = jobs.iter().map(|&(c, dry, end)| scope.spawn(move || run(c, dry, end))).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let text = serde_json::to_string_pretty(&json!({
        "status": "report only: nothing here validates the Ship, and no value is compared with a V3 flight.",
        "scenario": THRUST_FLAG,
        "attitude": ATTITUDE_FLAG,
        "lower_end": "six engines only, no hull: a bound for the calculation, not a possible Ship. The mass left at its cutoff has no physical meaning and is not given as propellant.",
        "analog_dry_mass": "ship.dry_mass_dlr_v2_model: DLR's model of the V2 Ship, 126 t. Between the two ends, not an estimate of the V3 Ship.",
        "inputs": {
            "from the booster flight": "c112_ascent.json and its flags",
            "launch azimuth deg": {"value": (azimuth(&pad2()).to_degrees() * 1e3).round() / 1e3, "note": "azimuth used in these runs, from north, clockwise; side from ascent.yaml target.launch_azimuth"},
            "simulated": ["ascent.yaml vehicle_v3 (thrust and specific impulse of the six engines)", "full thrust from hot staging to cutoff"],
            "unofficial": ["flights.flight10.orbit (guidance target)"],
            "design": ["target.perigee_altitude and target.cutoff_altitude of ascent.yaml", "guidance cycle and prediction step, inside the range C49 shows converged"],
            "analog": ["Ship drag case: Saturn V forebody curve, coefficient 0 above its last Mach number (8)"],
            "derived": ["Ship drag case: coefficient 1.84, stagnation pressure over the whole section (modified Newtonian flow, ratio of specific heats 1.4)"],
            "assumed": ["Ship propellant full (official capacity), none used before separation"],
        },
        "not_modelled": ["engine start and shutdown transients (C109)", "separation impulse", "back pressure on the engines", "normal force", "attitude dynamics (C106, C111)", "the booster after separation (C135)", "Ship drag, except in the two drag cases"],
        "orbit_note": "orbit_at_cutoff_minus_target tests the guidance (tolerances: ascent.yaml); coast_to_apogee is where the same gravity field takes the Ship, different because of the zonals, and is only reported",
        "guidance": {"cycle_s": GUIDANCE_CYCLE, "prediction_step_s": ship_start().prediction_step},
        "step_s": STEP,
        "runs": runs,
    }))
    .unwrap()
        + "\n";
    let path = format!("{}/../{REPORT}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("UPDATE_C138").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "{REPORT} is out of date (UPDATE_C138=1)");
}

fn snapshot(sim: &Sim) -> Vec<f64> {
    let mut out = vec![0.0; SNAPSHOT_LEN];
    sim.try_snapshot_into(&mut out).unwrap();
    out
}

#[test]
fn c138_sim_flies_the_ship_to_cutoff() {
    let [_, dry] = v3::ship_dry_mass_range(true);
    let mut sim = Sim::new();
    sim.try_load_ascent(Some(dry), true).unwrap();
    while !sim.flight().unwrap().finished() {
        sim.try_step(1).unwrap();
    }
    assert_eq!(snapshot(&sim)[4], 5.0);
    let mut direct: ShipFlight = sim.flight().unwrap().try_ship_flight(GUIDANCE_CYCLE, Drag::None, PHYSICS_DT).unwrap();
    let mut burning = 0u64;
    while !direct.finished() {
        direct.try_step().unwrap();
        sim.try_step(1).unwrap();
        let s = sim.ship().unwrap();
        assert!(s.state.r == direct.state.r && s.state.v == direct.state.v && s.state.m == direct.state.m && s.phase == direct.phase);
        if burning % 10_000 == 0 && !direct.finished() {
            let out = snapshot(&sim);
            // the last four fields are of the entry only (C136)
            let (flown, entry) = out.split_at(24);
            assert!(flown.iter().all(|x| x.is_finite()) && entry.iter().all(|x| x.is_nan()), "{out:?}");
            assert_eq!([out[4], out[5], out[12], out[13], out[22], out[23]], [7.0, direct.time(), direct.state.m, direct.propellant(), 6.0, direct.plan().engines.thrust]);
        }
        burning += 1;
    }
    assert_eq!(sim.ship().unwrap().phase, ShipPhase::Cutoff);
    let end = snapshot(&sim);
    assert!(end[4] == 8.0 && end[22] == 0.0 && end[23] == 0.0 && end[13] >= 0.0);
    sim.try_step(1000).unwrap();
    // bit for bit: the fields of the entry are no numbers here
    let bits = |s: &[f64]| s.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&snapshot(&sim)[4..]), bits(&end[4..]), "nothing after cutoff is modelled yet");
    assert!(Sim::ascent_flags().contains(THRUST_FLAG));
}
