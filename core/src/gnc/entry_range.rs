//! Entry with an angle of attack that is given, coefficients that follow the
//! Mach and Reynolds number, and bank reversals (C136 part 1;
//! docs/findings/C136_entry_given_angle_method.md; supervisor ruling 101).
//!
//! The motion is that of `entry3d`. The body tells which part of the flight it
//! is in (`Leg`); a change of the leg falls on the border of a step, found the
//! same way in the prediction and in the flight. Nothing turns here: angle and
//! bank change in no time 【假設】, so nothing says that the Ship can do it.

use super::entry3d::{check_aero, check_env, check_state, deriv, ellipsoid_height, finite_state, runge_kutta, track_length, Aero3, Env3, FlipPoint, State3, BISECTIONS, MAX_FLIGHT_TIME, PREDICTOR_STEP};
use crate::check::{self, InputError};
use crate::env::earth::WGS84_A;
use crate::math::{acos, asin, atan2, ln, pow};
use nalgebra::Vector3;

/// The air at one height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirState {
    pub density: f64,
    pub speed_of_sound: f64,
    /// Dynamic viscosity [Pa s].
    pub viscosity: f64,
}

pub trait EntryAir {
    /// The air at height `h` [m] above the ellipsoid.
    fn try_air(&self, h: f64) -> Result<AirState, InputError>;
    /// Pressure coefficient at the stagnation point behind a normal shock.
    fn try_cp_max(&self, h: f64, speed: f64) -> Result<f64, InputError>;
}

/// Part of the flight: above or below the Mach number at which the tables
/// change, and before or after the change of the angle of attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leg {
    pub above: bool,
    pub belly: bool,
}

pub trait EntryBody {
    /// Mass, area, C_L and C_D in this leg.
    fn try_aero(&self, leg: Leg, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError>;
    /// The leg that follows `leg` when the Mach number is `mach`.
    fn leg_after(&self, leg: Leg, mach: f64) -> Leg;
}

/// Fixed coefficients in one leg only: the vehicle of `entry3d`.
impl EntryBody for Aero3 {
    fn try_aero(&self, _: Leg, _: f64, _: f64, _: &AirState, _: &dyn EntryAir) -> Result<Aero3, InputError> {
        Ok(*self)
    }
    fn leg_after(&self, leg: Leg, _: f64) -> Leg {
        leg
    }
}

/// What a flight goes through besides its state.
#[derive(Clone, Copy)]
pub struct Course<'a> {
    pub body: &'a dyn EntryBody,
    pub air: &'a dyn EntryAir,
    pub env: Env3,
    /// Height of the flip above the ellipsoid [m].
    pub h_flip: f64,
}

/// Halvings of a guidance period to find when to reverse (1 ms of 2 s).
const MOMENT_HALVINGS: usize = 11;

/// Halvings of a step to find where the leg changes.
const CROSSING_HALVINGS: usize = 40;
/// Most parts of one step, which ends at every change of the leg or of an angular
/// acceleration. A step of 2 s has fewer than ten; a body whose leg changes back
/// and forth would never come to its end, and that is an error.
pub(crate) const MOST_PARTS: usize = 100;

impl Course<'_> {
    pub fn check(&self) -> Result<(), InputError> {
        check_env(self.env)?;
        check::finite("h_flip", self.h_flip)
    }

    fn check_flight(&self, s: &State3, sigma: f64, dt: f64) -> Result<(), InputError> {
        self.check()?;
        check_state(s)?;
        check::finite("sigma", sigma)?;
        check::positive("dt", dt)
    }

    pub fn try_mach(&self, s: &State3) -> Result<f64, InputError> {
        check_state(s)?;
        let mach = s.v.norm() / self.air.try_air(ellipsoid_height(&s.r))?.speed_of_sound;
        check::finite("mach", mach)?;
        Ok(mach)
    }

    fn try_within(&self, s: &State3, leg: Leg, sigma: f64, dt: f64) -> Result<State3, InputError> {
        let error = core::cell::Cell::new(None);
        let n = runge_kutta(s, dt, |s| {
            let h = ellipsoid_height(&s.r);
            let both = self.air.try_air(h).and_then(|at| {
                let aero = self.body.try_aero(leg, h, s.v.norm(), &at, self.air)?;
                check_aero(&aero)?;
                Ok((aero, at.density))
            });
            match both {
                Ok((aero, density)) => deriv(s, &aero, sigma, self.env, &|_: &Vector3<f64>| density),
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

    /// A step of `dt` [s] or, when the leg changes inside it, the part up to the
    /// change. Also the length of what was flown [s].
    pub fn try_to_change(&self, s: &State3, leg: Leg, sigma: f64, dt: f64) -> Result<(State3, Leg, f64), InputError> {
        self.check_flight(s, sigma, dt)?;
        let part = |dt: f64| -> Result<(State3, Leg), InputError> {
            let n = self.try_within(s, leg, sigma, dt)?;
            Ok((n, self.body.leg_after(leg, self.try_mach(&n)?)))
        };
        let (mut end, mut before, mut after) = (part(dt)?, 0.0, dt);
        if end.1 == leg {
            return Ok((end.0, leg, dt));
        }
        for _ in 0..CROSSING_HALVINGS {
            let middle = 0.5 * (before + after);
            let m = part(middle)?;
            if m.1 == leg { before = middle } else { (after, end) = (middle, m) }
        }
        Ok((end.0, end.1, after))
    }

    /// One step of `dt` [s], cut where the leg changes.
    pub fn try_step(&self, s: &State3, leg: Leg, sigma: f64, dt: f64) -> Result<(State3, Leg), InputError> {
        self.check_flight(s, sigma, dt)?;
        let (mut s, mut leg, mut left) = (*s, leg, dt);
        for _ in 0..MOST_PARTS {
            if left <= 0.0 {
                return Ok((s, leg));
            }
            let (n, then, flown) = self.try_to_change(&s, leg, sigma, left)?;
            (s, leg) = (n, then);
            left -= flown;
        }
        Err(InputError::NonFiniteResult("entry range: a step does not end"))
    }

    /// The state after `time` [s] with constant bank, in steps of the prediction
    /// (1 s, the last one shorter).
    pub fn try_after(&self, s: &State3, leg: Leg, sigma: f64, time: f64) -> Result<(State3, Leg), InputError> {
        self.check_flight(s, sigma, PREDICTOR_STEP)?;
        check::non_negative("time", time)?;
        if time > MAX_FLIGHT_TIME {
            return Err(InputError::OutOfDomain("time"));
        }
        let (mut s, mut leg, mut left) = (*s, leg, time);
        while left > 0.0 {
            let dt = left.min(PREDICTOR_STEP);
            (s, leg) = self.try_step(&s, leg, sigma, dt)?;
            left -= dt;
        }
        Ok((s, leg))
    }

    /// Flies with constant bank `sigma` [rad] to the flip.
    pub fn try_predict(&self, s0: &State3, leg: Leg, sigma: f64, dt: f64) -> Result<FlipPoint, InputError> {
        self.check_flight(s0, sigma, dt)?;
        let (mut s, mut leg, mut h) = (*s0, leg, ellipsoid_height(&s0.r));
        let (mut range, mut time) = (0.0, 0.0);
        while time < MAX_FLIGHT_TIME {
            let (n, then) = self.try_step(&s, leg, sigma, dt)?;
            let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
            if h_next <= self.h_flip {
                // Linear in height inside the last step, as in entry3d.
                let f = ((h - self.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                return Ok(FlipPoint { range: range + f * part, state, time: time + f * dt });
            }
            (s, leg, h) = (n, then, h_next);
            range += part;
            time += dt;
        }
        Err(InputError::NonFiniteResult("entry range: flip altitude not reached"))
    }

    /// Bank [rad] towards `side` whose predicted range is `target` [m from
    /// here]. The lift may point down, so both ends (0 and 90 deg) are looked at
    /// and the search runs between the nearer and the farther one; out of reach
    /// it is the end closer to the target. With lift up this is `try_guidance`
    /// of entry3d, number for number.
    pub fn try_bank(&self, s: &State3, leg: Leg, side: f64, target: f64) -> Result<BankCommand, InputError> {
        try_search_bank(side, target, &|sigma| self.try_predict(s, leg, sigma, PREDICTOR_STEP).map(|p| p.range))
    }
}

/// The search of `Course::try_bank` for any measure of how far a bank carries.
pub fn try_search_bank(side: f64, target: f64, carries: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<BankCommand, InputError> {
    check::finite("target", target)?;
    if side != 1.0 && side != -1.0 {
        return Err(InputError::OutOfDomain("side"));
    }
    let bank = |c: f64| side * acos(c);
    let range_at = |c: f64| -> Result<f64, InputError> {
        let range = carries(bank(c))?;
        check::finite("predicted range", range)?;
        Ok(range)
    };
    let (upright, sideways) = (range_at(1.0)?, range_at(0.0)?);
    let (near, far) = if upright >= sideways { (0.0, 1.0) } else { (1.0, 0.0) };
    let reach = [upright.min(sideways), upright.max(sideways)];
    let found = |c: f64| Ok(BankCommand { sigma: bank(c), reach });
    if reach[1] < target {
        return found(far);
    }
    if reach[0] > target {
        return found(near);
    }
    let (mut short, mut long) = (near, far);
    for _ in 0..BISECTIONS {
        let middle = 0.5 * (short + long);
        if range_at(middle)? < target { short = middle } else { long = middle }
    }
    found(0.5 * (short + long))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankCommand {
    pub sigma: f64,
    /// Nearest and farthest predicted range [m].
    pub reach: [f64; 2],
}

/// Great circle through two points of the ground.
#[derive(Clone, Copy, Debug)]
pub struct Corridor {
    normal: Vector3<f64>,
    from: Vector3<f64>,
}

impl Corridor {
    pub fn try_new(from: &Vector3<f64>, to: &Vector3<f64>) -> Result<Self, InputError> {
        let normal = to.cross(from);
        check::nonzero("corridor", &normal)?;
        Ok(Self { normal: normal.normalize(), from: from.normalize() })
    }

    /// Distance on the ground from the circle [m], positive to the right of the
    /// way from the first point to the second.
    pub fn crossrange(&self, r: &Vector3<f64>) -> f64 {
        WGS84_A * asin((r.normalize().dot(&self.normal)).clamp(-1.0, 1.0))
    }

    /// Distance along the circle from the first point [m], negative behind it.
    pub fn along(&self, r: &Vector3<f64>) -> f64 {
        WGS84_A * atan2(r.dot(&self.from.cross(&self.normal)), r.dot(&self.from))
    }
}

/// Predictive lateral logic of Smith (NTRS 20160001182, eqs. 4 and 5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reversals {
    /// Crossrange that counts as arrived [m].
    pub allowed: f64,
    /// Reversals still planned.
    pub left: u32,
}

impl Reversals {
    /// As many reversals as keep the ratio K at or below `most` for the first
    /// predicted crossrange (eq. 4, rounded up); none when it is within `allowed`.
    pub fn try_new(first: f64, allowed: f64, most: f64) -> Result<Self, InputError> {
        check::finite("crossrange", first)?;
        check::positive("allowed crossrange", allowed)?;
        if !(most > 1.0 && most.is_finite()) {
            return Err(InputError::OutOfDomain("largest ratio"));
        }
        let left = if first.abs() <= allowed { 0 } else { (ln(first.abs() / allowed) / ln(most)).ceil() as u32 };
        Ok(Self { allowed, left })
    }

    /// K = (|χ| ÷ χ_f)^(1/n); None when no reversal is left.
    pub fn ratio(&self, kept: f64) -> Option<f64> {
        (self.left > 0).then(|| pow(kept.abs() / self.allowed, 1.0 / f64::from(self.left)))
    }

    /// Whether to reverse now, and the plan that remains: `kept` and `reversed`
    /// are the predicted crossranges [m] with the bank as it is and mirrored.
    pub fn decide(&self, kept: f64, reversed: f64) -> (bool, Self) {
        let now = self.ratio(kept).is_some_and(|k| kept.abs() > k * reversed.abs());
        (now, Self { left: self.left - u32::from(now), ..*self })
    }

    /// Second version, steps 2 and 3 (method, section 11.2; rulings 105 to 107).
    /// Within the allowed crossrange `kept` [m] the plan is not made anew: one of
    /// the reversals left, if any, stays to bring it to 0, None without one.
    /// Outside, the plan is made anew by eq. 4 when no reversal is left.
    pub fn try_plan_for(&self, kept: f64, most: f64) -> Result<Option<Self>, InputError> {
        check::finite("crossrange", kept)?;
        check::positive("allowed crossrange", self.allowed)?;
        if kept.abs() < self.allowed {
            return Ok((self.left > 0).then_some(Self { left: 1, ..*self }));
        }
        if self.left > 0 {
            return Ok(Some(*self));
        }
        let new = Self::try_new(kept, self.allowed, most)?;
        Ok(Some(Self { left: new.left.max(1), ..new }))
    }

    /// Second version, steps 4 and 5: when to reverse within the next `period`
    /// [s], None for not yet. `mirrored(τ)` is the crossrange [m] after flying on
    /// for τ and reversing then.
    pub fn try_moment(&self, kept: f64, period: f64, mirrored: &dyn Fn(f64) -> Result<f64, InputError>) -> Result<Option<f64>, InputError> {
        check::finite("crossrange", kept)?;
        check::positive("allowed crossrange", self.allowed)?;
        check::positive("guidance period", period)?;
        let mirrored = |t: f64| mirrored(t).and_then(|x| check::finite("mirrored crossrange", x).map(|_| x));
        let Some(k) = self.ratio(kept) else { return Ok(None) };
        let ends = [mirrored(0.0)?, mirrored(period)?];
        if ends[0] == 0.0 {
            return Ok((kept != 0.0).then_some(0.0));
        }
        let crosses = |x: f64| x == 0.0 || (x > 0.0) != (ends[0] > 0.0);
        let through = crosses(ends[1]);
        let leaves = !through && ends[1].abs() > ends[0].abs();
        let past = (kept > 0.0) == (ends[0] > 0.0) && ends[0].abs() < kept.abs();
        if leaves && (past || (self.left == 1 && ends[0].abs() < self.allowed.min(kept.abs()))) {
            return Ok(Some(0.0));
        }
        // the earliest time, to 2^-HALVINGS of the interval, from which `holds`
        let first = |until: f64, holds: &dyn Fn(f64) -> bool| -> Result<f64, InputError> {
            let (mut before, mut after) = (0.0, until);
            for _ in 0..MOMENT_HALVINGS {
                let middle = 0.5 * (before + after);
                if holds(mirrored(middle)?) { after = middle } else { before = middle }
            }
            Ok(after)
        };
        if self.left == 1 {
            return if through { first(period, &crosses).map(Some) } else { Ok(None) };
        }
        let small = |x: f64| kept.abs() > k * x.abs();
        if small(ends[0]) {
            return Ok(Some(0.0));
        }
        // it may hold only in between, where the mirrored crossrange goes through 0
        let until = if through { first(period, &crosses)? } else { period };
        if through || small(ends[1]) { first(until, &small).map(Some) } else { Ok(None) }
    }
}
