//! C50 — Ship entry guidance: nominal and Monte Carlo (spec §13.6), Block 2,
//! with the entry of Flight 10. 待補依據. The spec's criteria are: flip miss
//! inside the range the catch can still correct (needs C136), heat flux not
//! above the derived limit, dynamic pressure only once a limit has a source.
//! No input may be chosen from this table (rulings 33 and 36).
//!
//! 18 combinations: the six Block 2 entry masses (dry mass at the lower end,
//! the DLR V2 model and the upper end, each with the header-tank propellant and
//! with or without the upper case left in the main tanks) at the three angles
//! of attack the attitude icon allows (64°, 28°, 38°; ruling 16).
//!
//! Model (rulings 36 and 37): `entry3d` with J2 and the Earth's rotation,
//! heights above the WGS84 ellipsoid; entry state, position, target range and
//! flip altitude all from Flight 10. The landing point was used for the entry
//! position, so it validates nothing here. Lift is banked to one side only.
//!
//! Reach (written before the runs, ruling 36 §4.4): each combination is flown
//! at bank 0° and 90°. Where the target lies between the two ranges the checks
//! below apply unchanged. Where it does not, the combination is reported as
//! "this model does not reach it" with the shortfall, checks 1, 2 and 4 do not
//! apply, heat and dynamic pressure are still reported, and it does not count
//! as passed. It is no reason to exclude that angle or mass: the model has one
//! angle of attack and one drag coefficient for the whole flight.
//!
//! Pass:
//!  1. every undisturbed flight, guidance re-solved every 2 s, misses the flip
//!     point by less than the ground distance flown in one guidance period
//!     (horizontal speed at the flip × 2 s, from that flight);
//!  2. the same flight with the bank angle fixed at 0° misses by more than
//!     that, so check 1 can fail;
//!  3. at one angle of attack, among the combinations within reach, a heavier
//!     Ship has a higher undisturbed peak dynamic pressure and peak heat flux;
//!  4. feedback matters (ruling 33 §7, as amended by ruling 38 after the first
//!     run): a draw is within reach if the target lies between the ranges it
//!     flies at bank 90° and 0° with its own dispersions; that is decided
//!     without looking at the guidance. Among those draws the first command
//!     held misses by more than the allowance of check 1 at worst, and guidance
//!     re-solved has the smaller worst miss. In a draw out of reach guidance
//!     must not miss by more than the held command plus the allowance. Fewer
//!     than 30 draws within reach: not judged, does not count as passed. Draws
//!     out of reach are counted at the top of the report, stay in the heat and
//!     dynamic pressure results, and count as "not arrived" when C50's flip
//!     miss is judged later (C136). The supporting checks and the two broken
//!     guidances that must fail are in C50_feedback.rs;
//!  5. data/reports/c50_entry_heat.json equals the values computed here. The
//!     full run (UPDATE_C50=1, about 30 minutes on 12 cores) writes all 100
//!     draws; the normal run flies every combination undisturbed, one of its
//!     seven sensitivities (a different one from combination to combination)
//!     and the first 5 draws again, compares them one by one, and recomputes
//!     every summary from the stored draws.
//! The original check 4 compared the worst misses of all draws. It failed for
//! 6 of the 17 combinations within reach (seed 50) and was met by 2 more only
//! through rounding, because the worst draw could not reach the target under
//! any command. That result stays in the
//! report. The amended check is judged on new draws only (seeds 51 and 52, each
//! fixed before its run).
//! Heat flux (ruling 39, written before the run with seed 52): the windward
//! line of the barrel is a swept cylinder (TP-2914, C76 part 2; radius half the
//! diameter, sweep 90° − angle of attack, cold wall). Each peak is classified
//! against limits.heat_flux_tps (358 kW/m², analog, C76) with decision 0009's
//! error range (0.60 to 1.45, ruling 48; the run was made with ±25 % and the
//! stored peaks were judged again), for every combination and draw; the verdict of a
//! combination is the worse of the two bank sides (ruling 38). The earlier
//! model, the barrel as a sphere of 4.5 m, stays beside it for comparison and
//! no longer decides. NOT JUDGED HERE: the stagnation point of the nose (radius
//! from an unofficial photo estimate), see C50_nose_stagnation.rs: the data
//! cannot decide and the heat flux criterion is not passed, whatever the
//! barrel gives. LAMINAR ONLY (ruling 41): "below" means
//! the laminar barrel is below; turbulent heating is in
//! C50_barrel_turbulent.rs (the data cannot decide). The ratio of the two models depends on
//! the angle of attack only (0.62 at 64°, 0.25 at 28°, 0.36 at 38°), so what
//! the change does to the peaks could be told from the earlier report; it is
//! made because of the geometry and was asked for by ruling 34 before any of
//! these peaks were known.
//!
//! Dispersions: entry angle, speed and aero factors are G-07 rows 13, 14 and
//! 16 (analog), 1 sigma of a normal distribution. The lift factor uses the drag
//! value and has no source of its own, so the draws are repeated with it at 0.
//! Density: C76's height-dependent table applied by `Dispersed` below, one
//! normal number of sigmas per draw; the table ends at 90 km and above that no
//! dispersion is applied (no data). All combinations use the same draws.
//! Atmospheres (C105 part 3, D-39): guidance `NominalAtmosphere`, simulation
//! `TrueAtmosphere`, Flight 10's day; both still use Starbase as the site.
//! Both are tabulated every metre, checked below against the model itself.

#[path = "../support/c95_checks.rs"]
mod c95_checks;
#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
use c95_checks::{check_feedback, heat_verdict, Feedback};
use entry_aero::{height_rate, start_state, Start};
use entry_atm::atmospheres;
use entry_c50::{draws, fly, in_parallel, start, val, Bank, Combo, Draw, Run, Setup, Shifted, World, GUIDANCE_PERIOD};
use serde_json::{json, Value};
use starship_core::gnc::entry::DensityModel;
use starship_core::gnc::entry3d::{ellipsoid_height, try_guidance};
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;

const REPORT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c50_entry_heat.json");
/// First run: 50. Ruling 38 §2.5: the amended check 4 needs new draws, 51.
/// Ruling 39: the swept-cylinder heating is a change of the model, 52.
const SEED: u64 = 52;
/// Draws flown again on every normal run (ruling 36 §4.5).
const RECHECKED_DRAWS: usize = 5;
/// Height error of the whole profile, reported only (ruling 37 §3) [m].
const HEIGHT_OFFSET: f64 = 50.0;
/// Undisturbed flights besides the guided one, reported for every combination.
const SENSITIVITIES: [&str; 7] = ["bank_to_the_other_side", "target_minus_1_sigma", "target_plus_1_sigma", "entry_position_north", "entry_position_south", "heights_plus_50_m", "heights_minus_50_m"];

/// One flight of a combination.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Flight {
    Guided,
    FirstCommandHeld,
    BankZero,
    Sensitivity(usize),
    Draw(usize),
    DrawWithoutLiftDispersion(usize),
    DrawFirstCommandHeld(usize),
}

/// Rounded to 1/`per` and never "-0".
fn tidy(x: f64, per: f64) -> f64 {
    (x * per).round() / per + 0.0
}

const COLUMNS: [&str; 11] = ["guided_miss_m", "first_command_held_miss_m", "peak_q_Pa", "peak_q_without_lift_dispersion_Pa", "sphere_peak_heat_W_m2", "peak_q_height_m", "peak_heat_height_m", "bank_at_peak_q_deg", "range_at_bank_90_m", "range_at_bank_0_m", "barrel_peak_heat_W_m2"];

/// One draw as stored, in the order of `COLUMNS`; `reach` is the ends of the
/// draw's own reach.
fn stored(guided: &Run, no_lift: &Run, held: &Run, reach: [f64; 2]) -> [f64; 11] {
    [tidy(guided.miss, 10.0), tidy(held.miss, 10.0), tidy(guided.q_max, 1.0), tidy(no_lift.q_max, 1.0), tidy(guided.heat_max, 1.0), tidy(guided.q_height, 1.0), tidy(guided.heat_height, 1.0), tidy(guided.q_bank.to_degrees(), 10.0), tidy(reach[0], 1.0), tidy(reach[1], 1.0), tidy(guided.barrel_heat_max, 1.0)]
}

fn within_reach(d: &[f64; 11], target: f64) -> bool {
    d[8] <= target && target <= d[9]
}

/// Summary of the stored draws.
fn summary(table: &[[f64; 11]], target: f64, allowed: f64, heat_limit: f64) -> Value {
    let top = |i: usize| table.iter().map(|d| d[i].abs()).fold(0.0, f64::max);
    let count = |i: usize, k: &str| table.iter().filter(|d| heat_verdict(d[i], heat_limit) == k).count();
    let inside = |i: usize| table.iter().filter(|d| within_reach(d, target)).map(|d| d[i].abs()).fold(0.0, f64::max);
    json!({
        "draws_out_of_own_reach": table.iter().filter(|d| !within_reach(d, target)).count(),
        "draws_within_own_reach_missing_by_more_than_one_period": table.iter().filter(|d| within_reach(d, target) && d[0].abs() > allowed).count(),
        "worst_flip_miss_m": top(0), "worst_flip_miss_first_command_held_m": top(1),
        "worst_flip_miss_within_own_reach_m": inside(0), "worst_flip_miss_first_command_held_within_own_reach_m": inside(1),
        "worst_peak_q_Pa": top(2), "worst_peak_q_without_lift_dispersion_Pa": top(3), "worst_barrel_peak_heat_W_m2": top(10), "worst_sphere_peak_heat_W_m2": top(4), "highest_peak_q_height_m": top(5), "highest_peak_heat_height_m": top(6),
        "barrel_heat_below": count(10, "below"), "barrel_heat_within_band": count(10, "within band"), "barrel_heat_above": count(10, "above"),
        "sphere_heat_below": count(4, "below"), "sphere_heat_within_band": count(4, "within band"), "sphere_heat_above": count(4, "above"),
    })
}

const NOTE: &str = "Written by C50_entry_guidance.rs (UPDATE_C50=1). NOT PASSED: heat flux must not exceed the limit in any case, and the stagnation point of the nose is judged in c50_nose_stagnation.json, where the data cannot decide; a combination this model cannot bring to the target does not count as passed; draws out of their own reach count as not arrived when the flip miss is judged (C136). Verdicts follow the error range of decision 0009 (ruling 48; not a validation): below if peak/0.60 <= limit, above if peak/1.45 > limit, otherwise within band; the run was made with +/-25 % and the stored peaks were judged again. Dynamic pressure and flip miss are values only: neither has a sourced limit. Entry state, position, target range and flip altitude are Flight 10's; the landing point was used for the position and validates nothing. The three angles of attack are the ends of two readings of the attitude icon that cannot be told apart, not measured results. One angle of attack, one drag and one lift coefficient for the whole flight, no bank reversals, cold wall. barrel_*: windward line of the barrel as a swept cylinder (TP-2914, C76 part 2), the values judged; sphere_*: the earlier model, the barrel as a sphere of 4.5 m, for comparison only (ruling 39). The barrel values are LAMINAR ONLY: a verdict 'below' means the laminar barrel is below, not that the barrel passes; turbulent flow is likely at the peak; with it the data cannot decide, see c50_barrel_turbulent.json (rulings 41 to 43). The ratio of the two models depends on the angle of attack only (0.62 at 64 deg, 0.25 at 28 deg, 0.36 at 38 deg), so what the change does to the peaks could be told from the earlier report before this run. Draws within reach that still miss by more than one guidance period do so because the onboard model has the standard atmosphere and nominal aerodynamics (shown in C50_feedback.rs). This table must not be used to choose an angle of attack, a dry mass, a residual or any other input (rulings 33 and 36). The lift dispersion uses the drag value and has no source of its own. No density dispersion above 90 km (no data). Atmosphere site: Starbase stand-in. Seed 52, one run, because the heating model changed; the earlier report (seed 51, sphere only) is in git at bec8847.";
const NOSE: &str = "NOT JUDGED HERE: see c50_nose_stagnation.json, where the data cannot decide (radius from an unofficial photo estimate). The heat flux criterion is not passed on the barrel alone (ruling 39).";
const ORIGINAL_CHECK_4: &str = "The first run (seed 50) used the original check 4: over all draws, guidance re-solved must have a smaller worst miss than the first command held. NOT STRICTLY MET by 8 of the 17 combinations within reach: 64 deg at 110.8, 157.0 and 227.0 t, 28 deg at 227.0, 291.2 and 361.2 t failed, and 38 deg at 291.2 and 361.2 t passed only because the two equal misses were rounded differently. In each the worst draw could not reach the target under any command (C50_feedback.rs repeats those flights). Ruling 38 amended the check; the amended check is judged on new draws only (seed 51, then the draws below).";

#[test]
fn c50_start_state_has_the_measured_height_rate_and_heights_are_geodetic() {
    let e = entry_c50::yaml("entry.yaml");
    let f10 = |k: &str| e["interface_states"]["flight10"][k]["value"].as_f64().unwrap();
    assert_eq!(val(&e, "entry", "interface_speed"), f10("speed"));
    assert_eq!(val(&e, "entry", "interface_fpa"), f10("flight_path_angle"));
    assert_eq!(val(&e, "entry", "interface_altitude"), val(&e, "interface_states", "interface_altitude"));
    let p = start(&e, "position");
    let (rate, measured) = (height_rate(&start_state(&p)), f10("altitude_rate"));
    println!("C50: height rate at the start {rate:.2} m/s, measured {measured} m/s");
    // The stored angle has two decimals: 0.005° × 7,415 m/s = 0.65 m/s.
    assert!((rate - measured).abs() < 0.65);
    let mut worst = 0.0f64;
    for lat in [-28.0f64, -23.0, -10.0, 0.0, 19.0] {
        for h in [700.0, 60_000.0, 121_920.0, 130_000.0] {
            let s = start_state(&Start { lat, h, ..p });
            let g = starship_core::env::earth::ecef_to_geodetic(&s.r).unwrap();
            worst = worst.max((g.h - ellipsoid_height(&s.r)).abs());
        }
    }
    println!("C50: height along the geocentric radius against the geodetic height: {worst:.2} m at most");
    assert!(worst < 1.0);
}

/// The barrel model written out by hand (TP-2914 eq. (41) with D-81's sweep law
/// for a cold wall), and the sweep must be 90° − angle of attack.
#[test]
fn c50_barrel_is_a_swept_cylinder() {
    let w = World::load();
    let (rho, v) = (3.0e-4, 6_500.0f64);
    for alpha in [64.0f64, 28.0, 38.0] {
        let ship = w.combos.iter().find(|c| c.alpha == alpha).unwrap().ship;
        let by_hand = |sweep: f64| 1.29e-4 * (rho / 4.5f64).sqrt() * v.powi(3) * sweep.cos().powf(1.5 - 2.0 * 0.45 * 0.29) * (1.0 - 0.18 * sweep.sin().powi(2));
        let (barrel, right, wrong) = (ship.barrel_heat(rho, v), by_hand((90.0 - alpha).to_radians()), by_hand(alpha.to_radians()));
        let sphere = 0.1113 * (rho * v * v / 101_325.0 / 4.5).sqrt() * 0.5 * v * v;
        println!("C50 α {alpha}°: barrel {:.1} kW/m², as a sphere {:.1}, ratio {:.3}", barrel / 1e3, sphere / 1e3, barrel / sphere);
        assert!((barrel / right - 1.0).abs() < 1e-12, "{barrel} vs {right}");
        assert!((barrel / wrong - 1.0).abs() > 0.1, "the angle of attack taken as the sweep would not be caught");
    }
}

/// Fly one flight of a combination.
fn run(w: &World, c: &Combo, all: &[Draw], f: Flight) -> Run {
    let (set, ship) = (w.setup(), &c.ship);
    let s0 = start_state(&w.entry);
    let plain = |set: &Setup, s, air: &dyn DensityModel, b| fly(set, ship, ship, s, air, b);
    match f {
        Flight::Guided => plain(&set, s0, &w.truth, Bank::Guided),
        Flight::FirstCommandHeld => plain(&set, s0, &w.truth, Bank::FirstCommandHeld),
        Flight::BankZero => plain(&set, s0, &w.truth, Bank::Fixed(0.0)),
        Flight::Sensitivity(k) => {
            let sigma = val(&w.e, "entry", "target_range_sigma");
            let at = |name| start_state(&start(&w.e, name));
            let high = |offset| Shifted { air: &w.truth, offset };
            match SENSITIVITIES[k] {
                "bank_to_the_other_side" => plain(&Setup { side: -1.0, ..set }, s0, &w.truth, Bank::Guided),
                "target_minus_1_sigma" => plain(&Setup { target: w.target - sigma, ..set }, s0, &w.truth, Bank::Guided),
                "target_plus_1_sigma" => plain(&Setup { target: w.target + sigma, ..set }, s0, &w.truth, Bank::Guided),
                "entry_position_north" => plain(&set, at("position_north"), &w.truth, Bank::Guided),
                "entry_position_south" => plain(&set, at("position_south"), &w.truth, Bank::Guided),
                "heights_plus_50_m" => plain(&set, s0, &high(HEIGHT_OFFSET), Bank::Guided),
                "heights_minus_50_m" => plain(&set, s0, &high(-HEIGHT_OFFSET), Bank::Guided),
                other => panic!("{other}"),
            }
        }
        Flight::Draw(k) => w.fly_draw(ship, &all[k], 1.0, Bank::Guided),
        Flight::DrawWithoutLiftDispersion(k) => w.fly_draw(ship, &all[k], 0.0, Bank::Guided),
        Flight::DrawFirstCommandHeld(k) => w.fly_draw(ship, &all[k], 1.0, Bank::FirstCommandHeld),
    }
}

/// Results by combination and flight.
type Flown = HashMap<(usize, Flight), Run>;

/// Every flight this run makes, on all cores.
fn fly_all(w: &World, all: &[Draw], update: bool) -> Flown {
    let mut jobs = Vec::new();
    for i in 0..w.combos.len() {
        jobs.extend([Flight::Guided, Flight::FirstCommandHeld, Flight::BankZero].map(|f| (i, f)));
        jobs.extend((0..SENSITIVITIES.len()).filter(|k| update || *k == i % SENSITIVITIES.len()).map(|k| (i, Flight::Sensitivity(k))));
        jobs.extend((0..all.len()).flat_map(|k| [Flight::Draw(k), Flight::DrawWithoutLiftDispersion(k), Flight::DrawFirstCommandHeld(k)]).map(|f| (i, f)));
    }
    let results = in_parallel(&jobs, |&(i, f)| run(w, &w.combos[i], all, f));
    jobs.into_iter().zip(results).collect()
}

/// Range change when the first command is flown unchanged to the other side or
/// from the ends of the entry track (ruling 37) [m].
fn range_changes(w: &World, c: &Combo) -> Value {
    let (s0, a) = (start_state(&w.entry), &c.ship.aero);
    let set = w.setup();
    let first = try_guidance(&s0, a, 1.0, entry_c50::ENV, w.target, set.h_flip, &w.onboard).unwrap();
    let from = |name: &str| start_state(&start(&w.e, name));
    let main = w.range(&s0, a, first, &w.onboard);
    let change = |x: f64| tidy(x - main, 1.0);
    json!({
        "bank_to_the_other_side": change(w.range(&s0, a, -first, &w.onboard)),
        "entry_position_north": change(w.range(&from("position_north"), a, first, &w.onboard)),
        "entry_position_south": change(w.range(&from("position_south"), a, first, &w.onboard)),
        "one_sigma_of_target": val(&w.e, "entry", "target_range_sigma"),
    })
}

/// The verdicts of a sensitivity flight from its peaks, also when it was read
/// from the report instead of flown.
fn labelled(flight: Value, undisturbed: &str, verdict_of: &impl Fn(f64) -> &'static str) -> Value {
    let of = |k: &str| verdict_of(flight[k].as_f64().unwrap());
    let (barrel, sphere) = (of("barrel_peak_heat_W_m2"), of("sphere_peak_heat_W_m2"));
    let labels = [("barrel_heat_verdict", json!(barrel)), ("barrel_heat_verdict_changed", json!(barrel != undisturbed)), ("sphere_heat_verdict", json!(sphere))];
    let peaks = flight.as_object().unwrap().clone();
    peaks.into_iter().chain(labels.map(|(k, v)| (k.to_string(), v))).collect()
}

/// Report entry of one combination, and the checks it fails.
fn report_case(w: &World, all: &[Draw], flown: &Flown, i: usize, old: Option<&Value>, runs: usize) -> (Value, Vec<String>) {
    let c = &w.combos[i];
    let heat_limit = val(&w.e, "limits", "heat_flux_tps");
    let label = format!("α {}°, {}, main {:.0} kg", c.alpha, c.name, c.main);
    let get = |f: Flight| flown[&(i, f)];
    let reach = [FRAC_PI_2, 0.0].map(|b| w.range(&start_state(&w.entry), &c.ship.aero, b, &w.onboard));
    let within = reach[0] <= w.target && w.target <= reach[1];
    let [nom, held, fixed] = [Flight::Guided, Flight::FirstCommandHeld, Flight::BankZero].map(get);
    let allowed = nom.flip_speed * GUIDANCE_PERIOD;

    let new: Vec<[f64; 11]> = (0..all.len()).map(|k| stored(&get(Flight::Draw(k)), &get(Flight::DrawWithoutLiftDispersion(k)), &get(Flight::DrawFirstCommandHeld(k)), w.reach_of_draw(&c.ship, &all[k]))).collect();
    let table = old.map_or(new.clone(), |o| {
        let whole: Vec<[f64; 11]> = serde_json::from_value(o["draws"].clone()).unwrap();
        assert_eq!(whole.len(), runs, "{label}: number of stored draws");
        for (k, (n, was)) in new.iter().zip(&whole).enumerate() {
            assert_eq!(n, was, "{label}: draw {k} differs from the report");
        }
        whole
    });
    let verdict_of = |heat: f64| heat_verdict(tidy(heat, 1.0), heat_limit);
    let verdict = verdict_of(nom.barrel_heat_max);
    let mut sensitivity: serde_json::Map<String, Value> = SENSITIVITIES
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let v = flown.get(&(i, Flight::Sensitivity(k))).map_or_else(
                || old.unwrap()["sensitivity"][name].clone(),
                |r| json!({ "flip_miss_m": tidy(r.miss, 10.0), "peak_q_Pa": tidy(r.q_max, 1.0), "barrel_peak_heat_W_m2": tidy(r.barrel_heat_max, 1.0), "sphere_peak_heat_W_m2": tidy(r.heat_max, 1.0) }),
            );
            ((*name).to_string(), labelled(v, verdict, &verdict_of))
        })
        .collect();
    let other = |k: &str| sensitivity["bank_to_the_other_side"][k].as_f64().unwrap();
    let (other_barrel, other_sphere) = (other("barrel_peak_heat_W_m2"), other("sphere_peak_heat_W_m2"));
    sensitivity.insert("range_change_without_new_commands_m".into(), range_changes(w, c));

    let sum = summary(&table, w.target, allowed, heat_limit);
    let triples: Vec<(f64, f64, bool)> = table.iter().map(|d| (d[0], d[1], within_reach(d, w.target))).collect();
    let feedback = check_feedback(&triples, allowed);
    let mut problems = Vec::new();
    if within {
        if nom.miss.abs() >= allowed {
            problems.push(format!("check 1: {label}: miss {:.1} m, allowed {allowed:.1} m", nom.miss));
        }
        if fixed.miss.abs() <= allowed {
            problems.push(format!("check 2: {label}: bank 0° misses by only {:.1} m", fixed.miss));
        }
        if let Err(why) = &feedback {
            problems.push(format!("check 4: {label}: {why}"));
        }
    }
    let judged = match (within, &feedback) {
        (false, _) => "not judged: the undisturbed target is out of reach".to_string(),
        (true, Err(why)) => format!("failed: {why}"),
        (true, Ok(Feedback::TooFewDraws(n))) => format!("not judged: only {n} draws within reach"),
        (true, Ok(Feedback::Works { .. })) => "holds".to_string(),
    };
    println!("C50 {label}, {:.1} t: reach {:.0}–{:.0} km, q {:.2} kPa, barrel heat {:.0} kW/m² {verdict}, other side {:.0}, as a sphere {:.0}, check 4 {judged}; {sum}", c.mass / 1e3, reach[0] / 1e3, reach[1] / 1e3, nom.q_max / 1e3, nom.barrel_heat_max / 1e3, other_barrel / 1e3, nom.heat_max / 1e3);
    let row = json!({
        "angle_of_attack_deg": c.alpha, "dry_mass": c.name, "dry_mass_kg": tidy(c.dry, 1.0), "main_tank_residual_kg": c.main, "entry_mass_kg": tidy(c.mass, 1.0),
        "reach": { "bank_90_m": tidy(reach[0], 1.0), "bank_0_m": tidy(reach[1], 1.0), "target_within_reach": within },
        "barrel_heat_verdict_worse_of_both_sides": verdict_of(nom.barrel_heat_max.max(other_barrel)),
        "sphere_heat_verdict_worse_of_both_sides": verdict_of(nom.heat_max.max(other_sphere)),
        "feedback_check": judged,
        "nominal": { "flip_miss_m": tidy(nom.miss, 10.0), "one_guidance_period_m": tidy(allowed, 10.0), "first_command_held_miss_m": tidy(held.miss, 1.0), "bank_0_miss_m": tidy(fixed.miss, 1.0),
            "peak_q_Pa": tidy(nom.q_max, 1.0), "peak_q_height_m": tidy(nom.q_height, 1.0), "barrel_peak_heat_W_m2": tidy(nom.barrel_heat_max, 1.0), "peak_heat_height_m": tidy(nom.heat_height, 1.0), "barrel_heat_verdict": verdict,
            "sphere_peak_heat_W_m2": tidy(nom.heat_max, 1.0), "sphere_heat_verdict": verdict_of(nom.heat_max) },
        "sensitivity": sensitivity,
        "monte_carlo": sum,
        "draws": table,
    });
    (row, problems)
}

/// Check 3: at one angle, among the combinations within reach, peaks grow with mass.
fn peaks_grow_with_mass(rows: &[Value]) -> Vec<String> {
    let reachable: Vec<&Value> = rows.iter().filter(|r| r["reach"]["target_within_reach"] == json!(true)).collect();
    let number = |r: &Value, k: &str| r["nominal"][k].as_f64().unwrap();
    reachable
        .windows(2)
        .filter(|p| p[0]["angle_of_attack_deg"] == p[1]["angle_of_attack_deg"])
        .filter(|p| {
            assert!(p[1]["entry_mass_kg"].as_f64() > p[0]["entry_mass_kg"].as_f64(), "combinations must be in order of mass");
            !["peak_q_Pa", "barrel_peak_heat_W_m2", "sphere_peak_heat_W_m2"].iter().all(|k| number(p[1], k) > number(p[0], k))
        })
        .map(|p| format!("check 3: α {}°, {} kg and {} kg: peak q or heat does not grow with mass", p[0]["angle_of_attack_deg"], p[0]["entry_mass_kg"], p[1]["entry_mass_kg"]))
        .collect()
}

/// The draw with the highest dynamic pressure of all.
fn highest_q(rows: &[Value]) -> Value {
    let all = rows.iter().flat_map(|r| r["draws"].as_array().unwrap().iter().enumerate().map(move |(k, d)| (r, k, d)));
    let (r, k, d) = all.max_by(|a, b| a.2[2].as_f64().unwrap().total_cmp(&b.2[2].as_f64().unwrap())).unwrap();
    json!({ "angle_of_attack_deg": r["angle_of_attack_deg"], "entry_mass_kg": r["entry_mass_kg"], "draw": k, "peak_q_Pa": d[2], "height_m": d[5], "bank_deg": d[7] })
}

#[test]
fn c50_nominal_and_monte_carlo() {
    let update = std::env::var("UPDATE_C50").is_ok();
    let w = World::load();
    assert!(w.e["limits"]["heat_flux"].is_null(), "the unverified 1 MW/m² placeholder must not come back");
    assert!(w.e["limits"]["dynamic_pressure"]["placeholder"].is_null(), "the unsourced 30 kPa must not come back (ruling 33)");
    assert_eq!(w.e["limits"]["heat_flux_tps"]["status"].as_str(), Some("analog"));
    let (guid, _) = atmospheres("flight10");
    for k in 0..1000 {
        let h = 0.5 + 399.0 * f64::from(k);
        let (a, b) = (w.onboard.try_density(h).unwrap(), guid.try_density(h).unwrap());
        assert!((a / b - 1.0).abs() < 1e-5, "density table at {h} m: {a} vs {b}");
    }
    let runs = val(&w.e, "monte_carlo", "runs") as usize;
    let all = draws(SEED, if update { runs } else { RECHECKED_DRAWS });
    let old: Option<Value> = (!update).then(|| serde_json::from_str(&std::fs::read_to_string(REPORT).unwrap()).unwrap());
    let flown = fly_all(&w, &all, update);

    let (rows, problems): (Vec<Value>, Vec<Vec<String>>) = (0..w.combos.len()).map(|i| report_case(&w, &all, &flown, i, old.as_ref().map(|o| &o["cases"][i]), runs)).unzip();
    let problems: Vec<String> = problems.into_iter().flatten().chain(peaks_grow_with_mass(&rows)).collect();
    let name = |r: &Value| format!("{} deg, {:.1} t", r["angle_of_attack_deg"], r["entry_mass_kg"].as_f64().unwrap() / 1e3);
    let out: Vec<String> = rows.iter().filter(|r| r["reach"]["target_within_reach"] == json!(false)).map(name).collect();
    let out_draws: serde_json::Map<String, Value> = rows.iter().map(|r| (name(r), r["monte_carlo"]["draws_out_of_own_reach"].clone())).collect();
    let not_judged: serde_json::Map<String, Value> = rows.iter().filter(|r| r["feedback_check"].as_str().unwrap().starts_with("not judged")).map(|r| (name(r), r["feedback_check"].clone())).collect();
    let doc = json!({
        "title": "C50 Ship entry, Block 2 configuration, entry of Flight 10",
        "combinations_out_of_reach": out, "draws_out_of_own_reach": out_draws, "original_check_4": ORIGINAL_CHECK_4, "failed_checks": problems, "nose_stagnation_point": NOSE, "check_4_not_judged_and_not_passed": not_judged,
        "highest_dynamic_pressure": highest_q(&rows), "note": NOTE,
        "heat_limit_W_m2": val(&w.e, "limits", "heat_flux_tps"), "target_range_m": w.target, "runs_per_case": runs, "seed": SEED, "draw_columns": COLUMNS,
        "cases": rows,
    });
    println!("C50: problems: {problems:?}");
    match old {
        None => std::fs::write(REPORT, report_text(&doc)).unwrap(),
        // The flights flown again equal the stored ones (report_case); only the
        // rule or the text changed.
        Some(_) if std::env::var("REJUDGE_C50").is_ok() => std::fs::write(REPORT, report_text(&doc)).unwrap(),
        Some(o) => assert_eq!(doc, o, "c50_entry_heat.json out of date (UPDATE_C50=1)"),
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The report as text: everything about the whole table first, the
/// combinations last, every array of numbers on one line.
fn report_text(doc: &Value) -> String {
    let mut head = doc.as_object().unwrap().clone();
    let cases = head.remove("cases").unwrap();
    let head = serde_json::to_string_pretty(&head).unwrap();
    compact_numbers(&format!("{},\n  \"cases\": {}\n}}", head.trim_end().trim_end_matches('}').trim_end(), serde_json::to_string_pretty(&cases).unwrap())) + "\n"
}

/// Pretty JSON with every array of numbers on one line.
fn compact_numbers(text: &str) -> String {
    let mut out = String::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        out.push_str(line);
        if line.ends_with('[') && lines.peek().is_some_and(|n| n.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '-')) {
            for inner in lines.by_ref() {
                let t = inner.trim_start();
                out.push_str(t);
                if t.starts_with(']') {
                    break;
                }
                out.push(' ');
            }
        }
        out.push('\n');
    }
    out.trim_end().to_string()
}

#[test]
fn c50_report_text_is_the_same_document() {
    let doc = json!({ "note": "{x}", "seed": 1, "cases": [{ "draws": [[1.0, -2.5], [3.0, 4.0]] }] });
    let text = report_text(&doc);
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), doc);
    assert!(text.find("\"note\"") < text.find("\"cases\"") && text.contains("[1.0, -2.5 ]"));
}
