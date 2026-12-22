//! C50 — turbulent heating of the barrel's windward line on the flights of
//! C50_entry_guidance.rs (supervisor rulings 41, 42 and 43). 待補依據: the
//! stagnation point of the nose is not judged, so C50 does not pass whatever
//! this file gives.
//!
//! Heating: C76 part 7 (TR R-104 eq. (2), equilibrium air), with the wall in
//! radiative equilibrium at every step, laminar and turbulent alike. The
//! cold-wall columns (same R̄*) stand beside them and decide nothing. Both reference
//! states are computed and none is preferred. Transition: turbulent from
//! R̄* ≥ 250 (gross disturbance) or ≥ 650 (smooth), R̄* taken with the laminar
//! wall temperature.
//!
//! Verdict, fixed and committed before the run; no column, combination or
//! threshold may be changed after it:
//!   upper edge = disturbed onset, the larger of the two reference states;
//!   lower edge = smooth onset, the smaller of the two;
//!   - upper edge / 0.75 ≤ limit in all 18 combinations, on both bank sides and
//!     in every draw: the barrel is not above the limit, "unverified" only
//!     (7 km/s dissociated air, T_w/T_e < 0.6 and 26° sweep are outside the
//!     validation, and tile gaps are not counted);
//!   - 0.75 × lower edge > limit in the undisturbed flights of every
//!     combination: not passed;
//!   - otherwise the data cannot decide (ruling 39 §3.3).
//! A sweep below 20° would have to go to the supervisor first (ruling 43).
//!
//! Pass:
//!  1. every state of every flight lies inside the air table (anything else is
//!     an error, never extrapolated). A wall that would be colder than the
//!     table's 200 K gets the flux radiated at 200 K, 79 W/m², an upper bound;
//!     such a state must not set the peak of any column. (Added after the first
//!     attempt stopped with an error at 30 km and 340 m/s, before any peak had
//!     been computed or seen.)
//!  2. the flights are the ones of c50_entry_heat.json: the cold-wall laminar
//!     peak of every flight equals the value stored there;
//!  3. laminar ≤ smooth ≤ disturbed ≤ all turbulent, in every flight;
//!  4. the sweep of every combination is at least 20°;
//!  5. the verdict rule gives each of its three answers on made-up peaks, and
//!     reading it with 1.25 instead of 1/0.75, one bank side, or the wrong
//!     edge is caught;
//!  6. data/reports/c50_barrel_turbulent.json equals the values computed here:
//!     the full run (UPDATE_C50=1) writes all draws, the normal run flies both
//!     undisturbed flights and the first draws again and recomputes the verdict
//!     from the stored draws.

#[path = "../support/barrel_turbulent.rs"]
mod barrel_turbulent;
#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
use barrel_turbulent::*;
use entry_aero::start_state;
use entry_c50::{draws, fly_watched, in_parallel, val, Bank, Setup, World};
use serde_json::{json, Value};
use starship_core::thermo::attachment_line::{AirRow, EquilibriumAir};

const REPORT: &str = "data/reports/c50_barrel_turbulent.json";
const FLIGHTS: &str = "data/reports/c50_entry_heat.json";
/// The flights of the laminar run (ruling 41: same seed).
const SEED: u64 = 52;
const RECHECKED_DRAWS: usize = 2;
const SMALLEST_SWEEP_DEG: f64 = 20.0;
/// Heights where the state of the flow is reported besides the peak [m].
const HEIGHTS: [f64; 2] = [60_000.0, 50_000.0];
const NOTE: &str = "Written by C50_barrel_turbulent.rs (UPDATE_C50=1). Does not pass C50: the stagnation point of the nose is not judged, its radius has no source. Same flights as c50_entry_heat.json (seed 52). Peak heat flux of each flight in W/m2, one value per column; radiative-equilibrium wall (emissivity 0.873) except in the cold_wall columns (298 K), which decide nothing. Verdict (rulings 42 and 43): upper edge = transition at R* 250, larger reference state, below if q/0.75 <= limit; lower edge = transition at R* 650, smaller reference state, above if 0.75 q > limit. Extrapolated: the formula was checked at Mach 4 and 8 in cold air, 40 and 60 deg sweep; the entry has dissociated air at 7 km/s and 26, 52 and 62 deg. The stagnation pressure is Newtonian, a few per cent high: with the dynamic part 5 % lower the turbulent flux falls by 3.5 to 6.5 % and the ten combinations above and the two below stay so; 38 deg at 40.8 t could become below (supervisor's own calculation, test review 2026-12-23-f). Tile gaps and steps, shock impingement and conduction into the tiles are not counted. This table must not be used to choose an angle of attack, a dry mass, a residual or any other input (rulings 33 and 36).";

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn json_file(p: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root(p)).unwrap()).unwrap()
}

fn air_table() -> EquilibriumAir {
    let text = std::fs::read_to_string(root("data/reference/c76/equilibrium_air.csv")).unwrap();
    let rows: Vec<AirRow> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>())
        .map(|v| AirRow { temperature: v[0], log10_pressure: v[1], enthalpy: v[2], log10_density_over_pressure: v[3], log10_viscosity: v[4] })
        .collect();
    EquilibriumAir::try_new(&rows).unwrap()
}

/// One flight of a combination: an undisturbed one by bank side, or a draw.
#[derive(Clone, Copy)]
enum Flight {
    Side(f64),
    Draw(usize),
}

struct Flown {
    peaks: Peaks,
    /// States at the peak of the disturbed columns' larger one, then at `HEIGHTS`.
    states: Vec<(String, State)>,
}

fn fly_one(w: &World, air: &EquilibriumAir, all: &[entry_c50::Draw], (i, f): (usize, Flight)) -> Flown {
    let (ship, eps) = (&w.combos[i].ship, val(&w.e, "limits", "tile_emissivity"));
    let mut peaks = [0.0; 14];
    let mut bounded = [0.0; 14];
    let mut at_peak: Option<State> = None;
    let mut at_heights: Vec<(String, State)> = Vec::new();
    let mut watch = |h: f64, rho: f64, v: f64| {
        let s = heating(air, ship, eps, h, rho, v);
        if at_peak.is_none_or(|p| upper(&s.heat) > upper(&p.heat)) {
            at_peak = Some(s);
        }
        if let Some(level) = HEIGHTS.get(at_heights.len()).filter(|level| h <= **level) {
            at_heights.push((format!("first_below_{level:.0}_m"), s));
        }
        peaks = larger(peaks, &s.heat);
        if s.line.bounded {
            bounded = larger(bounded, &s.heat);
        }
    };
    match f {
        Flight::Side(side) => fly_watched(&Setup { side, ..w.setup() }, ship, ship, start_state(&w.entry), &w.truth, Bank::Guided, &mut watch),
        Flight::Draw(k) => w.fly_draw_watched(ship, &all[k], 1.0, Bank::Guided, &mut watch),
    };
    assert!(bounded.iter().zip(&peaks).all(|(b, p)| b < p), "a wall below the table sets a peak: {bounded:?} {peaks:?}");
    let states = std::iter::once(("disturbed_peak".to_string(), at_peak.unwrap())).chain(at_heights).collect();
    Flown { peaks: peaks.map(f64::round), states }
}

fn describe(s: &State) -> Value {
    let r = |x: f64| x.round();
    json!({ "height_m": r(s.height), "r_star": r(s.line.r_star), "edge_temperature_K": r(s.line.edge.temperature),
        "wall_temperature_K": { "laminar": r(s.line.laminar.temperature), "turbulent_wall_reference": r(s.line.turbulent_wall.temperature), "turbulent_edge_reference": r(s.line.turbulent_edge.temperature) } })
}

/// Every stored array of numbers on one line.
fn text_of(doc: &Value) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in serde_json::to_string_pretty(doc).unwrap().lines() {
        let t = line.trim_start();
        let number = t.starts_with(|c: char| c.is_ascii_digit() || c == '-');
        if number {
            out.truncate(out.trim_end_matches('\n').len());
            out.push_str(if inside { " " } else { "" });
            out.push_str(t);
        } else if inside && t.starts_with(']') {
            out.truncate(out.trim_end_matches('\n').len());
            out.push_str(t);
        } else {
            out.push_str(line);
        }
        out.push('\n');
        inside = number;
    }
    out
}

#[test]
fn c50_barrel_with_turbulent_flow() {
    let update = std::env::var("UPDATE_C50").is_ok();
    let (w, air, flights) = (World::load(), air_table(), json_file(FLIGHTS));
    let old = (!update).then(|| json_file(REPORT));
    let limit = val(&w.e, "limits", "heat_flux_tps");
    let runs = val(&w.e, "monte_carlo", "runs") as usize;
    assert_eq!(flights["seed"].as_u64(), Some(SEED));
    let all = draws(SEED, if update { runs } else { RECHECKED_DRAWS });
    let per_case = 2 + all.len();
    let jobs: Vec<(usize, Flight)> = (0..w.combos.len()).flat_map(|i| [Flight::Side(1.0), Flight::Side(-1.0)].into_iter().chain((0..all.len()).map(Flight::Draw)).map(move |f| (i, f))).collect();
    let flown = in_parallel(&jobs, |j| fly_one(&w, &air, &all, *j));

    let mut judged = Vec::new();
    let mut rows = Vec::new();
    for (i, (c, f)) in w.combos.iter().zip(flown.chunks(per_case)).enumerate() {
        assert!(c.ship.sweep.to_degrees() >= SMALLEST_SWEEP_DEG, "ruling 43: ask the supervisor");
        let stored = &flights["cases"][i];
        let heat = |v: &Value| v.as_f64().unwrap();
        let expected = [heat(&stored["nominal"]["barrel_peak_heat_W_m2"]), heat(&stored["sensitivity"]["bank_to_the_other_side"]["barrel_peak_heat_W_m2"])];
        for (k, x) in f.iter().enumerate() {
            let want = if k < 2 { expected[k] } else { heat(&stored["draws"][k - 2][10]) };
            assert_eq!(x.peaks[7], want, "not the flight of the laminar report: combination {i}, flight {k}");
            for start in [0, 7] {
                for r in 1..=2 {
                    let p = [x.peaks[start], x.peaks[start + r], x.peaks[start + r + 2], x.peaks[start + r + 4]];
                    assert!(p.windows(2).all(|q| q[0] <= q[1]), "order of the columns: {p:?}");
                }
            }
        }
        let new: Vec<Peaks> = f[2..].iter().map(|x| x.peaks).collect();
        let table = old.as_ref().map_or(new.clone(), |o| serde_json::from_value(o["cases"][i]["draws"].clone()).unwrap());
        assert_eq!(table.len(), runs);
        assert_eq!(new[..], table[..new.len()], "draws of combination {i} differ from the report");
        let j = Judged { undisturbed: [f[0].peaks, f[1].peaks], draws: table };
        let worst = j.draws.iter().fold([0.0; 14], larger);
        println!("C50 α {}°, {:.1} t: undisturbed {:?}; upper edge below in all flights: {}; lower edge above: {}", c.alpha, c.mass / 1e3, j.undisturbed[0], j.upper_all_below(limit), j.lower_undisturbed_above(limit));
        rows.push(json!({
            "angle_of_attack_deg": c.alpha, "sweep_deg": c.ship.sweep.to_degrees().round(), "dry_mass": c.name, "main_tank_residual_kg": c.main, "entry_mass_kg": c.mass.round(),
            "upper_edge_below_in_every_flight": j.upper_all_below(limit),
            "lower_edge_above_in_both_undisturbed_flights": j.lower_undisturbed_above(limit),
            "draws_with_upper_edge_not_below": j.draws.iter().filter(|p| !is_below(upper(p), limit)).count(),
            "draws_with_lower_edge_above": j.draws.iter().filter(|p| is_above(lower(p), limit)).count(),
            "undisturbed": j.undisturbed[0], "undisturbed_other_bank_side": j.undisturbed[1], "worst_draw_of_each_column": worst,
            "states_undisturbed": f[0].states.iter().map(|(k, s)| (k.clone(), describe(s))).collect::<serde_json::Map<_, _>>(),
            "draws": j.draws,
        }));
        judged.push(j);
    }
    let doc = json!({
        "title": "C50 barrel windward line with turbulent flow", "note": NOTE, "seed": SEED, "runs_per_case": runs, "heat_limit_W_m2": limit,
        "barrel_verdict": verdict(&judged, limit), "columns": COLUMNS, "cases": rows,
    });
    println!("C50 barrel: {}", doc["barrel_verdict"]);
    match old {
        None => std::fs::write(root(REPORT), text_of(&doc)).unwrap(),
        Some(o) => assert_eq!(doc, o, "{REPORT} out of date (UPDATE_C50=1)"),
    }
}

/// Peaks of a flight whose edges are `lo` (both references) and `hi`.
fn made_up(lo: f64, hi: f64) -> Peaks {
    [0.0, lo, 1.1 * lo, hi, 0.9 * hi, 9e9, 9e9, 9e9, 9e9, 9e9, 9e9, 9e9, 9e9, 9e9]
}

#[test]
fn c50_barrel_verdict_rule() {
    let limit = 300.0;
    let case = |a: Peaks, b: Peaks, d: Peaks| Judged { undisturbed: [a, b], draws: vec![a, d] };
    let (cool, hot) = (made_up(100.0, 225.0), made_up(401.0, 500.0));
    let of = |c: Vec<Judged>| verdict(&c, limit);
    assert_eq!(of(vec![case(cool, cool, cool), case(cool, cool, cool)]), NOT_EXCEEDED);
    assert_eq!(of(vec![case(hot, hot, cool), case(hot, hot, hot)]), NOT_PASSED);
    // 230 × 1.25 is below 300, 230/0.75 is not.
    let slightly = made_up(100.0, 230.0);
    assert!(1.25 * upper(&slightly) <= limit);
    for c in [case(cool, cool, slightly), case(cool, slightly, cool), case(slightly, cool, cool)] {
        assert_eq!(of(vec![case(cool, cool, cool), c]), UNDECIDED);
    }
    // One bank side, or one combination, that is not above.
    assert_eq!(of(vec![case(hot, cool, hot)]), UNDECIDED);
    assert_eq!(of(vec![case(hot, hot, hot), case(cool, cool, cool)]), UNDECIDED);
    // The limits themselves: ≤ for below, strictly greater for above.
    assert!(is_below(225.0, limit) && !is_above(400.0, limit));
    // The smaller reference state sets the lower edge, the larger the upper.
    assert_eq!((lower(&hot), upper(&hot)), (401.0, 500.0));
    let doc = json!({ "a": [1.0, -2.5], "b": [[1.0], [2.0, 3.0]], "c": "1, 2", "d": 4 });
    let text = text_of(&doc);
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), doc);
    assert!(text.contains("[1.0, -2.5]"), "{text}");
}
