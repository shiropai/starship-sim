//! C111 (ruling 156, section 4): turning about the long axis. The flight computer steers it
//! with the smaller end of the inertia, where the liquid does not turn with the tank; with
//! the middle of both ends the loop swung at the rate limit of the slow actuators.
//! Pass, fixed before running:
//!  1. the margins of a made-up axis are those of the open loop written out here, within
//!     0.01 dB and 0.05 deg, and the axis driven by commands at 50 Hz dies out 0.3 dB below
//!     its gain margin and grows 0.3 dB above it;
//!  2. the linear axis of Starship is the rate of change of the whole flight, within 1e-6
//!     of each coefficient, with and without the reaction of the engines, at lift-off, in
//!     flight and after the cutoff;
//!  3. every second from lift-off to hot staging, after the cutoff too, for both ends of the
//!     inertia, both actuators, both ends of the reaction of the engines, both throttle laws
//!     and both Ships: 3 dB and 20 deg as flown, 6 dB and 30 deg for the model of the flight
//!     computer, nothing unstable, and with the gain × 0.708, 1 and 1.413 the axis driven by
//!     commands dies out. The smallest margins of every kind are those of `REPORT`, within
//!     0.001 dB and deg (UPDATE_C111_ROLL=1 writes it);
//!  4. flight 12708 without wind: no time with the roll at the rate limit;
//!  5. counterexample: with the middle of both ends 3 and 4 both fail;
//!  6. the factor on the gains acts on the roll too.
//! NOT covered: a rolling moment of the air, for which there are no data; flights in wind.

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_formal_plan.rs"]
mod ascent_formal_plan;
#[path = "../support/ascent_outcome.rs"]
mod ascent_outcome;
#[path = "../support/ascent_rows.rs"]
mod ascent_rows;
#[path = "../support/ascent_sampled.rs"]
mod ascent_sampled;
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

use ascent_cases::{Inputs, MassCase};
use ascent_formal_plan::{base_cases, Formal, CHOSEN};
use ascent_outcome::{blank, Outcome};
use ascent_rows::{try_flown, Plan};
use ascent_sampled::roll_holds;
use ascent_wind::Wind;
use nalgebra::{Complex, Vector2, Vector3};
use serde_json::{json, Value};
use starship_core::gnc::ascent_linear::RollAxis;
use starship_core::gnc::ascent_margins::{try_roll_margins, Requirement, RigidMargins, DISPERSED, UNDISPERSED};
use starship_core::gnc::attitude::Actuator;
use starship_core::gnc::margins::Margin;
use starship_core::mission::attitude_flight::{AttitudeFlight, Setup};
use starship_core::mission::booster::Phase;

const PERIOD: f64 = 0.02;
const FACTORS: [f64; 3] = [0.708, 1.0, 1.413];
/// The flight without wind that swung longest at the rate limit (ruling 156, section 3).
const SWUNG: usize = 12_708;

fn value(m: Margin) -> f64 {
    match m {
        Margin::Value(v) => v,
        Margin::NoCrossing => f64::INFINITY,
    }
}

/// The smaller gain margin [dB] and the phase margin [deg].
fn least(m: &RigidMargins) -> [f64; 2] {
    [value(m.low_frequency_db).min(value(m.high_frequency_db)), value(m.phase_deg)]
}

#[test]
fn the_margins_are_those_of_the_loop_written_out() {
    let roll = RollAxis { inertia: 7e6, rate_moment: -2e5, control_moment: 1.2e8, swing_moment: 9e4 };
    let a = Actuator { frequency: 15.0, damping: 0.8, rate_limit: 1.0, angle_limit: 1.0 };
    let k = 0.17;
    let open = |w: f64| {
        let s = Complex::new(0.0, w);
        (s * s * roll.swing_moment + roll.control_moment) / (s * roll.inertia - roll.rate_moment) * k * a.frequency.powi(2)
            / (s * s + s * (2.0 * a.damping * a.frequency) + a.frequency.powi(2)) * (s * (-1.5 * PERIOD)).exp()
    };
    let root = |f: &dyn Fn(f64) -> f64| {
        let (mut low, mut high) = (0.5, 20.0);
        assert!(f(low) > 0.0 && f(high) < 0.0);
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if f(middle) > 0.0 { low = middle } else { high = middle }
        }
        low
    };
    // the lag grows from 90 deg; it is 180 deg where L i has turned to -90 deg
    let behind = root(&|w| (open(w) * Complex::i()).arg().to_degrees() + 90.0);
    let crossover = root(&|w| open(w).norm() - 1.0);
    let wanted = [-20.0 * open(behind).norm().log10(), 180.0 + open(crossover).arg().to_degrees()];
    let m = try_roll_margins(&roll, &a, PERIOD, k).unwrap();
    println!("{wanted:?} {m:?}");
    assert!(m.unstable_poles == 0 && (least(&m)[0] - wanted[0]).abs() < 0.01 && (least(&m)[1] - wanted[1]).abs() < 0.05);
    let times = |db: f64| [10f64.powf((wanted[0] + db) / 20.0)];
    assert!(roll_holds(&roll, &a, k, &times(-0.3)) && !roll_holds(&roll, &a, k, &times(0.3)));
    for bad in [f64::NAN, 0.0, -1.0] {
        assert!(try_roll_margins(&roll, &a, PERIOD, bad).is_err());
        assert!(RollAxis { inertia: bad, ..roll }.try_command_to_rate(&a, PERIOD).is_err() && RollAxis { control_moment: bad, ..roll }.try_command_to_rate(&a, PERIOD).is_err());
    }
}

fn setup(plan: &Formal, base: usize) -> Setup {
    plan.setup(base, Wind::None, plan.airs().towards(Wind::None, 0.0), Vec::new(), false)
}

/// One base case of every kind that the roll can tell apart: both ends of the inertia, both
/// actuators, both reactions, both throttle laws, both Ships.
fn kinds() -> Vec<usize> {
    let cases = base_cases();
    let all: Vec<usize> = (0..cases.len()).filter(|i| {
        let c = &cases[*i];
        c.ends == cases[0].ends && c.mass != MassCase::HighLeast && !c.driven && c.offset_sign > 0.0
    }).collect();
    assert_eq!(all.len(), 32);
    all
}

/// The roll steered by the middle of both ends, as it was before ruling 156.
fn before() -> Formal {
    Formal::try_with(Inputs::load().with_the_middle_roll_inertia(), CHOSEN).unwrap()
}

/// The flight without wind, looked at every second and once after the cutoff at least.
fn seconds(plan: &Formal, s: &Setup, mut look: impl FnMut(&AttitudeFlight)) {
    let mut flight = AttitudeFlight::try_new(s.clone(), plan.propellant(0)).unwrap();
    let every = (1.0 / s.law.period).round() as u64;
    for cycle in 0.. {
        if cycle % every == 0 {
            look(&flight);
        }
        if flight.try_cycle_step().unwrap().is_none() {
            break;
        }
    }
    assert!(matches!(flight.ending(), Some(starship_core::mission::attitude_flight::Ending::HotStaging)), "{:?}", flight.ending());
}

#[test]
fn the_linear_roll_is_that_of_the_whole_flight() {
    let plan = Formal::try_load().unwrap();
    let close = |a: f64, b: f64, scale: f64| (a - b).abs() <= 1e-6 * scale;
    let kinds = kinds();
    for base in [kinds[0], kinds[1], kinds[30], kinds[31]] {
        let (mut looks, mut after) = (0, 0);
        seconds(&plan, &setup(&plan, base), |flight| {
            let ([flown, believed], _) = flight.try_roll_axis().unwrap();
            let whole = flight.try_roll_axis_by_difference().unwrap().unwrap();
            assert!(close(flown.control_moment, whole.control_moment, whole.control_moment), "{base} {}: {flown:?} {whole:?}", flight.time());
            assert!(close(flown.rate_moment, whole.rate_moment, whole.inertia), "{base} {}: {flown:?} {whole:?}", flight.time());
            assert!(close(flown.swing_moment, whole.swing_moment, flown.swing_moment.max(1.0)), "{base} {}: {flown:?} {whole:?}", flight.time());
            assert_eq!((believed.swing_moment, believed.rate_moment, believed.control_moment), (0.0, 0.0, flown.control_moment));
            looks += 1;
            after += usize::from(matches!(flight.phase, Phase::AfterCutoff { .. }));
        });
        assert!(looks > 100 && after >= 1, "{base}: {looks} looks, {after} after the cutoff");
    }
}

/// What is smallest over the looks of one flight; for the flight computer infinite where its
/// model is not looked at again.
struct Least {
    flown: [f64; 2],
    believed: [f64; 2],
    looks: usize,
    after: usize,
    /// Looks that do not meet what is required, and that grow when driven by commands.
    short: usize,
    growing: usize,
}

fn smallest(plan: &Formal, s: &Setup) -> Least {
    let mut out = Least { flown: [f64::INFINITY; 2], believed: [f64::INFINITY; 2], looks: 0, after: 0, short: 0, growing: 0 };
    let a = s.truth.gimbal.actuator;
    seconds(plan, s, |flight| {
        let ([flown, believed], gains) = flight.try_roll_axis().unwrap();
        let mut judge = |r: &RollAxis, needed: &Requirement, least_of: &mut [f64; 2]| {
            let m = try_roll_margins(r, &a, s.law.period, gains.derivative).unwrap();
            let here = least(&m);
            *least_of = [least_of[0].min(here[0]), least_of[1].min(here[1])];
            out.short += usize::from(!m.meets(needed));
            out.growing += usize::from(!roll_holds(r, &a, gains.derivative, &FACTORS));
        };
        let (mut f, mut b) = (out.flown, out.believed);
        judge(&flown, &DISPERSED, &mut f);
        // the flight computer knows of no reaction: the same axis as without it
        if s.truth.gimbal.engine.push() == 0.0 {
            judge(&believed, &UNDISPERSED, &mut b);
        }
        (out.flown, out.believed) = (f, b);
        out.looks += 1;
        out.after += usize::from(matches!(flight.phase, Phase::AfterCutoff { .. }));
    });
    out
}

const REPORT: &str = "data/reports/c111_roll_margins.json";

/// Rounded for the report; None where the model of the flight computer is not looked at.
fn stored(margins: [f64; 2]) -> Value {
    if margins[0].is_finite() { json!(margins.map(|x| (x * 1e4).round() / 1e4)) } else { Value::Null }
}

/// What `REPORT` holds: per kind the smallest gain margin [dB] and phase margin [deg].
fn report(plan: &Formal, all: &[(usize, Least)]) -> Value {
    let kinds: Vec<Value> = all
        .iter()
        .map(|(base, l)| {
            let d = plan.describe(*base);
            json!({
                "base": base, "fast_actuator": d["fast_actuator"], "engines_react": d["heavy_swing"], "full_thrust": d["full_thrust"],
                "inertia": if d["mass"] == "LowMost" { "largest" } else { "smallest" }, "ship_dry_kg": d["ship_dry_kg"],
                "as_flown_db_deg": stored(l.flown), "flight_computer_db_deg": stored(l.believed),
                "looks": l.looks, "after_the_cutoff": l.after, "short": l.short, "growing": l.growing,
            })
        })
        .collect();
    json!({
        "provenance": { "kind": "generated", "generator": "tests/checkpoints/C111_roll.rs" },
        "flag": "未審查、未驗證 (not reviewed, not validated)",
        "note": "Roll margins of Starship on the ascent after ruling 156, every second from lift-off to hot staging, flight without wind. Gain margin [dB] and phase margin [deg], the smallest of the flight. The air has no rolling moment in the model (no data): these margins hold without one. short: looks below what is required; growing: looks at which the axis driven by commands at 50 Hz with the gain times 0.708, 1 or 1.413 does not die out.",
        "required_db_deg": { "as_flown": [DISPERSED.gain_db, DISPERSED.phase_deg], "flight_computer": [UNDISPERSED.gain_db, UNDISPERSED.phase_deg] },
        "kinds": kinds,
    })
}

/// The same but for the last digits of the margins.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() <= 1e-3,
        _ => a == b,
    }
}

fn tell(plan: &Formal, base: usize, l: &Least) {
    let d = plan.describe(base);
    println!(
        "{base}: {} actuators, {}, {} thrust, inertia {}, Ship {} t | flown {:.2} dB {:.1} deg, flight computer {:.2} dB {:.1} deg | {} looks, {} after the cutoff; short {}, growing {}",
        if d["fast_actuator"] == true { "fast" } else { "slow" }, if d["heavy_swing"] == true { "engines react" } else { "no reaction" },
        if d["full_thrust"] == true { "full" } else { "held" }, if d["mass"] == "LowMost" { "largest" } else { "smallest" }, d["ship_dry_kg"].as_f64().unwrap() / 1e3,
        l.flown[0], l.flown[1], l.believed[0], l.believed[1], l.looks, l.after, l.short, l.growing
    );
}

fn every_kind(plan: &Formal) -> Vec<(usize, Least)> {
    let kinds = kinds();
    let threads = std::thread::available_parallelism().unwrap().get();
    std::thread::scope(|scope| {
        let parts: Vec<_> = kinds.chunks(kinds.len().div_ceil(threads)).map(|part| scope.spawn(move || part.iter().map(|b| (*b, smallest(plan, &setup(plan, *b)))).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })
}

#[test]
fn the_roll_has_the_margins_from_lift_off_to_hot_staging() {
    let plan = Formal::try_load().unwrap();
    let all = every_kind(&plan);
    for (base, l) in &all {
        tell(&plan, *base, l);
    }
    for (base, l) in &all {
        assert!(l.looks > 100 && l.after >= 1, "{base}: {} looks, {} after the cutoff", l.looks, l.after);
        assert_eq!((l.short, l.growing), (0, 0), "{base}");
    }
    let (path, now) = (format!("{}/../{REPORT}", env!("CARGO_MANIFEST_DIR")), report(&plan, &all));
    if std::env::var("UPDATE_C111_ROLL").is_ok() {
        std::fs::write(&path, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
    }
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(same(&kept, &now), "{REPORT} is out of date (UPDATE_C111_ROLL=1)");
    let mut other = kept.clone();
    other["kinds"][31]["as_flown_db_deg"][1] = json!(kept["kinds"][31]["as_flown_db_deg"][1].as_f64().unwrap() + 0.002);
    assert!(!same(&other, &now), "the comparison sees nothing");
}

#[test]
fn with_the_middle_of_both_ends_the_margins_fail() {
    let plan = before();
    // slow actuators without reaction, full thrust, the smaller inertia
    let base = kinds()[4];
    let l = smallest(&plan, &setup(&plan, base));
    tell(&plan, base, &l);
    assert!(l.short > 0 && l.growing > 0);
}

fn flown(plan: &Formal, s: Setup) -> Outcome {
    let o = try_flown(plan, s, plan.propellant(SWUNG)).unwrap();
    println!("roll at the rate limit {:.2} s, swing of one engine at most {:.3} of the rate limit, pitch and yaw at it {:.2} s, {:?}", o.roll_at_rate_limit, o.swing_rate_share, o.at_rate_limit, o.ending);
    o
}

#[test]
fn the_flight_that_swung_about_its_axis_does_not() {
    let plan = Formal::try_load().unwrap();
    let now = flown(&plan, setup(&plan, SWUNG));
    let plan = before();
    let before = flown(&plan, setup(&plan, SWUNG));
    assert_eq!((now.roll_at_rate_limit, blank().roll_at_rate_limit), (0.0, 0.0));
    assert!(before.roll_at_rate_limit > 1.0, "the middle of both ends does not swing: the test sees nothing");
}

#[test]
fn the_factor_on_the_gains_acts_on_the_roll() {
    let plan = Formal::try_load().unwrap();
    let first_roll = |factor: f64| {
        let mut s = setup(&plan, SWUNG);
        s.law.gain_factor = Vector2::repeat(factor);
        let mut flight = AttitudeFlight::try_new(s, plan.propellant(SWUNG)).unwrap();
        flight.state.w = Vector3::x() * 1e-4;
        let gain = flight.try_roll_axis().unwrap().1.derivative;
        // the command of the first cycle moves the engines in the second
        flight.try_cycle_step().unwrap().unwrap();
        flight.try_cycle_step().unwrap().unwrap();
        (gain, flight.try_cycle_step().unwrap().unwrap().roll)
    };
    let (one, more) = (first_roll(1.0), first_roll(1.413));
    assert!(one.1 != 0.0 && (more.0 / one.0 - 1.413).abs() < 1e-12 && (more.1 / one.1 - 1.413).abs() < 1e-2, "{one:?} {more:?}");
}
