//! C50 — laminar heating of the nose stagnation point on the flights of
//! C50_entry_guidance.rs, judged together with the barrel (supervisor rulings
//! 44, 45 and 46; method in docs/findings/C50_nose_stagnation_heat.md).
//!
//! 待補依據; C76 is not ticked. This file can show that C50's heat criterion is not met, never
//! that it is met: the formula did NOT pass the comparison with the measured
//! data of TN D-5121 (C76 part 8), so the nose has no upper edge and no
//! combination can be "below".
//!
//! Heating: NASA TM-84580 eq. (7) with Sutton–Graves, wall in radiative
//! equilibrium (emissivity 0.873), Newtonian stagnation pressure, equilibrium
//! air and a FULLY CATALYTIC wall. Real tiles are less catalytic and heat less;
//! the error range does not cover that, so every "above" carries this condition. The
//! curvatures come from c76_nose_stagnation.json: an UNOFFICIAL photo estimate
//! of a V3 nose, used for a Block 2 ship (analog).
//!
//! Verdict, fixed and committed before the run; nothing in it may be changed
//! after the run:
//!   - nose "above": lower edge / 1.45 > limit in the undisturbed flight on
//!     both bank sides, with the lower edge of the shape families AND with the
//!     one that needs no family; otherwise "in between";
//!   - a combination is above if the nose or the barrel
//!     (c50_barrel_turbulent.json) is above, otherwise in between;
//!   - all 18 combinations above: not passed; otherwise the data cannot decide.
//! The run was made with 0.75 q, committed before it. The factor became 1/1.45 by
//! a rule fixed before the axisymmetric comparison of C76 part 9 failed
//! (rulings 47 §3 and 48); the stored flights were judged again, not flown again.
//! The upper curvature at the stagnation point is reported and decides nothing.
//! The draws are reported and decide nothing, as in the barrel's lower edge.
//!
//! Not computed: transition behind the stagnation point, the shock interaction
//! of flaps and nose, tile gaps.
//!
//! Pass:
//!  1. the flights are the ones of c50_entry_heat.json: the cold-wall laminar
//!     barrel peak of every flight equals the value stored there;
//!  2. no state outside the range of Sutton–Graves (2.3–116.2 MJ/kg, 0.001–100
//!     atm) sets a peak, though its flux is taken with a 200 K wall, an upper
//!     bound of the formula;
//!  3. in every flight the columns are in the order of their curvatures;
//!  4. the verdict rule gives each of its answers on made-up peaks, and one
//!     bank side, one lower edge alone or the old 0.75 is caught;
//!  5. data/reports/c50_nose_stagnation.json equals the values computed here:
//!     the full run (UPDATE_C50=1) writes all draws, the normal run flies both
//!     undisturbed flights and the first draws again.

#[path = "../support/c50_report.rs"]
mod c50_report;
#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
#[path = "../support/nose_heat.rs"]
mod nose_heat;
#[path = "../support/rejudge.rs"]
mod rejudge;
use c50_report::*;
use entry_aero::start_state;
use entry_c50::{draws, fly_watched, in_parallel, val, Bank, Setup, World};
use nose_heat::*;
use rejudge::*;
use serde_json::{json, Value};
use starship_core::thermo::attachment_line::{AirProperties, EquilibriumAir};

const REPORT: &str = "data/reports/c50_nose_stagnation.json";
const FLIGHTS: &str = "data/reports/c50_entry_heat.json";
const BARREL: &str = "data/reports/c50_barrel_turbulent.json";
const NOSE: &str = "data/reports/c76_nose_stagnation.json";
/// The flights of the laminar and the turbulent barrel run.
const SEED: u64 = 52;
const RECHECKED_DRAWS: usize = 2;
const NOTE: &str = "COMPUTED WITH A FULLY CATALYTIC WALL. C76 IS NOT TICKED: to be run again if its formula changes. Written by C50_nose_stagnation.rs (UPDATE_C50=1). Cannot pass C50: the stagnation-point formula did not pass the comparison with measured data (C76 part 8, TN D-5121; part 9, three axisymmetric sets), so the nose has no upper edge and no combination can be below (ruling 46). Real tiles are less than fully catalytic and heat less, which the error range does not cover, so every 'above' carries this condition. Nose shape: UNOFFICIAL photo estimate of a V3 ship, used as an analog for Block 2. The stagnation pressure is Newtonian, slightly high, so the heat flux is about 2 to 4 % high; this makes 'above' slightly easier and is covered by the factor 1/1.45. Laminar stagnation point only; transition behind it, shock interaction of flaps and nose and tile gaps are not computed. Same flights as c50_entry_heat.json (seed 52). Peak heat flux of each flight in W/m2, one value per column. Nose above: q/1.45 > limit with both lower columns, undisturbed, on both bank sides. 1.45 is the high side of the error range of decision 0009 (rulings 47 and 48), chosen after the axisymmetric comparison failed, not a validation; the run was made with 0.75 q (1 combination above) and judged again from the stored values. This table must not be used to choose an angle of attack, a dry mass, a residual or any other input (rulings 33 and 36).";

#[derive(Clone, Copy)]
enum Flight {
    Side(f64),
    Draw(usize),
}

struct Flown {
    peaks: Peaks,
    /// Cold-wall laminar peak of the barrel, to identify the flight.
    barrel: f64,
    at_peak: State,
}

/// 1/R_eq of every column at each angle of attack of the nose report.
fn curvatures(nose: &Value, alpha: f64) -> Peaks {
    let rows = nose["ship_nose"]["ranges"].as_array().unwrap();
    let row = rows.iter().find(|r| r["angle_of_attack_deg"] == alpha).unwrap_or_else(|| panic!("no nose curvature at {alpha}°"));
    ["lower", "lower_without_a_family", "stagnation_point_upper"].map(|k| row[k].as_f64().unwrap())
}

fn fly_one(w: &World, air: &EquilibriumAir, nose: &Value, all: &[entry_c50::Draw], (i, f): (usize, Flight)) -> Flown {
    let (ship, eps, k) = (&w.combos[i].ship, val(&w.e, "limits", "tile_emissivity"), curvatures(nose, w.combos[i].alpha));
    let (mut peaks, mut outside, mut barrel) = ([0.0; 3], [0.0; 3], 0.0f64);
    let mut at_peak: Option<State> = None;
    let mut watch = |h: f64, rho: f64, v: f64| {
        let s = heating(air, &k, eps, h, rho, v);
        barrel = barrel.max(ship.barrel_heat(rho, v));
        if !s.in_range {
            outside = larger(outside, &s.heat);
            return;
        }
        if at_peak.is_none_or(|p| s.heat[0] > p.heat[0]) {
            at_peak = Some(s);
        }
        peaks = larger(peaks, &s.heat);
    };
    match f {
        Flight::Side(side) => fly_watched(&Setup { side, ..w.setup() }, ship, ship, start_state(&w.entry), &w.truth, Bank::Guided, &mut watch),
        Flight::Draw(k) => w.fly_draw_watched(ship, &all[k], 1.0, Bank::Guided, &mut watch),
    };
    assert!(outside.iter().zip(&peaks).all(|(o, p)| o < p), "a state outside the range of Sutton–Graves could set the peak: {outside:?} {peaks:?}");
    Flown { peaks: peaks.map(f64::round), barrel: barrel.round(), at_peak: at_peak.unwrap() }
}

fn describe(s: &State) -> Value {
    json!({ "height_m": s.height.round(), "speed_m_s": s.speed.round(), "stagnation_pressure_Pa": s.pressure.round(), "total_enthalpy_J_kg": s.enthalpy.round(), "wall_temperature_K": s.wall.map(f64::round) })
}

#[test]
fn c50_nose_stagnation_heating() {
    let update = std::env::var("UPDATE_C50").is_ok();
    let (w, air, flights, barrel, nose) = (World::load(), air_table(), json_file(FLIGHTS), json_file(BARREL), json_file(NOSE));
    let old = (!update).then(|| json_file(REPORT));
    let limit = val(&w.e, "limits", "heat_flux_tps");
    let runs = val(&w.e, "monte_carlo", "runs") as usize;
    assert_eq!((flights["seed"].as_u64(), barrel["seed"].as_u64()), (Some(SEED), Some(SEED)));
    assert_eq!(barrel["heat_limit_W_m2"], limit);
    assert_eq!(nose["tn_d5121_measured"]["pass"], false, "the note and the rule assume the failed comparison: ask the supervisor");
    let all = draws(SEED, if update { runs } else { RECHECKED_DRAWS });
    let per_case = 2 + all.len();
    let jobs: Vec<(usize, Flight)> = (0..w.combos.len()).flat_map(|i| [Flight::Side(1.0), Flight::Side(-1.0)].into_iter().chain((0..all.len()).map(Flight::Draw)).map(move |f| (i, f))).collect();
    let flown = in_parallel(&jobs, |j| fly_one(&w, &air, &nose, &all, *j));

    let mut classes = Vec::new();
    let mut rows = Vec::new();
    for (i, (c, f)) in w.combos.iter().zip(flown.chunks(per_case)).enumerate() {
        let stored = &flights["cases"][i];
        let heat = |v: &Value| v.as_f64().unwrap();
        let expected = [heat(&stored["nominal"]["barrel_peak_heat_W_m2"]), heat(&stored["sensitivity"]["bank_to_the_other_side"]["barrel_peak_heat_W_m2"])];
        for (k, x) in f.iter().enumerate() {
            let want = if k < 2 { expected[k] } else { heat(&stored["draws"][k - 2][10]) };
            assert_eq!(x.barrel, want, "not the flight of the laminar report: combination {i}, flight {k}");
            assert!(x.peaks[1] <= x.peaks[0] && x.peaks[0] <= x.peaks[2], "order of the columns: {:?}", x.peaks);
        }
        let of_barrel = &barrel["cases"][i];
        assert_eq!((of_barrel["angle_of_attack_deg"].as_f64(), of_barrel["entry_mass_kg"].as_f64()), (Some(c.alpha), Some(c.mass.round())));
        let barrel_above = of_barrel["lower_edge_above_in_both_undisturbed_flights"].as_bool().unwrap();
        let new: Vec<Peaks> = f[2..].iter().map(|x| x.peaks).collect();
        let table = old.as_ref().map_or(new.clone(), |o| serde_json::from_value(o["cases"][i]["draws"].clone()).unwrap());
        assert_eq!(table.len(), runs);
        assert_eq!(new[..], table[..new.len()], "draws of combination {i} differ from the report");
        let undisturbed = [f[0].peaks, f[1].peaks];
        let own = nose_class(&undisturbed, limit);
        let both = combined(own, barrel_above);
        println!("C50 α {}°, {:.1} t: nose {:?} W/m², {}; with the barrel {}", c.alpha, c.mass / 1e3, undisturbed[0], own.text(), both.text());
        rows.push(json!({
            "angle_of_attack_deg": c.alpha, "dry_mass": c.name, "main_tank_residual_kg": c.main, "entry_mass_kg": c.mass.round(),
            "curvature_1_m": curvatures(&nose, c.alpha),
            "nose": own.text(), "barrel_above": barrel_above, "nose_and_barrel": both.text(),
            "undisturbed": undisturbed[0], "undisturbed_other_bank_side": undisturbed[1],
            "draws_nose_above": table.iter().filter(|p| nose_class(&[**p, **p], limit) == Class::Above).count(),
            "worst_draw_of_each_column": table.iter().fold([0.0; 3], larger),
            "state_at_the_lower_peak": describe(&f[0].at_peak),
            "draws": table,
        }));
        classes.push((own, both));
    }
    let of = |pick: fn(&(Class, Class)) -> Class| verdict(&classes.iter().map(pick).collect::<Vec<_>>());
    let doc = json!({
        "title": "C50 nose stagnation point, and nose and barrel together", "note": NOTE, "seed": SEED, "runs_per_case": runs, "heat_limit_W_m2": limit,
        "wall": "fully catalytic, radiative equilibrium, emissivity 0.873", "nose_verdict": of(|c| c.0), "nose_and_barrel_verdict": of(|c| c.1), "columns": COLUMNS, "cases": rows,
    });
    println!("C50 nose: {}; nose and barrel: {}", doc["nose_verdict"], doc["nose_and_barrel_verdict"]);
    match old {
        None => std::fs::write(root(REPORT), text_of(&doc)).unwrap(),
        Some(o) if rejudge() => {
            assert_only_labels_differ(&o, &doc);
            std::fs::write(root(REPORT), text_of(&doc)).unwrap();
        }
        Some(o) => assert_eq!(doc, o, "{REPORT} out of date (UPDATE_C50=1)"),
    }
}

#[test]
fn c50_nose_verdict_rule() {
    let limit = 300.0;
    let (hot, cool) = ([450.0, 436.0, 900.0], [450.0, 434.0, 900.0]);
    assert_eq!(nose_class(&[hot, hot], limit), Class::Above);
    // The lower edge without a shape family alone keeps it in between, and so
    // do the other lower edge, one bank side and the limit itself. 434 × 0.75
    // is above the limit, 434/1.45 is not.
    assert!(0.75 * 434.0 > limit);
    for p in [[cool, cool], [hot, cool], [cool, hot], [[434.0, 436.0, 900.0]; 2], [[435.0, 435.0, 900.0]; 2]] {
        assert_eq!(nose_class(&p, limit), Class::InBetween, "{p:?}");
    }
    let (a, b) = (Class::Above, Class::InBetween);
    assert_eq!([combined(a, false), combined(b, true), combined(a, true), combined(b, false)], [a, a, a, b]);
    assert_eq!([verdict(&[a, a]), verdict(&[a, b]), verdict(&[b, b]), verdict(&[])], [NOT_PASSED, UNDECIDED, UNDECIDED, UNDECIDED]);
}

/// A new judgement may change labels, counts of verdicts and text, no number.
#[test]
fn c50_rejudging_refuses_changed_numbers() {
    let old = json!({ "note": "a", "cases": [{ "nose": "above", "draws_nose_above": 3, "undisturbed": [1.0, 2.0], "state": { "height_m": 5.0 } }] });
    let labels = json!({ "note": "b", "added": 7, "cases": [{ "nose": "in between", "draws_nose_above": 0, "undisturbed": [1.0, 2.0], "state": { "height_m": 5.0 } }] });
    assert_eq!(changed_numbers(&old, &labels), Vec::<String>::new());
    let with = |pointer: &str, v: Value| {
        let mut new = labels.clone();
        *new.pointer_mut(pointer).unwrap() = v;
        changed_numbers(&old, &new)
    };
    assert_eq!(with("/cases/0/undisturbed/1", json!(2.5)), ["/cases/0/undisturbed/1"]);
    assert_eq!(with("/cases/0/state", json!({})), ["/cases/0/state/height_m"]);
    assert_eq!(with("/cases/0/undisturbed", json!([1.0, 2.0, 3.0])), ["/cases/0/undisturbed/more entries"]);
}

#[test]
fn c50_nose_heating_of_one_state() {
    let (air, eps) = (air_table(), 0.873);
    let of = |k: Peaks, rho: f64, v: f64| heating(&air, &k, eps, 70_000.0, rho, v);
    // A made-up state, not one of a flight: ε σ T⁴ equals the formula at the
    // wall found, and the flux rises with the curvature.
    let s = of([0.2, 0.1, 0.4], 1e-4, 6000.0);
    assert!(s.in_range && s.heat[1] < s.heat[0] && s.heat[0] < s.heat[2]);
    for (k, (q, t)) in [0.2, 0.1, 0.4].into_iter().zip(s.heat.into_iter().zip(s.wall)) {
        let formula = 0.1113 * (s.pressure / 101_325.0 * k).sqrt() * (s.enthalpy - air.enthalpy(t, s.pressure).unwrap());
        assert!((q / formula - 1.0).abs() < 1e-9 && (q / (eps * 5.670_374e-8 * t.powi(4)) - 1.0).abs() < 1e-6, "{q} {formula} {t}");
    }
    // Too slow, or too thin: marked, and taken with the coldest wall.
    for (rho, v) in [(1e-2, 1500.0), (1e-6, 7000.0)] {
        let s = of([0.2; 3], rho, v);
        assert!(!s.in_range && s.wall[0] == 200.0 && s.heat[0] > 0.0);
    }
}
