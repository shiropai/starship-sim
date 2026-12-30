// Reserve for the table under Mach 5 that the guidance cannot know yet
// (C136_reserve_and_trim_method.md, section 2; rulings 129 and 130, section 4).
#![allow(dead_code)]

use super::entry_closed_flight::try_onward;
use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::gnc::entry3d::State3;
use starship_core::gnc::entry_estimate::Learned;
use starship_core::gnc::entry_free::Motion;
use std::rc::Rc;

/// C_N and C_A under Mach 5, each at the lower (0) or the upper (1) end.
pub const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
/// Between two banks that are looked at, and how fine the end of a search is [deg].
/// Both are the precision of the search, not of anything real.
pub const GRID: f64 = 5.0;
const FINE: f64 = 0.1;
const MOST_BANK: f64 = 90.0;
/// How long the bank of the plan stays while the coefficients are learned [s]: three
/// times the 5 s of the filter (NTRS 20250010732, table 3), 95 % of a step. Set by
/// ruling 134, section 2, not to be tuned.
pub const WAIT: f64 = 15.0;

pub struct Reserve<'a, T> {
    /// The motion of the guidance with one of `CORNERS` under Mach 5.
    pub below: Rc<dyn Fn(Learned, [f64; 2]) -> T + 'a>,
    /// Where to land (Earth-fixed, [m]).
    pub target: Vector3<f64>,
    pub grid: f64,
    /// [s]
    pub wait: f64,
    /// The first angle of attack [deg] of a programme that changes it under Mach 5:
    /// until then only the coefficients at that angle can be measured, so a second
    /// reserve is kept for the change (ruling 134, section 3).
    pub changes_from: Option<f64>,
    /// Always the bank that leaves the most instead of the nearest that leaves enough:
    /// a variant for the supervisor, in no batch.
    pub most: bool,
    /// Broken on purpose: what is missing counts as reserve.
    pub backwards: bool,
}

/// What a plan leaves for the four corners, along the way flown at the point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left {
    /// The least of the four, negative when the target is out of reach of one [m].
    pub margin: f64,
    /// Nearest and farthest end of each corner, seen from the target [m].
    pub spans: [[f64; 2]; 4],
    /// Between the way flown there and that to the target [deg].
    pub aside: f64,
}

/// What the reserve did in a flight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Log {
    /// Cycles before the point whose own plan left too little, and those of them that
    /// flew another plan.
    pub short: u32,
    pub changed: u32,
    /// The plan flown in the first and in the last cycle before the point.
    pub first: Option<Left>,
    pub last: Option<Left>,
}

impl Log {
    pub fn with(self, left: Left, short: bool, changed: bool) -> Self {
        Self { short: self.short + u32::from(short), changed: self.changed + u32::from(changed), first: self.first.or(Some(left)), last: Some(left) }
    }
}

/// `margin` = min(target − near, far − target) for every corner, the least of them.
pub fn margin(spans: &[[f64; 2]; 4]) -> f64 {
    spans.iter().map(|[near, far]| (-near).min(*far)).fold(f64::INFINITY, f64::min)
}

/// Written out: the derived one would ask `T: Clone`.
impl<T> Clone for Reserve<'_, T> {
    fn clone(&self) -> Self {
        Self { below: self.below.clone(), ..*self }
    }
}

/// Where a reserve is measured from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Mach5,
    Change,
}

impl<T: Motion> Reserve<'_, T> {
    /// What is still to come at `pose`, if anything a reserve is for.
    pub fn next(&self, m: &T, pose: T::Pose, t: f64) -> Option<Point> {
        if m.angles(pose, t).above {
            return Some(Point::Mach5);
        }
        self.changes_from.filter(|_| !self.passed(Point::Change, m, pose, t)).map(|_| Point::Change)
    }

    /// Whether a flight is past `point` at `pose`.
    pub fn passed(&self, point: Point, m: &T, pose: T::Pose, t: f64) -> bool {
        let a = m.angles(pose, t);
        match point {
            Point::Mach5 => !a.above,
            Point::Change => !a.above && self.changes_from.is_some_and(|first| a.alpha.angle != first || a.alpha.acceleration != 0.0),
        }
    }

    /// From the point `(t, s, pose)` where a plan passes a `Point`: every corner,
    /// first for `wait` with the orders of the plan, then at 0 and 90 deg of bank on
    /// `side`, without reversals.
    pub fn try_left(&self, corners: &[T; 4], side: f64, (t, s, pose): (f64, &State3, T::Pose)) -> Result<Left, InputError> {
        let onward = try_onward(s)?;
        let target = onward.along(&self.target);
        let mut spans = [[0.0; 2]; 4];
        for (span, m) in spans.iter_mut().zip(corners) {
            let (s, pose, t) = if self.wait > 0.0 { m.try_after(s, pose, t, self.wait).map(|(s, pose)| (s, pose, t + self.wait))? } else { (*s, pose, t) };
            let end = |bank: f64| m.try_predict(&s, m.try_order(pose, t, side * bank)?, t).map(|p| onward.along(&p.state.r) - target);
            let (upright, sideways) = (end(0.0)?, end(core::f64::consts::FRAC_PI_2)?);
            *span = [upright.min(sideways), upright.max(sideways)];
        }
        let level = |x: Vector3<f64>| x - s.r * (x.dot(&s.r) / s.r.norm_squared());
        let aside = level(s.v).angle(&level(self.target - s.r)).to_degrees();
        let sign = if self.backwards { -1.0 } else { 1.0 };
        Ok(Left { margin: sign * margin(&spans), spans, aside })
    }
}

/// Bank [rad] nearest to `own` that leaves enough, `own` itself leaving too little;
/// where none does, the one that leaves the most (`most`: always that one). `left` gives the margin of a bank.
pub fn try_bank(own: f64, grid: f64, most: bool, left: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    let own = own.to_degrees();
    let at = |deg: f64| left(deg.to_radians());
    let whole = (0..=(MOST_BANK / grid).round() as u32).map(|i| f64::from(i) * grid);
    let (under, over): (Vec<f64>, Vec<f64>) = whole.filter(|x| *x != own).partition(|x| *x < own);
    let mut looked = vec![(own, at(own)?)];
    let mut enough: Vec<f64> = Vec::new();
    for way in [under.into_iter().rev().collect::<Vec<_>>(), over] {
        let mut before = own;
        for bank in way {
            // farther than what the other side has found
            if enough.first().is_some_and(|b| (before - own).abs() > (b - own).abs()) {
                break;
            }
            let m = at(bank)?;
            looked.push((bank, m));
            if m >= 0.0 && !most {
                enough.push(try_edge(before, bank, &at)?);
                break;
            }
            before = bank;
        }
    }
    if let Some(bank) = enough.into_iter().min_by(|a, b| (a - own).abs().total_cmp(&(b - own).abs())) {
        return Ok(bank.to_radians());
    }
    let best = looked.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).ok_or(InputError::OutOfDomain("bank"))?;
    let top = try_most(best, grid, &at)?;
    if most || at(top)? < 0.0 {
        return Ok(top.to_radians());
    }
    // enough only between two banks of the grid: a degree of bank is 25 km early on
    let short = if top > own { (top - grid).max(own) } else { (top + grid).min(own) };
    try_edge(short, top, &at).map(f64::to_radians)
}

/// Between `short`, that leaves too little, and `enough`: the edge, on the good side.
fn try_edge(mut short: f64, mut enough: f64, at: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    while (enough - short).abs() > FINE {
        let middle = 0.5 * (short + enough);
        if at(middle)? >= 0.0 { enough = middle } else { short = middle }
    }
    Ok(enough)
}

/// Golden section on both sides of the best bank looked at; never worse than it.
fn try_most(best: (f64, f64), grid: f64, at: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    let share = 0.5 * (5f64.sqrt() - 1.0);
    let (mut low, mut high) = ((best.0 - grid).max(0.0), (best.0 + grid).min(MOST_BANK));
    let look = |x: f64| at(x).map(|m| (x, m));
    let (mut a, mut b) = (look(high - share * (high - low))?, look(low + share * (high - low))?);
    let mut most = [best, a, b].into_iter().fold(best, |x, y| if y.1 > x.1 { y } else { x });
    while high - low > FINE {
        if a.1 >= b.1 {
            (high, b) = (b.0, a);
            a = look(high - share * (high - low))?;
        } else {
            (low, a) = (a.0, b);
            b = look(low + share * (high - low))?;
        }
        most = [a, b].into_iter().fold(most, |x, y| if y.1 > x.1 { y } else { x });
    }
    Ok(most.0)
}
