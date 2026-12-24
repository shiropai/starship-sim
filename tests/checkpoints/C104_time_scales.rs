//! C104 part 3 (Duet D-74) — time scales: UTC, TAI, TT and Julian dates.
//! Pass:
//!  1. Julian dates equal the U.S. Naval Observatory's printed examples
//!     (https://aa.usno.navy.mil/faq/JD_formula): 1970 January 1 is JDN
//!     2440588; 1978 January 1, 0h is JD 2443509.5; 1978 July 21, 15h is
//!     JD 2443711.125; 1877 August 11, 7h30m is JD 2406842.8125. Calendar ⇄
//!     JDN round-trips every day from 1600 to 2400.
//!  2. J2000.0 = JD 2451545.0 TT = 2000 January 1, 11:59:27.816 TAI =
//!     11:58:55.816 UTC (USNO, https://aa.usno.navy.mil/faq/TT): each of the
//!     three is reached from the others, to 1e-9 s.
//!  3. The leap-second table equals data/reference/time/leap_seconds.yaml
//!     (a row-by-row copy of IERS Leap_Second.dat through Bulletin C 72),
//!     and its last value is the Bulletin's UTC − TAI = −37 s from 2017.
//!  4. Around every leap second: the UTC seconds 23:59:59, 23:59:60,
//!     00:00:00 map to consecutive TAI seconds, TAI − UTC changes by 1 s at
//!     0h, and TAI → UTC gives back 23:59:60. Counterexample: 23:59:60 on a
//!     day without a leap second, a date before 1972 and one after the
//!     table's expiry are errors.
//!  5. The worked examples of IAU SOFA, "SOFA Time Scale and Calendar Tools",
//!     software version 18, document revision 1.63, 2023 May 31
//!     (https://www.iausofa.org/s/sofa_ts_c.pdf), to the digits printed there:
//!     §1.5 p. 3: 2010 July 24, 11:18:07.318 UTC is TT 11:19:13.502 (to 1 ms);
//!     §4.4 p. 25: 2006 January 15, 21:24:37.500000 UTC is TAI 21:25:10.500000
//!     and TT 21:25:42.684000 (to 1 µs); §2.3 p. 5: Julian day number 2449444
//!     began at noon on 1994 April 1, and JD 2449443.5 was the midnight on
//!     which 1994 April 1 commenced.

use starship_core::time::{try_calendar, try_jd, try_jdn, try_tai_from_tt, try_tai_from_utc, try_tai_minus_utc, try_tt_from_tai, try_utc_from_tai, Mjd, Utc, LEAP_SECONDS, LEAP_TABLE_EXPIRES_MJD, TT_MINUS_TAI_S};

fn utc(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: f64) -> Utc {
    Utc { year, month, day, hour, minute, second }
}

fn jd_at(year: i64, month: i64, day: i64, hours: f64) -> f64 {
    // A UT1/TT clock reading with no leap second: JD = JDN − 0.5 + hours/24.
    (try_jdn(year, month, day).unwrap() as f64 - 0.5) + hours / 24.0
}

#[test]
fn c104_julian_dates_usno_examples() {
    assert_eq!(try_jdn(1970, 1, 1).unwrap(), 2440588);
    assert_eq!(jd_at(1978, 1, 1, 0.0), 2443509.5);
    assert_eq!(jd_at(1978, 7, 21, 15.0), 2443711.125);
    assert_eq!(jd_at(1877, 8, 11, 7.5), 2406842.8125);
    // Round trip, every day 1600-01-01 .. 2400-12-31, and consecutive days.
    let (first, last) = (try_jdn(1600, 1, 1).unwrap(), try_jdn(2400, 12, 31).unwrap());
    for j in first..=last {
        let (y, m, d) = try_calendar(j).unwrap();
        assert_eq!(try_jdn(y, m, d).unwrap(), j, "{y}-{m}-{d}");
    }
    println!("C104: JDN round trip over {} days", last - first + 1);
    // Invalid dates are errors.
    for (y, m, d) in [(2023, 2, 29), (1900, 2, 29), (2024, 13, 1), (2024, 0, 1), (2024, 4, 31), (2024, 1, 0), (-4800, 1, 1)] {
        assert!(try_jdn(y, m, d).is_err(), "{y}-{m}-{d} accepted");
    }
    assert_eq!(try_jdn(2000, 2, 29).unwrap() + 1, try_jdn(2000, 3, 1).unwrap());
}

#[test]
fn c104_j2000_in_three_scales() {
    // USNO: J2000.0 = JD 2451545.0 TT = 2000-01-01 11:59:27.816 TAI = 11:58:55.816 UTC.
    let tai = try_tai_from_utc(&utc(2000, 1, 1, 11, 58, 55.816)).unwrap();
    let tai_expected = Mjd { day: try_jdn(2000, 1, 1).unwrap() - 2_400_001, sec: 11.0 * 3600.0 + 59.0 * 60.0 + 27.816 };
    assert_eq!(tai.day, tai_expected.day);
    assert!((tai.sec - tai_expected.sec).abs() < 1e-9, "TAI {:?}", tai);
    let tt = try_tt_from_tai(&tai).unwrap();
    let (j1, j2) = try_jd(&tt).unwrap();
    println!("C104: J2000.0 from UTC 11:58:55.816: TT JD {j1} + {j2:.15}, sum {}", j1 + j2);
    assert_eq!(j1, 2451544.5);
    assert!((j2 - 0.5).abs() * 86400.0 < 1e-9, "TT fraction {j2}");
    // And back.
    let back = try_utc_from_tai(&try_tai_from_tt(&tt).unwrap()).unwrap();
    assert_eq!((back.year, back.month, back.day, back.hour, back.minute), (2000, 1, 1, 11, 58));
    assert!((back.second - 55.816).abs() < 1e-9, "UTC second {}", back.second);
    assert_eq!(TT_MINUS_TAI_S, 32.184);
    assert_eq!(try_tai_minus_utc(tai.day).unwrap(), 32);
}

#[test]
fn c104_leap_table_equals_the_iers_copy() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/time/leap_seconds.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let rows: Vec<(i64, i64)> = doc["rows"].as_sequence().unwrap().iter().map(|r| (r["mjd"].as_i64().unwrap(), r["tai_minus_utc_s"].as_i64().unwrap())).collect();
    assert_eq!(rows, LEAP_SECONDS.to_vec());
    assert_eq!(doc["source"]["expires_mjd"].as_i64().unwrap(), LEAP_TABLE_EXPIRES_MJD);
    assert_eq!(LEAP_TABLE_EXPIRES_MJD, try_jdn(2027, 6, 28).unwrap() - 2_400_001);
    // Each row's date is its MJD, and every step is +1 s (TAI − UTC was 10 s at 1972 January 1).
    for r in doc["rows"].as_sequence().unwrap() {
        let d: Vec<i64> = r["date"].as_str().unwrap().split('-').map(|x| x.parse().unwrap()).collect();
        assert_eq!(try_jdn(d[0], d[1], d[2]).unwrap() - 2_400_001, r["mjd"].as_i64().unwrap());
    }
    for w in LEAP_SECONDS.windows(2) {
        assert_eq!(w[1].1 - w[0].1, 1);
    }
    // Bulletin C 72: UTC − TAI = −37 s from 2017 January 1.
    assert_eq!(*LEAP_SECONDS.last().unwrap(), (try_jdn(2017, 1, 1).unwrap() - 2_400_001, 37));
    assert_eq!(try_tai_minus_utc(try_jdn(2026, 12, 31).unwrap() - 2_400_001).unwrap(), 37);
}

#[test]
fn c104_every_leap_second() {
    let mut checked = 0;
    for w in LEAP_SECONDS.windows(2) {
        let (new_day, new_off) = w[1];
        let (y, m, d) = try_calendar(new_day - 1 + 2_400_001).unwrap();
        let a = try_tai_from_utc(&utc(y, m, d, 23, 59, 59.0)).unwrap();
        let b = try_tai_from_utc(&utc(y, m, d, 23, 59, 60.0)).unwrap();
        let (ny, nm, nd) = try_calendar(new_day + 2_400_001).unwrap();
        let c = try_tai_from_utc(&utc(ny, nm, nd, 0, 0, 0.0)).unwrap();
        let s = |t: Mjd| t.day as f64 * 86400.0 + t.sec;
        assert_eq!(s(b) - s(a), 1.0, "{y}-{m}-{d}");
        assert_eq!(s(c) - s(b), 1.0, "{y}-{m}-{d}");
        assert_eq!(try_tai_minus_utc(new_day).unwrap() - try_tai_minus_utc(new_day - 1).unwrap(), 1);
        assert_eq!(try_tai_minus_utc(new_day).unwrap(), new_off);
        // TAI → UTC gives the leap second back as 23:59:60.
        let u = try_utc_from_tai(&b).unwrap();
        assert_eq!((u.year, u.month, u.day, u.hour, u.minute, u.second), (y, m, d, 23, 59, 60.0));
        let half = try_utc_from_tai(&Mjd { day: b.day, sec: b.sec + 0.5 }).unwrap();
        assert_eq!((half.hour, half.minute, half.second), (23, 59, 60.5));
        assert_eq!(try_utc_from_tai(&c).unwrap(), utc(ny, nm, nd, 0, 0, 0.0));
        // Counterexample: second 60 the day before has no leap second.
        let (py, pm, pd) = try_calendar(new_day - 2 + 2_400_001).unwrap();
        assert!(try_tai_from_utc(&utc(py, pm, pd, 23, 59, 60.0)).is_err(), "{py}-{pm}-{pd} 23:59:60 accepted");
        checked += 1;
    }
    println!("C104: {checked} leap seconds checked (1972-07-01 .. 2017-01-01)");
    assert_eq!(checked, 27);
}

#[test]
fn c104_domain_and_round_trip() {
    // Outside the table.
    assert!(try_tai_from_utc(&utc(1971, 12, 31, 12, 0, 0.0)).is_err(), "before 1972 accepted");
    assert!(try_tai_from_utc(&utc(2027, 6, 28, 0, 0, 0.0)).is_err(), "after the table's expiry accepted");
    assert!(try_tai_from_utc(&utc(2027, 6, 27, 12, 0, 0.0)).is_ok());
    // Invalid clock times and values.
    for bad in [utc(2020, 1, 1, 24, 0, 0.0), utc(2020, 1, 1, 0, 60, 0.0), utc(2020, 1, 1, 0, 0, -0.1), utc(2020, 1, 1, 0, 0, f64::NAN), utc(2020, 1, 1, 12, 30, 60.0)] {
        assert!(try_tai_from_utc(&bad).is_err(), "{bad:?} accepted");
    }
    assert!(try_tt_from_tai(&Mjd { day: 60000, sec: f64::INFINITY }).is_err());
    assert!(try_jd(&Mjd { day: 60000, sec: f64::NAN }).is_err());
    // UTC → TAI → UTC every 997 s across 2016 to 2017 (through the leap second).
    let start = try_tai_from_utc(&utc(2016, 12, 30, 0, 0, 0.0)).unwrap();
    let mut n = 0;
    for k in 0..400 {
        let t = Mjd { day: start.day, sec: start.sec + k as f64 * 997.0 };
        let u = try_utc_from_tai(&t).unwrap();
        let t2 = try_tai_from_utc(&u).unwrap();
        let back = (t2.day as f64 * 86400.0 + t2.sec) - (t.day as f64 * 86400.0 + t.sec);
        assert!(back.abs() < 1e-9, "round trip {k}: {u:?} off by {back} s");
        n += 1;
    }
    println!("C104: {n} UTC/TAI round trips through 2016-12-31 23:59:60");
}

/// Clock reading (hour, minute, second) of a TAI or TT time, the second
/// rounded to `digits` decimals as SOFA's iauD2dtf prints it.
fn clock(t: &Mjd, digits: i32) -> (i64, i64, i64, f64) {
    let scale = 10f64.powi(digits);
    let total = (t.sec * scale).round() / scale;
    let whole = total.floor() as i64;
    (t.day, whole / 3600, whole % 3600 / 60, ((total - (whole - whole % 60) as f64) * scale).round() / scale)
}

#[test]
fn c104_sofa_worked_examples() {
    // §1.5 p. 3: "The output is 2010/07/24 11:19:13.502".
    let tai = try_tai_from_utc(&utc(2010, 7, 24, 11, 18, 7.318)).unwrap();
    let tt = try_tt_from_tai(&tai).unwrap();
    let (day, h, m, sec) = clock(&tt, 3);
    println!("C104: SOFA 1.5: TT {h:02}:{m:02}:{sec:06.3} (SOFA 11:19:13.502)");
    assert_eq!((day, h, m, sec), (try_jdn(2010, 7, 24).unwrap() - 2_400_001, 11, 19, 13.502));
    // §4.4 p. 25: UTC 21:24:37.500000, TAI 21:25:10.500000, TT 21:25:42.684000.
    let tai = try_tai_from_utc(&utc(2006, 1, 15, 21, 24, 37.5)).unwrap();
    let tt = try_tt_from_tai(&tai).unwrap();
    let d = try_jdn(2006, 1, 15).unwrap() - 2_400_001;
    let (ta, tt_) = (clock(&tai, 6), clock(&tt, 6));
    println!("C104: SOFA 4.4: TAI {:02}:{:02}:{:09.6}, TT {:02}:{:02}:{:09.6} (SOFA 21:25:10.500000, 21:25:42.684000)", ta.1, ta.2, ta.3, tt_.1, tt_.2, tt_.3);
    assert_eq!(ta, (d, 21, 25, 10.5));
    assert_eq!(tt_, (d, 21, 25, 42.684));
    // And back to the UTC the example starts from.
    let u = try_utc_from_tai(&tai).unwrap();
    assert_eq!((u.year, u.month, u.day, u.hour, u.minute), (2006, 1, 15, 21, 24));
    assert!((u.second - 37.5).abs() < 1e-9);
    // §2.3 p. 5: JDN 2449444 began at noon on 1994 April 1; JD 2449443.5 was its midnight.
    assert_eq!(try_jdn(1994, 4, 1).unwrap(), 2449444);
    assert_eq!(try_calendar(2449444).unwrap(), (1994, 4, 1));
    let midnight = try_jd(&Mjd { day: try_jdn(1994, 4, 1).unwrap() - 2_400_001, sec: 0.0 }).unwrap();
    assert_eq!(midnight.0 + midnight.1, 2449443.5);
}

/// Numbers beyond the range of dates are errors, not made-up dates, and do not
/// overflow (D-74 review 1).
#[test]
fn c104_out_of_range_numbers_are_errors() {
    for year in [i64::MIN, -4714, 10_000, i64::MAX] {
        assert!(try_jdn(year, 1, 1).is_err(), "year {year}");
        assert!(try_tai_from_utc(&utc(year, 1, 1, 0, 0, 0.0)).is_err(), "year {year}");
    }
    let last = try_jdn(9999, 12, 31).unwrap();
    assert_eq!(try_calendar(last).unwrap(), (9999, 12, 31));
    for jdn in [i64::MIN, 0, last + 1, i64::MAX] {
        assert!(try_calendar(jdn).is_err(), "jdn {jdn}");
    }
    let last_day = last - 2_400_001;
    let bad = [(0, 1e300), (0, -1e300), (0, f64::MAX), (i64::MAX, 0.0), (i64::MIN, 0.0), (i64::MAX, -1e300), (last_day + 1, 0.0), (-2_400_001, 0.0), (0, f64::NAN), (0, f64::INFINITY)];
    for (day, sec) in bad {
        let t = Mjd { day, sec };
        assert!(try_tt_from_tai(&t).is_err(), "TT of {t:?}");
        assert!(try_tai_from_tt(&t).is_err(), "TAI of {t:?}");
        assert!(try_utc_from_tai(&t).is_err(), "UTC of {t:?}");
        assert!(try_jd(&t).is_err(), "JD of {t:?}");
    }
    // One second past either end.
    assert!(try_jd(&Mjd { day: last_day, sec: 86_400.0 }).is_err());
    assert!(try_jd(&Mjd { day: -2_400_000, sec: -1.0 }).is_err());
    for day in [i64::MIN, i64::MAX] {
        assert!(try_tai_minus_utc(day).is_err());
    }
    // The ends themselves are accepted.
    assert_eq!(try_jd(&Mjd { day: last_day, sec: 43_200.0 }).unwrap(), (last as f64 - 0.5, 0.5));
    assert!(try_jd(&Mjd { day: -2_400_000, sec: 0.0 }).is_ok());
}
