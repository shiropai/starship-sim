//! The boostback burn that brings the booster back to a point, and the height
//! at which its landing burn has to start (C135 part 1, section 4 of
//! docs/findings/C135_booster_return_method.md). Works on `booster_return`.
//!
//! Unknown are the azimuth of the thrust and the length of the burn with the
//! first number of engines; in the runs that ask how much propellant the
//! return needs, also the mass at hot staging, so that the booster is empty at
//! the catch height. That is a lower bound for this order of engines and a
//! direction fixed in space, not a flight that could be flown.

use super::booster_return::{Booster, Engines, Jets, Lean, Phase, Point, See, NO_JETS};
use crate::check::{finite, finite_all, non_negative, nonzero, positive, InputError};
use crate::gnc::ascent::State;
use crate::math::{cos, sin};
use nalgebra::{Matrix3, Vector2, Vector3};

/// Directions and the target, which the flight itself does not need.
pub trait Site {
    /// East, north and up at `r`, columns in ECI axes.
    fn try_axes(&self, t: f64, r: &Vector3<f64>) -> Result<Matrix3<f64>, InputError>;
    /// How far `r` lies east and north of the target [m].
    fn try_miss(&self, t: f64, r: &Vector3<f64>) -> Result<Vector2<f64>, InputError>;
}

/// The order of the engines, the same for every solution of a case.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    /// Seconds from hot staging to the boostback burn, and its engines.
    pub wait: f64,
    pub wait_engines: u32,
    /// Direction of the thrust while it waits; None: that of the burn.
    pub wait_along: Option<Vector3<f64>>,
    pub burn_engines: [u32; 2],
    /// Seconds with the second number of engines.
    pub last: f64,
    pub burn_throttle: f64,
    pub landing_engines: [u32; 2],
    pub landing_throttle: f64,
    /// Speed over the ground at which the second number takes over [m/s].
    pub switch_speed: f64,
    /// Deceleration down to `slow_speed`, and below it [m/s²].
    pub decelerations: [f64; 2],
    pub slow_speed: f64,
    pub end_speed: f64,
    /// Height of the catch above the ellipsoid [m].
    pub catch_height: f64,
    pub burn_jets: Jets,
    pub landing_jets: Jets,
    /// A trial of the landing burn that has become this light [kg] ends there,
    /// like one that comes down too fast; 0: none does.
    pub landing_least_mass: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// From north to east [rad].
    pub azimuth: f64,
    /// Above the horizontal [rad].
    pub pitch: f64,
    /// Seconds with the first number of engines.
    pub burn: f64,
    /// Mass at hot staging [kg].
    pub mass: f64,
}

/// The flight that belongs to an aim.
#[derive(Clone, Debug)]
pub struct Flown {
    pub aim: Aim,
    pub burn_start: Point,
    pub burn_end: Point,
    pub ignition: Point,
    /// Second number of engines takes over in the landing burn.
    pub switch: Point,
    pub slow: Point,
    pub end: Point,
    /// East and north of the target [m], and above the catch height [m].
    pub miss: Vector2<f64>,
    pub above: f64,
    /// The fall after the burn, for whoever wants to start from it.
    pub fall: Vec<Point>,
}

/// Why there is no solution, and how much is missing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoWay {
    /// The burn was lengthened until the propellant was used up and the flight
    /// never came back over the target: the least distance still left along the
    /// way out [m], and that longest burn [s].
    OutOfPropellant { nearest: f64, burn: f64 },
    /// No start of the landing burn is early enough: the way that is missing
    /// even for the best one tried [m].
    CannotStop { short_by: f64 },
    /// One start of the landing burn ends above the catch height and one just
    /// after it cannot be stopped, with nothing between: how far above, and the
    /// way that is missing [m]. The solver found no start, the vehicle may have one.
    NoIgnition { above: f64, short_by: f64 },
    /// The search ended without an answer, which says nothing about the vehicle:
    /// the last miss [m] and propellant at the end above the wanted one [kg];
    /// `short_by` [m] when it ended at a trial that cannot be stopped.
    NotConverged { miss: f64, mass: f64, short_by: Option<f64> },
    /// Not found: a trial came down to the catch height while the return burn
    /// was still on. When [s], height above it [m], the
    /// pitch of the trial [rad]; the last miss [m] if a flight had come before.
    /// Says nothing about the vehicle: the search began elsewhere.
    TrialHitsGround { t: f64, height: f64, pitch: f64, miss: Option<f64> },
}

/// An answer, or why there is none.
pub type Found<T> = Result<T, NoWay>;

/// Start of the return and what is asked for.
pub struct Case<'a> {
    pub booster: Booster<'a>,
    pub site: &'a dyn Site,
    pub order: Order,
    pub t: f64,
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
    pub dry: f64,
    /// Some: the booster is empty at the catch height; the mass is a guess.
    /// None: the mass of the aim is kept.
    pub empty_at_end: bool,
}

/// The solution is close enough: 【本專案自訂】, far inside check 5.
const NEAR: f64 = 0.05;
const NEAR_MASS: f64 = 0.1;
const NEAR_HEIGHT: f64 = 1e-3;
const ITERATIONS: usize = 60;
/// A new matrix of differences after so many steps without an end.
const RENEW: usize = 8;
/// Differences for that matrix: rad, s, kg; largest change in one step.
const PROBE: [f64; 3] = [1e-3, 0.05, 1000.0];
const LEAP: [f64; 3] = [0.2, 8.0, 80_000.0];
/// Search for the start of the landing burn [s].
const LOOK_BACK: f64 = 2.0;
/// Between the guesses of the length of the burn [s].
const BURN_STRIDE: f64 = 5.0;
/// Scale that makes a height comparable to a speed in the end of a burn.
const PER_SECOND: f64 = 1.0;
const PER_TONNE: f64 = 0.001;

fn tail_first() -> Lean {
    Lean { angle: 0, lift: Vector3::zeros() }
}

fn ignore(_: &Point, _: &Phase) {}

impl Order {
    fn check(&self) -> Result<(), InputError> {
        for (name, x) in [("burn_throttle", self.burn_throttle), ("landing_throttle", self.landing_throttle), ("end_speed", self.end_speed), ("deceleration", self.decelerations[0]), ("deceleration", self.decelerations[1])] {
            positive(name, x)?;
        }
        non_negative("wait", self.wait)?;
        non_negative("last", self.last)?;
        non_negative("landing_least_mass", self.landing_least_mass)?;
        finite("catch_height", self.catch_height)?;
        finite_all("jets", self.burn_jets.iter().chain(&self.landing_jets))?;
        finite_all("speeds", [&self.switch_speed, &self.slow_speed])?;
        if !(self.switch_speed > self.slow_speed && self.slow_speed > self.end_speed) {
            return Err(InputError::OutOfDomain("speeds"));
        }
        self.wait_along.map_or(Ok(()), |v| nonzero("wait_along", &v))
    }
}

impl Case<'_> {
    pub fn check(&self) -> Result<(), InputError> {
        self.booster.check()?;
        self.order.check()?;
        positive("dry", self.dry)
    }

    fn try_height(&self, t: f64, s: &State) -> Result<f64, InputError> {
        self.booster.world.try_around(t, &s.r, &s.v).map(|a| a.height - self.order.catch_height)
    }

    fn try_direction(&self, p: &Point, aim: &Aim) -> Result<Vector3<f64>, InputError> {
        let flat = cos(aim.pitch);
        Ok(self.site.try_axes(p.t, &p.s.r)? * Vector3::new(flat * sin(aim.azimuth), flat * cos(aim.azimuth), sin(aim.pitch)))
    }

    /// From hot staging to the end of the boostback burn; the start of that
    /// burn and its end. The direction is that at the start of the burn, or at
    /// hot staging when the vehicle turns there.
    pub fn try_burn(&self, aim: &Aim, see: See) -> Result<Found<(Point, Point)>, InputError> {
        self.check()?;
        finite_all("aim", [&aim.azimuth, &aim.pitch])?;
        non_negative("burn", aim.burn)?;
        let o = &self.order;
        let phase = |count: u32, along: Vector3<f64>| Phase { engines: Engines::Fixed { count, throttle: o.burn_throttle, along }, lean: tail_first(), jets: o.burn_jets };
        let staging = self.booster.try_start(self.t, State { r: self.r, v: self.v, m: aim.mass })?;
        let turned = o.wait_along.is_none().then(|| self.try_direction(&staging, aim)).transpose()?;
        let waiting = turned.or(o.wait_along).ok_or(InputError::OutOfDomain("wait_along"))?;
        // `see` also gets the point where a part begins.
        let mut part = |from: Point, duration: f64, p: Phase| {
            see(&from, &p);
            self.booster.try_for_above(from, duration, &p, &|t, s| self.try_height(t, s), see)
        };
        let hits = |p: Point| Ok(Err(NoWay::TrialHitsGround { t: p.t, height: self.try_height(p.t, &p.s)?, pitch: aim.pitch, miss: None }));
        let start = match part(staging, o.wait, phase(o.wait_engines, waiting))? {
            Ok(p) => p,
            Err(p) => return hits(p),
        };
        let along = turned.map_or_else(|| self.try_direction(&start, aim), Ok)?;
        let middle = match part(start, aim.burn, phase(o.burn_engines[0], along))? {
            Ok(p) => p,
            Err(p) => return hits(p),
        };
        match part(middle, o.last, phase(o.burn_engines[1], along))? {
            Ok(end) => Ok(Ok((start, end))),
            Err(p) => hits(p),
        }
    }

    /// The fall from `start` to the catch height, every point kept.
    pub fn try_fall(&self, start: Point, lean: Lean) -> Result<Vec<Point>, InputError> {
        let mut fall = vec![start];
        self.booster.try_to(start, &Phase { engines: Engines::Off, lean, jets: NO_JETS }, &|t, s| self.try_height(t, s), &mut |p, _| fall.push(*p))?;
        Ok(fall)
    }

    /// The landing burn from `start`: where the engines change, where it slows
    /// down more gently, where it ends, and how far above the catch height; a
    /// burn that comes to that height too fast, or is too light, stops there, and the answer is
    /// then minus the way it would still need.
    pub fn try_landing(&self, start: Point, lean: Lean, see: See) -> Result<([Point; 3], f64), InputError> {
        let o = &self.order;
        let [first, second] = o.landing_engines;
        let parts = [
            (Engines::Brake { count: first, throttle: o.landing_throttle }, o.switch_speed),
            (Engines::Hold { count: second, deceleration: o.decelerations[0] }, o.slow_speed),
            (Engines::Hold { count: second, deceleration: o.decelerations[1] }, o.end_speed),
        ];
        let (mut at, mut p) = ([start; 3], start);
        for (i, (engines, speed)) in parts.into_iter().enumerate() {
            see(&p, &Phase { engines, lean, jets: o.landing_jets });
            let over = |t: f64, s: &State| self.booster.world.try_around(t, &s.r, &s.v).map(|a| (a.ground_velocity.norm() - speed, a.height - o.catch_height));
            p = self.booster.try_to(p, &Phase { engines, lean, jets: o.landing_jets }, &|t, s| over(t, s).map(|(v, h)| if o.landing_least_mass > 0.0 { v.min(h * PER_SECOND).min((s.m - o.landing_least_mass) * PER_TONNE) } else { v.min(h * PER_SECOND) }), see)?;
            at[i] = p;
            let (left, height) = over(p.t, &p.s)?;
            let used_up = o.landing_least_mass > 0.0 && p.s.m <= o.landing_least_mass + NEAR_MASS;
            if left > NEAR_HEIGHT * NEAR_HEIGHT && (used_up || height <= NEAR_HEIGHT * NEAR_HEIGHT) {
                let v = left + speed;
                let missing = (v * v - o.end_speed * o.end_speed) / (2.0 * o.decelerations[1]);
                // too light while still high up: slow enough there is no landing
                return Ok((at, if used_up { -missing - height.max(0.0) } else { -missing }));
            }
        }
        Ok((at, self.try_height(p.t, &p.s)?))
    }

    /// The fall at `t`, between two of its points.
    pub fn try_on(&self, fall: &[Point], t: f64, lean: Lean) -> Result<Point, InputError> {
        let i = fall.partition_point(|p| p.t <= t).max(1) - 1;
        self.booster.try_for(fall[i], (t - fall[i].t).max(0.0), &Phase { engines: Engines::Off, lean, jets: NO_JETS }, &mut ignore)
    }

    /// Start of the landing burn that ends at the catch height, and that burn.
    /// `guess` [s] before the end of the fall.
    pub fn try_ignition(&self, fall: &[Point], guess: Option<f64>, lean: Lean) -> Result<Found<(Point, [Point; 3], f64)>, InputError> {
        let (first, last) = (fall[0].t, fall[fall.len() - 1].t);
        let at = |t: f64| -> Result<(Point, [Point; 3], f64), InputError> {
            let start = self.try_on(fall, t, lean)?;
            self.try_landing(start, lean, &mut ignore).map(|(p, above)| (start, p, above))
        };
        let near = guess.map(|g| (last - g).clamp(first, last));
        let (mut late, mut stride) = (near.map_or(last, |n| (n + 0.1 * LOOK_BACK).min(last)), if near.is_some() { 0.2 * LOOK_BACK } else { LOOK_BACK });
        let mut under = at(late)?;
        while under.2 > 0.0 && late < last {
            late = (late + stride).min(last);
            stride *= 2.0;
            under = at(late)?;
        }
        if under.2.abs() <= NEAR_HEIGHT {
            return Ok(Ok(under));
        }
        let mut early = late;
        let mut over = under;
        while over.2 <= 0.0 {
            if early <= first {
                return Ok(Err(NoWay::CannotStop { short_by: -over.2.max(under.2) }));
            }
            (late, under) = (early, over);
            early = (early - stride).max(first);
            over = at(early)?;
        }
        let (mut f_early, mut f_late, mut kept) = (over.2, under.2, 0);
        for i in 0..ITERATIONS {
            let guess = if i % 5 == 4 { 0.5 * (early + late) } else { (early * f_late - late * f_early) / (f_late - f_early) };
            let found = at(guess)?;
            if found.2.abs() <= NEAR_HEIGHT {
                return Ok(Ok(found));
            }
            if found.2 > 0.0 {
                (early, f_early) = (guess, found.2);
                over = found;
                f_late *= if kept == 1 { 0.5 } else { 1.0 };
                kept = 1;
            } else {
                (late, f_late) = (guess, found.2);
                under = found;
                f_early *= if kept == -1 { 0.5 } else { 1.0 };
                kept = -1;
            }
        }
        Ok(Err(NoWay::NoIgnition { above: over.2, short_by: -under.2 }))
    }

    /// The whole flight for one aim.
    pub fn try_fly(&self, aim: &Aim, guess: Option<f64>) -> Result<Found<Flown>, InputError> {
        let (burn_start, burn_end) = match self.try_burn(aim, &mut ignore)? {
            Ok(x) => x,
            Err(why) => return Ok(Err(why)),
        };
        let fall = self.try_fall(burn_end, tail_first())?;
        let (ignition, [switch, slow, end], above) = match self.try_ignition(&fall, guess, tail_first())? {
            Ok(x) => x,
            Err(why) => return Ok(Err(why)),
        };
        let miss = self.site.try_miss(end.t, &end.s.r)?;
        Ok(Ok(Flown { aim: *aim, burn_start, burn_end, ignition, switch, slow, end, miss, above, fall }))
    }

    fn left_over(&self, f: &Flown) -> Vector3<f64> {
        Vector3::new(f.miss.x, f.miss.y, if self.empty_at_end { f.end.s.m - self.dry } else { 0.0 })
    }

    /// Solves for azimuth, length of the burn and, if asked for, the mass.
    pub fn try_solve(&self, from: &Aim) -> Result<Found<Flown>, InputError> {
        let before = |f: &Flown| f.fall[f.fall.len() - 1].t - f.ignition.t;
        let moved = |a: &Aim, d: Vector3<f64>| Aim { azimuth: a.azimuth + d.x, burn: (a.burn + d.y).max(0.0), mass: (a.mass + d.z).max(self.dry), pitch: a.pitch };
        let mut here = match self.try_fly(from, None)? {
            Ok(f) => f,
            Err(why) => return Ok(Err(why)),
        };
        let lost = |f: &Flown, trial: Option<NoWay>| {
            if let Some(NoWay::TrialHitsGround { t, height, pitch, .. }) = trial {
                return Ok(Err(NoWay::TrialHitsGround { t, height, pitch, miss: Some(f.miss.norm()) }));
            }
            let short_by = trial.and_then(|w| match w {
                NoWay::CannotStop { short_by } | NoWay::NoIgnition { short_by, .. } => Some(short_by),
                _ => None,
            });
            Ok(Err(NoWay::NotConverged { miss: f.miss.norm(), mass: self.left_over(f).z, short_by }))
        };
        let mut inverse = Matrix3::zeros();
        for i in 0..ITERATIONS {
            let rest = self.left_over(&here);
            if rest.x.abs() < NEAR && rest.y.abs() < NEAR && rest.z.abs() < NEAR_MASS {
                return Ok(Ok(here));
            }
            if i % RENEW == 0 {
                let mut slopes = Matrix3::identity();
                for (k, probe) in PROBE.iter().enumerate().take(if self.empty_at_end { 3 } else { 2 }) {
                    let d = Vector3::from_fn(|j, _| if j == k { *probe } else { 0.0 });
                    let there = match self.try_fly(&moved(&here.aim, d), Some(before(&here)))? {
                        Ok(f) => f,
                        Err(why) => return lost(&here, Some(why)),
                    };
                    slopes.set_column(k, &((self.left_over(&there) - rest) / *probe));
                }
                let Some(found) = slopes.try_inverse() else { return lost(&here, None) };
                inverse = found;
            }
            let wanted = -(inverse * rest);
            let shrink = wanted.iter().zip(LEAP).map(|(w, l)| (l / w.abs()).min(1.0)).fold(1.0, f64::min);
            let aim = moved(&here.aim, wanted * shrink);
            let step = Vector3::new(aim.azimuth - here.aim.azimuth, aim.burn - here.aim.burn, aim.mass - here.aim.mass);
            let there = match self.try_fly(&aim, Some(before(&here)))? {
                Ok(f) => f,
                Err(why) => return lost(&here, Some(why)),
            };
            // Broyden's update of the inverse.
            let change = self.left_over(&there) - rest;
            let through = inverse * change;
            let below = step.dot(&through);
            if below != 0.0 {
                inverse += (step - through) * (step.transpose() * inverse) / below;
            }
            here = there;
        }
        lost(&here, None)
    }

    /// A first aim: opposite to `azimuth`, with the burn after which the miss
    /// along it changes its sign. The burn grows until the propellant is used up.
    pub fn try_guess(&self, azimuth: f64, pitch: f64, mass: f64) -> Result<Found<Aim>, InputError> {
        let out = Vector2::new(sin(azimuth), cos(azimuth));
        let aim = |burn: f64| Aim { azimuth: azimuth + core::f64::consts::PI, pitch, burn, mass };
        let left = |burn: f64| self.try_burn(&aim(burn), &mut ignore).map(|f| f.map(|(_, end)| end.s.m - self.dry));
        // The flow is that of a fixed throttle, so the propellant falls evenly.
        let (none, one) = match (left(0.0)?, left(BURN_STRIDE)?) {
            (Ok(none), Ok(one)) => (none, one),
            (Err(why), _) | (_, Err(why)) => return Ok(Err(why)),
        };
        let longest = (BURN_STRIDE * none / (none - one)).max(0.0);
        let mut last: Option<(f64, f64)> = None;
        let mut nearest = f64::INFINITY;
        let (mut why, mut fault, mut ground) = (None, None, None);
        for i in 0..=(longest / BURN_STRIDE).ceil() as usize {
            let burn = (i as f64 * BURN_STRIDE).min(longest);
            let along = match self.try_fly(&aim(burn), None) {
                Ok(Ok(f)) => Some(f.miss.dot(&out)),
                Ok(Err(w)) => {
                    why = Some(w);
                    if let NoWay::TrialHitsGround { .. } = w {
                        ground = why;
                    }
                    None
                }
                Err(e) if last.is_some() => return Err(e),
                Err(e) => {
                    fault = Some(e);
                    None
                }
            };
            if let (Some((b, before)), Some(now)) = (last, along) {
                if before > 0.0 && now <= 0.0 {
                    return Ok(Ok(aim(b + (burn - b) * before / (before - now))));
                }
            }
            nearest = along.map_or(nearest, |a| if a.abs() < nearest.abs() { a } else { nearest });
            last = along.map(|a| (burn, a)).or(last);
        }
        match (last, why, fault) {
            (None, Some(w), _) => Ok(Err(w)),
            (None, None, Some(e)) => Err(e),
            // not all the burns could be tried
            _ => Ok(Err(ground.unwrap_or(NoWay::OutOfPropellant { nearest, burn: longest }))),
        }
    }
}

/// The pitch with the least propellant among fixed directions.
#[derive(Clone, Debug)]
pub struct Cheapest {
    pub flown: Flown,
    /// Pitch [rad] and propellant [kg] of the scan, or why there is none.
    pub scan: Vec<(f64, Found<f64>)>,
    /// Pitches of the scan that need less than both neighbours.
    pub valleys: Vec<f64>,
}

/// Between the angles of the scan one had no answer: the solver failed there
/// [rad], which says nothing about the vehicle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interrupted {
    pub pitch: f64,
    pub why: NoWay,
}

/// Scan and golden section [deg].
const SCAN: (i32, i32, i32) = (-30, 60, 5);
const WIDEST: (i32, i32) = (-60, 85);
const GOLDEN: f64 = 0.618_033_988_749_894_9;
const PITCH_WITHIN: f64 = 0.1;

pub fn used(f: &Flown) -> f64 {
    f.aim.mass - f.end.s.m
}

impl Case<'_> {
    /// `level` is the solution with the thrust horizontal.
    pub fn try_cheapest(&self, level: &Flown) -> Result<Result<Cheapest, Interrupted>, InputError> {
        let solve = |deg: f64, from: &Flown| self.try_solve(&Aim { pitch: deg.to_radians(), ..from.aim });
        let mut found: std::collections::BTreeMap<i32, Found<Flown>> = Default::default();
        found.insert(0, Ok(level.clone()));
        let (mut low, mut high) = (SCAN.0, SCAN.1);
        loop {
            for way in [-SCAN.2, SCAN.2] {
                let mut from = level.clone();
                let mut deg = way;
                while (low..=high).contains(&deg) {
                    if !found.contains_key(&deg) {
                        found.insert(deg, solve(f64::from(deg), &from)?);
                    }
                    from = found[&deg].clone().unwrap_or(from);
                    deg += way;
                }
            }
            let best = least(&found).ok_or(InputError::OutOfDomain("scan"))?;
            let wider = (if best == low { low - SCAN.2 } else { low }, if best == high { high + SCAN.2 } else { high });
            if wider == (low, high) || wider.0 < WIDEST.0 || wider.1 > WIDEST.1 {
                break;
            }
            (low, high) = wider;
        }
        let best = least(&found).ok_or(InputError::OutOfDomain("scan"))?;
        let cost = |f: &Found<Flown>| f.as_ref().map(used).map_err(|w| *w);
        let scan: Vec<_> = found.iter().map(|(d, f)| (f64::from(*d).to_radians(), cost(f))).collect();
        let valleys = scan.windows(3).filter(|w| matches!((w[0].1, w[1].1, w[2].1), (Ok(a), Ok(b), Ok(c)) if b < a && b < c)).map(|w| w[1].0).collect();
        let middle = found[&best].clone().map_err(|_| InputError::OutOfDomain("scan"))?;
        let (mut a, mut b) = (f64::from(best - SCAN.2), f64::from(best + SCAN.2));
        let mut flown = middle.clone();
        let mut inner = [b - GOLDEN * (b - a), a + GOLDEN * (b - a)].map(|d| (d, None::<f64>));
        while b - a > PITCH_WITHIN {
            for i in &mut inner {
                if i.1.is_none() {
                    let f = match solve(i.0, &flown)? {
                        Ok(f) => f,
                        Err(why) => return Ok(Err(Interrupted { pitch: i.0.to_radians(), why })),
                    };
                    i.1 = Some(used(&f));
                    if used(&f) < used(&flown) {
                        flown = f;
                    }
                }
            }
            if inner[0].1 < inner[1].1 {
                b = inner[1].0;
                inner = [(b - GOLDEN * (b - a), None), inner[0]];
            } else {
                a = inner[0].0;
                inner = [inner[1], (a + GOLDEN * (b - a), None)];
            }
        }
        Ok(Ok(Cheapest { flown, scan, valleys }))
    }
}

fn least(found: &std::collections::BTreeMap<i32, Found<Flown>>) -> Option<i32> {
    let with = found.iter().filter_map(|(d, f)| f.as_ref().ok().map(|f| (*d, used(f))));
    with.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(d, _)| d)
}
