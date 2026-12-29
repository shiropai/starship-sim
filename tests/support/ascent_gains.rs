// The choice of the gains of C111 (method, section 3): one pair of frequency and
// damping for the whole ascent, the one whose worst margin over what is required
// is largest. Works on a list of `Look`s; where they come from is not its business.
#![allow(dead_code)]

use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::AscentPlane;
use starship_core::gnc::ascent_margins::{try_look, Judged, Requirement};
use starship_core::gnc::attitude::{try_gains, Actuator, Gains, Plant};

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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub plane: AscentPlane,
    pub actuator: Actuator,
    pub period: f64,
    pub believed: Plant,
    pub required: Requirement,
}

impl Look {
    pub fn try_gains(&self, c: &Cell) -> Result<Gains, InputError> {
        try_gains(&self.believed, 2.0 * std::f64::consts::PI * c.hz, c.zeta)
    }

    /// Smallest margin over its requirement: 1 just passes, 0 when the attitude is
    /// not held (ruling 128, section 2 for a slow drift).
    pub fn try_judge(&self, c: &Cell) -> Result<Judged, InputError> {
        try_look(&self.plane, &self.actuator, self.period, &self.try_gains(c)?, &self.required)
    }
}

/// Score that just passes.
pub const PASSES: f64 = 1.0;

/// What is known of one cell: the lowest score so far, where (a number the caller
/// gives), and whether nothing is left to look at. Until then the score is only an
/// upper bound: more looks can lower it, never raise it (ruling 128, section 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bound {
    pub cell: Cell,
    pub score: f64,
    pub look: usize,
    pub seen: usize,
    pub whole: bool,
}

impl Bound {
    pub fn unknown(cell: Cell) -> Self {
        Self { cell, score: f64::INFINITY, look: usize::MAX, seen: 0, whole: false }
    }

    /// With one more score; equal scores keep the lower number.
    pub fn try_with(self, look: usize, score: f64) -> Result<Self, InputError> {
        if score.is_nan() {
            return Err(InputError::NotFinite("score"));
        }
        let lower = score < self.score || (score == self.score && look < self.look);
        let (score, look) = if lower { (score, look) } else { (self.score, self.look) };
        Ok(Self { score, look, seen: self.seen + 1, ..self })
    }
}

/// The parts of one search of one cell together: whole when every part is.
pub fn join(parts: &[Bound]) -> Option<Bound> {
    let first = parts.first()?;
    if parts.iter().any(|p| p.cell != first.cell) {
        return None;
    }
    let least = parts.iter().copied().reduce(|a, b| if (b.score, b.look) < (a.score, a.look) { b } else { a })?;
    Some(Bound { seen: parts.iter().map(|p| p.seen).sum(), whole: parts.iter().all(|p| p.whole), ..least })
}

/// Two searches of one cell, the second over everything or not: the lower score
/// holds, and it is the true one when the second was whole.
pub fn tighter(old: &Bound, new: &Bound) -> Bound {
    if new.whole || (new.score, new.look) < (old.score, old.look) { *new } else { Bound { seen: old.seen + new.seen, ..*old } }
}

/// Every cell at every look that was the lowest of some cell: what is hard for one
/// is mostly hard for all. Only lowers bounds; a cell already whole stays as it is.
pub fn try_harden(bounds: &[Bound], score: impl Fn(usize, &Cell) -> Result<f64, InputError>) -> Result<Vec<Bound>, InputError> {
    let hard: std::collections::BTreeSet<usize> = bounds.iter().filter(|b| b.seen > 0).map(|b| b.look).collect();
    bounds.iter().map(|b| if b.whole { Ok(*b) } else { hard.iter().try_fold(*b, |b, i| b.try_with(*i, score(*i, &b.cell)?)) }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    /// The largest true worst score, the lower frequency when equal, then the lower
    /// damping. No bound of another cell is above it, so it is the one that looking
    /// at everything would name.
    Settled(Bound),
    /// No cell can pass: every bound is below 1. Nothing is chosen.
    NonePasses,
    /// This cell has the highest bound and has to be looked at whole.
    Next(Cell),
}

/// Cells in the order in which they could be chosen.
pub fn ranked(bounds: &[Bound]) -> Vec<Bound> {
    let mut all = bounds.to_vec();
    all.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.cell.hz.total_cmp(&b.cell.hz)).then(a.cell.zeta.total_cmp(&b.cell.zeta)));
    all
}

pub fn choose(bounds: &[Bound]) -> Result<Choice, InputError> {
    let best = *ranked(bounds).first().ok_or(InputError::OutOfDomain("no cells"))?;
    Ok(match best {
        b if b.score < PASSES => Choice::NonePasses,
        b if b.whole => Choice::Settled(b),
        b => Choice::Next(b.cell),
    })
}
