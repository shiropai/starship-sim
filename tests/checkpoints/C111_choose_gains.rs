//! C111: the rule that chooses the gains (method, section 3), as a program.
//! The vehicles are made up; NO gain or margin of Starship is computed here.
//!
//! Pass (fixed before the first run; 2 and 3 rewritten for ruling 128, section 3,
//! before anything of Starship was computed):
//!  1. the grid has 8 dampings and, for a bandwidth of 3 Hz, the 26 frequencies
//!     0.05 to 0.30 Hz;
//!  2. a few looks at every cell and then whole looks at the cell with the highest
//!     bound, until that one is whole, names the same cell, score and look as looking
//!     at everything, whatever the few were, and says so when none passes;
//!  3. by hand: the largest worst score wins; equal scores take the lower frequency;
//!     a bound is never taken for a true score; a score that is not a number, no
//!     cells and parts of different cells are errors;
//!  4. the score is margin over requirement, 0 for an unstable loop.
//! NOT covered: Starship.

#[path = "../support/ascent_gains.rs"]
mod ascent_gains;

use ascent_gains::{choose, grid, join, ranked, tighter, try_harden, Bound, Cell, Choice, Look, PASSES};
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
    Look { plane, actuator: actuator(), period: PERIOD, believed: Plant { inertia: 4.0e9, aero_moment: 4.0e8, control_moment: 1.5e9 }, required }
}

/// With air that turns the vehicle back among them.
fn looks() -> Vec<Look> {
    let spread = [-2.0e8, 1.0e8, 4.0e8, 6.0e8].into_iter().flat_map(|air| [2.5e9, 4.0e9, 6.0e9].map(|i| look(air, i, DISPERSED)));
    std::iter::once(look(4.0e8, 4.0e9, UNDISPERSED)).chain(spread).collect()
}

fn score(l: &Look, c: &Cell) -> f64 {
    l.try_judge(c).unwrap().score
}

fn over(c: Cell, looks: &[Look], which: impl Iterator<Item = usize>, whole: bool) -> Bound {
    Bound { whole, ..which.fold(Bound::unknown(c), |b, i| b.try_with(i, score(&looks[i], &c)).unwrap()) }
}

#[test]
fn grid_is_that_of_the_method() {
    let g = grid(3.0);
    assert!(g.len() == 8 * 26 && g[0] == Cell { hz: 0.05, zeta: 0.7 } && g[207] == Cell { hz: 0.3, zeta: 1.4 });
    assert_eq!(grid(4.0).len(), 8 * 36);
    assert!(g.windows(2).all(|w| (w[0].hz, w[0].zeta) < (w[1].hz, w[1].zeta)));
}

#[test]
fn best_first_names_what_looking_at_everything_names() {
    let (looks, cells) = (looks(), grid(3.0));
    let all = 0..looks.len();
    let full: Vec<Bound> = cells.iter().map(|c| over(*c, &looks, all.clone(), true)).collect();
    let best = ranked(&full)[0];
    let passing = full.iter().filter(|b| b.score >= PASSES).count();
    println!("{passing} of {} cells pass; best {best:?}", cells.len());
    // both kinds of cell must be there, or the comparison says nothing
    assert!(passing > 0 && passing < cells.len());
    assert_eq!(choose(&full), Ok(Choice::Settled(best)));
    for few in [vec![0], vec![5], vec![3, 9], all.clone().collect()] {
        let mut bounds: Vec<Bound> = cells.iter().map(|c| over(*c, &looks, few.iter().copied(), false)).collect();
        let mut rounds = 0;
        let settled = loop {
            match choose(&bounds).unwrap() {
                Choice::Next(cell) => {
                    // in two parts, as on several machines
                    let parts = [0, 1].map(|k| over(cell, &looks, all.clone().filter(|i| i % 2 == k), true));
                    let i = cells.iter().position(|c| *c == cell).unwrap();
                    bounds[i] = tighter(&bounds[i], &join(&parts).unwrap());
                    assert!(bounds[i].whole);
                    bounds = try_harden(&bounds, |i, c| Ok(score(&looks[i], c))).unwrap();
                    rounds += 1;
                }
                done => break done,
            }
        };
        println!("few {few:?}: {rounds} cells looked at whole");
        assert_eq!(settled, Choice::Settled(best));
        assert!(rounds <= 5);
        assert!(bounds.iter().zip(&full).all(|(b, f)| b.score >= f.score && (!b.whole || b == f)));
    }
    // a vehicle that nothing holds
    let wild = [look(9.0e10, 4.0e9, DISPERSED)];
    let none: Vec<Bound> = cells.iter().map(|c| over(*c, &wild, 0..1, false)).collect();
    assert_eq!(choose(&none), Ok(Choice::NonePasses));
}

#[test]
fn the_rule_by_hand() {
    let cell = |hz: f64, zeta: f64| Cell { hz, zeta };
    let b = |c: Cell, score: f64, whole: bool| Bound { cell: c, score, look: 7, seen: 1, whole };
    let (a, z, f) = (cell(0.1, 0.7), cell(0.1, 0.8), cell(0.2, 0.7));
    assert_eq!(choose(&[b(a, 1.2, true), b(z, 0.9, false), b(f, 1.4, true)]), Ok(Choice::Settled(b(f, 1.4, true))));
    assert_eq!(choose(&[b(f, 1.5, true), b(z, 1.5, true), b(a, 0.5, true)]), Ok(Choice::Settled(b(z, 1.5, true))));
    assert_eq!(choose(&[b(z, 1.5, true), b(a, 1.5, true)]), Ok(Choice::Settled(b(a, 1.5, true))));
    // only a bound, higher or equal and earlier: it has to be looked at
    assert_eq!(choose(&[b(f, 1.4, true), b(z, 1.6, false)]), Ok(Choice::Next(z)));
    assert_eq!(choose(&[b(f, 1.4, true), b(z, 1.4, false)]), Ok(Choice::Next(z)));
    assert_eq!(choose(&[b(a, 1.4, true), b(z, 1.4, false)]), Ok(Choice::Settled(b(a, 1.4, true))));
    assert_eq!(choose(&[b(a, 1.0, true)]), Ok(Choice::Settled(b(a, 1.0, true))));
    assert_eq!(choose(&[b(a, 0.99, true), b(f, 0.5, false)]), Ok(Choice::NonePasses));
    assert_eq!(choose(&[]), Err(InputError::OutOfDomain("no cells")));
    assert_eq!(Bound::unknown(a).try_with(0, f64::NAN), Err(InputError::NotFinite("score")));
    // parts: the lowest, whole only together, never of two cells
    assert_eq!(join(&[b(a, 2.0, true), b(a, 1.5, false)]), Some(Bound { seen: 2, ..b(a, 1.5, false) }));
    assert_eq!((join(&[b(a, 2.0, true), b(f, 1.5, true)]), join(&[])), (None, None));
    // equal scores keep the lower number, whatever came first
    assert_eq!(Bound::unknown(a).try_with(4, 1.0).unwrap().try_with(2, 1.0).unwrap().look, 2);
}

#[test]
fn score_is_margin_over_requirement() {
    let (c, l) = (Cell { hz: 0.13, zeta: 0.9 }, look(4.0e8, 4.0e9, UNDISPERSED));
    let j = l.try_judge(&c).unwrap();
    let value = |m: Margin| if let Margin::Value(v) = m { v } else { f64::INFINITY };
    let m = j.whole;
    let by_hand = (value(m.low_frequency_db) / 6.0).min(value(m.high_frequency_db) / 6.0).min(value(m.phase_deg) / 30.0);
    assert!(j.score == by_hand && (j.score >= PASSES) == m.meets(&UNDISPERSED));
    // half the requirement, twice the score of the gains; the phase is asked for less than double
    assert!(score(&look(4.0e8, 4.0e9, DISPERSED), &c) > j.score);
    // far more air than the flight computer believes
    assert_eq!(score(&look(9.0e9, 4.0e9, DISPERSED), &c), 0.0);
}

/// Prints seconds only: `cargo test --release --test C111_choose_gains -- --ignored --nocapture`.
#[test]
#[ignore]
fn time_of_one_score() {
    let (looks, cells) = (looks(), grid(3.0));
    let start = std::time::Instant::now();
    cells.iter().for_each(|c| looks.iter().for_each(|l| assert!(std::hint::black_box(l.try_judge(c)).is_ok())));
    println!("{:.1} µs", 1e6 * start.elapsed().as_secs_f64() / (cells.len() * looks.len()) as f64);
}
