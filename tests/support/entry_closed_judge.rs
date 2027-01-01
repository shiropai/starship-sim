// What the flights of the closed loop are judged by, and looks at single parts of the
// guidance: how far the real coefficients carry, where the corners of the reserve end, the
// same orders with another step. The product does not have it.
#![allow(dead_code)]

use super::entry_closed_past::{try_error, Past};
use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::gnc::closed::ahead::{nearer_first, try_ahead, END};
use starship_core::gnc::closed::flight::{Given, Mission};
use starship_core::gnc::closed::orders::{Order, MOST_RATIO};
use starship_core::gnc::closed::reserve::{try_bank, Point, Reserve, CORNERS};
use starship_core::gnc::closed::GUIDANCE_PERIOD;
use starship_core::gnc::entry3d::{ellipsoid_height, State3};
use starship_core::gnc::entry_estimate::{Correction, Learned};
use starship_core::gnc::entry_free::Motion;
use starship_core::gnc::entry_plan::{cycle, turns, From, Planner};
use starship_core::gnc::entry_range::Reversals;
use starship_core::gnc::entry_room::Moments;

/// Longest flight [guidance periods].
const LONGEST: u32 = 5_000;

/// Where the ends of `Judge::try_common_not_covered` are flown from: Mach 5, the last
/// moment before the turn to the belly, or as soon as it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begin {
    Mach5,
    Turn,
    Belly,
}

pub trait Judge<P> {
    fn try_common_from_the_change(&self, bank: f64) -> Result<f64, InputError>;
    fn try_first_search(&self, own: f64, grid: f64) -> Result<(f64, f64), InputError>;
    fn try_steady_ends(&self, allowed: f64) -> Result<Vec<(f64, State3)>, InputError>;
    fn try_steady_flown(&self, bank: f64, by: f64, past: &[Past], allowed: f64) -> Result<State3, InputError>;
    fn try_reach_flown(&self, by: f64, past: &[Past], allowed: f64) -> Result<[f64; 2], InputError>;
    fn try_ends_from_the_change(&self, bank: f64, banks: &[f64]) -> Result<(State3, Vec<Vector3<f64>>), InputError>;
    fn try_spans_before_the_turn(&self, bank: f64) -> Result<Vec<[f64; 2]>, InputError>;
    fn try_common_not_covered(&self, bank: f64, begin: Begin, wait: f64) -> Result<[f64; 4], InputError>;
    fn try_again(&self, given: &[Given<P>], first_sigma: f64, steps: u32) -> Result<(State3, f64), InputError>;
}

/// The flight without sensor errors at one bank angle [rad], up to `begin`, and the
/// landings at 0 and 90 deg of bank from there with the corners of the reserve.
/// `wait` [s] as in the reserve.
#[allow(clippy::type_complexity)]
fn try_corners_from<T: Motion, G: Fn(Learned) -> T>(x: &Mission<T, G>, bank: f64, begin: Begin, wait: f64) -> Result<(Vec<[f64; 2]>, (f64, State3, T::Pose)), InputError> {
    let r = x.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
    let m = &x.truth;
    let flown = m.try_predict_turns(&x.start, m.try_start(&x.start, x.side * bank)?, 0.0, &[])?;
    let turning = |(t, _, pose): &&(f64, State3, T::Pose)| r.passed(Point::Change, m, *pose, *t);
    let found = match begin {
        Begin::Mach5 => flown.track.iter().find(|(t, _, pose)| r.passed(Point::Mach5, m, *pose, *t)),
        Begin::Turn => flown.track.iter().take_while(|x| !turning(x)).last(),
        Begin::Belly => flown.track.iter().skip_while(|x| !turning(x)).find(|(t, _, pose)| m.angles(*pose, *t).alpha.acceleration == 0.0),
    };
    let (t, s, pose) = found.ok_or(InputError::OutOfDomain("never at the point of the reserve"))?;
    // what the guidance has learned there: the real place
    let (h, speed) = (ellipsoid_height(&s.r), s.v.norm());
    let real = x.truth_body.shape.place(x.truth_body.place.below, speed / x.truth_air.try_air(h)?.speed_of_sound, m.angles(*pose, *t).alpha.angle);
    let learned = Learned::NONE.with(false, Correction { place: Some(real), ..Correction::NONE });
    let point = if begin == Begin::Mach5 { Point::Mach5 } else { Point::Change };
    let spans = Reserve { wait, ..r.clone() }.try_left(Mission::<T, G>::corners(r, point, learned)?.iter(), x.side, (*t, s, *pose))?.spans;
    Ok((spans.to_vec(), (*t, s.clone(), *pose)))
}

impl<T: Motion, G: Fn(Learned) -> T> Judge<T::Pose> for Mission<'_, T, G> {
    /// With the true coefficients and one `bank` [rad] down to the last second before
    /// the change of the angle of attack: what all four corners reach together from there without a wait [m].
    fn try_common_from_the_change(&self, bank: f64) -> Result<f64, InputError> {
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let (m, corners) = (&self.truth, CORNERS.map(|c| (r.bodies)(Learned::NONE, None, c)));
        let flown = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
        let (t, s, pose) = flown.track.iter().take_while(|(t, _, pose)| !r.passed(Point::Change, m, *pose, *t)).last().ok_or(InputError::OutOfDomain("never before the change"))?;
        let spans = Reserve { wait: 0.0, ..r.clone() }.try_left(&corners, self.side, (*t, s, *pose))?.spans;
        Ok(spans.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min) - spans.iter().map(|x| x[0]).fold(f64::NEG_INFINITY, f64::max))
    }

    /// What the search of the reserve finds from the start with the grid `grid`, the own
    /// plan at the bank `own` [rad] without reversals: that bank and its margin [m].
    fn try_first_search(&self, own: f64, grid: f64) -> Result<(f64, f64), InputError> {
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let (m, corners) = ((self.onboard)(Learned::NONE), CORNERS.map(|c| (r.bodies)(Learned::NONE, None, c)));
        let left = |bank: f64| {
            let flown = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
            let (t, s, pose) = flown.track.iter().find(|(t, _, pose)| !m.angles(*pose, *t).above).ok_or(InputError::OutOfDomain("never below Mach 5"))?;
            r.try_left(&corners, self.side, (*t, s, *pose)).map(|x| x.margin)
        };
        let found = try_bank(own, grid, r.most, &left)?;
        Ok((found, left(found)?))
    }

    /// Ends of flights with the true coefficients at every 5 deg of bank from 0 to
    /// 90, reversals included: proof that a point cannot be reached.
    fn try_steady_ends(&self, allowed: f64) -> Result<Vec<(f64, State3)>, InputError> {
        (0..=18).map(|i| 5.0 * f64::from(i)).map(|deg| self.try_steady(&self.truth, self.side * deg.to_radians(), allowed).map(|p| (deg, p.state))).collect()
    }

    /// The real coefficients at one `bank` [rad], flown with the attitude errors of
    /// a flight that is over (`past`, see `try_error`); reversals after the rule of the guidance, planned with everything known (ruling 127, section 2).
    /// `by`: trim [deg] as soon as the Ship is at the angle under Mach 5.
    fn try_steady_flown(&self, bank: f64, by: f64, past: &[Past], allowed: f64) -> Result<State3, InputError> {
        let m = &self.truth;
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        let mut ship = self.try_ship(self.side * bank)?;
        let (mut side, mut free, mut times, mut plan) = (self.side, 0.0, Moments::default(), Reversals { allowed, left: 0 });
        for cycle_number in 0..LONGEST {
            let t = f64::from(cycle_number) * GUIDANCE_PERIOD;
            let sigma = side * bank;
            let trimmed = if by == 0.0 { None } else { m.try_trim(ship.pose, t, by)? };
            let pose = m.try_order(trimmed.unwrap_or(ship.pose), t, sigma)?;
            let found = planner.try_times(From { state: &ship.s, pose, t, sigma, free }, plan, &times)?;
            plan = found.plan.unwrap_or(plan);
            let ordered = m.try_plan_angle(&ship.s, pose, t, GUIDANCE_PERIOD, &turns(&found.times, sigma)?)?;
            let (turn, later) = cycle(&found.times, t + GUIDANCE_PERIOD)?;
            times = later;
            if let Some(at) = turn {
                (side, free) = (-side, at + m.try_turn_time(2.0 * bank)?);
                plan = Reversals { left: plan.left.saturating_sub(1), ..plan };
            }
            let speed = ship.s.v.norm();
            let given = Given { order: Order { before: sigma, turn: turn.map(|x| x - t) }, ordered, error: try_error(past, cycle_number as usize, speed)?, speed };
            if let Some((state, _)) = self.try_cycle(&mut ship, t, &given, self.steps, None, &mut ())? {
                return Ok(state);
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }

    /// Nearest and farthest along the corridor [m] of `try_steady_flown`.
    fn try_reach_flown(&self, by: f64, past: &[Past], allowed: f64) -> Result<[f64; 2], InputError> {
        let far = |bank: f64| self.try_steady_flown(bank, by, past, allowed).and_then(|s| try_ahead(&self.corridor, &s.r, END));
        Ok(nearer_first([far(0.0)?, far(core::f64::consts::FRAC_PI_2)?]))
    }

    /// With the true coefficients and one `bank` [rad] down to Mach 5: the state there,
    /// and where the flights with each of `banks` end from there (Earth-fixed, [m]).
    fn try_ends_from_the_change(&self, bank: f64, banks: &[f64]) -> Result<(State3, Vec<Vector3<f64>>), InputError> {
        let m = &self.truth;
        let above = m.try_predict_turns(&self.start, m.try_start(&self.start, self.side * bank)?, 0.0, &[])?;
        let (t, s, pose) = above.track.iter().find(|(t, _, pose)| !m.angles(*pose, *t).above).ok_or(InputError::OutOfDomain("never below Mach 5"))?;
        let ends = banks.iter().map(|b| m.try_predict(s, m.try_order(*pose, *t, self.side * b)?, *t).map(|p| p.state.r)).collect::<Result<_, _>>()?;
        Ok((*s, ends))
    }

    /// The landings of the corners right before the turn to the belly, without the wait.
    fn try_spans_before_the_turn(&self, bank: f64) -> Result<Vec<[f64; 2]>, InputError> {
        Ok(try_corners_from(self, bank, Begin::Turn, 0.0)?.0)
    }

    /// Ruling 146, section 3 item 1: with the true coefficients at one `bank` [rad] down to
    /// `begin`, and from there at 0 and 90 deg of bank: how far the true ends stay within
    /// the range that the corners have in common [m]; above 0 M does not hold for them. First for the change
    /// of the coefficients as early as it can be, as late, and both (ruling 147; the same
    /// where there is none), then the allowed distance. `wait` [s] as in the reserve.
    fn try_common_not_covered(&self, bank: f64, begin: Begin, wait: f64) -> Result<[f64; 4], InputError> {
        let (spans, (t, s, pose)) = try_corners_from(self, bank, begin, wait)?;
        let r = self.reserve.as_ref().ok_or(InputError::OutOfDomain("no reserve"))?;
        let own = Reserve { wait, ..r.clone() }.try_left(std::slice::from_ref(&self.truth), self.side, (t, &s, pose))?.spans[0];
        let lack = |spans: &[[f64; 2]]| {
            let (near, far) = (spans.iter().map(|x| x[0]).fold(f64::NEG_INFINITY, f64::max), spans.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min));
            (far - own[1]).max(own[0] - near)
        };
        let (_, flip) = self.try_first(&(self.onboard)(Learned::NONE))?;
        Ok([lack(&spans[..4]), lack(&spans[spans.len() - 4..]), lack(&spans), flip.state.v.norm() * GUIDANCE_PERIOD])
    }

    /// The orders of another flight once more, with `steps` steps per cycle and no
    /// guidance: what is different comes from the step alone (ruling 127, section 5
    /// item 2). Flying past the last cycle repeats its orders.
    fn try_again(&self, given: &[Given<T::Pose>], first_sigma: f64, steps: u32) -> Result<(State3, f64), InputError> {
        let last = given.last().ok_or(InputError::OutOfDomain("no orders"))?;
        let mut ship = self.try_ship(first_sigma)?;
        for cycle in 0..LONGEST {
            let one = given.get(cycle as usize).unwrap_or(last);
            if let Some(end) = self.try_cycle(&mut ship, f64::from(cycle) * GUIDANCE_PERIOD, one, steps, None, &mut ())? {
                return Ok(end);
            }
        }
        Err(InputError::NonFiniteResult("the entry does not end"))
    }
}
