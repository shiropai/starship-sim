//! C111 part 8: the program that flies the cases in shares and writes the rows
//! (docs/findings/C111_ascent_control_method.md, section 5.2; ruling 103).
//!
//! Pass (fixed before the first run), made-up stack only:
//!  1. shares of any number hold every base case exactly once;
//!  2. every base case gives one row without wind, one with the choice and four
//!     with a gust, one more for each flight that passes 90 deg, and each verdict is one of the known ones;
//!  3. flying the same base case twice gives the same bytes;
//!  4. the formal plan flies with the chosen gains, 0.23 Hz and 1.0, and 18,432 cases;
//!  5. one share and four shares give the same rows, byte for byte.
//! Joining the files is checked by C111_shards.test.ts. `write_a_share` (ignored) is what the workflow calls.
//! NOT covered: Starship; linear margins (D-116).

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_formal_plan.rs"]
mod ascent_formal_plan;
#[path = "../support/ascent_made_up_plan.rs"]
mod ascent_made_up_plan;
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
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_formal_plan::Formal;
use ascent_made_up_plan::MadeUp;
use ascent_rows::{passed, score, share_of, try_held_side, try_rows, Plan};
use ascent_wind::Wind;

/// Stage 1: no wind, and the day of Flight 7.
const WINDS: [Wind; 1] = [Wind::Day(ascent_turns::DAY)];

#[test]
fn shares_hold_every_case_once() {
    for shares in [1, 3, 4, 20] {
        let mut all: Vec<usize> = (0..shares).flat_map(|s| share_of(50, s, shares)).collect();
        all.sort_unstable();
        assert_eq!(all, (0..50).collect::<Vec<_>>());
    }
}

#[test]
fn rows_are_complete_and_repeatable() {
    let plan = MadeUp::load();
    let rows = try_rows(&plan, 3, &WINDS).unwrap();
    assert_eq!(rows.len(), 6);
    // base case 9 tumbles: past 90 deg every flight has a second one
    let tumbling = try_rows(&plan, 9, &WINDS).unwrap();
    let past = |tail: bool| tumbling.iter().filter(|r| r["tail"] == tail && (tail || r["result"]["largest_alpha_deg"].as_f64().unwrap() > 90.0)).count();
    assert!(past(true) > 0 && past(true) == past(false));
    assert_eq!((&rows[0]["wind"], rows[1]["chosen"].as_array().unwrap().len()), (&"W0".into(), 4));
    for r in rows.iter().filter(|r| r.get("result").is_some()) {
        let verdict = r["result"]["verdict"].as_str().unwrap();
        assert!(["Passed", "TrimExhausted", "OutsideTables", "HitGround", "OutOfPropellant", "NoOrbit"].contains(&verdict), "{verdict}");
    }
    let kg = |r: &serde_json::Value, k: &str| r["result"][k].as_f64().unwrap();
    assert_eq!(kg(&rows[0], "propellant_left_kg"), kg(&rows[0], "ship_mass_kg") - plan.ship()[0]);
    assert!(rows[0]["result"]["less_than_without_wind_kg"].is_null());
    assert_eq!(kg(&rows[2], "less_than_without_wind_kg"), kg(&rows[0], "ship_mass_kg") - kg(&rows[2], "ship_mass_kg"));
    // aside of the flight without wind: from there on, across its direction
    assert!(rows[0]["result"]["aside_of_without_wind_m"].is_null());
    assert!(kg(&rows[2], "aside_of_without_wind_m") > 0.0 && kg(&rows[2], "aside_speed_m_s") > 0.0);
    // the same flight again from its row (ruling 137)
    let again = try_held_side(&plan, &rows[2], WINDS[0], None).unwrap();
    for k in ["aside_of_without_wind_m", "aside_speed_m_s", "largest_alpha_deg", "offset_side_changes"] {
        assert_eq!(again["result"][k], rows[2]["result"][k], "{k}");
    }
    let text = |rows: &[serde_json::Value]| rows.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(text(&rows), text(&try_rows(&plan, 3, &WINDS).unwrap()));
}

#[test]
fn formal_plan_has_the_chosen_gains() {
    let plan = Formal::try_load().unwrap();
    assert_eq!(plan.count(), 18_432);
    for base in [0, 9_215, 18_431] {
        let law = plan.setup(base, Wind::None, 0.0, Vec::new(), false).law;
        assert!((law.omega / std::f64::consts::TAU - 0.23).abs() < 1e-15 && law.zeta == 1.0 && law.load_relief == 0.0, "{law:?}");
        assert!(law.gain_factor.x == 1.0 && law.gain_factor.y == 1.0 && law.period == 0.02);
    }
}

/// (base case, its rows as text) of one share, by base case, on all cores. The
/// engine table counts its calls and cannot be shared, so every thread loads a
/// plan of its own.
fn fly_share(load: &(dyn Fn() -> Box<dyn Plan> + Sync), share: usize, shares: usize) -> Vec<(usize, String)> {
    let bases = share_of(load().count(), share, shares);
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(bases.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::with_capacity(bases.len()));
    let work = || {
        let plan = load();
        while let Some(base) = bases.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let rows = try_rows(plan.as_ref(), *base, &WINDS).unwrap_or_else(|e| panic!("base case {base}: {e:?}"));
            let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
            done.lock().unwrap().push((*base, text));
        }
    };
    std::thread::scope(|scope| (0..threads).for_each(|_| drop(scope.spawn(work))));
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done
}

#[test]
fn one_share_and_four_shares_give_the_same_rows() {
    let load = || -> Box<dyn Plan> { Box::new(MadeUp::load()) };
    let mut four: Vec<(usize, String)> = (0..4).flat_map(|i| fly_share(&load, i, 4)).collect();
    four.sort_by_key(|d| d.0);
    assert_eq!(four.len(), MadeUp::load().count());
    assert!(fly_share(&load, 0, 1) == four, "the rows differ");
}

/// C111_PLAN (made-up or formal), C111_SHARE, C111_SHARES, C111_OUT.
#[test]
#[ignore]
fn write_a_share() {
    let text = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let number = |k: &str| text(k).parse::<usize>().unwrap_or_else(|_| panic!("{k} is not a number"));
    let (share, shares, name) = (number("C111_SHARE"), number("C111_SHARES"), text("C111_PLAN"));
    assert!(share < shares, "share {share} of {shares}");
    let load = || -> Box<dyn Plan> {
        match name.as_str() {
            "made-up" => Box::new(MadeUp::load()),
            "formal" => Box::new(Formal::try_load().unwrap()),
            other => panic!("unknown plan {other}"),
        }
    };
    let rows: String = fly_share(&load, share, shares).into_iter().map(|d| d.1).collect();
    let plan = load();
    let head = serde_json::json!({ "plan": plan.name(), "stage": 1, "count": plan.count(), "share": share, "shares": shares });
    std::fs::write(text("C111_OUT"), format!("{head}\n{rows}")).unwrap();
}

/// Of the rows of stage 1 in C111_ROWS, the flight that passed and went farthest aside
/// and the one whose offset changed its side most often, each flown again as it was and
/// with the offset held on either side (ruling 133, section 7). C111_OUT: a new file.
#[test]
#[ignore]
fn write_the_held_sides() {
    let text = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let rows: Vec<serde_json::Value> = std::fs::read_to_string(text("C111_ROWS")).unwrap().lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect();
    let plan = Formal::try_load().unwrap();
    let out: Vec<serde_json::Value> = ["aside_of_without_wind_m", "offset_side_changes"].iter().flat_map(|name| {
        let in_gusts = rows.iter().filter(|r| r.get("result").is_some() && r.get("gust_base_m").is_some() && passed(r));
        let worst = in_gusts.max_by(|a, b| score(a, name).total_cmp(&score(b, name))).expect("no flight passed");
        let flown = [None, Some(1.0), Some(-1.0)].map(|side| try_held_side(&plan, worst, WINDS[0], side).unwrap());
        for k in ["aside_of_without_wind_m", "offset_side_changes", "largest_alpha_deg"] {
            assert_eq!(flown[0]["result"][k], worst["result"][k], "{k}: not the flight of the row");
        }
        flown.map(|f| serde_json::json!({ "largest": name, "flight": f }))
    }).collect();
    std::fs::File::create_new(text("C111_OUT")).and_then(|f| serde_json::to_writer_pretty(f, &out).map_err(Into::into)).unwrap();
}
