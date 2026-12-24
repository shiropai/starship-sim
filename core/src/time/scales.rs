//! UTC ⇄ TAI ⇄ TT and Julian dates (C104 part 3, Duet D-74).
//!
//! Sources:
//! - Leap seconds: IERS Earth Orientation Center, `Leap_Second.dat`
//!   (https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat), "Updated
//!   through IERS Bulletin 72 issued in July 2026", "File expires on 28 June
//!   2027"; IERS Bulletin C 72 (Paris, 06 July 2026,
//!   https://datacenter.iers.org/data/latestVersion/bulletinC.txt): "NO leap
//!   second will be introduced at the end of December 2026", UTC − TAI = −37 s
//!   from 2017 January 1, 0h UTC. A copy with the version is in
//!   data/reference/time/leap_seconds.yaml; C104_time_scales checks that the
//!   table below equals it.
//! - TT = TAI + 32.184 s exactly: U.S. Naval Observatory, Astronomical
//!   Applications, "Terrestrial Time (TT)" (https://aa.usno.navy.mil/faq/TT).
//! - Julian day number of a Gregorian date: Fliegel & van Flandern (1968),
//!   Communications of the ACM 11, 657, as printed by the U.S. Naval
//!   Observatory, "Converting Between Julian Dates and Gregorian Calendar
//!   Dates" (https://aa.usno.navy.mil/faq/JD_formula), integer arithmetic with
//!   truncation toward zero.
//!
//! A time is held as a modified Julian day number and the seconds into that
//! day (`Mjd`), so that leap seconds and the 1e-10 s level stay exact; a JD as
//! two parts (day, fraction) is made only on request.
//!
//! Domain: UTC from 1972 January 1 (MJD 41317), when the table starts (before
//! it UTC had rate offsets, which this module does not model), up to the
//! table's expiry date. Outside it every conversion is an error. Dates, Julian
//! dates, TAI and TT: from the start of the Julian day count to the year 9999.

use crate::check::InputError;

/// TT − TAI [s], exact (USNO, "Terrestrial Time (TT)").
pub const TT_MINUS_TAI_S: f64 = 32.184;

/// Seconds in a day without a leap second.
const DAY_S: i64 = 86_400;
/// Seconds in a minute without a leap second.
const MINUTE_S: i64 = 60;

/// (MJD of the UTC day from which it holds, TAI − UTC [s]) from
/// `Leap_Second.dat` (IERS, through Bulletin C 72).
pub const LEAP_SECONDS: [(i64, i64); 28] = [
    (41317, 10), (41499, 11), (41683, 12), (42048, 13), (42413, 14), (42778, 15), (43144, 16), (43509, 17), (43874, 18), (44239, 19),
    (44786, 20), (45151, 21), (45516, 22), (46247, 23), (47161, 24), (47892, 25), (48257, 26), (48804, 27), (49169, 28), (49534, 29),
    (50083, 30), (50630, 31), (51179, 32), (53736, 33), (54832, 34), (56109, 35), (57204, 36), (57754, 37),
];

/// "File expires on 28 June 2027" (`Leap_Second.dat`): the last UTC day the
/// table covers is the day before.
pub const LEAP_TABLE_EXPIRES_MJD: i64 = 61584;

/// Last calendar year accepted (four digits), a numerical limit that keeps the
/// integer arithmetic and the day count exact, and the day number of its end.
const LAST_YEAR: i64 = 9999;
const LAST_JDN: i64 = 5_373_484;
/// JDN − MJD at 0h of a day.
const JDN_MINUS_MJD: i64 = 2_400_001;

/// A modified Julian day number and the seconds into that day of one time
/// scale. For TAI and TT `sec` is in [0, 86400); a UTC day can be one second
/// longer (see [`Utc`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mjd {
    pub day: i64,
    pub sec: f64,
}

/// A UTC calendar time. `second` may reach 60.x only in the last minute of a
/// day that ends with a leap second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Utc {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: f64,
}

/// Julian day number of the Gregorian date (the JD at its noon), Fliegel &
/// van Flandern. Month 1–12, day valid for the month; the JD must be > 0 and
/// the year at most 9999.
pub fn try_jdn(year: i64, month: i64, day: i64) -> Result<i64, InputError> {
    // The Julian day count starts in the year −4713.
    if !(-4713..=LAST_YEAR).contains(&year) {
        return Err(InputError::OutOfDomain("year"));
    }
    if !(1..=12).contains(&month) {
        return Err(InputError::OutOfDomain("month"));
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let len = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][(month - 1) as usize];
    if !(1..=len).contains(&day) {
        return Err(InputError::OutOfDomain("day"));
    }
    let (i, j, k) = (year, month, day);
    // Rust's `/` on integers truncates toward zero, as Fortran's does.
    let jd = k - 32075 + 1461 * (i + 4800 + (j - 14) / 12) / 4 + 367 * (j - 2 - (j - 14) / 12 * 12) / 12 - 3 * ((i + 4900 + (j - 14) / 12) / 100) / 4;
    if jd <= 0 {
        return Err(InputError::OutOfDomain("date before the Julian day count"));
    }
    Ok(jd)
}

/// Gregorian date of a Julian day number (GDATE of Fliegel & van Flandern).
pub fn try_calendar(jdn: i64) -> Result<(i64, i64, i64), InputError> {
    if !(1..=LAST_JDN).contains(&jdn) {
        return Err(InputError::OutOfDomain("jdn"));
    }
    let mut l = jdn + 68569;
    let n = 4 * l / 146097;
    l -= (146097 * n + 3) / 4;
    let mut i = 4000 * (l + 1) / 1461001;
    l = l - 1461 * i / 4 + 31;
    let mut j = 80 * l / 2447;
    let k = l - 2447 * j / 80;
    l = j / 11;
    j = j + 2 - 12 * l;
    i = 100 * (n - 49) + i + l;
    Ok((i, j, k))
}

/// The MJD day number of a date: MJD = JD − 2400000.5, and the JD at 0h of
/// the date is its JDN − 0.5, so MJD = JDN − 2400001.
fn mjd_day(year: i64, month: i64, day: i64) -> Result<i64, InputError> {
    Ok(try_jdn(year, month, day)? - JDN_MINUS_MJD)
}

/// TAI − UTC [s] on the UTC day `mjd`.
pub fn try_tai_minus_utc(mjd: i64) -> Result<i64, InputError> {
    if mjd < LEAP_SECONDS[0].0 {
        return Err(InputError::OutOfDomain("UTC before 1972 January 1 (no leap-second table)"));
    }
    if mjd >= LEAP_TABLE_EXPIRES_MJD {
        return Err(InputError::OutOfDomain("UTC after the leap-second table expires"));
    }
    Ok(LEAP_SECONDS.iter().rev().find(|(m, _)| *m <= mjd).map(|e| e.1).unwrap_or(LEAP_SECONDS[0].1))
}

/// Length of the UTC day `mjd` [s]: 86400, or 86401 when the next day's
/// TAI − UTC is one second larger.
fn utc_day_length(mjd: i64) -> Result<i64, InputError> {
    let today = try_tai_minus_utc(mjd)?;
    let tomorrow = if mjd + 1 >= LEAP_TABLE_EXPIRES_MJD { today } else { try_tai_minus_utc(mjd + 1)? };
    Ok(DAY_S + tomorrow - today)
}

/// Seconds into a day, carried into whole days so that 0 ≤ sec < 86400. A
/// time outside the range of dates is an error.
fn try_normalise(day: i64, sec: f64) -> Result<Mjd, InputError> {
    if !sec.is_finite() {
        return Err(InputError::NotFinite("sec"));
    }
    let days = 1 - JDN_MINUS_MJD..=LAST_JDN - JDN_MINUS_MJD;
    // The sum in f64 cannot overflow; its rounding is far below one day
    // wherever the result is in range.
    let near = day as f64 + sec / DAY_S as f64;
    if !days.contains(&day) || near < *days.start() as f64 || near >= (*days.end() + 1) as f64 {
        return Err(InputError::OutOfDomain("time outside the range of dates"));
    }
    let carry = (sec / DAY_S as f64).floor();
    let rest = sec - carry * DAY_S as f64;
    // A rest that rounds to 86400 belongs to the next day.
    let out = if rest >= DAY_S as f64 {
        Mjd { day: day + carry as i64 + 1, sec: rest - DAY_S as f64 }
    } else {
        Mjd { day: day + carry as i64, sec: rest }
    };
    if days.contains(&out.day) { Ok(out) } else { Err(InputError::OutOfDomain("time outside the range of dates")) }
}

/// TAI of a UTC calendar time. Errors: an invalid date or clock time, a
/// second 60 on a day without a leap second, or a date outside the table.
pub fn try_tai_from_utc(t: &Utc) -> Result<Mjd, InputError> {
    if !t.second.is_finite() {
        return Err(InputError::NotFinite("second"));
    }
    let day = mjd_day(t.year, t.month, t.day)?;
    if !(0..24).contains(&t.hour) || !(0..60).contains(&t.minute) || t.second < 0.0 {
        return Err(InputError::OutOfDomain("clock time"));
    }
    let len = utc_day_length(day)?;
    let minute_len = if t.hour == 23 && t.minute == 59 { MINUTE_S + (len - DAY_S) } else { MINUTE_S };
    if t.second >= minute_len as f64 {
        return Err(InputError::OutOfDomain("second (60 only in the last minute of a leap-second day)"));
    }
    let sec_utc = (t.hour * 3600 + t.minute * MINUTE_S) as f64 + t.second;
    try_normalise(day, sec_utc + try_tai_minus_utc(day)? as f64)
}

/// UTC calendar time of a TAI time, with second 60 during a leap second.
pub fn try_utc_from_tai(t: &Mjd) -> Result<Utc, InputError> {
    let t = try_normalise(t.day, t.sec)?;
    // The UTC day is either the TAI day or the one before (TAI − UTC > 0).
    for day in [t.day, t.day - 1] {
        // A day outside the table cannot hold this time; the other one may.
        let (Ok(off), Ok(len)) = (try_tai_minus_utc(day), utc_day_length(day)) else { continue };
        let sec_utc = (t.day - day) as f64 * DAY_S as f64 + t.sec - off as f64;
        if sec_utc >= 0.0 && sec_utc < len as f64 {
            let (year, month, d) = try_calendar(day + JDN_MINUS_MJD)?;
            let (hour, minute, second) = if sec_utc >= DAY_S as f64 {
                (23, 59, MINUTE_S as f64 + (sec_utc - DAY_S as f64))
            } else {
                let whole = sec_utc.floor() as i64;
                (whole / 3600, whole % 3600 / MINUTE_S, sec_utc - (whole - whole % MINUTE_S) as f64)
            };
            return Ok(Utc { year, month, day: d, hour, minute, second });
        }
    }
    Err(InputError::OutOfDomain("TAI outside the leap-second table"))
}

/// TT of a TAI time: TT = TAI + 32.184 s.
pub fn try_tt_from_tai(t: &Mjd) -> Result<Mjd, InputError> {
    try_normalise(t.day, t.sec + TT_MINUS_TAI_S)
}

/// TAI of a TT time.
pub fn try_tai_from_tt(t: &Mjd) -> Result<Mjd, InputError> {
    try_normalise(t.day, t.sec - TT_MINUS_TAI_S)
}

/// Two-part Julian date (day part at the preceding 0h, as JD = JDN − 0.5, and
/// the fraction of the day) of a TAI or TT time; the sum is the JD.
pub fn try_jd(t: &Mjd) -> Result<(f64, f64), InputError> {
    let t = try_normalise(t.day, t.sec)?;
    Ok(((t.day + JDN_MINUS_MJD) as f64 - 0.5, t.sec / DAY_S as f64))
}
