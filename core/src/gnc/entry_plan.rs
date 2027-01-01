//! One plan for the range and the crossrange of an entry: a bank and the times
//! of the reversals still to come, all flown in the same prediction (C136
//! closed loop; docs/findings/C136_closed_loop_method.md, section 3.1; ruling
//! 119). When to reverse follows Smith (NTRS 20160001182), predicting with the
//! reversals follows Powell (AIAA 98-4574); putting both together is this
//! project's own.

use super::entry3d::State3;
use super::entry_free::{Motion, Prediction, Reversal};
use super::entry_range::{Corridor, Reversals};
use super::entry_room::{Moments, Pile, Short, MOST_TURNS};
use crate::check::{self, InputError};

/// Between the times looked at when no earlier plan is known [s].
const COARSE: f64 = 20.0;
/// First distance from the time of the last plan [s]; doubled until the sign changes.
const NEAR: f64 = 1.0;
/// A time is found to this [s], or when the crossrange is this close [m].
const MOMENT: f64 = 1e-3;
const CLOSE: f64 = 0.1;
const TRIES: usize = 30;

/// What does not change from one search to the next.
pub struct Planner<'a, M: Motion> {
    pub motion: &'a M,
    pub corridor: &'a Corridor,
    /// Largest ratio K of the reversals.
    pub most: f64,
}

/// Where the search starts: `pose` already goes to the bank `sigma` [rad].
#[derive(Clone, Copy)]
pub struct From<'a, P> {
    pub state: &'a State3,
    pub pose: P,
    pub t: f64,
    pub sigma: f64,
    /// No reversal before this time: the last one is still turning [s].
    pub free: f64,
}

/// Reversal times and what was planned for the first of them.
#[derive(Debug)]
pub struct Times<P> {
    pub times: Moments,
    /// None when nothing is left to be done.
    pub plan: Option<Reversals>,
    /// The flight with all of them.
    pub flown: Prediction<P>,
}

/// The reversals at `times`, the first of them away from the bank `sigma`.
pub fn turns(times: &[f64], sigma: f64) -> Result<Short<Reversal, MOST_TURNS>, InputError> {
    Short::try_from_all(times.iter().enumerate().map(|(i, t)| Reversal { t: *t, sigma: if i % 2 == 0 { -sigma } else { sigma } }))
}

/// What a cycle that ends at `end` [s] does with its plan: the reversal it flies,
/// if any, and the times left. Others before its end are dropped, to be planned
/// again: they would be over when the next cycle begins.
pub fn cycle(times: &[f64], end: f64) -> Result<(Option<f64>, Moments), InputError> {
    let now = times.first().copied().filter(|t| *t < end);
    Ok((now, Short::try_from_all(times.iter().copied().filter(|t| *t >= end))?))
}

/// A trial of one reversal at `t`: how far on the other side of the corridor
/// the flight ends, less the distance allowed.
struct Trial<P> {
    t: f64,
    left: f64,
    flown: Prediction<P>,
}

/// One reversal that has been planned, and the search that found it.
struct Step<P> {
    kept: Prediction<P>,
    chi: f64,
    bank: f64,
    free: f64,
    latest: f64,
    t: f64,
}

type Steps<P> = Pile<Step<P>, MOST_TURNS>;

/// What is looked for: one reversal away from `bank` on the flight `kept`,
/// which ends at the crossrange `chi`.
struct Search<'a, P> {
    kept: &'a Prediction<P>,
    chi: f64,
    bank: f64,
    limit: f64,
    free: f64,
    latest: f64,
}

impl<M: Motion> Planner<'_, M> {
    fn cross(&self, p: &Prediction<M::Pose>) -> f64 {
        self.corridor.crossrange(&p.flip.state.r)
    }

    /// One time after the other: each with the earlier ones flown. `old` are the
    /// times of the last plan, as a first guess. When the next one finds no time,
    /// the one before it is planned again as the last (ruling 120).
    pub fn try_times(&self, from: From<M::Pose>, plan: Reversals, old: &[f64]) -> Result<Times<M::Pose>, InputError> {
        check::finite("bank", from.sigma)?;
        let mut kept = self.motion.try_predict_turns(from.state, from.pose, from.t, &[])?;
        let mut chi = self.cross(&kept);
        let first = plan.try_plan_for(chi, self.most)?;
        let (mut steps, mut bank) = (Steps::<M::Pose>::default(), from.sigma);
        // without a bank a reversal changes nothing
        let mut left = if from.sigma == 0.0 { 0 } else { first.map_or(0, |p| p.left) };
        let turn = self.motion.try_turn_time(2.0 * from.sigma.abs())?;
        let mut free = from.free.max(from.t);
        while left > 0 && chi != 0.0 {
            if chi.abs() < plan.allowed {
                left = 1;
            }
            let k = Reversals { left, ..plan }.ratio(chi).ok_or(InputError::OutOfDomain("reversals"))?;
            let limit = if left == 1 { 0.0 } else { chi.abs() / k };
            // the turn has to be over before the flip
            let latest = from.t + kept.flip.time - turn;
            let Some(found) = self.try_moment(&Search { kept: &kept, chi, bank, limit, free, latest }, old.get(steps.len()).copied())? else {
                kept = self.try_last(&mut steps, kept)?;
                break;
            };
            steps.try_push(Step { kept, chi, bank, free, latest, t: found.t })?;
            (kept, free, bank, left) = (found.flown, found.t + turn, -bank, left - 1);
            chi = self.cross(&kept);
        }
        let kept = self.try_fewer(&mut steps, kept)?;
        Ok(Times { times: Short::try_from_all(steps.iter().map(|s| s.t))?, plan: first, flown: kept })
    }

    /// Plans the last of `steps` again with nothing to be left on the other side;
    /// without a time for that it is dropped and the one before becomes the last.
    fn try_last(&self, steps: &mut Steps<M::Pose>, mut kept: Prediction<M::Pose>) -> Result<Prediction<M::Pose>, InputError> {
        while let Some(s) = steps.pop() {
            let search = Search { kept: &s.kept, chi: s.chi, bank: s.bank, limit: 0.0, free: s.free, latest: s.latest };
            if let Some(found) = self.try_moment(&search, Some(s.t))? {
                steps.try_push(Step { t: found.t, ..s })?;
                return Ok(found.flown);
            }
            kept = s.kept;
        }
        Ok(kept)
    }

    /// Ruling 121: while crossrange is left, tries without the last of `steps`, the
    /// one before planned again to leave nothing; taken when less is left.
    fn try_fewer(&self, steps: &mut Steps<M::Pose>, mut kept: Prediction<M::Pose>) -> Result<Prediction<M::Pose>, InputError> {
        while let Some(s) = steps.before_last() {
            let left = self.cross(&kept).abs();
            if left <= CLOSE {
                break;
            }
            let search = Search { kept: &s.kept, chi: s.chi, bank: s.bank, limit: 0.0, free: s.free, latest: s.latest };
            let Some(found) = self.try_moment(&search, Some(s.t))?.filter(|f| self.cross(&f.flown).abs() < left) else { break };
            steps.pop();
            if let Some(last) = steps.last_mut() {
                last.t = found.t;
            }
            kept = found.flown;
        }
        Ok(kept)
    }

    fn try_trial(&self, x: &Search<M::Pose>, t: f64) -> Result<Trial<M::Pose>, InputError> {
        let i = x.kept.track.partition_point(|p| p.0 <= t).max(1) - 1;
        let (begun, state, pose) = &x.kept.track[i];
        let mut flown = self.motion.try_predict_turns(state, *pose, *begun, &[Reversal { t, sigma: -x.bank }])?;
        // counted from the same start as `kept`
        flown.flip.time += begun - x.kept.track[0].0;
        flown.track.try_put_before(&x.kept.track[..i])?;
        let other = self.cross(&flown) * if x.chi > 0.0 { -1.0 } else { 1.0 };
        check::finite("mirrored crossrange", other)?;
        Ok(Trial { t, left: other - x.limit, flown })
    }

    /// The earliest time between `free` and `latest` at which a reversal leaves
    /// at most `limit` on the other side; None without one.
    fn try_moment(&self, x: &Search<M::Pose>, old: Option<f64>) -> Result<Option<Trial<M::Pose>>, InputError> {
        if x.free > x.latest {
            return Ok(None);
        }
        // it holds from the beginning: at once, unless the other side is worse
        let at_once = |y: Trial<M::Pose>| (y.left + x.limit > -x.chi.abs()).then_some(y);
        let old = old.filter(|t| *t > x.free && *t < x.latest);
        let mut stride = if old.is_some() { NEAR } else { COARSE };
        let mut early = self.try_trial(x, old.unwrap_or(x.free))?;
        let mut late = None;
        while early.left <= 0.0 {
            if early.t <= x.free {
                return Ok(at_once(early));
            }
            let before = self.try_trial(x, (early.t - stride).max(x.free))?;
            (late, early) = (Some(early), before);
            stride *= 2.0;
        }
        let mut late = match late {
            Some(late) => late,
            None => loop {
                if early.t >= x.latest {
                    return Ok(None);
                }
                let after = self.try_trial(x, (early.t + stride).min(x.latest))?;
                if after.left <= 0.0 {
                    break after;
                }
                early = after;
                stride *= if old.is_some() { 2.0 } else { 1.0 };
            },
        };
        // Illinois: the end that stays counts half
        let (mut high, mut low) = (early.left, late.left);
        for _ in 0..TRIES {
            if late.t - early.t <= MOMENT || late.left >= -CLOSE {
                break;
            }
            if early.left <= CLOSE {
                return Ok(Some(early));
            }
            let y = self.try_trial(x, (early.t + (late.t - early.t) * high / (high - low)).clamp(early.t, late.t))?;
            if y.left > 0.0 {
                (high, low) = (y.left, 0.5 * low);
                early = y;
            } else {
                (low, high) = (y.left, 0.5 * high);
                late = y;
            }
        }
        Ok(Some(late))
    }
}
