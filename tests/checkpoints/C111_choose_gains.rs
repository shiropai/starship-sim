//! C111: the rule that chooses the gains (method, section 3), as a program.
//! The vehicles are made up; NO gain or margin of Starship is computed here.
//!
//! Pass (fixed before the first run):
//!  1. the grid has 8 dampings and, for a bandwidth of 3 Hz, the 26 frequencies
//!     0.05 to 0.30 Hz;
//!  2. the short search names the same cell, score and look as looking at
//!     everything, and the same cells pass;
//!  3. by hand: the largest worst score wins; equal scores take the lower
//!     frequency; when nothing passes nothing is chosen; a score that is not a
//!     number and an empty list are errors;
//!  4. the score is margin over requirement, 0 for an unstable loop.
//! NOT covered: which moments and angles of attack are looked at (waits for the
//! supervisor), Starship.

#[path = "../support/ascent_gains.rs"]
mod ascent_gains;

use ascent_gains::{choose, grid, try_worst, Cell, Look, Worst, PASSES};
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::AscentPlane;
use starship_core::gnc::ascent_margins::{Requirement, DISPERSED, UNDISPERSED};
use starship_core::gnc::attitude::{Actuator, Plant};
use starship_core::gnc::margins::Margin;

const PERIOD: f64 = 0.02;

fn actuator() -> Actuator {
    Actuator { frequency: 18.0, damping: 0.5, rate_limit: 1.0, angle_limit: 1.0 }
}

/// A made-up plane; the flight computer believes in air and inertia of its own.
fn look(air: f64, inertia: f64, required: Requirement) -> Look {
    let plane = AscentPlane { mass: 4.0e6, inertia, airspeed: 400.0, axial: 7.0e7, normal_force: 9.0e6, aero_moment: air, rate_moment: -3.0e7, rate_force: 2.0e6, control_force: 3.0e7, control_moment: 1.5e9, swing_force: 6.5e4, swing_moment: 3.4e6 };
    Look { model: plane.try_command_to_attitude(&actuator(), PERIOD).unwrap(), believed: Plant { inertia: 4.0e9, aero_moment: 4.0e8, control_moment: 1.5e9 }, required }
}

fn looks() -> Vec<Look> {
    let spread = [1.0e8, 4.0e8, 6.0e8].into_iter().flat_map(|air| [2.5e9, 4.0e9, 6.0e9].map(|i| look(air, i, DISPERSED)));
    std::iter::once(look(4.0e8, 4.0e9, UNDISPERSED)).chain(spread).collect()
}

#[test]
fn grid_is_that_of_the_method() {
    let g = grid(3.0);
    assert!(g.len() == 8 * 26 && g[0] == Cell { hz: 0.05, zeta: 0.7 } && g[207] == Cell { hz: 0.3, zeta: 1.4 });
    assert_eq!(grid(4.0).len(), 8 * 36);
    assert!(g.windows(2).all(|w| (w[0].hz, w[0].zeta) < (w[1].hz, w[1].zeta)));
}

#[test]
fn short_search_finds_what_the_full_one_does() {
    let (looks, cells) = (looks(), grid(3.0));
    let score = |i: usize, c: &Cell| looks[i].try_score(c);
    let short = try_worst(&cells, looks.len(), score).unwrap();
    let full: Vec<Worst> = cells
        .iter()
        .map(|c| {
            let all: Vec<f64> = (0..looks.len()).map(|i| score(i, c).unwrap()).collect();
            let least = all.iter().copied().fold(f64::INFINITY, f64::min);
            Worst { cell: *c, score: least, look: all.iter().position(|s| *s == least).unwrap(), whole: true }
        })
        .collect();
    let passing = full.iter().filter(|w| w.score >= PASSES).count();
    println!("{passing} of {} cells pass; chosen {:?}", cells.len(), choose(&full));
    // both kinds of cell must be there, or the comparison says nothing
    assert!(passing > 0 && passing < cells.len());
    for (s, f) in short.iter().zip(&full) {
        assert_eq!(s.score >= PASSES, f.score >= PASSES, "{:?}", f.cell);
        assert!(if f.score >= PASSES { s == f } else { s.score >= f.score });
    }
    assert_eq!(choose(&short), choose(&full));
}

#[test]
fn the_rule_by_hand() {
    let cells = [Cell { hz: 0.1, zeta: 0.7 }, Cell { hz: 0.1, zeta: 0.8 }, Cell { hz: 0.2, zeta: 0.7 }, Cell { hz: 0.3, zeta: 0.7 }];
    let of = |table: [[f64; 2]; 4]| try_worst(&cells, 2, move |i, c| Ok(table[cells.iter().position(|x| x == c).unwrap()][i]));
    let chosen = |table| choose(&of(table).unwrap()).map(|w| (w.cell, w.score, w.look));
    assert_eq!(chosen([[1.2, 3.0], [0.9, 9.0], [1.5, 1.4], [9.0, 1.3]]), Some((cells[2], 1.4, 1)));
    assert_eq!(chosen([[0.5, 3.0], [2.0, 1.5], [1.5, 1.5], [1.5, 2.0]]), Some((cells[1], 1.5, 1)));
    assert_eq!(chosen([[1.0, 1.0], [0.9, 9.0], [0.0, 0.0], [9.0, 0.99]]), Some((cells[0], 1.0, 0)));
    assert_eq!(chosen([[0.99, 3.0], [0.9, 9.0], [0.0, 0.0], [9.0, 0.5]]), None);
    assert_eq!(of([[f64::NAN, 1.0]; 4]), Err(InputError::NotFinite("score")));
    assert_eq!(try_worst(&cells, 0, |_, _| Ok(1.0)), Err(InputError::OutOfDomain("no looks")));
}

#[test]
fn score_is_margin_over_requirement() {
    let (c, l) = (Cell { hz: 0.13, zeta: 0.9 }, look(4.0e8, 4.0e9, UNDISPERSED));
    let m = l.try_margins(&c).unwrap();
    let value = |m: Margin| if let Margin::Value(v) = m { v } else { f64::INFINITY };
    let by_hand = (value(m.low_frequency_db) / 6.0).min(value(m.high_frequency_db) / 6.0).min(value(m.phase_deg) / 30.0);
    let got = l.try_score(&c).unwrap();
    assert!(got == by_hand && (got >= PASSES) == m.meets(&UNDISPERSED));
    // half the requirement, twice the score of the gains; the phase is asked for less than double
    assert!(look(4.0e8, 4.0e9, DISPERSED).try_score(&c).unwrap() > got);
    // far more air than the flight computer believes
    assert_eq!(look(9.0e9, 4.0e9, DISPERSED).try_score(&c).unwrap(), 0.0);
}

/// Prints seconds only: `cargo test --release --test C111_choose_gains -- --ignored --nocapture`.
#[test]
#[ignore]
fn time_of_one_score() {
    let (looks, cells) = (looks(), grid(3.0));
    let start = std::time::Instant::now();
    cells.iter().for_each(|c| looks.iter().for_each(|l| assert!(std::hint::black_box(l.try_score(c)).is_ok())));
    println!("{:.1} µs", 1e6 * start.elapsed().as_secs_f64() / (cells.len() * looks.len()) as f64);
}
