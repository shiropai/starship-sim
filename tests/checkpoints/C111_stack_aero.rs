//! C111 part 2: normal force of the stack from the tables of C107 part 2d
//! (docs/findings/C111_ascent_control_method.md, section 2).
//!
//! Pass (fixed before the first run):
//!  1. a made-up stack: force and moment equal the sum written out by hand
//!     within 1e-12, with the offset at the station of the body and each flap
//!     in its own plane;
//!  2. pitch and yaw exchanged, and the stream reversed, give the exchanged and
//!     the reversed force (a stack whose flaps are the same in both planes);
//!  3. every combination of ends reads the stored table: at every node the body
//!     alone and the body with flaps equal the numbers of the file within
//!     1e-12, and no combination lies outside the ends of the body;
//!  4. outside the tables the answer is None: Mach above 5, more than 15 deg
//!     above Mach 0.4, more than 30 deg from Mach 0.3 to 0.4, more than
//!     105 deg below (ruling 102); below Mach 0.1 the coefficients of Mach 0.1
//!     are held; at 15 deg the body of `wide` is the one of the main table and
//!     at 90 deg both treatments of the tail give the same force and moment;
//!  5. arguments that are not finite or below 0 (Mach) are refused.
//! NOT covered: whether the tables are right (they are not validated), grid
//! fins (not in the tables), trim, margins, flight.

#[path = "../support/stack_aero.rs"]
mod stack_aero;

use nalgebra::Vector2;
use stack_aero::{End, Ends, Tables};
use starship_core::aero::stack::{FlapPair, NormalForce, Region, StackAero, StackSegment};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;

const NONE: Vector2<f64> = Vector2::new(0.0, 0.0);

/// Tables linear in the angle: `slope` per degree, station as given.
fn segment(slope: f64, station: f64, pitch: f64, yaw: f64) -> StackSegment {
    let axes = || vec![vec![0.0, 5.0], vec![0.0, 20.0]];
    let line = |s: f64| CoeffTable::new(axes(), vec![0.0, 20.0 * s, 0.0, 20.0 * s]);
    let flap = |x: f64| FlapPair { pitch: line(pitch), yaw: line(yaw), station: x };
    StackSegment { body: line(slope), body_station: CoeffTable::new(axes(), vec![station; 4]), flaps: vec![flap(110.0), flap(80.0)] }
}

fn made_up(pitch: f64, yaw: f64) -> StackAero {
    StackAero { main: segment(0.05, 100.0, pitch, yaw), slow: segment(0.5, 60.0, pitch, yaw), wide: segment(0.05, 100.0, pitch, yaw), slow_below: 0.3 }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn sum_is_the_one_written_out_by_hand() {
    let n = made_up(0.01, 0.002).try_eval(1.0, &Vector2::new(3.0, -4.0), &Vector2::new(0.06, 0.0)).unwrap().unwrap();
    // body: 5 deg, 0.25 along (0.6, -0.8), plus the offset; flaps: twice 0.03 and twice 0.008
    let body = (0.15 + 0.06, -0.2);
    assert!(near(n.force.x, body.0 + 0.06) && near(n.force.y, body.1 - 0.016), "{n:?}");
    assert!(near(n.moment.x, body.0 * 100.0 + 0.03 * 190.0) && near(n.moment.y, body.1 * 100.0 - 0.008 * 190.0), "{n:?}");
    let about = n.about(50.0);
    assert!(near(about.x, body.0 * 50.0 + 0.03 * 90.0) && near(about.y, body.1 * 50.0 - 0.008 * 90.0));
    let slow = made_up(0.0, 0.0).try_eval(0.29, &Vector2::new(2.0, 0.0), &NONE).unwrap().unwrap();
    assert!(near(slow.force.x, 1.0) && near(slow.moment.x, 60.0), "{slow:?}");
}

#[test]
fn exchanged_planes_and_a_reversed_stream_give_the_same_force() {
    let stack = made_up(0.01, 0.01);
    let at = |x: f64, y: f64| stack.try_eval(1.0, &Vector2::new(x, y), &NONE).unwrap().unwrap();
    for (x, y) in [(3.0, 1.0), (0.0, 5.0), (-7.0, 2.0)] {
        let (n, exchanged, reversed) = (at(x, y), at(y, x), at(-x, -y));
        assert_eq!((n.force.x, n.force.y, n.moment.x, n.moment.y), (exchanged.force.y, exchanged.force.x, exchanged.moment.y, exchanged.moment.x));
        assert_eq!((n.force, n.moment), (-reversed.force, -reversed.moment));
    }
}

#[test]
fn every_combination_reads_the_stored_tables() {
    let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/c107/ascent/starship_table.json")).unwrap()).unwrap();
    let get = |v: &serde_json::Value| v.as_f64().unwrap();
    let tables = Tables::load();
    let all = Ends::all();
    assert_eq!(all.len(), 96);
    let mut widest = 0.0f64;
    for ends in &all {
        let stack = tables.stack(ends);
        let crossflow = if ends.crossflow == End::Low { "low" } else { "high" };
        let (pick, force, station) = (|e: End, a: f64, b: f64| if e == End::Low { a.min(b) } else { a.max(b) }, ends.force as usize, ends.station as usize);
        for (m, angles) in file["body"].as_object().unwrap() {
            for (a, noses) in angles.as_object().unwrap().iter().filter(|(a, _)| *a != "0") {
                let limit = |key: &str, i: usize, e: End| pick(e, get(&noses["one"][crossflow][key][i]), get(&noses["two"][crossflow][key][i]));
                let (c, x) = (limit("C_N limits", force, ends.force), limit("station limits", station, ends.station));
                let flap = |which: &str| {
                    let f = &file["flaps"][which][ends.flap_angle.to_string().as_str()]["pitch"][m][a];
                    let i = ends.flaps as usize;
                    pick(ends.flaps, get(&f["filled"]["C_N limits"][i]), get(&f["gap"]["C_N limits"][i]))
                };
                let (forward, mut aft) = (flap("forward"), flap("aft"));
                if ends.downwash {
                    aft = aft.max(forward) - forward;
                }
                let n = stack.try_eval(m.parse().unwrap(), &Vector2::new(a.parse().unwrap(), 0.0), &NONE).unwrap().unwrap();
                let stations = ["forward", "aft"].map(|w| get(&file["flap stations"][w]["foremost"]));
                assert!(near(n.force.x, c + forward + aft), "{ends:?} Mach {m}, {a} deg: {n:?}");
                assert!(near(n.moment.x, c * x + forward * stations[0] + aft * stations[1]), "{ends:?} Mach {m}, {a} deg: {n:?}");
                assert_eq!(n.force.y, 0.0);
                widest = widest.max(n.force.x);
            }
        }
    }
    assert!(widest > 1.0, "{widest}");
}

#[test]
fn nothing_is_extrapolated_upwards() {
    let tables = Tables::load();
    let ends = Ends { force: End::High, station: End::High, crossflow: End::High, flaps: End::High, flap_angle: 90, downwash: false, tail: false };
    let stack = tables.stack(&ends);
    let at = |m: f64, a: f64| stack.try_eval(m, &Vector2::new(0.0, a), &NONE).unwrap();
    assert!(at(5.0, 15.0).is_some() && at(5.01, 1.0).is_none() && at(0.401, 15.1).is_none());
    assert!(at(0.4, 30.0).is_some() && at(0.4, 30.1).is_none() && at(0.3, 30.1).is_none());
    assert!(at(0.299, 105.0).is_some() && at(0.299, 105.1).is_none());
    assert_eq!([at(0.299, 20.0), at(0.3, 20.0), at(0.3, 15.0)].map(|n| n.unwrap().region), [Region::Slow, Region::Wide, Region::Main]);
    assert_eq!(at(0.0, 30.0), at(0.1, 30.0));
    assert_eq!(at(1.0, 0.0).unwrap().force, NONE);
}

#[test]
fn the_sets_of_tables_meet_as_the_rules_say() {
    let tables = Tables::load();
    for ends in Ends::all() {
        let bare = |tail: bool| {
            let mut s = tables.stack(&Ends { tail, ..ends });
            for part in [&mut s.main, &mut s.slow, &mut s.wide] {
                part.flaps.clear();
            }
            s
        };
        let (gone, tail) = (bare(false), bare(true));
        let at = |s: &StackAero, m: f64, a: f64| s.try_eval(m, &Vector2::new(a, 0.0), &NONE).unwrap().unwrap();
        let close = |a: NormalForce, b: NormalForce, within: f64| (a.force.x / b.force.x - 1.0).abs() < within && (a.moment.x / b.moment.x - 1.0).abs() < within;
        for m in [0.3, 0.35, 0.4] {
            assert!(close(at(&gone, m, 15.0), at(&gone, m, 15.0 + 1e-9), 1e-3), "{ends:?} Mach {m}");
        }
        for m in [0.05, 0.15, 0.29] {
            assert_eq!(at(&gone, m, 90.0), at(&tail, m, 90.0));
            assert!(close(at(&gone, m, 90.0 + 1e-9), at(&gone, m, 90.0), 1e-6) && close(at(&tail, m, 90.0 + 1e-9), at(&gone, m, 90.0), 1e-6));
            let (g, t) = (at(&gone, m, 100.0), at(&tail, m, 100.0));
            assert!(t.force.x > g.force.x && close(NormalForce { force: g.force, ..t }, g, 2e-3), "the term at the tail adds force and no moment about the base");
        }
    }
}

#[test]
fn bad_arguments_are_refused() {
    let stack = made_up(0.0, 0.0);
    let bad = Vector2::new(f64::NAN, 0.0);
    assert_eq!(stack.try_eval(-0.1, &NONE, &NONE).err(), Some(InputError::OutOfDomain("mach")));
    assert_eq!(stack.try_eval(f64::INFINITY, &NONE, &NONE).err(), Some(InputError::NotFinite("mach")));
    assert_eq!(stack.try_eval(1.0, &bad, &NONE).err(), Some(InputError::NotFinite("alpha")));
    assert_eq!(stack.try_eval(1.0, &NONE, &bad).err(), Some(InputError::NotFinite("offset")));
}
