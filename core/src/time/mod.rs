//! Time scales (C104 part 3, Duet D-74): UTC, TAI and TT, Julian dates and
//! the leap-second table. Separate from the Earth model in `env` (D-01).

pub mod scales;

pub use scales::{
    try_calendar, try_jd, try_jdn, try_tai_from_tt, try_tai_from_utc, try_tai_minus_utc, try_tt_from_tai, try_utc_from_tai, Mjd, Utc, LEAP_SECONDS, LEAP_TABLE_EXPIRES_MJD, TT_MINUS_TAI_S,
};
