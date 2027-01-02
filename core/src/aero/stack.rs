//! Normal force of the full stack and the height it acts at, looked up from
//! the tables of C107 part 2d (C111; docs/findings/
//! C111_ascent_control_method.md, section 2). One value of this type is one
//! combination of the ends of the listed ranges.
//!
//! The force lies across the long axis. It is a sum of
//!   the body: C(M, α) along the crossflow, at the station x(M, α);
//!   a constant offset of the body force (the zero offset of the tables), in
//!     a direction the caller chooses, at the same station;
//!   each pair of flaps: C_pitch(M, |α_p|) and C_yaw(M, |α_y|), each in its own
//!     plane and at one station, with α_p and α_y the two components of the
//!     angle of attack 【推導】: the tables hold one plane at a time.
//!
//! Three sets of tables (ruling 102): `slow` below Mach `slow_below`, `wide`
//! from there to its last Mach number for angles beyond those of `main`, and
//! `main`. They are not smoothed into each other. The angle runs from 0 to
//! 180 deg: at release the stream is the wind alone, at 90 deg to the axis.
//! No table is extrapolated upwards in Mach number or in angle: outside, the
//! answer is None. That says that the force is not known there, not that the
//! vehicle cannot bear it. Below the lowest Mach number the coefficients of
//! that Mach number are held 【推導】.

use super::table::CoeffTable;
use crate::check::{finite_all, finite_result, non_negative, InputError};
use nalgebra::Vector2;

/// A pair of flaps: coefficient in both planes against (Mach, angle [deg]).
#[derive(Clone, Debug)]
pub struct FlapPair {
    pub pitch: CoeffTable,
    pub yaw: CoeffTable,
    /// Height of the force above the base of the booster [m].
    pub station: f64,
}

/// One set of tables, each against (Mach, angle of attack [deg]).
#[derive(Clone, Debug)]
pub struct StackSegment {
    pub body: CoeffTable,
    pub body_station: CoeffTable,
    pub flaps: Vec<FlapPair>,
}

#[derive(Clone, Debug)]
pub struct StackAero {
    pub main: StackSegment,
    pub slow: StackSegment,
    /// Larger angles just above `slow_below`; nothing measured to compare with.
    pub wide: StackSegment,
    /// Mach number below which `slow` is used.
    pub slow_below: f64,
}

/// Which set of tables an answer comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Slow,
    Wide,
    Main,
}

/// Coefficients on the reference area of the tables, (pitch, yaw).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalForce {
    pub force: Vector2<f64>,
    /// Σ C x [m], x the height above the base of the booster.
    pub moment: Vector2<f64>,
    pub region: Region,
}

impl NormalForce {
    /// C_m about the height `x` [m]; positive turns the vehicle further away
    /// from the stream.
    pub fn about(&self, x: f64) -> Vector2<f64> {
        self.moment - self.force * x
    }
}

impl StackSegment {
    fn eval(&self, mach: f64, alpha: &Vector2<f64>, offset: &Vector2<f64>, region: Region) -> Result<Option<NormalForce>, InputError> {
        let total = alpha.norm();
        let at = [mach.max(self.body.axes[0][0]), total];
        let (Some(body), Some(station)) = (self.body.try_eval(&at)?, self.body_station.try_eval(&at)?) else {
            return Ok(None);
        };
        let along = if total > 0.0 { alpha / total } else { Vector2::zeros() };
        let force = along * body + offset;
        let mut sum = NormalForce { force, moment: force * station, region };
        for pair in &self.flaps {
            let (Some(p), Some(y)) = (pair.pitch.try_eval(&[at[0], alpha.x.abs()])?, pair.yaw.try_eval(&[at[0], alpha.y.abs()])?) else {
                return Ok(None);
            };
            let force = Vector2::new(p * alpha.x.signum(), y * alpha.y.signum());
            sum = NormalForce { force: sum.force + force, moment: sum.moment + force * pair.station, region };
        }
        Ok(Some(sum))
    }
}

impl StackAero {
    /// Largest angle of attack [deg] the tables hold at `mach`; None above the
    /// last Mach number.
    pub fn widest(&self, mach: f64) -> Option<f64> {
        let ends = |s: &StackSegment| s.body.axes.iter().map(|a| a[a.len() - 1]).collect::<Vec<_>>();
        let (slow, wide, main) = (ends(&self.slow), ends(&self.wide), ends(&self.main));
        match mach {
            m if m < self.slow_below => Some(slow[1]),
            m if m <= wide[0] => Some(wide[1]),
            m if m <= main[0] => Some(main[1]),
            _ => None,
        }
    }

    /// Force and moment at `mach` for the angle of attack `alpha` [deg]
    /// (pitch, yaw) with the constant `offset` of the body coefficient. None
    /// outside the tables.
    pub fn try_eval(&self, mach: f64, alpha: &Vector2<f64>, offset: &Vector2<f64>) -> Result<Option<NormalForce>, InputError> {
        non_negative("mach", mach)?;
        finite_all("alpha", alpha.iter())?;
        finite_all("offset", offset.iter())?;
        let angles = &self.main.body.axes[1];
        let (segment, region) = if mach < self.slow_below {
            (&self.slow, Region::Slow)
        } else if alpha.norm() > angles[angles.len() - 1] {
            (&self.wide, Region::Wide)
        } else {
            (&self.main, Region::Main)
        };
        let found = segment.eval(mach, alpha, offset, region)?;
        if let Some(n) = &found {
            finite_result("normal force", n.force.iter().chain(n.moment.iter()))?;
        }
        Ok(found)
    }
}
