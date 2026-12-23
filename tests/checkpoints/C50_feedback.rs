//! C50 — supporting checks of the feedback check (supervisor ruling 38; the
//! conditions were committed before the run they are judged on).
//! Pass:
//!  1. the original failure is explained: in the worst draw (seed 50) of each
//!     combination whose worst miss was the same with and without re-solving,
//!     the guided miss, the miss with the first command held and the distance
//!     from the target to the end of that draw's own reach agree within one
//!     guidance period of flight at the flip;
//!  2. bank 0° and 90° really are the ends of the reach: for the lightest and
//!     the heaviest combination within reach at each angle of attack, the range
//!     falls at every step from 0° to 90° in steps of 15°, on both sides;
//!  3. the check catches guidance that is re-solved but not applied, and
//!     guidance that corrects in the wrong direction (38°, 110.8 t, 30 draws);
//!  4. draws within reach that miss by more than one period (64°, 227.0 t) do
//!     so because of the onboard model: with the draw's own density and
//!     aerodynamics on board the miss is within one period. The normal run
//!     flies the first 5 of them, UPDATE_C50=1 all;
//!  5. the highest dynamic pressure of all draws is no artefact: with half the
//!     time step and the atmosphere model itself instead of its table it
//!     changes by less than 2.5 % (a tenth of decision 0009's original ±25 %).

#[path = "../support/c95_checks.rs"]
mod c95_checks;
#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
use c95_checks::{check_feedback, Feedback, FEWEST_REACHABLE};
use entry_aero::start_state;
use entry_c50::{draws, fly, in_parallel, Bank, Dispersed, Setup, World, GUIDANCE_PERIOD, STEPS_PER_PERIOD};
use serde_json::Value;

const REPORT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c50_entry_heat.json");
const FIRST_SEED: u64 = 50;
/// Combination and its worst draw in the first run (seed 50): the 6 that
/// failed the original check 4, then the 2 that passed it by rounding only.
const ORIGINAL_WORST: [(usize, usize); 8] = [(1, 60), (2, 60), (3, 60), (9, 25), (10, 25), (11, 25), (16, 25), (17, 25)];
const BROKEN_GUIDANCE_COMBO: usize = 13;
const ONBOARD_MODEL_COMBO: usize = 3;
const ONBOARD_DRAWS_RECHECKED: usize = 5;
const Q_LIMIT: f64 = 0.025;

fn report() -> Value {
    serde_json::from_str(&std::fs::read_to_string(REPORT).unwrap()).unwrap()
}

#[test]
fn c50_original_check_4_failed_on_draws_no_command_can_bring_to_the_target() {
    let w = World::load();
    let all = draws(FIRST_SEED, 100);
    let lines = in_parallel(&ORIGINAL_WORST, |&(i, k)| {
        let (c, d) = (&w.combos[i], &all[k]);
        let reach = w.reach_of_draw(&c.ship, d);
        let [guided, held] = [Bank::Guided, Bank::FirstCommandHeld].map(|b| w.fly_draw(&c.ship, d, 1.0, b));
        let allowed = guided.flip_speed * GUIDANCE_PERIOD;
        let limit = if reach[1] < w.target { reach[1] } else { reach[0] } - w.target;
        println!("C50 α {}°, {:.1} t, draw {k} of seed 50: own reach {:.1}–{:.1} km, limit {limit:+.0} m from the target, guided {:+.0} m, first command held {:+.0} m, one period {allowed:.0} m", c.alpha, c.mass / 1e3, reach[0] / 1e3, reach[1] / 1e3, guided.miss, held.miss);
        let out = !(reach[0]..=reach[1]).contains(&w.target);
        (out && (guided.miss - limit).abs() < allowed && (held.miss - limit).abs() < allowed, i)
    });
    let unexplained: Vec<usize> = lines.iter().filter(|(ok, _)| !ok).map(|(_, i)| *i).collect();
    assert!(unexplained.is_empty(), "combinations whose failure is not explained: {unexplained:?}");
}

#[test]
fn c50_range_falls_steadily_from_bank_0_to_90() {
    let w = World::load();
    let s0 = start_state(&w.entry);
    for alpha in [64.0, 28.0, 38.0] {
        let ranges = |i: usize, side: f64| -> Vec<f64> { (0..=6).map(|k| w.range(&s0, &w.combos[i].ship.aero, side * f64::from(15 * k).to_radians(), &w.truth)).collect() };
        let inside: Vec<usize> = (0..w.combos.len()).filter(|&i| w.combos[i].alpha == alpha).filter(|&i| { let r = ranges(i, 1.0); r[6] <= w.target && w.target <= r[0] }).collect();
        for i in [inside[0], *inside.last().unwrap()] {
            for side in [1.0, -1.0] {
                let r = ranges(i, side);
                println!("C50 α {alpha}°, {:.1} t, side {side:+}: range {:?} km at bank 0°, 15° … 90°", w.combos[i].mass / 1e3, r.iter().map(|x| (x / 1e3).round()).collect::<Vec<_>>());
                assert!(r.windows(2).all(|p| p[1] < p[0]), "α {alpha}°, combination {i}, side {side}: the range does not fall steadily: {r:?}");
            }
        }
    }
}

#[test]
fn c50_feedback_check_catches_two_broken_guidances() {
    let w = World::load();
    let c = &w.combos[BROKEN_GUIDANCE_COMBO];
    let all = draws(FIRST_SEED, FEWEST_REACHABLE);
    let allowed = report()["cases"][BROKEN_GUIDANCE_COMBO]["nominal"]["one_guidance_period_m"].as_f64().unwrap();
    let fly_with = |bank: Bank| -> Vec<(f64, f64, bool)> {
        in_parallel(&all, |d| {
            let r = w.reach_of_draw(&c.ship, d);
            (w.fly_draw(&c.ship, d, 1.0, bank).miss, w.fly_draw(&c.ship, d, 1.0, Bank::FirstCommandHeld).miss, r[0] <= w.target && w.target <= r[1])
        })
    };
    let good = check_feedback(&fly_with(Bank::Guided), allowed);
    println!("C50 real guidance: {good:?}");
    assert!(matches!(good, Ok(Feedback::Works { .. })), "{good:?}");
    for (name, bank) in [("re-solved but not applied", Bank::SolvedNotApplied), ("corrections with the wrong sign", Bank::Reversed)] {
        let result = check_feedback(&fly_with(bank), allowed);
        println!("C50 {name}: {result:?}");
        assert!(result.is_err(), "{name}: not caught");
    }
}

#[test]
fn c50_feedback_check_rules() {
    let good = vec![(1.0, 500.0, true); FEWEST_REACHABLE];
    let with = |d: (f64, f64, bool)| [good.clone(), vec![d]].concat();
    assert!(check_feedback(&good, 100.0).is_ok());
    assert!(check_feedback(&with((9000.0, 9000.0, false)), 100.0).is_ok(), "a draw out of reach must not decide the check");
    assert!(check_feedback(&with((9101.0, 9000.0, false)), 100.0).is_err(), "guidance making an unreachable draw worse not caught");
    assert!(check_feedback(&with((9000.0, 9000.0, true)), 100.0).is_err(), "equal worst misses within reach not caught");
    assert_eq!(check_feedback(&good[1..], 100.0), Ok(Feedback::TooFewDraws(FEWEST_REACHABLE - 1)));
}

#[test]
fn c50_reachable_draws_that_miss_do_so_because_of_the_onboard_model() {
    let w = World::load();
    let r = report();
    let all = draws(r["seed"].as_u64().unwrap(), r["runs_per_case"].as_u64().unwrap() as usize);
    let allowed = |i: usize| r["cases"][i]["nominal"]["one_guidance_period_m"].as_f64().unwrap();
    let number = |i: usize, k: usize, column: usize| r["cases"][i]["draws"][k][column].as_f64().unwrap();
    let missed_by = |i: usize| (0..all.len()).filter(move |&k| number(i, k, 8) <= w.target && w.target <= number(i, k, 9) && number(i, k, 0).abs() > allowed(i)).map(move |k| (i, k));
    // The update run explains every such draw of every combination.
    let missed: Vec<(usize, usize)> = if std::env::var("UPDATE_C50").is_ok() {
        (0..w.combos.len()).flat_map(missed_by).collect()
    } else {
        missed_by(ONBOARD_MODEL_COMBO).take(ONBOARD_DRAWS_RECHECKED).collect()
    };
    assert!(!missed.is_empty(), "no draw to explain");
    let with_truth = in_parallel(&missed, |&(i, k)| {
        let (ship, start, air) = w.dispersed(&w.combos[i].ship, &all[k], 1.0);
        fly(&Setup { onboard: &air, ..w.setup() }, &ship, &ship, start, &air, Bank::Guided).miss
    });
    let mut unexplained = 0;
    for (&(i, k), miss) in missed.iter().zip(&with_truth) {
        let c = &w.combos[i];
        println!("C50 α {}°, {:.1} t, draw {k}: miss {:+.0} m, with the draw's own density and aerodynamics on board {miss:+.1} m (allowed {:.0} m)", c.alpha, c.mass / 1e3, number(i, k, 0), allowed(i));
        unexplained += usize::from(miss.abs() >= allowed(i));
    }
    println!("C50: {} draws within reach miss by more than one period; {unexplained} of them not because of the onboard model", missed.len());
    assert_eq!(unexplained, 0, "another cause must be found");
}

#[test]
fn c50_highest_dynamic_pressure_is_no_numerical_artefact() {
    let w = World::load();
    let r = report();
    let top = &r["highest_dynamic_pressure"];
    let number = |k: &str| top[k].as_f64().unwrap();
    let c = w.combos.iter().find(|c| c.alpha == number("angle_of_attack_deg") && (c.mass - number("entry_mass_kg")).abs() < 1.0).unwrap();
    let k = top["draw"].as_u64().unwrap() as usize;
    let d = &draws(r["seed"].as_u64().unwrap(), k + 1)[k];
    let (ship, start, air) = w.dispersed(&c.ship, d, 1.0);
    let (_, model) = entry_atm::atmospheres("flight10");
    let direct = Dispersed { truth: &model, rows: &w.rows, sigmas: air.sigmas };
    let fine = fly(&Setup { steps: 2 * STEPS_PER_PERIOD, ..w.setup() }, &c.ship, &ship, start, &direct, Bank::Guided);
    let change = fine.q_max / number("peak_q_Pa") - 1.0;
    println!("C50 highest dynamic pressure: α {}°, {:.1} t, draw {k} (density {:+.2}σ, angle {:+.2}σ, speed {:+.2}σ): {:.1} kPa at {:.1} km, bank {}°; half step and no table: {:+.3} %", c.alpha, c.mass / 1e3, d.density, d.fpa, d.speed, number("peak_q_Pa") / 1e3, number("height_m") / 1e3, number("bank_deg"), change * 100.0);
    assert!(change.abs() < Q_LIMIT);
}
