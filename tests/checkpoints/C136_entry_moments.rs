//! C136 part 1: moment of the body and the ten flights that measure the time
//! (docs/findings/C136_entry_given_angle_method.md, sections 5 and 6).
//!
//! Pass (fixed before the program was written):
//!  7. moment 0 from C_N when the centre of mass is at the centre of pressure;
//!     less nose-up when it moves to the nose; nose down for C_N = 0, C_A > 0,
//!     z > 0.
//! The ignored test writes flights to C136_OUT; it judges nothing.
//! NOT covered: flaps, turning, heat, whether the Ship can do any of it.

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
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
mod entry_given_moment;

use entry_given::Stores;
use entry_given_cases::Entries;
use entry_given_moment::{moment, range};

#[test]
fn moment_has_the_signs_of_the_method() {
    assert_eq!(moment(1.3, 0.0, 25.0, 25.0, 1.0), 0.0);
    assert!(moment(1.3, 0.2, 25.0, 24.0, 0.0) > moment(1.3, 0.2, 25.0, 26.0, 0.0));
    assert!(moment(0.0, 0.2, 25.0, 20.0, 0.5) < 0.0);
    // every pairing of the ends: by hand
    assert_eq!(range([1.0, 2.0], [-0.5, 0.5], [20.0, 30.0], [24.0, 28.0], [-2.0, 1.0]), [-17.0, 13.0]);
}

#[test]
fn centre_of_part_2a_lies_in_the_body() {
    let s = Stores::load();
    for alpha in [28.0, 38.0, 64.0] {
        let c = s.fast_centre(alpha);
        assert!(c[0] > 0.0 && c[1] < 52.0 && c[1] - c[0] < 0.1 * 52.0, "{alpha}: {c:?}");
    }
}

#[test]
fn cases_are_those_of_the_method() {
    let w = Entries::load();
    let cases = w.main_cases();
    assert_eq!((w.masses.len(), w.programmes.len(), cases.len()), (12, 10, 960));
    assert!(cases.iter().enumerate().all(|(i, c)| !cases[..i].contains(c)));
}

/// Ten flights spread evenly over the list, fixed before any was flown, one
/// after the other on one core.
#[test]
#[ignore = "formal inputs: ten flights to measure the time (ruling 101)"]
fn ten_flights_for_the_time() {
    let out = std::env::var("C136_OUT").expect("C136_OUT");
    let w = Entries::load();
    let cases = w.main_cases();
    let rows: Vec<_> = (0..10).map(|i| {
        let clock = std::time::Instant::now();
        let row = w.row(&cases[i * 97]);
        println!("flight {i}: {:.1} s", clock.elapsed().as_secs_f64());
        row
    }).collect();
    std::fs::write(out, serde_json::to_string_pretty(&serde_json::json!({ "note": "NOT REVIEWED, NOT VALIDATED: ten flights to measure the time", "rows": rows })).unwrap()).unwrap();
}
