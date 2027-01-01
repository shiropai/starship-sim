//! Reserve for the table under Mach 5 that the guidance cannot know yet
//! (C136_reserve_and_trim_method.md, section 2; rulings 129 and 130, section 4).

use super::ahead::{try_ahead, try_onward, ONWARD, TARGET};
use nalgebra::Vector3;
use crate::check::{self, InputError};
use crate::gnc::entry3d::{FlipPoint, State3};
use crate::gnc::entry_estimate::Learned;
use crate::gnc::entry_free::Motion;
use crate::gnc::entry_plan::turns;
use crate::gnc::entry_room::{Pile, Short};
use crate::math::atan2;
use std::rc::Rc;

/// C_N and C_A under Mach 5, each at the lower (0) or the upper (1) end.
pub const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
/// Most of them at a time: every one above with every one under Mach 5.
pub const MOST_CORNERS: usize = CORNERS.len() * CORNERS.len();
/// The guidance's motion with the coefficients of each.
pub type Corners<T> = Pile<T, MOST_CORNERS>;
/// Between two banks that are looked at, and how fine the end of a search is [deg].
/// Both are the precision of the search, not of anything real.
pub const GRID: f64 = 5.0;
const FINE: f64 = 0.1;
const MOST_BANK: f64 = 90.0;
/// How long the bank of the plan stays while the coefficients are learned [s]: three
/// times the 5 s of the filter (NTRS 20250010732, table 3), 95 % of a step. Set by
/// ruling 134, section 2, not to be tuned.
pub const WAIT: f64 = 15.0;

/// Parts (2) and (3) of ruling 135, section 2, each on its own for the checks. Part
/// (1), a reserve under Mach 5, failed its check and is not here (ruling 136).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// (2) The ends are flown with the reversals that the plan still has.
    pub reversals: bool,
    /// (3) Until they are measured, also the coefficients above Mach 5 are unknown.
    pub learning: bool,
}

/// The motion of the guidance with C_N and C_A at the places given: above Mach 5
/// (None: the guidance's own) and under it.
pub type Bodies<'a, T> = Rc<dyn Fn(Learned, Option<[f64; 2]>, [f64; 2]) -> T + 'a>;

/// The same that hold what was learned until the turn to the belly is over, and C_N and
/// C_A of the table at the places given from then on.
pub type LateBodies<'a, T> = Rc<dyn Fn(Learned, [f64; 2]) -> T + 'a>;

pub struct Reserve<'a, T> {
    pub bodies: Bodies<'a, T>,
    /// Ruling 147: the change of the coefficients as late as it can be, in the reserve
    /// for the change only; `bodies` has it as early as it can be.
    pub late: Option<LateBodies<'a, T>>,
    pub parts: Parts,
    /// The coefficients above Mach 5 are known from the start: only in a check, with
    /// the guidance's own the real ones and sensors without errors.
    pub above_known: bool,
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
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    /// The least of all corners, negative when the target is out of reach of one [m].
    pub margin: f64,
    /// Nearest and farthest end of each corner, seen from the target [m].
    pub spans: Short<[f64; 2], MOST_CORNERS>,
    /// Between the way flown there and that to the target [deg].
    pub aside: f64,
}

/// What the reserve did in a flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log {
    /// Cycles before the point whose own plan left too little, and those of them that
    /// flew another plan.
    pub short: u32,
    pub changed: u32,
    /// Cycles in which even the plan flown left too little.
    pub below_zero: u32,
    /// The plan flown in the first and in the last cycle before the point.
    pub first: Option<Left>,
    pub last: Option<Left>,
}

impl Log {
    pub(super) fn with(self, left: Left, short: bool, changed: bool) -> Self {
        let below_zero = self.below_zero + u32::from(left.margin < 0.0);
        Self { short: self.short + u32::from(short), changed: self.changed + u32::from(changed), below_zero, first: self.first.or_else(|| Some(left.clone())), last: Some(left) }
    }
}

/// `margin` = min(target − near, far − target) for every corner, the least of them.
pub fn margin(spans: &[[f64; 2]]) -> f64 {
    spans.iter().map(|[near, far]| (-near).min(*far)).fold(f64::INFINITY, f64::min)
}

/// Written out: the derived one would ask `T: Clone`.
impl<T> Clone for Reserve<'_, T> {
    fn clone(&self) -> Self {
        Self { bodies: self.bodies.clone(), late: self.late.clone(), ..*self }
    }
}

/// Where a reserve is measured from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Mach5,
    Change,
    /// Before the coefficients above Mach 5 are measured: where learning begins.
    Learning,
}

/// Since when the filter learns above Mach 5 [s].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clocks {
    pub above: Option<f64>,
}

impl Clocks {
    pub(super) fn measured(since: Option<f64>, t: f64) -> bool {
        since.is_some_and(|x| t >= x + WAIT)
    }
}

/// Where the ends of a plan are flown from: its state, the bank it flies there, the
/// reversals it still has, and how long it stays as it is [s].
pub struct Start<'s, P> {
    pub t: f64,
    pub s: &'s State3,
    pub pose: P,
    pub sigma: f64,
    pub times: &'s [f64],
    pub wait: f64,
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
            // judged by the acceleration, not by the pose (`Mission::try_left`)
            Point::Learning => true,
        }
    }

    /// From the point `(t, s, pose)` where a plan passes a `Point`: every corner,
    /// first for `wait` with the orders of the plan, then at 0 and 90 deg of bank on
    /// `side`, without reversals.
    pub fn try_left<'c>(&self, corners: impl IntoIterator<Item = &'c T>, side: f64, (t, s, pose): (f64, &State3, T::Pose)) -> Result<Left, InputError>
    where
        T: 'c,
    {
        self.try_left_with(corners, &Start { t, s, pose, sigma: side, times: &[], wait: self.wait })
    }

    /// The same with the reversals `times` of the plan, while it waits and at 90 deg;
    /// at 0 deg there is nothing to reverse. The ends begin on the side of `sigma`.
    pub(super) fn try_left_with<'c>(&self, corners: impl IntoIterator<Item = &'c T>, from: &Start<T::Pose>) -> Result<Left, InputError>
    where
        T: 'c,
    {
        let s = from.s;
        let onward = try_onward(s)?;
        let target = try_ahead(&onward, &self.target, TARGET)?;
        let mut spans = Short::default();
        for m in corners {
            let (s, pose, t, sigma, left) = try_wait(m, from)?;
            let side = 1f64.copysign(sigma);
            let along = |p: &FlipPoint| try_ahead(&onward, &p.state.r, ONWARD).map(|x| x - target);
            let upright = along(&m.try_predict(&s, m.try_order(pose, t, side * 0.0)?, t)?)?;
            let bank = side * core::f64::consts::FRAC_PI_2;
            let sideways = along(&m.try_predict_turns(&s, m.try_order(pose, t, bank)?, t, &*turns(left, bank)?)?.flip)?;
            spans.try_push([upright.min(sideways), upright.max(sideways)])?;
        }
        let level = |x: Vector3<f64>| x - s.r * (x.dot(&s.r) / s.r.norm_squared());
        let (flies, lies) = (level(s.v), level(self.target - s.r));
        let aside = atan2(flies.cross(&lies).norm(), flies.dot(&lies)).to_degrees();
        let sign = if self.backwards { -1.0 } else { 1.0 };
        Ok(Left { margin: sign * margin(&spans), spans, aside })
    }
}

/// The plan as it is, its reversals included, until the wait is over: state, pose,
/// time, bank and the reversals still left.
#[allow(clippy::type_complexity)]
fn try_wait<'s, T: Motion>(m: &T, from: &Start<'s, T::Pose>) -> Result<(State3, T::Pose, f64, f64, &'s [f64]), InputError> {
    let (mut s, mut pose, mut t, mut sigma) = (*from.s, from.pose, from.t, from.sigma);
    let end = from.t + from.wait;
    let (within, left) = from.times.split_at(from.times.partition_point(|x| *x < end));
    if from.wait > 0.0 {
        for turn in within {
            (s, pose) = m.try_after(&s, pose, t, turn - t)?;
            (t, sigma) = (*turn, -sigma);
            pose = m.try_order(pose, t, sigma)?;
        }
        (s, pose) = m.try_after(&s, pose, t, end - t)?;
        t = end;
    }
    Ok((s, pose, t, sigma, left))
}

/// Bank [rad] nearest to `own` that leaves enough, `own` itself leaving too little;
/// where none does, the one that leaves the most (`most`: always that one). `left` gives the margin of a bank.
pub fn try_bank(own: f64, grid: f64, most: bool, left: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<f64, InputError> {
    check::finite("bank", own)?;
    check::positive("grid", grid)?;
    let own = own.to_degrees();
    let at = |deg: f64| left(deg.to_radians());
    let last = (MOST_BANK / grid).round() as u32;
    let mut best = (own, at(own)?);
    let mut enough: Option<f64> = None;
    for down in [true, false] {
        let way = (0..=last).map(|i| f64::from(if down { last - i } else { i }) * grid).filter(|x| *x != own && (*x < own) == down);
        let mut before = own;
        for bank in way {
            // farther than what the other side has found
            if enough.is_some_and(|b| (before - own).abs() > (b - own).abs()) {
                break;
            }
            let m = at(bank)?;
            if m.total_cmp(&best.1).is_ge() {
                best = (bank, m);
            }
            if m >= 0.0 && !most {
                let edge = try_edge(before, bank, &at)?;
                enough = Some(enough.filter(|b| (b - own).abs().total_cmp(&(edge - own).abs()).is_le()).unwrap_or(edge));
                break;
            }
            before = bank;
        }
    }
    if let Some(bank) = enough {
        return Ok(bank.to_radians());
    }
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
