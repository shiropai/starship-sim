//! The Ship's body for `entry_range`: one end of the ranges of C_N and C_A all
//! the way (C136 part 1, method section 3). Body only, no flaps: with flaps
//! the fall may be slower, and faster cannot be excluded (ruling 125).

use super::entry3d::Aero3;
use super::entry_range::{AirState, EntryAir, EntryBody, Leg};
use crate::aero::belly_range::{BellySlice, Row};
use crate::aero::table::CoeffTable;
use crate::check::{self, InputError};
use crate::math::{cos, sin};
use core::sync::atomic::{AtomicU32, Ordering};

/// Mach number at which the two tables meet.
pub const TABLES_MEET: f64 = 5.0;
/// A flight under it goes back to the table above only from this Mach number on
/// 【this project's own】. With the table above the Mach number may fall at 5 and
/// with the one below rise: with one border for both ways the table would change
/// back and forth without the time going on (review 2027-01-01-j, section 3).
/// Up to here the table below is held at Mach 5, where it ends.
pub const BACK_ABOVE: f64 = 5.05;

/// Where a flight goes back to the table above Mach 5. The flight, its predictions and
/// what the guidance believes all ask here (ruling 153, section 5).
#[derive(Clone, Copy, Debug)]
pub struct Border<'a> {
    /// `BACK_ABOVE`; another number only to show what it changes. With `TABLES_MEET`
    /// there is one border for both ways, as before the repair.
    pub back_above: f64,
    pub tally: Option<&'a Tally>,
}

/// What the flights that share it have met.
#[derive(Debug, Default)]
pub struct Tally {
    risen: AtomicU32,
    most_parts: AtomicU32,
}

impl Tally {
    /// How often the side was asked for with the table below and a Mach number of 5 or
    /// more. Zero: the height of `Border::back_above` has decided nothing.
    pub fn risen(&self) -> u32 {
        self.risen.load(Ordering::Relaxed)
    }

    /// Most parts that one step was cut into.
    pub fn most_parts(&self) -> u32 {
        self.most_parts.load(Ordering::Relaxed)
    }

    pub fn clear(&self) {
        self.risen.store(0, Ordering::Relaxed);
        self.most_parts.store(0, Ordering::Relaxed);
    }

    pub(crate) fn cut_into(&self, parts: u32) {
        self.most_parts.fetch_max(parts, Ordering::Relaxed);
    }
}

impl Border<'_> {
    pub const USUAL: Border<'static> = Border { back_above: BACK_ABOVE, tally: None };

    pub(crate) fn check(&self) -> Result<(), InputError> {
        check::finite("border of the tables", self.back_above)?;
        if self.back_above < TABLES_MEET { Err(InputError::OutOfDomain("border of the tables")) } else { Ok(()) }
    }

    /// Whether the table above Mach 5 is read at `mach` after the one on the side `above`.
    pub(crate) fn reads_above(&self, above: bool, mach: f64) -> bool {
        if let Some(tally) = self.tally.filter(|_| !above && mach >= TABLES_MEET) {
            tally.risen.fetch_add(1, Ordering::Relaxed);
        }
        mach >= if above { TABLES_MEET } else { self.back_above }
    }
}

/// One angle of attack: C_N and C_A for C_p,max = 1 at the chosen ends (part 2a
/// divided by the end of its ratio), and the belly table at this angle, None
/// where it has none.
#[derive(Clone, Debug)]
pub struct Attitude {
    /// [deg]
    pub alpha: f64,
    pub fast: [f64; 2],
    pub slow: Option<BellySlice>,
}

#[derive(Clone, Debug)]
pub struct RangedBody {
    pub mass: f64,
    pub diameter: f64,
    /// Reference areas of the table above and below Mach 5, each from its own
    /// file [m²].
    pub areas: [f64; 2],
    /// Angle of attack before and after the change, which comes when the Mach
    /// number first falls below `belly_below`.
    pub attitudes: [Attitude; 2],
    pub belly_below: f64,
    /// Upper end of C_N and of C_A below Mach 5.
    pub upper: [bool; 2],
    /// C_A at 0 deg against the Mach number (analog, ruling 17).
    pub axial_at_zero: CoeffTable,
    /// Added to C_A below Mach 5 [on the same area]; 0 in the main cases.
    pub base_pressure: f64,
}

impl RangedBody {
    fn check(&self) -> Result<(), InputError> {
        check::positive("mass", self.mass)?;
        check::positive("diameter", self.diameter)?;
        self.areas.into_iter().try_for_each(|a| check::positive("reference area", a))?;
        check::finite("base pressure", self.base_pressure)
    }

    fn check_air(speed: f64, at: &AirState) -> Result<(), InputError> {
        check::positive("speed", speed)?;
        check::non_negative("density", at.density)?;
        check::positive("speed of sound", at.speed_of_sound)?;
        check::positive("viscosity", at.viscosity)
    }

    pub fn leg_at_start(&self, mach: f64) -> Leg {
        self.leg_after(Leg { above: true, belly: false }, mach)
    }

    pub fn attitude(&self, leg: Leg) -> &Attitude {
        &self.attitudes[usize::from(leg.belly)]
    }

    /// The row of the belly table in this state. Inside a step the Mach number
    /// may lie a hair above 5: the table is held there.
    pub fn try_belly_row(&self, leg: Leg, speed: f64, at: &AirState) -> Result<Row, InputError> {
        Self::check_air(speed, at)?;
        let a = self.attitude(leg);
        let slice = a.slow.as_ref().ok_or(InputError::OutOfDomain("angle of attack"))?;
        let across = at.density * speed * sin(a.alpha.to_radians()) * self.diameter / at.viscosity;
        slice.try_at((speed / at.speed_of_sound).min(TABLES_MEET), across)
    }

    /// C_N and C_A on the area of the table of this leg.
    pub fn try_coefficients(&self, leg: Leg, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<[f64; 2], InputError> {
        self.check()?;
        Self::check_air(speed, at)?;
        check::finite("h", h)?;
        let a = self.attitude(leg);
        if leg.above {
            let cp = air.try_cp_max(h, speed)?;
            return Ok(a.fast.map(|c| c * cp));
        }
        let row = self.try_belly_row(leg, speed, at)?;
        let machs = &self.axial_at_zero.axes[0];
        let zero = self.axial_at_zero.eval(&[(speed / at.speed_of_sound).min(TABLES_MEET).clamp(machs[0], machs[machs.len() - 1])]).ok_or(InputError::OutOfDomain("mach"))?;
        let c = cos(a.alpha.to_radians());
        let pick = |low: usize, upper: bool| row[low + usize::from(upper)];
        Ok([pick(0, self.upper[0]), zero * c * c + pick(4, self.upper[1]) + self.base_pressure])
    }

    pub fn area(&self, leg: Leg) -> f64 {
        self.areas[usize::from(!leg.above)]
    }
}

impl EntryBody for RangedBody {
    fn try_aero(&self, leg: Leg, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        let [cn, ca] = self.try_coefficients(leg, h, speed, at, air)?;
        let alpha = self.attitude(leg).alpha.to_radians();
        let (s, c) = (sin(alpha), cos(alpha));
        let aero = Aero3 { mass: self.mass, sref: self.area(leg), cl: cn * c - ca * s, cd: cn * s + ca * c };
        check::finite_all("entry coefficients", [&aero.cl, &aero.cd])?;
        Ok(aero)
    }

    fn leg_after(&self, leg: Leg, mach: f64) -> Leg {
        Leg { above: Border::USUAL.reads_above(leg.above, mach), belly: leg.belly || mach < self.belly_below }
    }
}
