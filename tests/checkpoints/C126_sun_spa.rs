//! C126 part 2 (D-37): NREL Solar Position Algorithm against the report's own
//! test values. Source: I. Reda and A. Andreas, "Solar Position Algorithm for
//! Solar Radiation Applications", NREL/TP-560-34302, revised January 2008:
//!   Table A4.1 (p. A-7): Julian Day examples;
//!   §A.5 and Table A5.1 (pp. A-15–A-16): one full example with every
//!   intermediate value.
//! Tolerance rule: a printed value is matched to half a unit of its last
//! printed digit, widened to 8 ulp of the value where the report prints more
//! digits than an f64 holds (L1, R0, L0). The one exception is the hour angle
//! H, explained at its check.
//! Pass: the Julian days of Table A4.1 and the values of Table A5.1, zenith
//! 50.11162 deg and azimuth 194.34024 deg included, within that rule, except H
//! and H' (explained at their checks); inputs outside the algorithm's domain
//! are refused. This file covers the Sun position only, not all of C126.
use starship_core::check::InputError;
use starship_core::env::sun::{try_julian_day, try_spa, SpaInput};

fn tol(printed_decimals: i32, value: f64) -> f64 {
    let half_unit = 0.5 * 10f64.powi(-printed_decimals);
    let ulp8 = 8.0 * f64::EPSILON * value.abs();
    half_unit.max(ulp8)
}

fn check(name: &str, got: f64, printed: f64, decimals: i32) {
    let t = tol(decimals, printed);
    assert!((got - printed).abs() <= t, "{name}: got {got:.12}, report {printed}, tolerance {t:e}");
}

/// §A.5 site parameters.
fn example() -> SpaInput {
    SpaInput {
        year: 2003, month: 10, day: 17, hour: 12, minute: 30, second: 30.0,
        timezone_h: -7.0, delta_t_s: 67.0,
        longitude_deg: -105.1786, latitude_deg: 39.742476, elevation_m: 1830.14,
        pressure_mbar: 820.0, temperature_c: 11.0,
        slope_deg: 30.0, azm_rotation_deg: -10.0,
    }
}

#[test]
fn table_a4_1_julian_days() {
    // (year, month, day with decimal UT time, JD) as printed; UT 07:12:00 is
    // 0.3 day, 21:36:00 is 0.9 day.
    let rows: [(i32, u32, f64, f64); 16] = [
        (2000, 1, 1.5, 2451545.0),
        (1999, 1, 1.0, 2451179.5),
        (1987, 1, 27.0, 2446822.5),
        (1987, 6, 19.5, 2446966.0),
        (1988, 1, 27.0, 2447187.5),
        (1988, 6, 19.5, 2447332.0),
        (1900, 1, 1.0, 2415020.5),
        (1600, 1, 1.0, 2305447.5),
        (1600, 12, 31.0, 2305812.5),
        (837, 4, 10.3, 2026871.8),
        (-123, 12, 31.0, 1676496.5),
        (-122, 1, 1.0, 1676497.5),
        (-1000, 7, 12.5, 1356001.0),
        (-1000, 2, 29.0, 1355866.5),
        (-1001, 8, 17.9, 1355671.4),
        (-4712, 1, 1.5, 0.0),
    ];
    for (y, m, d, jd) in rows {
        let got = try_julian_day(y, m, d).unwrap();
        // Printed to 0.1 day at most; the day fractions 0.3 and 0.9 are not
        // exact in binary, so allow 1e-6 day (0.09 s).
        assert!((got - jd).abs() <= 1e-6, "{y}-{m}-{d}: {got} vs {jd}");
    }
}

#[test]
fn table_a5_1_intermediate_values() {
    let o = try_spa(&example()).unwrap();
    check("JD", o.jd, 2452930.312847, 6);
    let l = [172067561.526586, 628332010650.051147, 61368.682493, -26.902819, -121.279536, -0.999999];
    for i in 0..6 { check(&format!("L{i}"), o.l_terms[i], l[i], 6); }
    check("L", o.l_deg, 24.0182616917, 10);
    check("B0", o.b_terms[0], -176.502688, 6);
    check("B1", o.b_terms[1], 3.067582, 6);
    check("B", o.b_deg, -0.0001011219, 10);
    let r = [99653849.037796, 100378.567146, -1140.953507, -141.115419, 1.232361];
    for i in 0..5 { check(&format!("R{i}"), o.r_terms[i], r[i], 6); }
    check("R", o.r_au, 0.9965422974, 10);
    check("Theta", o.theta_deg, 204.0182616917, 10);
    check("beta", o.beta_deg, 0.0001011219, 10);
    check("dpsi", o.dpsi_deg, -0.00399840, 8);
    check("deps", o.deps_deg, 0.00166657, 8);
    check("eps", o.eps_deg, 23.440465, 6);
    check("lambda", o.lambda_deg, 204.0085519281, 10);
    check("alpha", o.alpha_deg, 202.22741, 5);
    check("delta", o.delta_deg, -9.31434, 5);
    check("alpha'", o.alpha_prime_deg, 202.22704, 5);
    check("delta'", o.delta_prime_deg, -9.316179, 6);
    check("I", o.incidence_deg, 25.18700, 5);
    // H is printed as 11.105900 (six decimals) but every input to eq. 32
    // (ν from eqs. 28–29, α above) and the H' that eq. 40 derives from H
    // agree with the table at their printed precision while H comes out
    // 11.105902, 2e-6° (four units of the sixth decimal) above the print.
    // H is therefore checked at the precision of H' (half a unit of the fifth
    // decimal), and the 2e-6° is far inside the report's ±0.0003°.
    assert!((o.h_deg - 11.105900).abs() <= 0.5e-5, "H {}", o.h_deg);
    assert!((o.h_deg - 11.105900).abs() > 0.5e-6, "H now matches the sixth decimal; tighten this check");
    // H' is printed as 11.10629, but eq. 40 (H' = H − Δα, with Δα = α' − α
    // from eq. 38) applied to the table's own printed H, α and α' gives
    // 11.105900 − (202.22704 − 202.22741) = 11.10627. H' is checked against
    // that value, allowing the half units of the three printed inputs
    // (0.5e-6 + 0.5e-5 + 0.5e-5); the printed 11.10629 is 2e-5° away, and the
    // zenith and azimuth that eqs. 41–46 derive from H' match the table.
    let h_prime_from_table = 11.105900 - (202.22704 - 202.22741);
    assert!((o.h_prime_deg - h_prime_from_table).abs() <= 0.5e-6 + 0.5e-5 + 0.5e-5, "H' {}", o.h_prime_deg);
    assert!((o.h_prime_deg - 11.10629).abs() > 0.5e-5, "H' now matches the printed value; check it directly");
}

#[test]
fn table_a5_1_zenith_and_azimuth() {
    let o = try_spa(&example()).unwrap();
    // The pass condition of the dispatch row: θ and Φ as printed (five
    // decimals), which is also inside the report's stated ±0.0003°.
    check("zenith", o.zenith_deg, 50.11162, 5);
    check("azimuth", o.azimuth_deg, 194.34024, 5);
    assert!((o.zenith_deg - 50.11162).abs() <= 0.0003);
    assert!((o.azimuth_deg - 194.34024).abs() <= 0.0003);
    // Eq. 46: Φ = Γ + 180 (mod 360).
    assert!(((o.azimuth_astro_deg + 180.0) % 360.0 - o.azimuth_deg).abs() < 1e-12);
}

#[test]
fn invalid_inputs_are_refused() {
    let base = example();
    let cases: Vec<(SpaInput, &str)> = vec![
        (SpaInput { year: -2001, ..base }, "year"),
        (SpaInput { year: 6001, ..base }, "year"),
        (SpaInput { month: 0, ..base }, "month"),
        (SpaInput { month: 13, ..base }, "month"),
        (SpaInput { day: 0, ..base }, "day"),
        (SpaInput { day: 32, ..base }, "day"),
        (SpaInput { hour: 24, ..base }, "hour"),
        (SpaInput { minute: 60, ..base }, "minute"),
        (SpaInput { second: 60.0, ..base }, "second"),
        (SpaInput { second: -0.5, ..base }, "second"),
        (SpaInput { longitude_deg: 180.5, ..base }, "longitude_deg"),
        (SpaInput { latitude_deg: -90.5, ..base }, "latitude_deg"),
        (SpaInput { elevation_m: -6378140.0, ..base }, "elevation_m"),
        (SpaInput { temperature_c: -273.0, ..base }, "temperature_c"),
    ];
    for (inp, name) in cases {
        assert_eq!(try_spa(&inp), Err(InputError::OutOfDomain(name)), "{name}");
    }
    assert_eq!(try_spa(&SpaInput { pressure_mbar: 0.0, ..base }), Err(InputError::OutOfDomain("pressure_mbar")));
    for (inp, name) in [
        (SpaInput { second: f64::NAN, ..base }, "second"),
        (SpaInput { timezone_h: f64::INFINITY, ..base }, "timezone_h"),
        (SpaInput { delta_t_s: f64::NAN, ..base }, "delta_t_s"),
        (SpaInput { longitude_deg: f64::NAN, ..base }, "longitude_deg"),
        (SpaInput { latitude_deg: f64::NAN, ..base }, "latitude_deg"),
        (SpaInput { elevation_m: f64::NEG_INFINITY, ..base }, "elevation_m"),
        (SpaInput { pressure_mbar: f64::NAN, ..base }, "pressure_mbar"),
        (SpaInput { temperature_c: f64::NAN, ..base }, "temperature_c"),
        (SpaInput { slope_deg: f64::NAN, ..base }, "slope_deg"),
        (SpaInput { azm_rotation_deg: f64::INFINITY, ..base }, "azm_rotation_deg"),
    ] {
        assert_eq!(try_spa(&inp), Err(InputError::NotFinite(name)), "{name}");
    }
    assert_eq!(try_julian_day(-4713, 1, 1.0), Err(InputError::OutOfDomain("year")));
    assert_eq!(try_julian_day(2000, 13, 1.0), Err(InputError::OutOfDomain("month")));
    assert_eq!(try_julian_day(2000, 1, 0.5), Err(InputError::OutOfDomain("day")));
    assert_eq!(try_julian_day(2000, 1, f64::NAN), Err(InputError::NotFinite("day")));
    // Dates that are not in the calendar: the length of the month, the leap
    // years of the Julian (through 1582) and the Gregorian calendar, and the
    // ten days left out in October 1582.
    for (year, month, day) in [(2025, 2, 30), (2025, 2, 29), (2024, 2, 30), (1900, 2, 29), (2025, 4, 31), (1582, 10, 5), (1582, 10, 14)] {
        let e = Err(InputError::OutOfDomain("day"));
        assert_eq!(try_julian_day(year, month, f64::from(day) + 0.5), e, "{year}-{month}-{day}");
        assert_eq!(try_spa(&SpaInput { year, month, day, ..base }).map(|_| 0.0), e, "{year}-{month}-{day}");
    }
    for (year, month, day) in [(2024, 2, 29), (2000, 2, 29), (1500, 2, 29), (-4712, 2, 29), (1582, 10, 4), (1582, 10, 15)] {
        assert!(try_julian_day(year, month, f64::from(day) + 0.5).is_ok(), "{year}-{month}-{day}");
    }
    // October 15 follows October 4.
    assert_eq!(try_julian_day(1582, 10, 15.0).unwrap() - try_julian_day(1582, 10, 4.0).unwrap(), 1.0);
    // The poles and the range ends are accepted and give finite angles.
    for inp in [
        SpaInput { latitude_deg: 90.0, ..base },
        SpaInput { latitude_deg: -90.0, ..base },
        SpaInput { year: -2000, ..base },
        SpaInput { year: 6000, ..base },
    ] {
        let o = try_spa(&inp).unwrap();
        assert!((0.0..=180.0).contains(&o.zenith_deg) && (0.0..360.0).contains(&o.azimuth_deg));
    }
}
