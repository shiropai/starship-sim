// Trim of the angle of attack under Mach 5 (C136_reserve_and_trim_method.md,
// section 3; rulings 129 and 130, section 4).
#![allow(dead_code)]

use starship_core::check::InputError;

/// Largest trim [deg]: that of the Space Shuttle, by analogy (method, section 3.1).
/// That the Ship can hold it is not shown.
pub const MOST: f64 = 3.0;
/// How fine the search is [deg]: 3 deg carry up to 9.5 km, so this is 0.03 km.
const FINE: f64 = 0.01;

/// What the trim did in a flight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Log {
    /// Cycles with an order that is not 0, and those of them at the limit.
    pub cycles: u32,
    pub at_the_limit: u32,
    /// Largest order either way [deg].
    pub least: f64,
    pub most: f64,
    /// The last order.
    pub last: f64,
    /// Side of the last order that was not 0, kept over a 0, and how often it changed
    /// (ruling 146, section 3 item 3).
    pub side: f64,
    pub changes: u32,
}

impl Log {
    pub fn with(self, by: f64) -> Self {
        let side = if by == 0.0 { self.side } else { by.signum() };
        let changes = self.changes + u32::from(self.side != 0.0 && side != self.side);
        Self { side, changes, cycles: self.cycles + u32::from(by != 0.0), at_the_limit: self.at_the_limit + u32::from(by.abs() >= MOST), least: self.least.min(by), most: self.most.max(by), last: by }
    }
}

/// Which side the trim was on last (0: none yet), and by how much the other side has to
/// end nearer before the trim changes sides [m].
#[derive(Clone, Copy, Debug)]
pub struct Stay {
    pub side: f64,
    pub unless: f64,
}

/// `try_by`, but on the side of the last trim as long as the other one does not end
/// nearer by more than `unless` (docs/findings/C136_place_method.md, section 4).
pub fn try_staying(last: f64, stay: Stay, past: &dyn Fn(f64, f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    let free = try_by(last, past)?;
    if stay.side == 0.0 || free * stay.side >= 0.0 {
        return Ok(free);
    }
    let ends = [past(0.0, 0.0)?, past(0.0, core::f64::consts::FRAC_PI_2)?];
    let (bank, still) = if ends[0].abs() <= ends[1].abs() { (0.0, ends[0]) } else { (core::f64::consts::FRAC_PI_2, ends[1]) };
    let most = stay.side * MOST;
    let farthest = past(most, bank)?;
    let own = if farthest * still <= 0.0 {
        try_edge(most, still, bank, past)?
    } else if farthest.abs() < still.abs() {
        most
    } else {
        0.0
    };
    Ok(if past(own, bank)?.abs() - past(free, bank)?.abs() > stay.unless { free } else { own })
}

/// Trim [deg] for this cycle. The `last` one stays while the target lies between the
/// ends of the bank with it (ruling 135, section 3). `past` gives how far past the target the end is for a
/// trim and a bank [m]. 0 when the target lies between the ends of the bank; else the
/// trim that brings the nearer end to it, or as near as it goes.
pub fn try_by(last: f64, past: &dyn Fn(f64, f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    let ends = [0.0, core::f64::consts::FRAC_PI_2];
    if last != 0.0 && past(last, ends[0])? * past(last, ends[1])? <= 0.0 {
        return Ok(last);
    }
    let [upright, sideways] = [past(0.0, ends[0])?, past(0.0, ends[1])?];
    if upright * sideways <= 0.0 {
        return Ok(0.0);
    }
    let (bank, still) = if upright.abs() <= sideways.abs() { (ends[0], upright) } else { (ends[1], sideways) };
    let sides = [(-MOST, past(-MOST, bank)?), (MOST, past(MOST, bank)?)];
    let near = |x: &(f64, f64), y: &(f64, f64)| x.1.abs().total_cmp(&y.1.abs());
    let Some((far, _)) = sides.iter().filter(|x| x.1 * still <= 0.0).min_by(|x, y| near(x, y)) else {
        return Ok([(0.0, still), sides[0], sides[1]].iter().min_by(|x, y| near(x, y)).map_or(0.0, |x| x.0));
    };
    try_edge(*far, still, bank, past)
}

/// The smallest trim towards `far` [deg] that brings the end at `bank` to the target,
/// on its other side; `still`: where the end is without one.
fn try_edge(far: f64, still: f64, bank: f64, past: &dyn Fn(f64, f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    let (mut short, mut over) = (0.0, far);
    while (over - short).abs() > FINE {
        let middle = 0.5 * (short + over);
        if past(middle, bank)? * still > 0.0 { short = middle } else { over = middle }
    }
    Ok(over)
}
