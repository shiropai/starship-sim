//! C111 (ruling 148, sections 3, 4 and 6): the limits on the command in the flights of
//! Starship, and the check of the chosen gains that follows the flights of stage 1.
//! Pass, fixed before running:
//!  1. with a gust from the side, near the ground and at 9 km, on all four paths, the
//!     direction that is told moves by no more than 0.02 deg in a cycle from the pad to
//!     hot staging;
//!  2. counterexamples: without the limits it does at the start of the turn; with the
//!     limits on the start of the turn only it does later, where the command changes to
//!     the direction of flight;
//!  3. without the limits, with the roll steered as it was before ruling 156 and the winds
//!     of before ruling 151 (0 above 1 hPa), a flight of stage 1 of run 53055817726 comes out as it did, bit
//!     for bit (`the_rows_from_before_the_limits`, ignored: every row of a list of cases);
//!  4. the turn that is solved with the limits meets the wanted path within 0.001 deg in
//!     steps of the flight computer;
//!  5. the check of the gains takes the four flights longest at the rate limit in each of
//!     the 24 cells of the four inputs, each once with every factor; the 20 flights that
//!     failed it in run 53132572598 once more; all of them with other constants of the
//!     limiters and with slower actuators (ruling 153, section 4, and 154, section 5);
//!  6. (ruling 154) one of the flights that failed check 5 in run 53132572598, number 12708
//!     with the gust from 8 km and the gains × 1.413, does not pass without the limiters
//!     with phase compensation and passes with them; with the gains as chosen it passes
//!     both ways.
//! `write_the_check_of_the_gains` (ignored) flies check 5: after stage 1, never before.
//! NOT covered: whether stage 1 passes.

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

use ascent_cases::Inputs;
use ascent_formal_plan::{Formal, CHOSEN};
use ascent_rows::{passed, try_again, try_rows, Plan};
use ascent_turns::DAY;
use ascent_wind::{gust, Wind};
use nalgebra::{Vector2, Vector3};
use serde_json::{json, Value};
use starship_core::mission::attitude_flight::AttitudeFlight;
use starship_core::mission::gravity_turn::try_to_cutoff;

const WIND: Wind = Wind::Day(DAY);
/// Largest change of the command in a cycle [deg], and room for rounding.
const MOST: f64 = 0.02 * (1.0 + 1e-9);
/// The command has arrived where it is wanted [deg].
const ARRIVED: f64 = 1e-6;

/// The same four paths: bits 2 and 3 of a base case are thrust and Ship.
const PATHS: [usize; 4] = [0, 4, 8, 12];

fn angle(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b)).to_degrees()
}

/// Time [s], direction told and direction wanted in every cycle, in a gust from `bottom` [m] on.
fn commands(plan: &Formal, base: usize, bottom: f64) -> Vec<[(f64, Vector3<f64>); 2]> {
    let towards = plan.airs().towards(WIND, bottom);
    let setup = plan.setup(base, WIND, towards, vec![gust(bottom, 300.0, booster_stage::ground_height(), towards)], false);
    let mut flight = AttitudeFlight::try_new(setup, plan.propellant(base)).unwrap();
    std::iter::from_fn(|| flight.try_cycle_step().unwrap()).map(|c| [(c.t, c.told), (c.t, c.wanted)]).collect()
}

/// When the command moved by more than is allowed [s], and the largest move [deg].
fn jumps(told: &[(f64, Vector3<f64>)]) -> (Vec<f64>, f64) {
    let moves = || told.windows(2).map(|w| (w[1].0, angle(&w[0].1, &w[1].1)));
    (moves().filter(|m| m.1 > MOST).map(|m| m.0).collect(), moves().map(|m| m.1).fold(0.0, f64::max))
}

#[test]
fn in_side_wind_the_command_never_jumps() {
    let (limited, free) = (Formal::try_load().unwrap(), Formal::try_with(Inputs::load().without_command_limits(), CHOSEN).unwrap());
    let mut later = 0;
    for (base, bottom) in PATHS.into_iter().flat_map(|b| [(b, 0.0), (b + 2, 9_000.0)]) {
        let flown = commands(&limited, base, bottom);
        let only = |which: usize, c: &[[(f64, Vector3<f64>); 2]]| c.iter().map(|x| x[which]).collect::<Vec<_>>();
        let (times, most) = jumps(&only(0, &flown));
        assert!(times.is_empty(), "case {base}, gust {bottom} m: {most} deg at {times:?}");
        let (times, most_free) = jumps(&only(0, &commands(&free, base, bottom)));
        assert!(times[0] < 8.0 && most_free > 0.5, "the check does not see the start of the turn: {times:?}");
        // the limits on the start of the turn only
        let turn = flown.iter().position(|[told, wanted]| angle(&told.1, &wanted.1) > ARRIVED).unwrap();
        let there = turn + flown[turn..].iter().position(|[told, wanted]| angle(&told.1, &wanted.1) < ARRIVED).unwrap();
        let partly = [only(0, &flown[..there]), only(1, &flown[there..])].concat();
        let (times, most_partly) = jumps(&partly);
        println!("case {base}, gust {bottom} m: limited {most:.5} deg, free {most_free:.2}, at the turn only {most_partly:.2} at {:?}", times.first());
        later += usize::from(times.first().is_some_and(|t| *t > flown[there][0].0) && most_partly > 0.1);
    }
    assert!(later == 8, "the check does not see the second jump: {later}");
}

/// Base case 2 in the gust from 12 and from 13 km, run 53055817726.
#[test]
fn without_the_limits_a_flight_is_what_it_was() {
    let free = Formal::try_with(Inputs::load().without_command_limits().with_the_middle_roll_inertia(), CHOSEN).unwrap().with_winds_to_1_hpa();
    let old = [
        (12_000.0, [1272.2909816946842, 26.106310872391806, 0.8150335263009245, 204020.52915693822, 250290.3865398853, 0.008630643724945803]),
        (13_000.0, [1027.2889840597786, 20.745523817516048, 0.8151592228975338, 191554.3399913346, 250298.30282226973, 0.008633098467056528]),
    ];
    for (bottom, wanted) in old {
        let row = json!({ "base": 2, "tail": false, "gust_base_m": bottom, "thickness_m": 300.0 });
        let again = try_again(&free, &row, WIND, &|_| ()).unwrap();
        let keys = ["aside_of_without_wind_m", "aside_speed_m_s", "deflection_share", "largest_q_alpha_pa_deg", "ship_mass_kg", "last_error_rad"];
        assert_eq!(keys.map(|k| again["result"][k].as_f64().unwrap()), wanted);
    }
}

#[test]
fn the_compensation_saves_a_flight_at_the_rate_limit() {
    let row = json!({ "base": 12_708, "tail": false, "gust_base_m": 8_000.0, "thickness_m": 300.0 });
    let fly = |plan: &Formal, factor: f64| {
        let again = try_again(plan, &row, WIND, &|s| s.law.gain_factor = Vector2::repeat(factor)).unwrap();
        println!("gains × {factor}: {}", again["result"]);
        passed(&again)
    };
    let with = Formal::try_load().unwrap();
    let without = with.with_engines(Inputs::load().with_compensation(None));
    assert_eq!([fly(&without, 1.0), fly(&without, 1.413)], [true, false]);
    assert_eq!([fly(&with, 1.0), fly(&with, 1.413)], [true, true]);
}

fn text(k: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"))
}

fn read_rows() -> Vec<Value> {
    std::fs::read_to_string(text("C111_ROWS")).unwrap().lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// New rows have both, those of run 53055817726 neither (review 2027-01-02-n, section 2).
const COLUMNS_OF_RULING_156: [&str; 2] = ["roll_at_rate_limit_s", "swing_rate_share"];

/// `row` without the columns that were not there before ruling 148.
fn as_before(row: &Value) -> Value {
    let mut row = row.clone();
    if let Some(r) = row.get_mut("result").and_then(Value::as_object_mut) {
        r.remove("both_stops");
        r.remove("at_rate_limit_s");
        r.remove("reach_share");
        r.remove("alpha_above_1_kpa_deg_mach");
        for name in COLUMNS_OF_RULING_156 {
            assert!(r.remove(name).is_some(), "{name} is missing");
        }
        if r["verdict"] == "BothStops" {
            r.insert("verdict".into(), "Passed".into());
        }
    }
    row
}

/// C111_ROWS: the joined rows of run 53055817726; every 331st base case. Every row there
/// is now was there, the same; a gust that is not flown any more is one of the others that
/// are flown only when the first four passed (method, section 5.2), where one of those
/// four now fails for being at both stops.
#[test]
#[ignore]
fn the_rows_from_before_the_limits() {
    let rows = read_rows();
    assert!(rows.iter().all(|r| COLUMNS_OF_RULING_156.iter().all(|name| r["result"].get(name).is_none())));
    let bases: Vec<usize> = (0..18_432).step_by(331).collect();
    std::thread::scope(|s| {
        for part in bases.chunks(bases.len().div_ceil(8)) {
            let rows = &rows;
            s.spawn(move || {
                let free = Formal::try_with(Inputs::load().without_command_limits().with_the_middle_roll_inertia(), CHOSEN).unwrap().with_winds_to_1_hpa();
                for base in part {
                    let old: Vec<&Value> = rows.iter().filter(|r| r["base"] == *base).collect();
                    let new = try_rows(&free, *base, &[WIND]).unwrap();
                    let stopped = new.iter().filter(|r| r["result"]["verdict"] == "BothStops").count();
                    let fewer = new.len() < old.len();
                    for row in &new {
                        let mut row = as_before(row);
                        if fewer && row["extended"] == false {
                            row["extended"] = true.into();
                        }
                        assert!(old.contains(&&row), "case {base}: {row}");
                    }
                    assert!(new.len() == old.len() || fewer && stopped > 0, "case {base}: {} rows, {} before", new.len(), old.len());
                    println!("case {base}: {} of {} rows, {stopped} at both stops", new.len(), old.len());
                }
            });
        }
    });
    println!("{} cases", bases.len());
}

/// The turn of each throttle law and Ship, flown in steps of the flight computer.
#[test]
fn the_solved_turn_meets_the_path() {
    let plan = Formal::try_load().unwrap();
    let f7 = booster_stage::flight7();
    let wanted = f7.pitch.eval(&[f7.cutoff_speed]).unwrap();
    for base in PATHS {
        let setup = plan.setup(base, Wind::None, plan.airs().towards(Wind::None, 0.0), Vec::new(), false);
        let at = |dt: f64| (try_to_cutoff(&setup, plan.propellant(base), dt).unwrap().unwrap().flight_path - wanted).to_degrees();
        println!("case {base}: {:?}, path {:.1e} deg from the wanted, {:.3} in steps of 0.1 s", setup.reference, at(CHOSEN.period), at(0.1));
        assert!(at(CHOSEN.period).abs() < 1e-3);
    }
}

/// Factors on both gains, 3 dB down and up (ruling 148, section 4).
const FACTORS: [f64; 2] = [0.708, 1.413];
/// The four inputs of the base cases, and how many flights of each of their cells.
const FOUR: [&str; 4] = ["fast_actuator", "full_thrust", "mass", "ship_dry_kg"];
const OF_EACH: usize = 4;

/// Of each cell of the four inputs the flights that were longest at the rate limit, the
/// earlier row when equal.
fn longest_at_the_rate_limit(rows: &[Value]) -> Vec<(String, Vec<&Value>)> {
    largest_of_each(rows, "at_rate_limit_s")
}

/// The same with the largest angle of one engine, all three axes together (ruling 156,
/// section 4, item 5).
fn nearest_to_the_angle_limit(rows: &[Value]) -> Vec<(String, Vec<&Value>)> {
    largest_of_each(rows, "reach_share")
}

fn largest_of_each<'a>(rows: &'a [Value], what: &str) -> Vec<(String, Vec<&'a Value>)> {
    let cell = |case: &Value| FOUR.map(|k| case[k].to_string()).join(" ");
    let cell_of: std::collections::BTreeMap<u64, String> = rows.iter().filter(|r| r["case"].is_object()).map(|r| (r["base"].as_u64().unwrap(), cell(&r["case"]))).collect();
    let mut cells = std::collections::BTreeMap::<String, Vec<&Value>>::new();
    for row in rows.iter().filter(|r| r["result"].is_object()) {
        cells.entry(cell_of[&row["base"].as_u64().unwrap()].clone()).or_default().push(row);
    }
    let size = |r: &Value| r["result"][what].as_f64().unwrap();
    cells.into_iter().map(|(name, mut all)| {
        all.sort_by(|a, b| size(b).total_cmp(&size(a)));
        all.truncate(OF_EACH);
        (name, all)
    }).collect()
}

/// The flights that did not pass with the gains × 1.413 in run 53132572598, without the
/// limiters of the engines: base case and bottom of the gust [m]. All 300 m thick, with the
/// slender-body term at the nose (ruling 153, section 4).
const FAILED_BEFORE: [(u64, f64); 20] = [
    (10_400, 7e3), (10_408, 7e3), (10_409, 7e3), (10_412, 7e3), (10_413, 7e3), (12_672, 7e3), (12_704, 7e3), (12_705, 7e3), (12_712, 7e3), (12_713, 7e3),
    (12_716, 7e3), (12_717, 7e3), (12_708, 8e3), (12_709, 8e3), (12_804, 8e3), (12_836, 8e3), (12_837, 8e3), (12_900, 8e3), (13_028, 8e3), (13_092, 8e3),
];
/// Share of the rate the flight computer believes that the slower actuators have.
const SLOWER: f64 = 0.9;

/// One way to fly the flights of the check again.
struct Way {
    name: &'static str,
    plan: Formal,
    /// Factors on the gains for the flights longest at the rate limit, for those of
    /// `FAILED_BEFORE` and for those nearest to the angle limit.
    factors: [&'static [f64]; 3],
    /// Factors with which every flight has to pass; the others are listed only.
    must_pass: &'static [f64],
}

/// Ruling 153, section 4, items 2 to 4, with the constants of ruling 154, section 5, and
/// ruling 156, section 4, item 5.
fn ways() -> Vec<Way> {
    let inputs = Inputs::load;
    let [gain, time] = ["compensation_gain", "compensation_time"].map(|k| inputs().number(k));
    let high = &FACTORS[1..];
    let chosen = Formal::try_load().unwrap();
    let other = |name, pair: [f64; 2]| (name, inputs().with_compensation(Some(pair)), [high, high, &[]], high);
    [
        ("as chosen", inputs(), [&FACTORS[..], high, &FACTORS[..]], &FACTORS[..]),
        other("gain 5", [5.0, time]),
        other("gain 10", [10.0, time]),
        other("time 0.5 s", [gain, 0.5]),
        other("time 2 s", [gain, 2.0]),
        ("actuators 10 % slower", inputs().with_real_rate(SLOWER), [&[1.0, 1.413], &[1.0, 1.413], &[]], &[1.0]),
    ]
    .map(|(name, inputs, factors, must_pass)| Way { name, plan: chosen.with_engines(inputs), factors, must_pass })
    .into()
}

fn with_gains(plan: &dyn Plan, row: &Value, factor: f64) -> Value {
    let again = try_again(plan, row, WIND, &|s| s.law.gain_factor = Vector2::repeat(factor)).unwrap();
    json!({ "factor": factor, "at_rate_limit_s_before": row["result"]["at_rate_limit_s"], "reach_share_before": row["result"]["reach_share"], "flight": again, "passed": passed(&again) })
}

/// Every flight of the check: the way, the group, the row and the factor on the gains.
fn checks<'a>(ways: &'a [Way], longest: &'a [(String, Vec<&'a Value>)], before: &'a [Value], nearest: &'a [(String, Vec<&'a Value>)]) -> Vec<(&'a Way, &'a str, &'a Value, f64)> {
    let of_cells = |group: usize, cells: &'a [(String, Vec<&'a Value>)]| cells.iter().flat_map(move |(cell, all)| all.iter().map(move |r| (group, cell.as_str(), *r)));
    let rows = || of_cells(0, longest).chain(before.iter().map(|r| (1, "failed before", r))).chain(of_cells(2, nearest));
    ways.iter().flat_map(|way| rows().flat_map(move |(group, cell, row)| way.factors[group].iter().map(move |f| (way, cell, row, *f)))).collect()
}

fn failed_before() -> Vec<Value> {
    FAILED_BEFORE.map(|(base, bottom)| json!({ "base": base, "tail": false, "gust_base_m": bottom, "thickness_m": 300.0 })).into()
}

#[test]
fn four_flights_of_every_cell_are_taken() {
    let case = |base: u64| json!({ "fast_actuator": base & 1 == 1, "full_thrust": false, "mass": "High", "ship_dry_kg": 1.0 });
    let row = |base: u64, time: f64, place: u64| json!({ "base": base, "place": place, "result": { "at_rate_limit_s": time } });
    let mut rows: Vec<Value> = (0..4).map(|b| json!({ "base": b, "case": case(b), "result": { "at_rate_limit_s": 0.0 } })).collect();
    rows.push(json!({ "base": 0, "chosen": [] }));
    rows.extend([(0, 1.0), (2, 5.0), (0, 3.0), (2, 3.0), (0, 2.0), (1, 9.0)].iter().enumerate().map(|(i, (b, t))| row(*b, *t, i as u64)));
    let taken = longest_at_the_rate_limit(&rows);
    // the other choice reads another number
    let near: Vec<Value> = rows.iter().cloned().map(|mut r| {
        if let Some(t) = r["result"]["at_rate_limit_s"].as_f64() {
            r["result"] = json!({ "at_rate_limit_s": 0.0, "reach_share": t });
        }
        r
    }).collect();
    assert_eq!(nearest_to_the_angle_limit(&near)[0].1.iter().map(|r| &r["place"]).collect::<Vec<_>>(), taken[0].1.iter().map(|r| &r["place"]).collect::<Vec<_>>());
    let places = |i: usize| taken[i].1.iter().map(|r| r["place"].as_u64()).collect::<Vec<_>>();
    assert_eq!((taken.len(), places(0), places(1)), (2, vec![Some(1), Some(2), Some(3), Some(4)], vec![Some(5), None, None]));
    let all: std::collections::BTreeSet<String> = {
        let plan = Formal::try_load().unwrap();
        (0..plan.count()).map(|b| FOUR.map(|k| plan.describe(b)[k].to_string()).join(" ")).collect()
    };
    assert_eq!(all.len() * OF_EACH * FACTORS.len(), 192);
}

/// How many flights each way has: 24 cells of 4, the 20 that failed before, and as chosen
/// 24 cells of 4 more.
#[test]
fn the_check_has_every_flight_of_the_ruling() {
    let (ways, before) = (ways(), failed_before());
    let row = json!({ "base": 0 });
    let longest: Vec<(String, Vec<&Value>)> = (0..24).map(|k| (k.to_string(), vec![&row; OF_EACH])).collect();
    let all = checks(&ways, &longest, &before, &longest);
    assert_eq!(all.len(), 1_100);
    let of = |name: &str, must: bool| all.iter().filter(|(w, _, _, f)| w.name == name && w.must_pass.contains(f) == must).count();
    assert_eq!([of("as chosen", true), of("as chosen", false)], [2 * 24 * OF_EACH * 2 + 20, 0]);
    for name in ["gain 5", "gain 10", "time 0.5 s", "time 2 s"] {
        assert_eq!([of(name, true), of(name, false)], [116, 0], "{name}");
    }
    assert_eq!([of("actuators 10 % slower", true), of("actuators 10 % slower", false)], [116, 116]);
    let different: std::collections::BTreeSet<u64> = FAILED_BEFORE.iter().map(|f| f.0).collect();
    assert_eq!(different.len(), 20);
    // the real actuators are slower, and the flight computer does not know it
    let setup = |w: &Way| w.plan.setup(0, WIND, 0.0, Vec::new(), false);
    let [chosen, slower] = [setup(&ways[0]), setup(&ways[5])];
    let rate = |s: &starship_core::mission::attitude_flight::Setup| (s.truth.gimbal.actuator.rate_limit, s.compensation.unwrap().rate);
    assert_eq!((rate(&chosen).0, rate(&slower)), (rate(&chosen).1, (SLOWER * rate(&chosen).0, rate(&chosen).0)));
}

/// C111_ROWS: the joined rows of stage 1 with the limits. C111_OUT: a new file, with 1,100
/// flights; one that did not pass where it has to stops the work.
#[test]
#[ignore]
fn write_the_check_of_the_gains() {
    let (rows, ways, before) = (read_rows(), ways(), failed_before());
    let (longest, nearest) = (longest_at_the_rate_limit(&rows), nearest_to_the_angle_limit(&rows));
    let taken = checks(&ways, &longest, &before, &nearest);
    assert_eq!(taken.len(), 1_100);
    let threads = std::thread::available_parallelism().unwrap().get();
    let out: Vec<Value> = std::thread::scope(|s| {
        let parts: Vec<_> = taken.chunks(taken.len().div_ceil(threads)).map(|part| s.spawn(move || {
            part.iter().map(|(way, cell, row, f)| json!({ "way": way.name, "must_pass": way.must_pass.contains(f), "cell": cell, "again": with_gains(&way.plan, row, *f) })).collect::<Vec<_>>()
        })).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    let count = |must: bool| out.iter().filter(|o| o["must_pass"] == must && o["again"]["passed"] == false).count();
    println!("{} flights; did not pass: {} that have to, {} that are listed only", out.len(), count(true), count(false));
    std::fs::File::create_new(text("C111_OUT")).and_then(|f| serde_json::to_writer_pretty(f, &out).map_err(Into::into)).unwrap();
}
