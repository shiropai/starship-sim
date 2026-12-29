//! The booster from hot staging to the catch height, translation only (C135
//! part 1; docs/findings/C135_booster_return_method.md).
//!
//! The attitude is given, not computed: nothing here says that engines or grid
//! fins can hold it. Engines start, stop and turn the vehicle in no time
//! 【假設】. Phases: a wait with three engines; the boostback burn along a
//! direction fixed in inertial space, with 13 and then 3 engines; the fall,
//! engines first at a given angle to the stream; the landing burn against the
//! velocity over the ground, with 13 engines at one throttle down to a given
//! speed and then 3 engines that hold a given deceleration.
//!
//! No step crosses a jump of the coefficients or the end of a phase: the step
//! is cut there.

use super::booster_air::{Ends, ReturnAir};
use crate::check::{finite, finite_all, finite_result, non_negative, nonzero, positive, InputError};
use crate::gnc::ascent::State;
use crate::raptor::l0::L0Table;
use nalgebra::Vector3;

/// The world at one place and time.
#[derive(Clone, Copy, Debug)]
pub struct Around {
    /// Height of the point above the ellipsoid [m].
    pub height: f64,
    pub density: f64,
    pub pressure: f64,
    pub speed_of_sound: f64,
    pub viscosity: f64,
    /// Velocity relative to the air and to the ground, ECI axes.
    pub air_velocity: Vector3<f64>,
    pub ground_velocity: Vector3<f64>,
    pub gravity: Vector3<f64>,
    /// Rotation of the ground.
    pub spin: Vector3<f64>,
}

pub trait World {
    fn try_around(&self, t: f64, r: &Vector3<f64>, v: &Vector3<f64>) -> Result<Around, InputError>;
}

/// How the long axis stands to the stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    /// Number of the angle in the table; 0: tail first.
    pub angle: usize,
    /// Where the lift points; only its part across the stream counts.
    pub lift: Vector3<f64>,
}

/// Factors on the normal and the axial force (three cases of the landing burn).
pub type Jets = [f64; 2];
pub const NO_JETS: Jets = [1.0, 1.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Engines {
    Off,
    /// So many engines at a throttle, pushing along a direction.
    Fixed { count: u32, throttle: f64, along: Vector3<f64> },
    /// The same against the velocity over the ground.
    Brake { count: u32, throttle: f64 },
    /// So many engines hold this deceleration over the ground [m/s²].
    Hold { count: u32, deceleration: f64 },
}

/// One part of the flight.
#[derive(Clone, Copy, Debug)]
pub struct Phase {
    pub engines: Engines,
    pub lean: Lean,
    pub jets: Jets,
}

/// Rates and what caused them, for the record.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub acceleration: Vector3<f64>,
    pub flow: f64,
    pub around: Around,
    pub mach: f64,
    pub dynamic_pressure: f64,
    /// Vacuum thrust of one engine needed / that at full throttle; 0: off.
    pub needed: f64,
    /// Everything but gravity / mass [m/s²].
    pub felt: f64,
    pub thrust: f64,
}

pub struct Booster<'a> {
    pub world: &'a dyn World,
    pub engine: &'a L0Table,
    pub air: &'a ReturnAir,
    pub ends: Ends,
    /// Longest step [s].
    pub step: f64,
    /// Height above the ellipsoid that no step may pass [m]: the air is not
    /// known far below the ground.
    pub floor: f64,
}

/// A state with its time and the leg of the coefficients it is in.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub t: f64,
    pub s: State,
    pub leg: usize,
    /// The leg it came from when that changed at this very point.
    pub came: Option<usize>,
}

/// Gets every point of a flight and the phase that led to it.
pub type See<'a> = &'a mut dyn FnMut(&Point, &Phase);

/// Halvings and part of a step [s] at which the search for a moment ends.
const SEARCHES: usize = 80;
const MOMENT: f64 = 1e-10;
/// More changes of the leg than this within one step are an error.
const MOST_CUTS: usize = 200;
/// Longest phase [s]; a flight that takes longer is an error.
/// Below this height [m], falling, a step that leaves the data ends at the ground
/// (ruling 118).
const LOW: f64 = 2000.0;
const LONGEST: f64 = 3_000.0;

impl Engines {
    fn check(&self) -> Result<(), InputError> {
        match self {
            Engines::Off => Ok(()),
            Engines::Fixed { throttle, along, .. } => positive("throttle", *throttle).and_then(|()| nonzero("along", along)),
            Engines::Brake { throttle, .. } => positive("throttle", *throttle),
            Engines::Hold { count, deceleration } => positive("deceleration", *deceleration).and_then(|()| positive("engines", f64::from(*count))),
        }
    }
}

impl Phase {
    fn check(&self) -> Result<(), InputError> {
        finite_all("jets", &self.jets)?;
        finite_all("lift", self.lean.lift.iter())?;
        self.engines.check()
    }
}

/// Thrust and flow of one engine at a vacuum thrust that may lie outside the
/// table: there the specific impulse of its end is kept, and the caller is told
/// by `Motion::needed`.
fn at_vacuum_thrust(engine: &L0Table, vacuum: f64, pressure: f64) -> Result<f64, InputError> {
    let last = engine.thrust_vac.len() - 1;
    for end in [0, last] {
        if (end == 0 && vacuum < engine.thrust_vac[0]) || (end == last && vacuum > engine.thrust_vac[last]) {
            return Ok(engine.mdot[end] / engine.thrust_vac[end] * vacuum);
        }
    }
    let throttle = engine.try_throttle_for(vacuum - pressure * engine.exit_area, pressure)?;
    engine.eval(throttle, pressure).map(|f| f.1).ok_or(InputError::OutOfDomain("throttle"))
}

impl Booster<'_> {
    pub fn check(&self) -> Result<(), InputError> {
        positive("step", self.step)?;
        finite("floor", self.floor)?;
        self.air.check()?;
        let e = self.engine;
        finite_all("engine", e.throttle.iter().chain(&e.thrust_vac).chain(&e.mdot).chain([&e.exit_area]))?;
        let (n, rising) = (e.throttle.len(), |x: &[f64]| x[0] > 0.0 && x.windows(2).all(|w| w[1] > w[0]));
        if n < 2 || e.thrust_vac.len() != n || e.mdot.len() != n || !rising(&e.throttle) || !rising(&e.thrust_vac) || !rising(&e.mdot) || e.exit_area < 0.0 {
            return Err(InputError::OutOfDomain("engine"));
        }
        Ok(())
    }

    /// Air force on the vehicle [N], ECI axes.
    fn try_air_force(&self, a: &Around, leg: usize, phase: &Phase) -> Result<(Vector3<f64>, f64, f64), InputError> {
        let speed = a.air_velocity.norm();
        let q = 0.5 * a.density * speed * speed;
        if speed == 0.0 || a.density == 0.0 {
            return Ok((Vector3::zeros(), 0.0, q));
        }
        let mach = speed / a.speed_of_sound;
        let c = self.air.try_at(leg, mach, a.density * speed * self.air.diameter / a.viscosity, phase.lean.angle, &self.ends)?;
        let ahead = a.air_velocity / speed;
        let (normal, axial) = (c.normal * phase.jets[0], c.axial * phase.jets[1]);
        let scale = q * self.air.area;
        if phase.lean.angle == 0 {
            return Ok((-ahead * (axial * scale), mach, q));
        }
        let across = phase.lean.lift - ahead * ahead.dot(&phase.lean.lift);
        nonzero("lift across the stream", &across)?;
        let lift = across.normalize();
        let angle = self.air.angles[phase.lean.angle].to_radians();
        let (sin, cos) = (crate::math::sin(angle), crate::math::cos(angle));
        // The nose leans away from the lift; the normal force pushes the body
        // the way the stream crosses it.
        let nose = -ahead * cos - lift * sin;
        let push = -ahead * sin + lift * cos;
        let force = nose * axial + push * normal;
        // nothing is added where there is no side force: the paths stay the same
        let force = if c.aside == 0.0 { force } else { force + ahead.cross(&lift) * (c.aside * phase.jets[0]) };
        Ok((force * scale, mach, q))
    }

    pub fn try_motion(&self, t: f64, s: &State, leg: usize, phase: &Phase) -> Result<Motion, InputError> {
        positive("mass", s.m)?;
        let a = self.world.try_around(t, &s.r, &s.v)?;
        let (force, mach, dynamic_pressure) = self.try_air_force(&a, leg, phase)?;
        let full = self.engine.thrust_vac[self.engine.thrust_vac.len() - 1];
        let against = |v: &Vector3<f64>| nonzero("ground velocity", v).map(|()| -v.normalize());
        let fixed = |count: u32, throttle: f64, along: Vector3<f64>| -> Result<_, InputError> {
            let (thrust, flow) = self.engine.eval(throttle, a.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
            let n = f64::from(count);
            Ok((along * (n * thrust), n * flow, (thrust + a.pressure * self.engine.exit_area) / full))
        };
        let (thrust, flow, needed) = match phase.engines {
            Engines::Off => (Vector3::zeros(), 0.0, 0.0),
            Engines::Fixed { count, throttle, along } => fixed(count, throttle, along.normalize())?,
            Engines::Brake { count, throttle } => fixed(count, throttle, against(&a.ground_velocity)?)?,
            Engines::Hold { count, deceleration } => {
                let back = against(&a.ground_velocity)?;
                let other = force / s.m + a.gravity - a.spin.cross(&s.v);
                let one = s.m * (deceleration - back.dot(&other)) / f64::from(count);
                let vacuum = one + a.pressure * self.engine.exit_area;
                non_negative("thrust to hold the deceleration", vacuum)?;
                (back * (one * f64::from(count)), f64::from(count) * at_vacuum_thrust(self.engine, vacuum, a.pressure)?, vacuum / full)
            }
        };
        let felt = (force + thrust) / s.m;
        let acceleration = felt + a.gravity;
        finite_result("acceleration", acceleration.iter().chain([&flow]))?;
        Ok(Motion { acceleration, flow, around: a, mach, dynamic_pressure, needed, felt: felt.norm(), thrust: thrust.norm() })
    }

    fn try_rk4(&self, p: &Point, dt: f64, phase: &Phase) -> Result<State, InputError> {
        let rate = |t: f64, s: &State| self.try_motion(t, s, p.leg, phase).map(|m| State { r: s.v, v: m.acceleration, m: -m.flow });
        let to = |k: &State, h: f64| State { r: p.s.r + k.r * h, v: p.s.v + k.v * h, m: p.s.m + k.m * h };
        let a = rate(p.t, &p.s)?;
        let b = rate(p.t + 0.5 * dt, &to(&a, 0.5 * dt))?;
        let c = rate(p.t + 0.5 * dt, &to(&b, 0.5 * dt))?;
        let d = rate(p.t + dt, &to(&c, dt))?;
        let mean = State { r: a.r + (b.r + c.r) * 2.0 + d.r, v: a.v + (b.v + c.v) * 2.0 + d.v, m: a.m + (b.m + c.m) * 2.0 + d.m };
        let n = to(&mean, dt / 6.0);
        finite_result("state", n.r.iter().chain(n.v.iter()).chain([&n.m]))?;
        Ok(n)
    }

    pub fn try_mach(&self, t: f64, s: &State) -> Result<f64, InputError> {
        let a = self.world.try_around(t, &s.r, &s.v)?;
        Ok(a.air_velocity.norm() / a.speed_of_sound)
    }

    pub fn try_start(&self, t: f64, s: State) -> Result<Point, InputError> {
        finite("t", t)?;
        finite_all("r", s.r.iter())?;
        finite_all("v", s.v.iter())?;
        positive("mass", s.m)?;
        Ok(Point { t, s, leg: self.air.try_leg(self.try_mach(t, &s)?)?, came: None })
    }

    /// The step of `dt` or its part up to where `past` first holds; `measure`
    /// is 0 there and changes its sign.
    fn try_part(&self, p: &Point, dt: f64, phase: &Phase, measure: &dyn Fn(f64, &State) -> Result<f64, InputError>) -> Result<(State, f64), InputError> {
        let at = |h: f64| -> Result<(State, f64), InputError> {
            let s = self.try_rk4(p, h, phase)?;
            let m = measure(p.t + h, &s)?;
            Ok((s, m))
        };
        let (mut low, mut f_low) = (0.0, measure(p.t, &p.s)?);
        let (mut high, (mut end, mut f_high)) = (dt, at(dt)?);
        let mut kept = 0;
        for i in 0..SEARCHES {
            if high - low <= MOMENT || f_high == 0.0 {
                break;
            }
            // The false position, with the end that stays halved (Illinois);
            // every fourth time the middle.
            let guess = if i % 4 == 3 || f_low == f_high { 0.5 * (low + high) } else { (low * f_high - high * f_low) / (f_high - f_low) };
            let middle = guess.clamp(low + 0.1 * MOMENT, high - 0.1 * MOMENT);
            let (s, f) = at(middle)?;
            if (f > 0.0) == (f_high > 0.0) || f == 0.0 {
                (high, f_high, end) = (middle, f, s);
                f_low *= if kept == 1 { 0.5 } else { 1.0 };
                kept = 1;
            } else {
                (low, f_low) = (middle, f);
                f_high *= if kept == -1 { 0.5 } else { 1.0 };
                kept = -1;
            }
        }
        Ok((end, high))
    }

    /// One step of at most `dt`, cut at the next border of the coefficients.
    /// Where the vehicle speeds up on one side of a border and slows down on the
    /// other it stays at the border: it would then cross without end. After a
    /// change the next step is therefore flown whole before it may go back.
    fn try_cut(&self, p: &Point, dt: f64, phase: &Phase) -> Result<Point, InputError> {
        let n = self.try_rk4(p, dt, phase)?;
        let leg = self.air.try_leg(self.try_mach(p.t + dt, &n)?)?;
        if leg == p.leg {
            return Ok(Point { t: p.t + dt, s: n, leg, came: None });
        }
        let next = if leg > p.leg { p.leg + 1 } else { p.leg - 1 };
        if p.came == Some(next) {
            return Ok(Point { t: p.t + dt, s: n, leg, came: Some(p.leg) });
        }
        let borders = self.air.borders(p.leg);
        let border = if leg > p.leg { borders[1] } else { borders[0] };
        let measure = |t: f64, s: &State| self.try_mach(t, s).map(|m| m - border);
        let (s, h) = self.try_part(p, dt, phase, &measure)?;
        Ok(Point { t: p.t + h, s, leg: next, came: Some(p.leg) })
    }

    /// Flies `phase` for `duration` [s]; `see` gets every point.
    pub fn try_for(&self, start: Point, duration: f64, phase: &Phase, see: See) -> Result<Point, InputError> {
        phase.check()?;
        non_negative("duration", duration)?;
        if duration > LONGEST {
            return Err(InputError::OutOfDomain("duration"));
        }
        let steps = (duration / self.step).ceil() as usize;
        let (mut p, dt) = (start, duration / steps.max(1) as f64);
        for i in 0..steps {
            let until = start.t + (i + 1) as f64 * dt;
            p = self.try_until(p, until, phase, see)?;
        }
        Ok(p)
    }

    /// `try_for`, step for step, but it ends where `height` [m] is used up: Err
    /// is that point. A step that leaves the data is cut short at the ground if
    /// it began lower than `LOW` and falling; every other error stays an error.
    pub fn try_for_above(&self, start: Point, duration: f64, phase: &Phase, height: &dyn Fn(f64, &State) -> Result<f64, InputError>, see: See) -> Result<Result<Point, Point>, InputError> {
        phase.check()?;
        non_negative("duration", duration)?;
        if duration > LONGEST {
            return Err(InputError::OutOfDomain("duration"));
        }
        let steps = (duration / self.step).ceil() as usize;
        let (mut p, dt) = (start, duration / steps.max(1) as f64);
        // a part may begin just above the ground: the first step has no earlier one
        let (mut h, mut falling) = (height(p.t, &p.s)?, p.s.v.dot(&p.s.r) < 0.0);
        for i in 0..steps {
            let until = start.t + (i + 1) as f64 * dt;
            let next = match self.try_until(p, until, phase, see) {
                Ok(n) => n,
                Err(e) if falling && h < LOW => {
                    // the steps of `try_to` never go below the floor
                    let ground = self.try_to(p, phase, height, &mut |_, _| {}).map_err(|_| e)?;
                    return if ground.t <= until { Ok(Err(ground)) } else { Err(e) };
                }
                Err(e) => return Err(e),
            };
            let now = height(next.t, &next.s)?;
            if now <= 0.0 {
                return Ok(Err(next));
            }
            falling = now < h;
            (p, h) = (next, now);
        }
        Ok(Ok(p))
    }

    fn try_until(&self, start: Point, until: f64, phase: &Phase, see: See) -> Result<Point, InputError> {
        let mut p = start;
        for _ in 0..MOST_CUTS {
            let left = until - p.t;
            if left <= MOMENT {
                return Ok(p);
            }
            p = self.try_cut(&p, left, phase)?;
            see(&p, phase);
        }
        Err(InputError::OutOfDomain("the leg changes without end"))
    }

    /// Flies `phase` until `measure`, positive at the start, is 0 or less.
    pub fn try_to(&self, start: Point, phase: &Phase, measure: &dyn Fn(f64, &State) -> Result<f64, InputError>, see: See) -> Result<Point, InputError> {
        phase.check()?;
        let mut p = start;
        if measure(p.t, &p.s)? <= 0.0 {
            return Ok(p);
        }
        while p.t - start.t < LONGEST {
            let a = self.world.try_around(p.t, &p.s.r, &p.s.v)?;
            let room = (a.height - self.floor) / a.ground_velocity.norm();
            if !(room > MOMENT) {
                return Err(InputError::OutOfDomain("floor"));
            }
            let n = self.try_cut(&p, self.step.min(room), phase)?;
            if measure(n.t, &n.s)? > 0.0 {
                see(&n, phase);
                p = n;
                continue;
            }
            let (s, h) = self.try_part(&p, n.t - p.t, phase, measure)?;
            let end = Point { t: p.t + h, s, leg: p.leg, came: None };
            see(&end, phase);
            return Ok(end);
        }
        Err(InputError::OutOfDomain("the end of the phase is not reached"))
    }
}
