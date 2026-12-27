//! Moments of the air about the centre of mass of the booster on its return
//! (C135 part 1; docs/findings/C135_booster_return_method.md, sections 5 and 8).
//!
//! NOT VALIDATED. A range over everything that has no source: both ends of every
//! force, the centre of the body's force moved either way, the four centres of
//! mass. The attitude is given and does not answer to the moment. What engines,
//! deflected fins or actuators would do is not here.
//!
//! Positive: turns the nose the way the stream crosses the body, which makes
//! the angle away from tail-first flight smaller.

use super::booster_air::{Ends, ReturnAir};
use crate::check::{finite, finite_all, finite_result, non_negative, positive, InputError};

/// One liquid: the mass and length of the full column and its bottom [m].
#[derive(Clone, Copy, Debug)]
pub struct Liquid {
    pub full: f64,
    pub bottom: f64,
    pub length: f64,
}

/// A booster without a Ship, stations from the engine end [m].
#[derive(Clone, Copy, Debug)]
pub struct Alone {
    pub dry: f64,
    pub dry_station: f64,
    pub liquids: [Liquid; 2],
}

impl Alone {
    /// Centre of mass at the whole `mass`; both tanks are equally full and the
    /// propellant lies at the bottom of them. Lighter than dry: that of dry.
    pub fn try_centre(&self, mass: f64) -> Result<f64, InputError> {
        positive("mass", mass)?;
        let full: f64 = self.liquids.iter().map(|l| l.full).sum();
        let left = ((mass - self.dry) / full).max(0.0);
        if left > 1.0 {
            return Err(InputError::OutOfDomain("mass"));
        }
        let turn: f64 = self.liquids.iter().map(|l| l.full * left * (l.bottom + 0.5 * l.length * left)).sum();
        Ok((self.dry * self.dry_station + turn) / (self.dry + full * left))
    }
}

/// Which way the fin faces that stands alone; the other two stand at the sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roll {
    Windward,
    Leeward,
}

/// Where the forces act.
#[derive(Clone, Debug)]
pub struct Stations {
    pub boosters: Vec<Alone>,
    pub length: f64,
    pub middle: f64,
    /// Mach number up to which it holds, and how far the centre is moved [m].
    pub shifts: Vec<[f64; 2]>,
    pub fins: f64,
    /// Middle of a fin from the axis [m].
    pub arm: f64,
}

/// Least and most, on dynamic pressure x area [m].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moments {
    pub pitch: [f64; 2],
    /// The same without the fins.
    pub body: [f64; 2],
    /// To the side: unequal fins and the one-sided wake, either way.
    pub yaw: f64,
}

fn widen(range: [f64; 2], x: f64) -> [f64; 2] {
    [range[0].min(x), range[1].max(x)]
}

const NOTHING: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];

impl Stations {
    pub fn check(&self) -> Result<(), InputError> {
        for (name, x) in [("length", self.length), ("middle", self.middle), ("fins", self.fins), ("arm", self.arm)] {
            positive(name, x)?;
        }
        finite_all("shifts", self.shifts.iter().flatten())?;
        for b in &self.boosters {
            positive("dry", b.dry)?;
            finite("dry_station", b.dry_station)?;
            for l in &b.liquids {
                positive("full", l.full)?;
                positive("length", l.length)?;
                non_negative("bottom", l.bottom)?;
            }
        }
        if self.boosters.is_empty() || self.shifts.is_empty() || self.shifts.windows(2).any(|w| w[1][0] <= w[0][0]) {
            return Err(InputError::OutOfDomain("stations"));
        }
        Ok(())
    }

    /// Least and most sum of C_N x station of the body about `about` [m].
    fn body(&self, sides: [f64; 2], measured: Option<[f64; 2]>, mach: f64, about: f64) -> [f64; 2] {
        let [crossflow, engine_end] = sides;
        if let Some([normal, station]) = measured {
            return [normal * (station - about); 2];
        }
        let shift = self.shifts.iter().find(|s| mach <= s[0]).or(self.shifts.last()).map_or(0.0, |s| s[1]);
        let (whole, total) = (crossflow * (self.middle - about) - engine_end * about, crossflow + engine_end);
        let by = (total * shift).abs();
        [whole - by, whole + by]
    }

    /// The moments of one moment of a flight; `jets` as in the flight.
    #[allow(clippy::too_many_arguments)]
    pub fn try_at(&self, air: &ReturnAir, leg: usize, mach: f64, reynolds: f64, angle: usize, ends: &Ends, jets: [f64; 2], mass: f64, roll: Roll) -> Result<Moments, InputError> {
        finite_all("jets", &jets)?;
        let p = air.try_parts(leg, mach, reynolds, angle, ends)?;
        let one = p.fins_axial.map(|f| jets[1] * f / 3.0);
        // an axial force to the nose on the windward side turns the nose to leeward
        let lever = match roll {
            Roll::Windward => self.arm,
            Roll::Leeward => -self.arm,
        };
        let mut out = Moments { pitch: NOTHING, body: NOTHING, yaw: 0.0 };
        for booster in &self.boosters {
            let about = booster.try_centre(mass)?;
            for body in self.body([p.crossflow, p.engine_end], p.measured, mach, about) {
                out.body = widen(out.body, jets[0] * body);
                for normal in p.fins_normal {
                    for axial in one {
                        out.pitch = widen(out.pitch, jets[0] * (body + normal * (self.fins - about)) + axial * lever);
                    }
                }
            }
            let wake = (jets[0] * p.aside).abs() * about.max(self.length - about);
            out.yaw = out.yaw.max(wake + self.arm * (one[1] - one[0]).abs());
        }
        finite_result("moments", out.pitch.iter().chain(&out.body).chain([&out.yaw]))?;
        Ok(out)
    }
}
