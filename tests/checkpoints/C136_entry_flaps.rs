//! C136 part 1 again, with the drag of four flaps at the largest C_N of the
//! inferred table (ruling 125, section 2; docs/findings/C136_flap_drag_rerun.md):
//! the slow end of the fall. The lower end does not fly: with the body it would
//! make a drag below 0.
//!
//! Pass (fixed before any flight):
//!  1. four flaps at 90 deg have C_N 8.47 at Mach 0.3 and 9.03 at Mach 0.6 (the
//!     table of the ruling, two decimals); nothing from Mach 1.96 or below 60 deg;
//!  2. without flaps the coefficients are those of the body, bit for bit; with
//!     them lift and drag change by the added normal force only;
//!  3. counterexample: the lower end of the flaps on the lower end of the body, at
//!     90 deg and Mach 0.6 with the largest Reynolds number, is refused;
//!  4. below Mach 0.2, where the body's table ends, the body with flaps has the
//!     coefficients of Mach 0.2 at the true Reynolds number (written after two of
//!     eight trial tracks had stopped there); without flaps it stays an error;
//!  5. of the flights (they run apart): the change with half the step as check 2 of
//!     the method, and the speed at 90 deg against √(2mg ÷ ρ S C_N), listed.
//! NOT covered: moments, trim, turning, flap angles; the flaps' C_N was not measured.

#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
#[path = "../support/entry_given.rs"]
mod entry_given;
#[path = "../support/entry_given_cases.rs"]
mod entry_given_cases;
#[path = "../support/entry_given_flaps.rs"]
mod entry_given_flaps;
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
mod entry_given_moment;

use entry_c50::in_parallel_on;
use entry_given_cases::{Case, Entries};
use entry_given_flaps::{End, FlapForce, Flapped};
use entry_given_flight::Version;
use serde_json::{json, Value};
use starship_core::gnc::entry_range::{AirState, EntryAir, EntryBody, Leg};
use std::io::Write;

const BELLY: Leg = Leg { above: false, belly: true };

/// The tracks: a second mass with the same entry mass flies the same one.
fn tracks(w: &Entries) -> Vec<Case> {
    let first = |m: usize| w.masses.iter().position(|x| x.entry == w.masses[m].entry) == Some(m);
    w.main_cases().into_iter().filter(|c| first(c.mass)).map(|c| Case { version: Version::Second, ..c }).collect()
}

/// Air in which the crossflow has the Reynolds number `re` on 9 m at `speed`.
fn air_for(re: f64, speed: f64, mach: f64) -> AirState {
    AirState { density: 1.0, speed_of_sound: speed / mach, viscosity: speed * 9.0 / re }
}

#[test]
fn four_flaps_have_the_force_of_the_ruling() {
    let (low, high) = (FlapForce::load(End::Lower), FlapForce::load(End::Upper));
    for (mach, ends) in [(0.3, [-3.78, 8.47]), (0.6, [-4.36, 9.03])] {
        let both = [&low, &high].map(|f| f.try_four(mach, 90.0).unwrap());
        assert!((0..2).all(|i| (both[i] - ends[i]).abs() < 0.0051), "Mach {mach}: {both:?}");
    }
    let aft_too = high.try_four(1.459, 90.0).unwrap();
    let forward_only = high.try_four(1.46, 90.0).unwrap();
    assert!(forward_only > 0.0 && aft_too > 2.0 * forward_only);
    assert_eq!([high.try_four(1.96, 90.0), high.try_four(0.5, 38.0)].map(Result::unwrap), [0.0, 0.0]);
    assert!(high.try_four(0.05, 90.0).is_err(), "below the table");
}

#[test]
fn flaps_change_only_the_normal_force_and_no_drag_below_0_flies() {
    let w = Entries::load();
    let low = FlapForce::load(End::Lower);
    let of = |c: &Case, flaps| Flapped { body: w.body(c, c.upper), flaps };
    let cases = tracks(&w);
    for c in cases.iter().step_by(37) {
        let alpha = w.programmes[c.angles].belly.to_radians();
        for (speed, mach) in [(100.0, 0.3), (250.0, 0.8), (400.0, 1.3)] {
            let at = air_for(1e7, speed, mach);
            let aero = |f: Flapped| f.try_aero(BELLY, 5e3, speed, &at, &w.nominal).unwrap();
            let (bare, none, with) = (w.body(c, c.upper).try_aero(BELLY, 5e3, speed, &at, &w.nominal).unwrap(), aero(of(c, None)), aero(of(c, Some(&w.flaps))));
            assert_eq!((bare.cl.to_bits(), bare.cd.to_bits()), (none.cl.to_bits(), none.cd.to_bits()));
            let added = w.flaps.try_four(mach, alpha.to_degrees()).unwrap();
            assert!((with.cl - bare.cl - added * alpha.cos()).abs() < 1e-12 && (with.cd - bare.cd - added * alpha.sin()).abs() < 1e-12);
        }
    }
    let worst = cases.iter().find(|c| w.programmes[c.angles].belly == 90.0 && !c.upper[0]).unwrap();
    let refused = of(worst, Some(&low)).try_aero(BELLY, 5e3, 200.0, &air_for(1e7, 200.0, 0.6), &w.nominal);
    assert!(refused.is_err(), "{refused:?}");
}

#[test]
fn below_mach_02_the_body_keeps_its_last_row_only_with_flaps() {
    let w = Entries::load();
    let c = tracks(&w)[0];
    let none = FlapForce::load(End::Upper);
    let of = |flaps| Flapped { body: w.body(&c, c.upper), flaps };
    let (slow, edge) = (air_for(3e6, 50.0, 0.15), air_for(3e6, 50.0, 0.2 * (1.0 + 1e-12)));
    assert!(of(None).try_aero(BELLY, 1e3, 50.0, &slow, &w.nominal).is_err());
    let with = of(Some(&none)).try_aero(BELLY, 1e3, 50.0, &slow, &w.nominal).unwrap();
    let body = of(None).try_aero(BELLY, 1e3, 50.0, &edge, &w.nominal).unwrap();
    let alpha = w.programmes[c.angles].belly;
    let added = none.try_four(0.15, alpha).unwrap() * alpha.to_radians().sin();
    assert!((with.cd - added - body.cd).abs() < 1e-9, "{} {} {}", with.cd, added, body.cd);
}

/// Speed [m/s] of a steady vertical fall at 90 deg in the state of `row`, with what
/// the case has: only for a path within 1 deg of the vertical.
fn steady_fall(w: &Entries, c: &Case, flip: &Value) -> Option<f64> {
    if w.programmes[c.angles].belly != 90.0 || flip["path_angle_deg"].as_f64().unwrap() > -89.0 {
        return None;
    }
    let speed = flip["speed_m_s"].as_f64().unwrap();
    let at = w.truth.try_air(w.h_flip).unwrap();
    let f = Flapped { body: w.body(c, c.upper), flaps: c.flaps.then_some(&w.flaps) };
    let aero = f.try_aero(BELLY, w.h_flip, speed, &at, &w.truth).unwrap();
    Some((2.0 * aero.mass * 9.79 / (at.density * aero.sref * aero.cd)).sqrt())
}

fn row(w: &Entries, set: &str, i: usize, c: &Case) -> Value {
    let full = w.row(c);
    let steady = full.get("result").and_then(|r| steady_fall(w, c, &r["flip"]));
    json!({ "set": set, "track": i, "case": full["case"], "error": full.get("error"), "result": full.get("result"), "steady_fall_m_s": steady,
        "states": full["along"]["states"], "peak_dynamic_pressure_Pa": full["along"]["peak_dynamic_pressure_Pa"], "peak_aerodynamic_acceleration_m_s2": full["along"]["peak_aerodynamic_acceleration_m_s2"] })
}

fn number(name: &str) -> usize {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set")).parse().unwrap()
}

/// All tracks three times (without flaps, with them, with them and half the step),
/// every C136_SHARES-th from C136_SHARE on, one line each to the new file C136_OUT.
#[test]
#[ignore = "formal run (ruling 125): on GitHub, tools/c136_flap_drag.py reads it"]
fn a_share_of_the_flap_flights() {
    let (share, shares, every) = (number("C136_SHARE"), number("C136_SHARES"), number("C136_EVERY"));
    assert!(share < shares && every > 0);
    let w = Entries::load();
    let cases = tracks(&w);
    assert_eq!(cases.len(), 800);
    let kinds: [(&str, fn(&Case) -> Case); 3] = [("body only", |c| *c), ("flaps", |c| Case { flaps: true, ..*c }), ("flaps, half step", |c| Case { flaps: true, steps: 2 * c.steps, ..*c })];
    let jobs: Vec<(&str, usize, Case)> = kinds.iter().flat_map(|(name, change)| cases.iter().enumerate().step_by(every).map(move |(i, c)| (*name, i, change(c)))).enumerate().filter(|(n, _)| n % shares == share).map(|(_, j)| j).collect();
    let clock = std::time::Instant::now();
    let cores = std::thread::available_parallelism().unwrap().get();
    let rows = in_parallel_on(cores, &jobs, |(set, i, c)| row(&w, set, *i, c));
    let mut out = std::fs::File::create_new(std::env::var("C136_OUT").expect("C136_OUT")).unwrap();
    writeln!(out, "{}", json!({ "commit": option_env!("C136_COMMIT").unwrap_or("not set"), "share": share, "shares": shares, "every": every, "note": "NOT REVIEWED, NOT VALIDATED, simulated: flaps inferred, largest C_N; ends of ranges, not probabilities" })).unwrap();
    rows.iter().for_each(|r| writeln!(out, "{r}").unwrap());
    println!("{} flights in {} s on {cores} cores", rows.len(), clock.elapsed().as_secs());
}
