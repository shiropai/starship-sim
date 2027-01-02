//! One cycle of the guidance: bank, reversals, reserve and trim from the state it sees
//! (C136_closed_loop_method.md, section 3; C136_reserve_and_trim_method.md).

use super::ahead::{nearer_first, try_ahead, END};
use super::flight::{Command, Goal, Memory, Mission};
use super::orders::{Lateral, Order, MOST_RATIO};
use super::reserve::{try_bank, Clocks, Corners, Left, Log, Point, Reserve, Start, CORNERS, WAIT};
use super::rules::Rules;
use super::{trim, GUIDANCE_PERIOD};
use crate::check::InputError;
use crate::gnc::entry3d::{FlipPoint, State3};
use crate::gnc::entry_estimate::{Correction, Learned};
use crate::gnc::entry_free::{Motion, Prediction};
use crate::gnc::entry_plan::{cycle, turns, From, Planner, Times};
use crate::gnc::entry_range::{try_search_bank, Reversals};
use crate::gnc::entry_room::Moments;

/// A plan has settled when no time moves by more than this [s].
const SETTLED: f64 = 0.05;
/// Share of the allowed distance by which the other side of the trim has to end nearer
/// 【本專案自訂】: what the method counts as the same when it halves the step (ruling 146).
const SAME: f64 = 0.1;

/// The root is exact on every machine, `f64::hypot` is not.
fn hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

impl<T: Motion, G: Fn(Learned) -> T> Mission<'_, T, G> {
    pub(super) fn try_carried(&self, p: &FlipPoint) -> Result<f64, InputError> {
        match self.goal {
            Goal::Track(_) => Ok(p.range),
            Goal::Point(_) => try_ahead(&self.corridor, &p.state.r, END),
        }
    }

    /// What `try_carried` has to become after `flown` [m] of track.
    pub(super) fn wanted(&self, flown: f64) -> f64 {
        match self.goal {
            Goal::Track(target) => target - flown,
            Goal::Point(target) => target,
        }
    }

    fn try_end(&self, m: &T, s: &State3, pose: T::Pose, t: f64) -> Result<f64, InputError> {
        m.try_predict(s, pose, t).map(|p| self.corridor.crossrange(&p.state.r))
    }

    pub(super) fn try_command(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: Memory) -> Result<Command<T::Pose>, InputError> {
        let carries = |sigma: f64| m.try_predict(s, m.try_order(pose, t, sigma)?, t).and_then(|p| self.try_carried(&p));
        let command = try_search_bank(memory.side, self.wanted(flown), &carries)?;
        let flat = command.reach[1] - command.reach[0] < memory.plan.allowed;
        let kept_bank = memory.bank.filter(|_| flat);
        let bank = kept_bank.unwrap_or(command.sigma.abs());
        let memory = Memory { bank: Some(bank), without_lift: memory.without_lift + u32::from(flat), held: memory.held + u32::from(kept_bank.is_some()), ..memory };
        let sigma = memory.side * bank;
        let pose = m.try_plan_angle(s, m.try_order(pose, t, sigma)?, t, GUIDANCE_PERIOD, &[])?;
        let (turn, memory) = self.try_lateral(m, s, pose, t, sigma, memory)?;
        Ok((Order { before: sigma, turn }, pose, memory))
    }

    /// Method of part 1, section 11.2; `pose` already goes to the bank `sigma`.
    fn try_lateral(&self, m: &T, s: &State3, pose: T::Pose, t: f64, sigma: f64, memory: Memory) -> Result<(Option<f64>, Memory), InputError> {
        if self.lateral == Lateral::NeverReverse {
            return Ok((None, memory));
        }
        let kept = self.try_end(m, s, pose, t)?;
        let Some(plan) = memory.plan.try_plan_for(kept, MOST_RATIO)? else { return Ok((None, memory)) };
        let memory = Memory { plan, replanned: memory.replanned + u32::from(memory.plan.left == 0), ..memory };
        let mirrored = |time: f64| {
            let (s, pose) = m.try_after(s, pose, t, time)?;
            self.try_end(m, &s, m.try_order(pose, t + time, -sigma)?, t + time)
        };
        let turn = if self.lateral == Lateral::WrongWay {
            plan.try_moment(mirrored(0.0)?, GUIDANCE_PERIOD, &|_| Ok(kept))?
        } else {
            plan.try_moment(kept, GUIDANCE_PERIOD, &mirrored)?
        };
        if turn.is_none() {
            return Ok((None, memory));
        }
        Ok((turn, Memory { side: -memory.side, plan: Reversals { left: plan.left - 1, ..plan }, ..memory }))
    }

    /// Bank and reversals of one cycle from one prediction. `to_bank` is the pose
    /// on the way to a bank; ends early when the times stay where they are.
    #[allow(clippy::type_complexity)]
    pub(super) fn try_together(&self, m: &T, s: &State3, to_bank: &dyn Fn(f64) -> Result<T::Pose, InputError>, t: f64, flown: f64, memory: &Memory, rounds: u32) -> Result<(f64, bool, Times<T::Pose>, u32, bool), InputError> {
        let mut times = memory.times;
        let mut done = 0;
        loop {
            let carries = |sigma: f64| m.try_predict_turns(s, to_bank(sigma)?, t, &*turns(&times, sigma)?).and_then(|p| self.try_carried(&p.flip));
            let command = try_search_bank(memory.side, self.wanted(flown), &carries)?;
            let flat = command.reach[1] - command.reach[0] < memory.plan.allowed;
            let plan = |bank: f64| self.try_reversals(m, s, to_bank(memory.side * bank)?, t, memory.side * bank, memory, &times);
            let outside = !(command.reach[0]..=command.reach[1]).contains(&self.wanted(flown));
            let (bank, found) = match memory.bank.filter(|_| flat) {
                Some(last) => (last, plan(last)?),
                None if outside => self.try_nearest(memory.bank, flown, &plan)?,
                None => (command.sigma.abs(), plan(command.sigma.abs())?),
            };
            let settled = found.times.len() == times.len() && found.times.iter().zip(times.iter()).all(|(a, b)| (a - b).abs() < SETTLED);
            done += 1;
            if settled || done >= rounds {
                // the lateral rules that are broken on purpose keep what breaks them
                let whole = self.rules != Rules::Batch1 && self.lateral == Lateral::Smith;
                let (bank, found) = self.try_stay(memory, flown, (bank, found), whole, &|last| {
                    let (sigma, pose) = (memory.side * last, to_bank(memory.side * last)?);
                    if !whole {
                        return self.try_reversals(m, s, pose, t, sigma, memory, &memory.times);
                    }
                    let flown = m.try_predict_turns(s, pose, t, &*turns(&memory.times, sigma)?)?;
                    Ok(Times { times: memory.times, plan: None, flown })
                })?;
                return Ok((bank, flat, found, done, settled));
            }
            times = found.times;
        }
    }

    /// How far a plan ends from the target [m].
    fn try_away(&self, end: &FlipPoint, flown: f64) -> Result<f64, InputError> {
        Ok(hypot(self.try_carried(end)? - self.wanted(flown), self.corridor.crossrange(&end.state.r)))
    }

    /// Ruling 121: the bank for a range is not the only one, and the search may jump
    /// from one to another. The last bank, with its own reversals, stays unless its
    /// flight ends farther from the target than that of the `new` one. `whole`
    /// (ruling 127): the last bank with the last reversal times, not planned anew.
    fn try_stay(&self, memory: &Memory, flown: f64, new: (f64, Times<T::Pose>), whole: bool, plan: &dyn Fn(f64) -> Result<Times<T::Pose>, InputError>) -> Result<(f64, Times<T::Pose>), InputError> {
        let Some(last) = memory.bank.filter(|b| whole || *b != new.0) else { return Ok(new) };
        let old = plan(last)?;
        Ok(if self.try_away(&old.flown.flip, flown)? <= self.try_away(&new.1.flown.flip, flown)? { (last, old) } else { new })
    }

    /// Ruling 120: neither end carries to the target. Of the last bank, 0 and 90 deg
    /// the one whose flight, with its own reversals, ends nearest to it.
    #[allow(clippy::type_complexity)]
    fn try_nearest(&self, last: Option<f64>, flown: f64, plan: &dyn Fn(f64) -> Result<Times<T::Pose>, InputError>) -> Result<(f64, Times<T::Pose>), InputError> {
        let mut best: Option<(f64, f64, Times<T::Pose>)> = None;
        for bank in last.into_iter().chain([0.0, core::f64::consts::FRAC_PI_2]) {
            let found = plan(bank)?;
            let away = self.try_away(&found.flown.flip, flown)?;
            if best.as_ref().is_none_or(|b| away < b.0) {
                best = Some((away, bank, found));
            }
        }
        best.map(|(_, bank, found)| (bank, found)).ok_or(InputError::OutOfDomain("bank"))
    }

    fn try_reversals(&self, m: &T, s: &State3, pose: T::Pose, t: f64, sigma: f64, memory: &Memory, old: &[f64]) -> Result<Times<T::Pose>, InputError> {
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        if self.lateral == Lateral::Smith {
            return planner.try_times(From { state: s, pose, t, sigma, free: memory.free }, memory.plan, old);
        }
        let end = |flown: &Prediction<T::Pose>| self.corridor.crossrange(&flown.flip.state.r);
        let flown = m.try_predict_turns(s, pose, t, &[])?;
        let nothing = Times { times: Moments::default(), plan: None, flown };
        if self.lateral == Lateral::NeverReverse {
            return Ok(nothing);
        }
        // wrong way: the two crossranges change places, the plan does not see it coming
        let kept = end(&nothing.flown);
        let Some(plan) = memory.plan.try_plan_for(kept, MOST_RATIO)? else { return Ok(nothing) };
        let mirrored = end(&m.try_predict_turns(s, m.try_order(pose, t, -sigma)?, t, &[])?);
        let now = t >= memory.free && plan.ratio(kept).is_some_and(|k| mirrored.abs() >= k * kept.abs());
        Ok(if now { Times { times: Moments::try_from_all([t])?, plan: Some(plan), ..nothing } } else { nothing })
    }

    /// What a reserve is kept for in this cycle; None when nothing is left to learn.
    fn point(&self, r: &Reserve<T>, m: &T, pose: T::Pose, t: f64, clocks: Clocks) -> Option<Point> {
        let next = r.next(m, pose, t);
        if next == Some(Point::Mach5) && r.parts.learning && !r.above_known && !Clocks::measured(clocks.above, t) {
            return Some(Point::Learning);
        }
        next
    }

    /// Every way the coefficients not measured yet may be (ruling 135, section 2).
    pub fn corners(r: &Reserve<T>, point: Point, learned: Learned) -> Result<Corners<T>, InputError> {
        if point != Point::Learning {
            let above_only = Learned { below: Correction::NONE, ..learned };
            let late = r.late.iter().filter(|_| point == Point::Change).flat_map(|late| CORNERS.iter().map(move |c| late(learned, *c)));
            return Corners::try_from_all(CORNERS.iter().map(|c| (r.bodies)(above_only, None, *c)).chain(late));
        }
        Corners::try_from_all(CORNERS.iter().flat_map(|above| CORNERS.iter().map(move |below| (*above, *below))).map(|(above, below)| (r.bodies)(Learned::NONE, Some(above), below)))
    }

    /// What a plan leaves: its bank [rad] with the reversals `times`, as predicted from `now` on.
    fn try_left(&self, r: &Reserve<T>, point: Point, corners: &Corners<T>, (m, now): (&T, f64), memory: &Memory, (bank, flown, times): (f64, &Prediction<T::Pose>, &[f64])) -> Result<Left, InputError> {
        let there = |(t, s, pose): &&(f64, State3, T::Pose)| -> Result<bool, InputError> {
            let a = m.angles(*pose, *t);
            Ok(match point {
                Point::Learning => memory.clocks.above.is_some() || !a.above || {
                    let [n, x] = Self::try_load(&self.model, self.model_air, s, true, a.alpha.angle)?;
                    hypot(n, x) > self.filter.threshold
                },
                _ => r.passed(point, m, *pose, *t),
            })
        };
        let mut at = None;
        for x in flown.track.iter() {
            if there(&x)? {
                at = Some(x);
                break;
            }
        }
        let (t, s, pose) = at.ok_or(InputError::OutOfDomain("never at the point of the reserve"))?;
        let wait = match (point, memory.clocks.above) {
            (Point::Learning, Some(since)) => since + WAIT - now,
            _ => r.wait,
        };
        if !r.parts.reversals {
            return r.try_left_with(corners.iter(), &Start { t: *t, s, pose: *pose, sigma: memory.side, times: &[], wait });
        }
        let past = times.partition_point(|x| x < t);
        let side = if past % 2 == 0 { memory.side } else { -memory.side };
        r.try_left_with(corners.iter(), &Start { t: *t, s, pose: *pose, sigma: side * bank, times: &times[past..], wait })
    }

    /// Method of the reserve, section 2.2, before a `Point` only. `own` is the plan without
    /// it, its bank the size in `from`: it flies when it leaves enough for every corner;
    /// else the whole last plan when that does; else the nearest bank that does, or the
    /// one that leaves the most, with its own reversals.
    #[allow(clippy::type_complexity)]
    fn try_keep_reserve(&self, (r, point, corners): (&Reserve<T>, Point, &Corners<T>), m: &T, from: From<T::Pose>, memory: &Memory, own: Times<T::Pose>) -> Result<(f64, Times<T::Pose>, Log), InputError> {
        let From { state: s, pose, t, sigma: bank, .. } = from;
        let log = memory.reserve[point as usize].clone();
        let of = |bank: f64, flown: &Prediction<T::Pose>, times: &[f64]| self.try_left(r, point, corners, (m, t), memory, (bank, flown, times));
        let fly = |bank: f64, times: &[f64]| {
            let sigma = memory.side * bank;
            m.try_predict_turns(s, m.try_order(pose, t, sigma)?, t, &*turns(times, sigma)?)
        };
        let left = of(bank, &own.flown, &own.times)?;
        if left.margin >= 0.0 && !r.most {
            return Ok((bank, own, log.with(left, false, false)));
        }
        let (own_times, short) = (own.times, left.margin < 0.0);
        let mut best = (bank, left, own);
        if let Some(last) = memory.bank {
            let flown = fly(last, &memory.times)?;
            let left = of(last, &flown, &memory.times)?;
            if left.margin >= 0.0 && !r.most {
                return Ok((last, Times { times: memory.times, plan: None, flown }, log.with(left, true, last != bank)));
            }
            if left.margin >= best.1.margin {
                best = (last, left, Times { times: memory.times, plan: None, flown });
            }
        }
        // looked for with the reversals of the own plan, planned anew for what is found
        let chosen = try_bank(bank, r.grid, r.most, &|b| of(b, &fly(b, &own_times)?, &own_times).map(|x| x.margin))?;
        let sigma = memory.side * chosen;
        let new = self.try_reversals(m, s, m.try_order(pose, t, sigma)?, t, sigma, memory, &own_times)?;
        let left = of(chosen, &new.flown, &new.times)?;
        if left.margin > best.1.margin {
            best = (chosen, left, new);
        }
        Ok((best.0, best.2, log.with(best.1, short, best.0 != bank)))
    }

    /// The pose with the trim of this cycle (method, section 3.2): of the ends at 0 and
    /// 90 deg of bank with the reversals of the last plan.
    fn try_trimmed(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: &Memory) -> Result<(T::Pose, trim::Log), InputError> {
        let nothing = (pose, memory.trim);
        let Some(way) = self.rules.trims() else { return Ok(nothing) };
        if m.try_trim(pose, t, 0.0)?.is_none() {
            return Ok(nothing);
        }
        let to = |by: f64| m.try_trim(pose, t, by).map(|p| p.unwrap_or(pose));
        let past = |by: f64, bank: f64| {
            let sigma = memory.side * bank;
            m.try_predict_turns(s, m.try_order(to(by)?, t, sigma)?, t, &*turns(&memory.times, sigma)?).and_then(|p| Ok(self.try_carried(&p.flip)? - self.wanted(flown)))
        };
        let by = match self.rules {
            Rules::Last(_) => trim::try_staying(memory.trim.last, trim::Stay { side: memory.trim.side, unless: SAME * memory.plan.allowed }, &past)?,
            _ => way * trim::try_by(way * memory.trim.last, &past)?,
        };
        Ok((to(by)?, memory.trim.with(by)))
    }

    pub(super) fn try_command_together(&self, m: &T, s: &State3, pose: T::Pose, t: f64, flown: f64, memory: Memory, rounds: u32, learned: Learned) -> Result<Command<T::Pose>, InputError> {
        let (pose, trim) = self.try_trimmed(m, s, pose, t, flown, &memory)?;
        let to_bank = |sigma: f64| m.try_order(pose, t, sigma);
        let (bank, flat, found, _, settled) = self.try_together(m, s, &to_bank, t, flown, &memory, rounds)?;
        let mut reserve = memory.reserve.clone();
        let point = self.reserve.as_ref().and_then(|r| self.point(r, m, pose, t, memory.clocks).map(|point| (r, point)));
        let (bank, found) = match point {
            Some((r, point)) => {
                let corners = Self::corners(r, point, learned)?;
                let (bank, found, log) = self.try_keep_reserve((r, point, &corners), m, From { state: s, pose, t, sigma: bank, free: memory.free }, &memory, found)?;
                reserve[point as usize] = log;
                (bank, found)
            }
            None => (bank, found),
        };
        let sigma = memory.side * bank;
        let pose = m.try_plan_angle(s, to_bank(sigma)?, t, GUIDANCE_PERIOD, &*turns(&found.times, sigma)?)?;
        let clamped = found.flown.clamped;
        let mut next = Memory {
            bank: Some(bank), without_lift: memory.without_lift + u32::from(flat), held: memory.held + u32::from(flat && memory.bank.is_some()),
            unsettled: memory.unsettled + u32::from(!settled), stayed: memory.stayed + u32::from(!flat && memory.bank == Some(bank)), clamped: (memory.clamped.0.max(clamped), memory.clamped.1 + u32::from(clamped > 0.0)), times: found.times, reserve, trim, ..memory
        };
        if let Some(plan) = found.plan {
            next = Memory { plan, replanned: next.replanned + u32::from(memory.plan.left == 0), ..next };
        }
        self.try_turned(m, bank, t, next).map(|(order, next)| (order, pose, next))
    }

    /// The bank of the coming cycle with the reversal planned for it, if there is one.
    fn try_turned(&self, m: &T, bank: f64, t: f64, memory: Memory) -> Result<(Order, Memory), InputError> {
        let before = memory.side * bank;
        let (turn, later) = cycle(&memory.times, t + GUIDANCE_PERIOD)?;
        let next = match turn {
            Some(at) => Memory {
                side: -memory.side, free: at + m.try_turn_time(2.0 * bank)?, times: later,
                plan: Reversals { left: memory.plan.left.saturating_sub(1), ..memory.plan }, ..memory
            },
            None => memory,
        };
        Ok((Order { before, turn: turn.map(|x| x - t) }, next))
    }

    /// The command of the last cycle once more: its bank with the reversals it planned,
    /// and the orders of the angle of attack and the trim that the Ship (`pose`) already
    /// has. None before the first command.
    pub(super) fn try_last_command(&self, memory: &Memory, pose: T::Pose, t: f64) -> Result<Option<Command<T::Pose>>, InputError> {
        let Some(bank) = memory.bank else { return Ok(None) };
        self.try_turned(&self.truth, bank, t, memory.clone()).map(|(order, next)| Some((order, pose, next)))
    }

    /// How far a bank of 0 and of 90 deg carries from the start with the reversals
    /// each of them needs, nearer first [m].
    pub(super) fn try_reach(&self, m: &T, allowed: f64) -> Result<[f64; 2], InputError> {
        let far = |sigma: f64| self.try_steady(m, sigma, allowed).and_then(|p| self.try_carried(&p));
        Ok(nearer_first([far(0.0)?, far(self.side * core::f64::consts::FRAC_PI_2)?]))
    }

    /// The flight at one size of the bank with its reversals.
    pub fn try_steady(&self, m: &T, sigma: f64, allowed: f64) -> Result<FlipPoint, InputError> {
        let planner = Planner { motion: m, corridor: &self.corridor, most: MOST_RATIO };
        let from = From { state: &self.start, pose: m.try_start(&self.start, sigma)?, t: 0.0, sigma, free: 0.0 };
        planner.try_times(from, Reversals { allowed, left: 0 }, &[]).map(|x| x.flown.flip)
    }
}
