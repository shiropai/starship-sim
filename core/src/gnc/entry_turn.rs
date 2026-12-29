//! Turning an angle with a limited angular acceleration (C136 closed loop;
//! docs/findings/C136_closed_loop_method.md, section 4; ruling 116).
//!
//! The Ship's real rates have no source, so the acceleration is given and the
//! flight tells whether it is enough. Every turn takes the shortest time: full
//! acceleration one way, then full the other way, and ends at rest. Angles in
//! any unit, the acceleration in the same unit per s².

use crate::check::{self, InputError};

/// Angle, its rate and its acceleration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub angle: f64,
    pub rate: f64,
    pub acceleration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    from: Swing,
    to: f64,
    /// Time at which the turn begins [s]; before it the angle rests at `from`.
    begin: f64,
    /// Signed acceleration of the first part; the second has the opposite one.
    push: f64,
    /// Lengths of the two parts [s].
    parts: [f64; 2],
}

impl Turn {
    pub fn try_still(angle: f64) -> Result<Self, InputError> {
        check::finite("angle", angle)?;
        Ok(Self { from: Swing { angle, rate: 0.0, acceleration: 0.0 }, to: angle, begin: 0.0, push: 0.0, parts: [0.0; 2] })
    }

    /// The fastest turn from the angle and rate `from` at `begin` to rest at `to`.
    pub fn try_new(from: Swing, to: f64, begin: f64, limit: f64) -> Result<Self, InputError> {
        check::finite_all("turn", [&from.angle, &from.rate, &to, &begin])?;
        check::positive("angular acceleration", limit)?;
        // where it would stop when it brakes at once; the rest decides the way
        let stop = from.rate * from.rate.abs() / (2.0 * limit);
        let (way, rest) = (to - from.angle, to - from.angle - stop);
        if way == 0.0 && from.rate == 0.0 {
            return Ok(Self { begin, ..Self::try_still(to)? });
        }
        let sign = if rest >= 0.0 { 1.0 } else { -1.0 };
        // p² = a·way + rate²/2 from the two parabolas
        let peak = (limit * sign * way + 0.5 * from.rate * from.rate).max(0.0).sqrt();
        let parts = [((peak - sign * from.rate) / limit).max(0.0), peak / limit];
        check::finite_result("turn", parts.iter())?;
        Ok(Self { from: Swing { acceleration: 0.0, ..from }, to, begin, push: sign * limit, parts })
    }

    pub fn begin(&self) -> f64 {
        self.begin
    }

    pub fn end(&self) -> f64 {
        self.begin + self.parts[0] + self.parts[1]
    }

    /// At the time `t` [s].
    pub fn at(&self, t: f64) -> Swing {
        if t >= self.end() {
            return Swing { angle: self.to, rate: 0.0, acceleration: 0.0 };
        }
        let t = t - self.begin;
        if t < 0.0 {
            return self.from;
        }
        if t < self.parts[0] {
            return Swing { angle: self.from.angle + (self.from.rate + 0.5 * self.push * t) * t, rate: self.from.rate + self.push * t, acceleration: self.push };
        }
        // the second part, seen from its end
        let left = self.parts[0] + self.parts[1] - t;
        Swing { angle: self.to - 0.5 * self.push * left * left, rate: self.push * left, acceleration: -self.push }
    }

    /// The first time after `t` at which the acceleration jumps.
    pub(crate) fn next_jump(&self, t: f64) -> Option<f64> {
        let first = self.begin + self.parts[0];
        [self.begin, first, first + self.parts[1]].into_iter().find(|j| *j > t && self.end() > self.begin)
    }
}
