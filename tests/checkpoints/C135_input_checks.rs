//! C135 part 1, check 11: illegal inputs to the booster's return
//! (`mission::booster_return`, `return_solve`, `booster_air`).
//!
//! Pass (fixed before the first run), as in C113_flight_checks.rs: every
//! number of the list is replaced in turn by NaN, ±∞, 0, −1, −10³⁰⁰ and
//! 10³⁰⁰ and one whole return is flown:
//!   - NaN and ±∞ must return Err; 0 where the number must be > 0; −1 and
//!     −10³⁰⁰ where it must be ≥ 0;
//!   - everything else returns Err, says that the vehicle cannot be stopped in
//!     time, or gives finite numbers only; never a panic, never an endless run.
//! NOT covered: numbers inside the tables other than those listed.

#[path = "../support/bad_inputs.rs"]
mod bad_inputs;
#[path = "../support/booster_return.rs"]
mod booster_return;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/return_cases.rs"]
mod return_cases;

use bad_inputs::{scan, Dom::{Any, NonNeg, Pos}, Number};
use booster_return::{dry_mass, earth, order, return_air, stagings, Staging};
use nalgebra::Vector3;
use return_cases::{ends, STEP};
use starship_core::check::InputError;
use starship_core::mission::booster_air::{End, Ends, ReturnAir};
use starship_core::mission::booster_return::Booster;
use starship_core::mission::return_solve::{Aim, Case, NoWay, Order};
use starship_core::raptor::l0::L0Table;

#[derive(Clone)]
struct All {
    start: Staging,
    order: Order,
    aim: Aim,
    dry: f64,
    step: f64,
    floor: f64,
    ends: Ends,
    air: ReturnAir,
    engine: L0Table,
}

#[test]
fn c135_11_return_refuses_illegal_numbers() {
    let world = earth();
    let start = stagings().swap_remove(0);
    let order = order(&start, 1.0, 1.0, 0.0, false);
    let legal = All {
        aim: Aim { azimuth: 4.81, pitch: 0.1, burn: 12.5, mass: dry_mass() + 190e3 },
        dry: dry_mass(),
        step: STEP,
        floor: order.catch_height - 50.0,
        ends: ends(End::Most, false, 2.0),
        air: return_air(),
        engine: world.ascent.stage.engine.clone(),
        start,
        order,
    };
    let fly = |a: &All| -> Result<Vec<f64>, InputError> {
        let booster = Booster { world: &world, engine: &a.engine, air: &a.air, ends: a.ends, step: a.step, floor: a.floor };
        let c = Case { booster, site: &world, order: a.order, t: a.start.t, r: a.start.r, v: a.start.v, dry: a.dry, empty_at_end: true };
        let f = match c.try_fly(&a.aim, None)? {
            Ok(f) => f,
            Err(NoWay::CannotStop { short_by }) => return Ok(vec![short_by]),
            Err(NoWay::NoIgnition { above, short_by }) => return Ok(vec![above, short_by]),
            Err(NoWay::TrialHitsGround { t, height, .. }) => return Ok(vec![t, height]),
            Err(why) => panic!("one flight searches nothing: {why:?}"),
        };
        Ok([&f.burn_end, &f.ignition, &f.end].iter().flat_map(|p| [p.t, p.s.m, p.s.r.norm(), p.s.v.norm()]).chain([f.miss.x, f.miss.y, f.above]).collect())
    };
    fn along(a: &mut All) -> &mut Vector3<f64> {
        a.order.wait_along.as_mut().unwrap()
    }
    let numbers: Vec<Number<All>> = vec![
        ("t", Any, |a| &mut a.start.t),
        ("r.x", Any, |a| &mut a.start.r.x),
        ("r.z", Any, |a| &mut a.start.r.z),
        ("v.x", Any, |a| &mut a.start.v.x),
        ("v.z", Any, |a| &mut a.start.v.z),
        ("azimuth", Any, |a| &mut a.aim.azimuth),
        ("pitch", Any, |a| &mut a.aim.pitch),
        ("burn", NonNeg, |a| &mut a.aim.burn),
        ("mass", Pos, |a| &mut a.aim.mass),
        ("dry", Pos, |a| &mut a.dry),
        ("step", Pos, |a| &mut a.step),
        ("floor", Any, |a| &mut a.floor),
        ("wait", NonNeg, |a| &mut a.order.wait),
        ("wait_along", Any, |a| &mut along(a).x),
        ("last", NonNeg, |a| &mut a.order.last),
        ("landing_least_mass", NonNeg, |a| &mut a.order.landing_least_mass),
        ("burn_throttle", Pos, |a| &mut a.order.burn_throttle),
        ("landing_throttle", Pos, |a| &mut a.order.landing_throttle),
        ("switch_speed", Pos, |a| &mut a.order.switch_speed),
        ("deceleration", Pos, |a| &mut a.order.decelerations[0]),
        ("last deceleration", Pos, |a| &mut a.order.decelerations[1]),
        ("slow_speed", Pos, |a| &mut a.order.slow_speed),
        ("end_speed", Pos, |a| &mut a.order.end_speed),
        ("catch_height", Any, |a| &mut a.order.catch_height),
        ("burn_jets", Any, |a| &mut a.order.burn_jets[1]),
        ("landing_jets", Any, |a| &mut a.order.landing_jets[1]),
        ("above_table", Any, |a| &mut a.ends.above_table),
        ("area", Pos, |a| &mut a.air.area),
        ("diameter", Pos, |a| &mut a.air.diameter),
        ("plan_over_area", Pos, |a| &mut a.air.plan_over_area),
        ("fineness", Pos, |a| &mut a.air.fineness),
        ("gamma", Pos, |a| &mut a.air.gamma),
        ("plates_up_to", Pos, |a| &mut a.air.plates_up_to),
        ("slow_below", NonNeg, |a| &mut a.air.slow_below),
        ("first Mach number of a leg", NonNeg, |a| &mut a.air.legs[3].mach[0]),
        ("body C_A", Any, |a| &mut a.air.legs[3].body[0][1]),
        ("plates", Any, |a| &mut a.air.legs[3].plates[0][1]),
        ("ratio", Any, |a| &mut a.air.legs[3].ratios[1]),
        ("fin", Any, |a| &mut a.air.legs[3].fins[0][0].whole),
        ("critical_log_re", Any, |a| &mut a.air.crossflow.critical_log_re),
        ("least", Any, |a| &mut a.air.crossflow.least),
        ("crossflow curve", Any, |a| &mut a.air.crossflow.symbols[2][1]),
        ("engine throttle", Pos, |a| &mut a.engine.throttle[0]),
        ("engine thrust", Pos, |a| &mut a.engine.thrust_vac[0]),
        ("engine flow", Pos, |a| &mut a.engine.mdot[0]),
        ("exit_area", NonNeg, |a| &mut a.engine.exit_area),
    ];
    let failures = scan(&legal, &numbers, fly);
    println!("{} numbers, {} failures", numbers.len(), failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
