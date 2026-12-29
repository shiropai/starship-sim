// The choice of the gains of C111 (method, section 3): one pair of frequency and
// damping for the whole ascent, the one whose worst margin over what is required
// is largest. Works on a list of `Look`s; where they come from is not its business.
#![allow(dead_code)]

use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::CommandToAttitude;
use starship_core::gnc::ascent_margins::{try_rigid_margins, Requirement, RigidMargins};
use starship_core::gnc::attitude::{try_gains, Plant};
use starship_core::gnc::margins::Margin;

/// One pair of the grid: frequency [Hz] and damping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub hz: f64,
    pub zeta: f64,
}

/// Damping 0.7 to 1.4 in steps of 0.1, frequency from 0.05 Hz in steps of
/// 0.01 Hz up to a tenth of `bandwidth` [Hz]; the lower frequency first.
pub fn grid(bandwidth: f64) -> Vec<Cell> {
    // counted in hundredths, so that rounding cannot drop the last step
    let last = (10.0 * bandwidth + 1e-9).floor() as u32;
    (5..=last).flat_map(|h| (7..=14).map(move |z| Cell { hz: f64::from(h) / 100.0, zeta: f64::from(z) / 10.0 })).collect()
}

/// One plane at one moment of one combination: how it answers, what the flight
/// computer believes it to be, and the margins it must have.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub model: CommandToAttitude,
    pub believed: Plant,
    pub required: Requirement,
}

impl Look {
    pub fn try_margins(&self, c: &Cell) -> Result<RigidMargins, InputError> {
        try_rigid_margins(&self.model, &try_gains(&self.believed, 2.0 * std::f64::consts::PI * c.hz, c.zeta)?)
    }

    /// Smallest margin over its requirement: 1 just passes. A margin without a
    /// limit does not count; an unstable loop has 0.
    pub fn try_score(&self, c: &Cell) -> Result<f64, InputError> {
        let m = self.try_margins(c)?;
        if m.unstable_poles != 0 {
            return Ok(0.0);
        }
        let share = |m: Margin, need: f64| if let Margin::Value(v) = m { v / need } else { f64::INFINITY };
        Ok(share(m.low_frequency_db, self.required.gain_db).min(share(m.high_frequency_db, self.required.gain_db)).min(share(m.phase_deg, self.required.phase_deg)))
    }
}

/// A cell, its worst score and the look that has it. When `whole` is false the
/// search stopped at a score that already failed; the true one is not higher.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Worst {
    pub cell: Cell,
    pub score: f64,
    pub look: usize,
    pub whole: bool,
}

/// Score that just passes.
pub const PASSES: f64 = 1.0;

/// Worst score of every cell over `count` looks. Exact for every cell that
/// passes; one that fails is left at its first failure. The look that failed the
/// last cell is tried first, which changes the time and nothing else.
pub fn try_worst(cells: &[Cell], count: usize, score: impl Fn(usize, &Cell) -> Result<f64, InputError>) -> Result<Vec<Worst>, InputError> {
    if count == 0 {
        return Err(InputError::OutOfDomain("no looks"));
    }
    let mut first = 0;
    cells
        .iter()
        .map(|cell| {
            let mut worst = Worst { cell: *cell, score: f64::INFINITY, look: first, whole: true };
            for (n, i) in std::iter::once(first).chain((0..count).filter(|i| *i != first)).enumerate() {
                let s = score(i, cell)?;
                if s.is_nan() {
                    return Err(InputError::NotFinite("score"));
                }
                // equal scores keep the lower place, whatever was tried first
                if s < worst.score || (s == worst.score && i < worst.look) {
                    worst = Worst { score: s, look: i, ..worst };
                }
                if s < PASSES {
                    worst.whole = n + 1 == count;
                    first = i;
                    break;
                }
            }
            Ok(worst)
        })
        .collect()
}

/// The cell to use: the largest worst score, the lower frequency when equal, then
/// the lower damping; None when no cell passes, and then nothing is chosen.
pub fn choose(worst: &[Worst]) -> Option<Worst> {
    worst.iter().filter(|w| w.score >= PASSES).copied().reduce(|best, w| {
        let earlier = (w.cell.hz, w.cell.zeta) < (best.cell.hz, best.cell.zeta);
        if w.score > best.score || (w.score == best.score && earlier) { w } else { best }
    })
}
