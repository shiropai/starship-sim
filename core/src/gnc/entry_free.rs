//! Entry in which the bank and the angle of attack turn with a limited angular
//! acceleration (C136 closed loop; docs/findings/C136_closed_loop_method.md,
//! section 4; ruling 116). `Limited` is that motion; `Instant` is the one of
//! `entry_range`, in which angles change in no time, behind the same interface.

use super::entry3d::{check_aero, check_state, deriv, ellipsoid_height, finite_state, runge_kutta_in_time, track_length, FlipPoint, State3, MAX_FLIGHT_TIME, PREDICTOR_STEP};
use super::entry_any_angle::{AnyAngle, Programme, Reading, LAST_ANGLE};
use super::entry_body::TABLES_MEET;
use super::entry_range::{Course, EntryBody, Leg, MOST_PARTS};
use super::entry_room::{Room, Track};
use super::entry_turn::{Swing, Turn};
use crate::check::{self, InputError};
use nalgebra::Vector3;
use std::rc::Rc;

/// Halvings of a step to find where Mach 5 is crossed, as in `entry_range`.
const CROSSING_HALVINGS: usize = 40;
/// The change of the angle of attack is to end this close to its Mach number.
const MACH_TOLERANCE: f64 = 1e-6;
/// Most tries for it; what is left is then a fraction of a step.
const MACH_TRIES: usize = 60;

/// How far the real attitude lies from the ordered one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttitudeError {
    /// [deg]
    pub alpha: f64,
    /// [rad]
    pub bank: f64,
}

/// What an attitude is at one time: ordered, without the error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Angles {
    pub above: bool,
    /// [deg]
    pub alpha: Swing,
    /// [rad]
    pub bank: Swing,
}

/// A reversal to come: at `t` [s] towards the bank `sigma` [rad].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reversal {
    pub t: f64,
    pub sigma: f64,
}

/// A prediction to the flip, reversals included.
#[derive(Debug)]
pub struct Prediction<P> {
    pub flip: FlipPoint,
    /// Time, state and pose about every second, from the start on.
    pub track: Track<P>,
    /// Seconds in which the table under Mach 5 was read at its first angle
    /// because the turn was not that far: the change comes too late.
    pub clamped: f64,
}

/// A way of flying from orders of bank. `Pose` is what a flight carries besides
/// its state; `t` is the time since the entry began [s].
pub trait Motion {
    type Pose: Copy;
    /// At the start of the entry, already at the bank `sigma` [rad].
    fn try_start(&self, s: &State3, sigma: f64) -> Result<Self::Pose, InputError>;
    /// From now on towards the bank `sigma`.
    fn try_order(&self, pose: Self::Pose, t: f64, sigma: f64) -> Result<Self::Pose, InputError>;
    fn try_step(&self, s: &State3, pose: Self::Pose, t: f64, dt: f64, error: AttitudeError) -> Result<(State3, Self::Pose), InputError>;
    /// To the flip with the orders as they are.
    fn try_predict(&self, s: &State3, pose: Self::Pose, t: f64) -> Result<FlipPoint, InputError>;
    /// To the flip with reversals still to come, in the order of their times.
    /// Without any it is `try_predict`.
    fn try_predict_turns(&self, s: &State3, pose: Self::Pose, t: f64, turns: &[Reversal]) -> Result<Prediction<Self::Pose>, InputError>;
    /// Seconds for a turn of the bank by `angle` [rad] from rest to rest.
    fn try_turn_time(&self, angle: f64) -> Result<f64, InputError>;
    /// The state after `time` [s] with the orders as they are.
    fn try_after(&self, s: &State3, pose: Self::Pose, t: f64, time: f64) -> Result<(State3, Self::Pose), InputError>;
    /// Orders the change of the angle of attack if it has to begin within `period`,
    /// on a flight with the reversals `turns`.
    fn try_plan_angle(&self, s: &State3, pose: Self::Pose, t: f64, period: f64, turns: &[Reversal]) -> Result<Self::Pose, InputError>;
    /// The pose of the guidance for a flight whose state it sees as `s`, with the same
    /// orders: on which side of Mach 5 it is follows from that state and from the side
    /// `above` on which the guidance believed to be one cycle before, by the same border
    /// as in flight. Its predictions go on from there with the table in use.
    fn try_seen(&self, s: &State3, pose: Self::Pose, above: bool) -> Result<Self::Pose, InputError>;
    /// The pose of the real Ship when it takes the `orders` of the guidance: only
    /// on which side of Mach 5 it is stays its own.
    fn take(&self, own: Self::Pose, orders: Self::Pose) -> Self::Pose;
    fn angles(&self, pose: Self::Pose, t: f64) -> Angles;
    /// Orders the angle of attack under Mach 5 to `by` [deg] from that of the
    /// programme, within the table; None unless the Ship is there and at rest at it.
    fn try_trim(&self, _: Self::Pose, _t: f64, _by: f64) -> Result<Option<Self::Pose>, InputError> {
        Ok(None)
    }
}

/// Angles change in no time (part 1).
#[derive(Clone, Copy)]
pub struct Instant<'a> {
    pub programme: Programme<'a>,
    /// The body of this course is not used: `programme` takes its place.
    pub course: Course<'a>,
    pub room: &'a Rc<Room<(Leg, f64)>>,
}

impl Instant<'_> {
    fn course(&self) -> Course<'_> {
        Course { body: &self.programme, ..self.course }
    }
}

impl Motion for Instant<'_> {
    type Pose = (Leg, f64);

    fn try_start(&self, s: &State3, sigma: f64) -> Result<Self::Pose, InputError> {
        let mach = self.course().try_mach(s)?;
        Ok((self.programme.leg_after(Leg { above: true, belly: false }, mach), sigma))
    }

    fn try_order(&self, pose: Self::Pose, _: f64, sigma: f64) -> Result<Self::Pose, InputError> {
        Ok((pose.0, sigma))
    }

    fn try_step(&self, s: &State3, (leg, sigma): Self::Pose, _: f64, dt: f64, error: AttitudeError) -> Result<(State3, Self::Pose), InputError> {
        if error != AttitudeError::default() {
            return Err(InputError::OutOfDomain("attitude error"));
        }
        let (n, then) = self.course().try_step(s, leg, sigma, dt)?;
        Ok((n, (then, sigma)))
    }

    fn try_predict(&self, s: &State3, (leg, sigma): Self::Pose, _: f64) -> Result<FlipPoint, InputError> {
        self.course().try_predict(s, leg, sigma, PREDICTOR_STEP)
    }

    fn try_predict_turns(&self, s: &State3, pose: Self::Pose, t: f64, turns: &[Reversal]) -> Result<Prediction<Self::Pose>, InputError> {
        check_turns(turns, t)?;
        let course = self.course();
        let (mut s, (mut leg, mut sigma), mut h) = (*s, pose, ellipsoid_height(&s.r));
        let (mut range, mut track, mut next) = (0.0, self.room.try_track()?, turns.iter().peekable());
        track.try_push((t, s, pose))?;
        // `grid` counts the steps of the prediction since `t`
        let (mut now, mut grid) = (0.0, 0.0);
        while now < MAX_FLIGHT_TIME {
            while let Some(turn) = next.next_if(|x| x.t - t <= now) {
                sigma = turn.sigma;
            }
            if now >= grid {
                grid += PREDICTOR_STEP;
            }
            let until = next.peek().map_or(grid, |x| (x.t - t).min(grid));
            let dt = until - now;
            let (n, then) = course.try_step(&s, leg, sigma, dt)?;
            let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
            if h_next <= course.h_flip {
                let f = ((h - course.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                return Ok(Prediction { flip: FlipPoint { range: range + f * part, state, time: now + f * dt }, track, clamped: 0.0 });
            }
            (s, leg, h, now) = (n, then, h_next, until);
            range += part;
            track.try_push((t + now, s, (leg, sigma)))?;
        }
        Err(InputError::NonFiniteResult("entry: flip altitude not reached"))
    }

    fn try_turn_time(&self, angle: f64) -> Result<f64, InputError> {
        check::non_negative("angle", angle).map(|_| 0.0)
    }

    fn try_after(&self, s: &State3, (leg, sigma): Self::Pose, _: f64, time: f64) -> Result<(State3, Self::Pose), InputError> {
        let (n, then) = self.course().try_after(s, leg, sigma, time)?;
        Ok((n, (then, sigma)))
    }

    fn try_plan_angle(&self, _: &State3, pose: Self::Pose, _: f64, _: f64, _: &[Reversal]) -> Result<Self::Pose, InputError> {
        Ok(pose)
    }

    fn try_seen(&self, _: &State3, pose: Self::Pose, _: bool) -> Result<Self::Pose, InputError> {
        Ok(pose)
    }

    fn take(&self, own: Self::Pose, orders: Self::Pose) -> Self::Pose {
        (own.0, orders.1)
    }

    fn angles(&self, (leg, sigma): Self::Pose, _: f64) -> Angles {
        let rest = |angle: f64| Swing { angle, rate: 0.0, acceleration: 0.0 };
        Angles { above: leg.above, alpha: rest(self.programme.angles[usize::from(leg.belly)]), bank: rest(sigma) }
    }
}

fn check_turns(turns: &[Reversal], t: f64) -> Result<(), InputError> {
    for x in turns {
        check::finite_all("reversal", [&x.t, &x.sigma])?;
    }
    let order = turns.first().is_none_or(|x| x.t >= t) && turns.windows(2).all(|x| x[0].t <= x[1].t);
    if order { Ok(()) } else { Err(InputError::OutOfDomain("order of the reversals")) }
}

/// Every turn takes the shortest time at the acceleration `limit`.
#[derive(Clone, Copy)]
pub struct Limited<'a> {
    pub body: AnyAngle<'a>,
    /// Air, Earth and height of the flip; its body is not used.
    pub course: Course<'a>,
    /// Angle of attack before and after the change [deg], and the Mach number at
    /// which the change is to be finished.
    pub angles: [f64; 2],
    pub belly_below: f64,
    /// [deg/s²]
    pub limit: f64,
    pub room: &'a Rc<Room<Pose>>,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub above: bool,
    pub bank: Turn,
    /// None before the change of the angle of attack is ordered.
    pub alpha: Option<Turn>,
}

impl Pose {
    /// The next jump of an angular acceleration; infinite without one.
    fn next_jump(&self, t: f64) -> f64 {
        [self.bank.next_jump(t), self.alpha.and_then(|a| a.next_jump(t))].into_iter().flatten().fold(f64::INFINITY, f64::min)
    }
}

/// A prediction to the flip, and the pose there.
struct Along {
    flown: Prediction<Pose>,
    pose: Pose,
}

impl Limited<'_> {
    /// Whether the change of the angle of attack comes too late for the table
    /// under Mach 5 on the predicted flight: the prediction then read its first
    /// angle, and the real flight ends with an error if it comes to that.
    pub fn try_too_late(&self, s: &State3, pose: Pose, t: f64) -> Result<bool, InputError> {
        self.check_start(s, t)?;
        self.try_along(s, pose, t, &[]).map(|a| a.flown.clamped > 0.0)
    }

    fn check(&self) -> Result<(), InputError> {
        self.course.check()?;
        check::finite_all("angles", &self.angles)?;
        check::positive("Mach number of the change", self.belly_below)?;
        check::positive("angular acceleration", self.limit)
    }

    fn alpha(&self, pose: &Pose, t: f64) -> Swing {
        pose.alpha.map_or(Swing { angle: self.angles[0], rate: 0.0, acceleration: 0.0 }, |a| a.at(t))
    }

    fn try_change_at(&self, begin: f64) -> Result<Turn, InputError> {
        Turn::try_new(Swing { angle: self.angles[0], rate: 0.0, acceleration: 0.0 }, self.angles[1], begin, self.limit)
    }

    /// One Runge–Kutta step without any jump inside, on the table of `pose.above`.
    fn try_smooth(&self, s: &State3, pose: &Pose, t: f64, dt: f64, off: AttitudeError, reading: Reading) -> Result<State3, InputError> {
        let error = core::cell::Cell::new(None);
        let n = runge_kutta_in_time(s, dt, |s, x| {
            let h = ellipsoid_height(&s.r);
            let both = self.course.air.try_air(h).and_then(|at| {
                let aero = self.body.try_read(reading, pose.above, self.alpha(pose, t + x).angle + off.alpha, h, s.v.norm(), &at, self.course.air)?;
                check_aero(&aero)?;
                Ok((aero, at.density))
            });
            match both {
                Ok((aero, density)) => deriv(s, &aero, pose.bank.at(t + x).angle + off.bank, self.course.env, &|_: &Vector3<f64>| density),
                Err(e) => {
                    error.set(Some(e));
                    State3 { r: Vector3::zeros(), v: Vector3::zeros() }
                }
            }
        });
        if let Some(e) = error.take() {
            return Err(e);
        }
        finite_state("entry step", &n)?;
        Ok(n)
    }

    /// Up to where the table changes (`Border::reads_above`), if that falls inside `dt`; also the time flown.
    /// A long step can go so far past it that the table above has no value: that
    /// counts as past the crossing, which is then found; without one it is an error.
    fn try_to_crossing(&self, s: &State3, pose: &Pose, t: f64, dt: f64, off: AttitudeError, reading: Reading) -> Result<(State3, bool, f64), InputError> {
        let part = |dt: f64| -> Result<(State3, bool), InputError> {
            let n = self.try_smooth(s, pose, t, dt, off, reading)?;
            Ok((n, self.body.border.reads_above(pose.above, self.course.try_mach(&n)?)))
        };
        let (mut end, mut before, mut after) = (part(dt), 0.0, dt);
        match &end {
            Ok(e) if e.1 == pose.above => return Ok((e.0, e.1, dt)),
            Err(_) if !pose.above => return end.map(|e| (e.0, e.1, dt)),
            _ => {}
        }
        for _ in 0..CROSSING_HALVINGS {
            let middle = 0.5 * (before + after);
            let m = part(middle);
            if m.as_ref().is_ok_and(|m| m.1 == pose.above) { before = middle } else { (after, end) = (middle, m) }
        }
        end.map(|e| (e.0, e.1, after))
    }

    fn try_fly(&self, s: &State3, mut pose: Pose, t: f64, dt: f64, off: AttitudeError, reading: Reading) -> Result<(State3, Pose), InputError> {
        let (mut s, mut now, end) = (*s, t, t + dt);
        for parts in 0..MOST_PARTS {
            if now >= end {
                if let Some(tally) = self.body.border.tally {
                    tally.cut_into(parts);
                }
                return Ok((s, pose));
            }
            // the table of `pose.above` holds for all of this part: for the four
            // evaluations of its step and for the search of the crossing
            let until = pose.next_jump(now).min(end);
            let (n, above, flown) = self.try_to_crossing(&s, &pose, now, until - now, off, reading)?;
            now = if flown == until - now { until } else { now + flown };
            (s, pose.above) = (n, above);
        }
        Err(InputError::NonFiniteResult("entry: a step does not end"))
    }

    /// One step of a flight that only looks for the time at which a change of the
    /// angle has to begin. A change that ends at Mach 5 keeps the table above it to
    /// the end of the step: on which side it ends is what is asked, and the other
    /// table has no small angles.
    fn try_looking(&self, s: &State3, mut pose: Pose, t: f64, dt: f64) -> Result<(State3, Pose), InputError> {
        if !pose.above || self.belly_below < TABLES_MEET {
            return self.try_fly(s, pose, t, dt, AttitudeError::default(), Reading::Trial);
        }
        let (mut s, mut now, end) = (*s, t, t + dt);
        while now < end {
            let until = pose.next_jump(now).min(end);
            s = self.try_smooth(&s, &pose, now, until - now, AttitudeError::default(), Reading::Held)?;
            now = until;
        }
        pose.above = true;
        Ok((s, pose))
    }

    /// Trial steps over `dt` with the reversals that begin in it; `looking` for the
    /// time of the change of the angle of attack, or with it known.
    fn try_trial(&self, s: &State3, mut pose: Pose, t: f64, dt: f64, turns: &[Reversal], looking: bool) -> Result<(State3, Pose), InputError> {
        let one = |s: &State3, pose: Pose, t: f64, dt: f64| if looking { self.try_looking(s, pose, t, dt) } else { self.try_fly(s, pose, t, dt, AttitudeError::default(), Reading::Trial) };
        let (mut s, mut now, end) = (*s, t, t + dt);
        for turn in turns.iter().filter(|x| x.t >= t && x.t < end) {
            if turn.t > now {
                (s, pose) = one(&s, pose, now, turn.t - now)?;
                now = turn.t;
            }
            pose = self.try_order(pose, now, turn.sigma)?;
        }
        if now == t { one(&s, pose, t, dt) } else { one(&s, pose, now, end - now) }
    }

    /// How far above its Mach number a change that begins at `begin` ends, flown
    /// from the state `s` at `t`; also the state when it begins. One that is too
    /// late stops where that Mach number is passed: then less by what the rest of
    /// the turn would still lose at the last deceleration.
    fn try_margin(&self, s: &State3, pose: &Pose, t: f64, begin: f64, turns: &[Reversal]) -> Result<(f64, State3, Pose), InputError> {
        let (mut s, mut pose) = self.try_trial(s, Pose { alpha: None, ..*pose }, t, begin - t, turns, true)?;
        let change = self.try_change_at(begin)?;
        pose.alpha = Some(change);
        let start = (s, pose);
        let (mut now, mut mach) = (begin, self.course.try_mach(&s)?);
        loop {
            let until = change.end().min(now + PREDICTOR_STEP);
            (s, pose) = self.try_trial(&s, pose, now, until - now, turns, true)?;
            let after = self.course.try_mach(&s)?;
            let per_second = ((mach - after) / (until - now)).max(0.0);
            (now, mach) = (until, after);
            if now >= change.end() || mach < self.belly_below {
                return Ok((mach - self.belly_below - (change.end() - now) * per_second, start.0, start.1));
            }
        }
    }

    /// When the change has to begin so that it ends at its Mach number, between
    /// the first and the last state of `path` (1 s apart, no change on it), and
    /// the state then. At once when it is too late.
    fn try_begin(&self, path: &[(f64, State3, Pose)], turns: &[Reversal]) -> Result<(f64, State3, Pose), InputError> {
        let last = path.len() - 1;
        let mach = |begin: f64| {
            let i = path.partition_point(|p| p.0 <= begin).max(1) - 1;
            self.try_margin(&path[i].1, &path[i].2, path[i].0, begin, turns)
        };
        let length = self.try_change_at(0.0)?.end();
        // bracket: `late` ends below the Mach number, `early` above it
        let (mut late, mut early) = (path[last].0, (path[last].0 - length).max(path[0].0));
        let mut at_early = mach(early)?;
        while at_early.0 < 0.0 {
            if early == path[0].0 {
                return Ok((early, at_early.1, at_early.2));
            }
            (late, early) = (early, (early - length).max(path[0].0));
            at_early = mach(early)?;
        }
        let (mut low, mut high) = (mach(late)?.0, at_early.0);
        for _ in 0..MACH_TRIES {
            if at_early.0 <= MACH_TOLERANCE {
                break;
            }
            // Illinois: the end that stays counts half
            let guess = (early + (late - early) * high / (high - low)).clamp(early, late);
            let got = mach(guess)?;
            if got.0 >= 0.0 {
                (early, high, at_early) = (guess, got.0, got);
                low *= 0.5;
            } else {
                (late, low) = (guess, got.0);
                high *= 0.5;
            }
        }
        Ok((early, at_early.1, at_early.2))
    }

    /// Flies in steps of the prediction to the flip; the change of the angle of
    /// attack comes where it has to.
    fn try_along(&self, s0: &State3, pose: Pose, t0: f64, turns: &[Reversal]) -> Result<Along, InputError> {
        let (mut s, mut pose, mut t, mut h) = (*s0, pose, t0, ellipsoid_height(&s0.r));
        let (mut range, mut clamped) = (0.0, 0.0);
        let mut path = self.room.try_track()?;
        path.try_push((t, s, pose))?;
        while t - t0 < MAX_FLIGHT_TIME {
            let dt = PREDICTOR_STEP;
            let waiting = pose.alpha.is_none();
            let (n, then) = self.try_trial(&s, pose, t, dt, turns, waiting)?;
            if !then.above && !waiting && self.alpha(&then, t + dt).angle < self.body.tables.belly.first_angle() {
                clamped += dt;
            }
            if pose.alpha.is_none() && self.course.try_mach(&n)? < self.belly_below {
                path.try_push((t + dt, n, then))?;
                let (begin, state, with_change) = self.try_begin(&path, turns)?;
                let i = path.partition_point(|p| p.0 <= begin).max(1) - 1;
                range = path[..=i].windows(2).fold(0.0, |sum, x| sum + track_length(&x[0].1.r, &x[1].1.r)) + track_length(&path[i].1.r, &state.r);
                (s, pose, t, h) = (state, with_change, begin, ellipsoid_height(&state.r));
                path.truncate(i + 1);
                if path[i].0 == begin {
                    path[i] = (t, s, pose);
                } else {
                    path.try_push((t, s, pose))?;
                }
                continue;
            }
            let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
            if h_next <= self.course.h_flip {
                // linear in height inside the last step, as in entry_range
                let f = ((h - self.course.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                return Ok(Along { flown: Prediction { flip: FlipPoint { range: range + f * part, state, time: t - t0 + f * dt }, track: path, clamped }, pose: then });
            }
            (s, pose, h) = (n, then, h_next);
            range += part;
            t += dt;
            path.try_push((t, s, pose))?;
        }
        Err(InputError::NonFiniteResult("entry: flip altitude not reached"))
    }

    fn check_start(&self, s: &State3, t: f64) -> Result<(), InputError> {
        self.check()?;
        check_state(s)?;
        check::finite("t", t)
    }
}

impl Motion for Limited<'_> {
    type Pose = Pose;

    fn try_start(&self, s: &State3, sigma: f64) -> Result<Pose, InputError> {
        self.check_start(s, 0.0)?;
        Ok(Pose { above: self.course.try_mach(s)? >= TABLES_MEET, bank: Turn::try_still(sigma)?, alpha: None })
    }

    fn try_order(&self, pose: Pose, t: f64, sigma: f64) -> Result<Pose, InputError> {
        self.check()?;
        Ok(Pose { bank: Turn::try_new(pose.bank.at(t), sigma, t, self.limit.to_radians())?, ..pose })
    }

    fn try_step(&self, s: &State3, pose: Pose, t: f64, dt: f64, error: AttitudeError) -> Result<(State3, Pose), InputError> {
        self.check_start(s, t)?;
        check::positive("dt", dt)?;
        check::finite_all("attitude error", [&error.alpha, &error.bank])?;
        self.try_fly(s, pose, t, dt, error, Reading::Strict)
    }

    fn try_predict(&self, s: &State3, pose: Pose, t: f64) -> Result<FlipPoint, InputError> {
        self.check_start(s, t)?;
        self.try_along(s, pose, t, &[]).map(|a| a.flown.flip)
    }

    fn try_predict_turns(&self, s: &State3, pose: Pose, t: f64, turns: &[Reversal]) -> Result<Prediction<Pose>, InputError> {
        self.check_start(s, t)?;
        check_turns(turns, t)?;
        self.try_along(s, pose, t, turns).map(|a| a.flown)
    }

    fn try_turn_time(&self, angle: f64) -> Result<f64, InputError> {
        self.check()?;
        check::non_negative("angle", angle)?;
        Ok(2.0 * (angle / self.limit.to_radians()).sqrt())
    }

    /// Without a new change of the angle of attack: one that has to begin within
    /// the time asked for is ordered beforehand (`try_plan_angle`).
    fn try_after(&self, s: &State3, pose: Pose, t: f64, time: f64) -> Result<(State3, Pose), InputError> {
        self.check_start(s, t)?;
        check::non_negative("time", time)?;
        if time > MAX_FLIGHT_TIME {
            return Err(InputError::OutOfDomain("time"));
        }
        let (mut s, mut pose, mut flown) = (*s, pose, 0.0);
        while flown < time {
            let dt = (time - flown).min(PREDICTOR_STEP);
            (s, pose) = self.try_fly(&s, pose, t + flown, dt, AttitudeError::default(), Reading::Trial)?;
            flown += dt;
        }
        Ok((s, pose))
    }

    fn try_plan_angle(&self, s: &State3, pose: Pose, t: f64, period: f64, turns: &[Reversal]) -> Result<Pose, InputError> {
        self.check_start(s, t)?;
        check::positive("guidance period", period)?;
        check_turns(turns, t)?;
        if pose.alpha.is_some() {
            return Ok(pose);
        }
        let ordered = self.try_along(s, pose, t, turns)?.pose.alpha;
        Ok(Pose { alpha: ordered.filter(|a| a.begin() < t + period), ..pose })
    }

    fn try_seen(&self, s: &State3, pose: Pose, above: bool) -> Result<Pose, InputError> {
        Ok(Pose { above: self.body.border.reads_above(above, self.course.try_mach(s)?), ..pose })
    }

    fn take(&self, own: Pose, orders: Pose) -> Pose {
        Pose { above: own.above, ..orders }
    }

    fn angles(&self, pose: Pose, t: f64) -> Angles {
        Angles { above: pose.above, alpha: self.alpha(&pose, t), bank: pose.bank.at(t) }
    }

    fn try_trim(&self, pose: Pose, t: f64, by: f64) -> Result<Option<Pose>, InputError> {
        check::finite("trim", by)?;
        let Some(done) = pose.alpha.filter(|a| !pose.above && a.end() <= t) else { return Ok(None) };
        let (now, first) = (done.at(t), self.body.tables.belly.first_angle());
        let to = (self.angles[1] + by).clamp(first.min(self.angles[1]), LAST_ANGLE.max(self.angles[1]));
        if to == now.angle {
            return Ok(Some(pose));
        }
        Ok(Some(Pose { alpha: Some(Turn::try_new(now, to, t, self.limit)?), ..pose }))
    }
}
