//! The Ship's body at any angle of attack, with coefficients anywhere between
//! the ends of their ranges (C136 closed loop; docs/findings/
//! C136_closed_loop_method.md, sections 1 and 2). At a fixed angle and at an end
//! it is `RangedBody`, number for number. Body only, no flaps.

use super::entry3d::Aero3;
use super::entry_body::{Border, TABLES_MEET};
use super::entry_estimate::{Correction, Learned};
use super::entry_range::{AirState, EntryAir, EntryBody, Leg};
use crate::aero::belly_range::BellyRange;
use crate::aero::table::CoeffTable;
use crate::check::{self, InputError};
use crate::math::{cos, ln, sin};

/// Largest angle of attack of both tables [deg]. A belly attitude of 90 deg with
/// an attitude error goes past it: the coefficients on the body's axes stay those
/// of 90 deg 【assumption】, the direction of the force is that of the real angle.
pub const LAST_ANGLE: f64 = 90.0;
/// How far past it that is allowed [deg] (ruling 117); farther has no coefficients.
pub const PAST_LAST_ANGLE: f64 = 10.0;

/// Which table is read, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The table of that side of Mach 5; an error where it has no angle.
    Strict,
    /// A prediction: as `Strict`, but below its first angle the table under Mach 5
    /// is read at that angle, so that a trial does not end the flight.
    Trial,
    /// Only to find when a change of angle has to begin: the table above Mach 5
    /// also for the rest of the step that crosses it, with C_p,max of Mach 5.
    Held,
}

/// Calculated ÷ measured of part 2a from one angle to another [deg]: smallest and
/// largest for C_N and C_A.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub from: f64,
    pub to: f64,
    pub ratio: [[f64; 2]; 2],
}

/// Place of C_N and C_A between the lower (0) and the upper (1) end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub above: [f64; 2],
    pub below: [f64; 2],
}

/// Mach numbers between which a `Shape::ByMach` goes straight in ln(Mach): the
/// borders of the parts of a flight that are listed.
pub const SHAPE_MACHS: [f64; 3] = [TABLES_MEET, 1.2, 0.4];

/// How the place under Mach 5 changes (docs/findings/C136_place_method.md, section 3;
/// ruling 146): extremes picked on purpose, no data says the Ship is like that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// The `Place` everywhere.
    Fixed,
    /// C_N and C_A at `SHAPE_MACHS`; the last holds below.
    ByMach([[f64; 2]; 3]),
    /// At two angles of attack [deg], the smaller first, straight between, held outside.
    ByAngle([(f64, [f64; 2]); 2]),
    /// A prediction of the guidance: what it holds itself until the angle of attack is
    /// the one given [deg], from then on this place and nothing learned (ruling 147).
    OnceAt(f64, [f64; 2]),
}

/// How near the angle of attack has to be to count as the one of `Shape::OnceAt` [deg].
const AT_THE_ANGLE: f64 = 1e-9;

impl Shape {
    /// Whether nothing of what was learned holds at this angle any more.
    fn replaces(&self, alpha: f64) -> bool {
        matches!(self, Self::OnceAt(angle, _) if (alpha - angle).abs() <= AT_THE_ANGLE)
    }

    /// Place under Mach 5; `fixed` is the one of the body.
    pub fn place(&self, fixed: [f64; 2], mach: f64, alpha: f64) -> [f64; 2] {
        let between = |a: [f64; 2], b: [f64; 2], f: f64| {
            let f = f.clamp(0.0, 1.0);
            core::array::from_fn(|k| (1.0 - f) * a[k] + f * b[k])
        };
        match *self {
            Self::Fixed => fixed,
            Self::OnceAt(_, place) => if self.replaces(alpha) { place } else { fixed },
            Self::ByMach([a, b, c]) => {
                let [first, middle, last] = SHAPE_MACHS;
                let part = |from: f64, to: f64| ln(from / mach) / ln(from / to);
                if mach >= middle { between(a, b, part(first, middle)) } else { between(b, c, part(middle, last)) }
            }
            Self::ByAngle([(from, a), (to, b)]) => between(a, b, (alpha - from) / (to - from)),
        }
    }
}

/// Tables shared by all flights.
#[derive(Clone, Debug)]
pub struct ShipTables {
    /// C_N and C_A of part 2a for C_p,max = 1 against the angle.
    pub fast: [CoeffTable; 2],
    pub bands: Vec<Band>,
    pub belly: BellyRange,
    pub axial_at_zero: CoeffTable,
    pub areas: [f64; 2],
    pub diameter: f64,
}

/// Both ends of C_N and of C_A.
pub type Ends = [[f64; 2]; 2];

impl ShipTables {
    /// Ends in this state; `above` Mach 5 or below.
    pub(crate) fn try_ends(&self, above: bool, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Ends, InputError> {
        check::positive("speed", speed)?;
        check::finite("h", h)?;
        check::finite("angle of attack", alpha)?;
        check::non_negative("density", at.density)?;
        check::positive("speed of sound", at.speed_of_sound)?;
        check::positive("viscosity", at.viscosity)?;
        if alpha > LAST_ANGLE + PAST_LAST_ANGLE {
            return Err(InputError::OutOfDomain("angle of attack"));
        }
        let alpha = alpha.min(LAST_ANGLE);
        if above { self.try_fast(alpha, air.try_cp_max(h, speed)?) } else { self.try_slow(alpha, speed, at) }
    }

    fn try_fast(&self, alpha: f64, cp: f64) -> Result<Ends, InputError> {
        // on a border both bands count
        let mut wide = [[f64::MAX, f64::MIN]; 2];
        for b in self.bands.iter().filter(|b| b.from <= alpha && alpha <= b.to) {
            wide = core::array::from_fn(|k| [wide[k][0].min(b.ratio[k][0]), wide[k][1].max(b.ratio[k][1])]);
        }
        if wide[0][0] == f64::MAX {
            return Err(InputError::OutOfDomain("angle of attack"));
        }
        let mut ends = [[0.0; 2]; 2];
        for k in 0..2 {
            let plain = self.fast[k].eval(&[alpha]).ok_or(InputError::OutOfDomain("angle of attack"))?;
            // the largest ratio calculated ÷ measured gives the smallest force
            ends[k] = [plain / wide[k][1] * cp, plain / wide[k][0] * cp];
        }
        Ok(ends)
    }

    fn try_slow(&self, alpha: f64, speed: f64, at: &AirState) -> Result<Ends, InputError> {
        let across = at.density * speed * sin(alpha.to_radians()) * self.diameter / at.viscosity;
        let mach = speed / at.speed_of_sound;
        // between Mach 5 and `Border::back_above` this table is held at 5, where it ends
        let mach = mach.min(TABLES_MEET);
        let row = self.belly.try_at(alpha, mach, across)?;
        let machs = &self.axial_at_zero.axes[0];
        let zero = self.axial_at_zero.eval(&[mach.clamp(machs[0], machs[machs.len() - 1])]).ok_or(InputError::OutOfDomain("mach"))?;
        let c = cos(alpha.to_radians());
        Ok([[row[0], row[1]], [row[4], row[5]].map(|x| zero * c * c + x)])
    }
}

/// One Ship: its mass and where its coefficients lie.
#[derive(Clone, Copy, Debug)]
pub struct AnyAngle<'a> {
    pub tables: &'a ShipTables,
    pub mass: f64,
    pub place: Place,
    /// Only for the real coefficients: the guidance does not know it.
    pub shape: Shape,
    /// Added to C_A below Mach 5; 0 in the main cases.
    pub base_pressure: f64,
    pub learned: Learned,
    pub border: Border<'a>,
}

impl AnyAngle<'_> {
    /// Both ends of C_N and C_A in the table at `alpha` [deg], nothing added.
    pub fn try_ends(&self, above: bool, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Ends, InputError> {
        self.tables.try_ends(above, alpha, h, speed, at, air)
    }

    /// C_N and C_A at `alpha` [deg].
    pub fn try_coefficients(&self, above: bool, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<[f64; 2], InputError> {
        check::finite("base pressure", self.base_pressure)?;
        self.border.check()?;
        let ends = self.try_ends(above, alpha, h, speed, at, air)?;
        let own = if above { self.place.above } else { self.shape.place(self.place.below, speed / at.speed_of_sound, alpha) };
        let learned = if !above && self.shape.replaces(alpha) { Correction::NONE } else { self.learned.of(above) };
        let place = learned.place_or(own);
        let base = if above { 0.0 } else { self.base_pressure };
        let between = |k: usize| (1.0 - place[k]) * ends[k][0] + place[k] * ends[k][1];
        let c = learned.apply([between(0), between(1) + base]);
        check::finite_all("entry coefficients", c.iter())?;
        Ok(c)
    }

    /// The aerodynamics as a prediction reads them.
    #[allow(clippy::too_many_arguments)]
    pub fn try_read(&self, reading: Reading, above: bool, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        // `max` below would replace a number that is none by the limit
        check::finite("angle of attack", alpha)?;
        check::finite("speed", speed)?;
        match reading {
            Reading::Trial if !above => self.try_turned(above, alpha.max(self.tables.belly.first_angle()), alpha, h, speed, at, air),
            // the speed counts for C_p,max only
            Reading::Held if above => self.try_turned(above, alpha, alpha, h, speed.max(TABLES_MEET * at.speed_of_sound), at, air),
            _ => self.try_aero(above, alpha, h, speed, at, air),
        }
    }

    pub fn area(&self, above: bool) -> f64 {
        self.tables.areas[usize::from(!above)]
    }

    /// `alpha`: the angle [deg] at which the coefficients are read and along which
    /// the force acts.
    pub fn try_aero(&self, above: bool, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        self.try_turned(above, alpha, alpha, h, speed, at, air)
    }

    /// Coefficients read at the angle `read`, force along `alpha` [deg].
    #[allow(clippy::too_many_arguments)]
    fn try_turned(&self, above: bool, read: f64, alpha: f64, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        check::positive("mass", self.mass)?;
        let [cn, ca] = self.try_coefficients(above, read, h, speed, at, air)?;
        let a = alpha.to_radians();
        let (s, c) = (sin(a), cos(a));
        Ok(Aero3 { mass: self.mass, sref: self.area(above), cl: cn * c - ca * s, cd: cn * s + ca * c })
    }
}

/// The angles of a flight that change in no time (part 1): for the comparison.
#[derive(Clone, Copy, Debug)]
pub struct Programme<'a> {
    pub body: AnyAngle<'a>,
    /// Before and after the change [deg].
    pub angles: [f64; 2],
    pub belly_below: f64,
}

impl EntryBody for Programme<'_> {
    fn try_aero(&self, leg: Leg, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        self.body.try_aero(leg.above, self.angles[usize::from(leg.belly)], h, speed, at, air)
    }

    fn leg_after(&self, leg: Leg, mach: f64) -> Leg {
        Leg { above: self.body.border.reads_above(leg.above, mach), belly: leg.belly || mach < self.belly_below }
    }
}
