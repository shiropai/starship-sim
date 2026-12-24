//! Solar position for rendering (C126 part 2, D-37): the NREL Solar Position
//! Algorithm, I. Reda and A. Andreas, "Solar Position Algorithm for Solar
//! Radiation Applications", NREL/TP-560-34302, National Renewable Energy
//! Laboratory, revised January 2008 (read at OSTI biblio 15003974).
//! Appearance only: the result places the sun in the sky picture and is not a
//! physics input (spec C126 note (e)).
//!
//! Steps follow the report's section 3 one for one; equation numbers in the
//! comments are the report's. Constants are the report's own:
//!   eq. 4 Julian Day (Meeus form, report §3.1.1, Table A4.1 checks it),
//!   eqs. 15–19 Delaunay arguments, eq. 24 mean obliquity (arc seconds),
//!   eq. 26 aberration 20.4898″, eq. 28 sidereal time, eq. 33 parallax 8.794″,
//!   eqs. 34–36 flattening factor 0.99664719 (radius: see EARTH_RADIUS_M),
//!   eq. 42 refraction, Table A4.2 Earth periodic terms (13 series),
//!   Table A4.3 nutation terms (63 rows).
//! The two tables at the end of this file were generated from the report's
//! text (Table A4.2) and word positions (Table A4.3, where empty cells are 0)
//! and are checked end to end against the report's example, Table A5.1, whose
//! printed partial sums L0…L5, B0, B1, R0…R4, Δψ and Δε each depend on every
//! row of their table (C126_sun_spa).
//!
//! Two readings of the report and one substitution are marked 【推導】:
//!   - eq. 34, u = arctan(0.99664719·tan φ), is evaluated as
//!     atan2(0.99664719·sin φ, cos φ), the same angle for |φ| < 90°, so that
//!     φ = ±90° does not pass through tan(±90°);
//!   - "Δe = 0 when the sun is below the horizon" (after eq. 42) is read as
//!     e₀ < 0, so the refraction term is added only for e₀ ≥ 0;
//!   - the Earth radius of eqs. 35–36 is the crate's WGS84 value (see
//!     EARTH_RADIUS_M).
//! The report states an uncertainty of ±0.0003° for years −2000 to 6000
//! (abstract and §4); `try_spa` refuses years outside that range.

use crate::check::{finite, positive, InputError};
use crate::math::{acos, asin, atan2, cos, sin, tan};

const DEG: f64 = core::f64::consts::PI / 180.0;

/// Observer, time and surface for one SPA evaluation (report §3, Table A5.1
/// site parameters). Time is local standard time with `timezone_h` hours east
/// of Greenwich (negative west), as in the report's example.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaInput {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: f64,
    pub timezone_h: f64,
    /// ΔT = TT − UT [s] (eq. 5).
    pub delta_t_s: f64,
    /// Geographic longitude [deg], east positive (eq. 32).
    pub longitude_deg: f64,
    /// Geographic latitude [deg], north positive (eq. 34).
    pub latitude_deg: f64,
    /// Observer elevation [m] (eqs. 35–36).
    pub elevation_m: f64,
    /// Annual average local pressure [mbar] (eq. 42).
    pub pressure_mbar: f64,
    /// Annual average local temperature [°C] (eq. 42).
    pub temperature_c: f64,
    /// Surface slope from horizontal [deg] (eq. 47).
    pub slope_deg: f64,
    /// Surface azimuth rotation from south, west positive [deg] (eq. 47).
    pub azm_rotation_deg: f64,
}

/// Every intermediate quantity the report lists in Table A5.1, in degrees
/// unless named otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaOutput {
    pub jd: f64,
    pub jde: f64,
    pub jc: f64,
    pub jce: f64,
    pub jme: f64,
    /// L0…L5 sums of Table A4.2 (eq. 10), units 1e-8 rad.
    pub l_terms: [f64; 6],
    pub l_deg: f64,
    /// B0, B1 sums (step 3.2.7), units 1e-8 rad.
    pub b_terms: [f64; 2],
    pub b_deg: f64,
    /// R0…R4 sums (step 3.2.8), units 1e-8 AU.
    pub r_terms: [f64; 5],
    pub r_au: f64,
    pub theta_deg: f64,
    pub beta_deg: f64,
    pub dpsi_deg: f64,
    pub deps_deg: f64,
    pub eps_deg: f64,
    pub dtau_deg: f64,
    pub lambda_deg: f64,
    pub nu_deg: f64,
    pub alpha_deg: f64,
    pub delta_deg: f64,
    pub h_deg: f64,
    pub xi_deg: f64,
    pub dalpha_deg: f64,
    pub alpha_prime_deg: f64,
    pub delta_prime_deg: f64,
    pub h_prime_deg: f64,
    pub e0_deg: f64,
    pub de_deg: f64,
    pub e_deg: f64,
    /// Topocentric zenith angle θ (eq. 44).
    pub zenith_deg: f64,
    /// Astronomers' azimuth Γ, westward from south (eq. 45).
    pub azimuth_astro_deg: f64,
    /// Azimuth Φ, eastward from north (eq. 46).
    pub azimuth_deg: f64,
    /// Incidence angle I on the surface (eq. 47).
    pub incidence_deg: f64,
}

/// Step 3.2.6: limit an angle to [0°, 360°).
fn limit_deg(x: f64) -> f64 {
    let r = x - 360.0 * (x / 360.0).floor();
    if r >= 360.0 { r - 360.0 } else { r }
}

/// Report's INT: integer part, truncated toward zero (§3.1.1).
fn int(x: f64) -> f64 {
    x.trunc()
}

/// Julian Day (eq. 4) for year `y`, month `m` and day `d` with its decimal
/// fraction, minus the time zone `tz_h` hours, subtracted before the test for
/// the Gregorian correction as the report says (§3.1.1). Calendar dates are
/// Julian when the uncorrected JD is ≤ 2299160 and Gregorian after.
fn julian_day(y: i32, m: u32, d: f64, tz_h: f64) -> f64 {
    let (mut yy, mut mm) = (f64::from(y), f64::from(m));
    if m <= 2 {
        yy -= 1.0;
        mm += 12.0;
    }
    let mut jd = int(365.25 * (yy + 4716.0)) + int(30.6001 * (mm + 1.0)) + d - 1524.5;
    jd -= tz_h / 24.0;
    if jd > 2299160.0 {
        let a = int(yy / 100.0);
        jd += 2.0 - a + int(a / 4.0);
    }
    jd
}

/// Refuses a date that is not in the calendar eq. 4 uses: Julian through 1582
/// October 4 (a leap year every fourth year), Gregorian from October 15; the
/// ten days between do not exist.
fn check_date(year: i32, month: u32, day: u32) -> Result<(), InputError> {
    if !(1..=12).contains(&month) { return Err(InputError::OutOfDomain("month")); }
    let every_fourth = year.rem_euclid(4) == 0;
    let leap = if year <= 1582 { every_fourth } else { (every_fourth && year % 100 != 0) || year % 400 == 0 };
    let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][(month - 1) as usize];
    let skipped = year == 1582 && month == 10 && (5..=14).contains(&day);
    if !(1..=days).contains(&day) || skipped { return Err(InputError::OutOfDomain("day")); }
    Ok(())
}

/// Checked Julian Day (eq. 4): `day` carries the decimal time of day in UT
/// (for example 1.5 is the 1st at 12:00 UT). Years from −4712 (the start of
/// the Julian date, §3.1) are accepted; Table A4.1 checks it.
pub fn try_julian_day(year: i32, month: u32, day: f64) -> Result<f64, InputError> {
    if year < -4712 { return Err(InputError::OutOfDomain("year")); }
    finite("day", day)?;
    // A negative day becomes 0 here, which no month has.
    check_date(year, month, day as u32)?;
    Ok(julian_day(year, month, day, 0.0))
}

/// Σ A·cos(B + C·JME) over one series of Table A4.2 (eqs. 9–10).
fn series(t: &[[f64; 3]], jme: f64) -> f64 {
    t.iter().map(|r| r[0] * cos(r[1] + r[2] * jme)).sum()
}

/// Σ xᵢ·JMEⁱ (eq. 11 without the 1e8 divisor).
fn poly(terms: &[f64], jme: f64) -> f64 {
    terms.iter().rev().fold(0.0, |acc, &t| acc * jme + t)
}

/// Evaluate the SPA (report §3.1–3.16) for one input.
pub fn try_spa(inp: &SpaInput) -> Result<SpaOutput, InputError> {
    if !(-2000..=6000).contains(&inp.year) { return Err(InputError::OutOfDomain("year")); }
    check_date(inp.year, inp.month, inp.day)?;
    if inp.hour > 23 { return Err(InputError::OutOfDomain("hour")); }
    if inp.minute > 59 { return Err(InputError::OutOfDomain("minute")); }
    finite("second", inp.second)?;
    if !(0.0..60.0).contains(&inp.second) { return Err(InputError::OutOfDomain("second")); }
    finite("timezone_h", inp.timezone_h)?;
    finite("delta_t_s", inp.delta_t_s)?;
    finite("longitude_deg", inp.longitude_deg)?;
    if inp.longitude_deg.abs() > 180.0 { return Err(InputError::OutOfDomain("longitude_deg")); }
    finite("latitude_deg", inp.latitude_deg)?;
    if inp.latitude_deg.abs() > 90.0 { return Err(InputError::OutOfDomain("latitude_deg")); }
    finite("elevation_m", inp.elevation_m)?;
    // eqs. 35–36: the observer must stay outside the Earth's centre.
    if inp.elevation_m <= -EARTH_RADIUS_M { return Err(InputError::OutOfDomain("elevation_m")); }
    positive("pressure_mbar", inp.pressure_mbar)?;
    finite("temperature_c", inp.temperature_c)?;
    // eq. 42 divides by 273 + T.
    if inp.temperature_c <= -273.0 { return Err(InputError::OutOfDomain("temperature_c")); }
    finite("slope_deg", inp.slope_deg)?;
    finite("azm_rotation_deg", inp.azm_rotation_deg)?;

    // 3.1 time scales (eqs. 4–8).
    let day = f64::from(inp.day)
        + (f64::from(inp.hour) + (f64::from(inp.minute) + inp.second / 60.0) / 60.0) / 24.0;
    let jd = julian_day(inp.year, inp.month, day, inp.timezone_h);
    let jde = jd + inp.delta_t_s / 86400.0;
    let jc = (jd - 2451545.0) / 36525.0;
    let jce = (jde - 2451545.0) / 36525.0;
    let jme = jce / 10.0;

    // 3.2 heliocentric L, B, R (eqs. 9–12, steps 3.2.7–3.2.8).
    let l_terms = [series(&L0, jme), series(&L1, jme), series(&L2, jme), series(&L3, jme), series(&L4, jme), series(&L5, jme)];
    let l_deg = limit_deg(poly(&l_terms, jme) / 1e8 / DEG);
    let b_terms = [series(&B0, jme), series(&B1, jme)];
    let b_deg = poly(&b_terms, jme) / 1e8 / DEG;
    let r_terms = [series(&R0, jme), series(&R1, jme), series(&R2, jme), series(&R3, jme), series(&R4, jme)];
    let r_au = poly(&r_terms, jme) / 1e8;

    // 3.3 geocentric Θ, β (eqs. 13–14).
    let theta_deg = limit_deg(l_deg + 180.0);
    let beta_deg = -b_deg;

    // 3.4 nutation (eqs. 15–23).
    let x = [
        297.85036 + 445267.111480 * jce - 0.0019142 * jce * jce + jce * jce * jce / 189474.0,
        357.52772 + 35999.050340 * jce - 0.0001603 * jce * jce - jce * jce * jce / 300000.0,
        134.96298 + 477198.867398 * jce + 0.0086972 * jce * jce + jce * jce * jce / 56250.0,
        93.27191 + 483202.017538 * jce - 0.0036825 * jce * jce + jce * jce * jce / 327270.0,
        125.04452 - 1934.136261 * jce + 0.0020708 * jce * jce + jce * jce * jce / 450000.0,
    ];
    let (mut sum_psi, mut sum_eps) = (0.0, 0.0);
    for r in NUTATION.iter() {
        let arg = (x[0] * r[0] + x[1] * r[1] + x[2] * r[2] + x[3] * r[3] + x[4] * r[4]) * DEG;
        sum_psi += (r[5] + r[6] * jce) * sin(arg);
        sum_eps += (r[7] + r[8] * jce) * cos(arg);
    }
    let dpsi_deg = sum_psi / 36000000.0;
    let deps_deg = sum_eps / 36000000.0;

    // 3.5 obliquity (eqs. 24–25), U = JME/10.
    let u = jme / 10.0;
    let eps0 = poly(&[84381.448, -4680.93, -1.55, 1999.25, -51.38, -249.67, -39.05, 7.12, 27.87, 5.79, 2.45], u);
    let eps_deg = eps0 / 3600.0 + deps_deg;

    // 3.6–3.7 aberration and apparent longitude (eqs. 26–27).
    let dtau_deg = -20.4898 / (3600.0 * r_au);
    let lambda_deg = theta_deg + dpsi_deg + dtau_deg;

    // 3.8 sidereal time (eqs. 28–29).
    let nu0 = limit_deg(280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * jc * jc - jc * jc * jc / 38710000.0);
    let nu_deg = nu0 + dpsi_deg * cos(eps_deg * DEG);

    // 3.9–3.10 geocentric α, δ (eqs. 30–31).
    let (lam, eps, beta) = (lambda_deg * DEG, eps_deg * DEG, beta_deg * DEG);
    let alpha_deg = limit_deg(atan2(sin(lam) * cos(eps) - tan(beta) * sin(eps), cos(lam)) / DEG);
    let delta_deg = asin(sin(beta) * cos(eps) + cos(beta) * sin(eps) * sin(lam)) / DEG;

    // 3.11 local hour angle (eq. 32).
    let h_deg = limit_deg(nu_deg + inp.longitude_deg - alpha_deg);

    // 3.12 topocentric α′, δ′ (eqs. 33–39).
    let xi_deg = 8.794 / (3600.0 * r_au);
    let phi = inp.latitude_deg * DEG;
    let uu = atan2(FLATTENING_FACTOR * sin(phi), cos(phi)); // eq. 34 【推導】 form
    let xx = cos(uu) + inp.elevation_m / EARTH_RADIUS_M * cos(phi);
    let yy = FLATTENING_FACTOR * sin(uu) + inp.elevation_m / EARTH_RADIUS_M * sin(phi);
    let (xi, h, delta) = (xi_deg * DEG, h_deg * DEG, delta_deg * DEG);
    let den = cos(delta) - xx * sin(xi) * cos(h);
    let dalpha = atan2(-xx * sin(xi) * sin(h), den);
    let dalpha_deg = dalpha / DEG;
    let alpha_prime_deg = alpha_deg + dalpha_deg;
    let delta_prime = atan2((sin(delta) - yy * sin(xi)) * cos(dalpha), den);
    let delta_prime_deg = delta_prime / DEG;

    // 3.13 topocentric hour angle (eq. 40).
    let h_prime_deg = h_deg - dalpha_deg;
    let hp = h_prime_deg * DEG;

    // 3.14 zenith angle (eqs. 41–44).
    let e0_deg = asin(sin(phi) * sin(delta_prime) + cos(phi) * cos(delta_prime) * cos(hp)) / DEG;
    let de_deg = if e0_deg >= 0.0 {
        inp.pressure_mbar / 1010.0 * 283.0 / (273.0 + inp.temperature_c)
            * 1.02 / (60.0 * tan((e0_deg + 10.3 / (e0_deg + 5.11)) * DEG))
    } else {
        0.0
    };
    let e_deg = e0_deg + de_deg;
    let zenith_deg = 90.0 - e_deg;

    // 3.15 azimuth (eqs. 45–46).
    let azimuth_astro_deg = limit_deg(atan2(sin(hp), cos(hp) * sin(phi) - tan(delta_prime) * cos(phi)) / DEG);
    let azimuth_deg = limit_deg(azimuth_astro_deg + 180.0);

    // 3.16 incidence angle (eq. 47).
    let (th, w, gam) = (zenith_deg * DEG, inp.slope_deg * DEG, inp.azm_rotation_deg * DEG);
    let cos_i = cos(th) * cos(w) + sin(w) * sin(th) * cos(azimuth_astro_deg * DEG - gam);
    let incidence_deg = acos(cos_i.clamp(-1.0, 1.0)) / DEG;

    let out = SpaOutput {
        jd, jde, jc, jce, jme, l_terms, l_deg, b_terms, b_deg, r_terms, r_au, theta_deg, beta_deg,
        dpsi_deg, deps_deg, eps_deg, dtau_deg, lambda_deg, nu_deg, alpha_deg, delta_deg, h_deg, xi_deg,
        dalpha_deg, alpha_prime_deg, delta_prime_deg, h_prime_deg, e0_deg, de_deg, e_deg, zenith_deg,
        azimuth_astro_deg, azimuth_deg, incidence_deg,
    };
    let all = [out.zenith_deg, out.azimuth_deg, out.incidence_deg, out.alpha_prime_deg, out.delta_prime_deg, out.r_au];
    if all.iter().all(|v| v.is_finite()) { Ok(out) } else { Err(InputError::NonFiniteResult("spa")) }
}

/// eqs. 34 and 36: 1 − f as printed in the report.
const FLATTENING_FACTOR: f64 = 0.99664719;
/// eqs. 35–36: Earth equatorial radius [m]. The report prints 6378140 m;
/// the crate keeps one set of Earth constants (C03, C104), so the WGS84 value
/// 6378137 m from `env::earth` is used instead. 【推導】 effect: E/R changes by
/// 4.7e-7 relative, about 1e-10 of the parallax terms x and y for the
/// example's 1830 m, far below the report's printed digits (C126_sun_spa
/// still matches Table A5.1).
const EARTH_RADIUS_M: f64 = crate::env::earth::WGS84_A;

/// Table A4.2, term L0: rows (A, B, C), 64 rows.
const L0: [[f64; 3]; 64] = [
    [175347046.0, 0.0, 0.0],
    [3341656.0, 4.6692568, 6283.07585],
    [34894.0, 4.6261, 12566.1517],
    [3497.0, 2.7441, 5753.3849],
    [3418.0, 2.8289, 3.5231],
    [3136.0, 3.6277, 77713.7715],
    [2676.0, 4.4181, 7860.4194],
    [2343.0, 6.1352, 3930.2097],
    [1324.0, 0.7425, 11506.7698],
    [1273.0, 2.0371, 529.691],
    [1199.0, 1.1096, 1577.3435],
    [990.0, 5.233, 5884.927],
    [902.0, 2.045, 26.298],
    [857.0, 3.508, 398.149],
    [780.0, 1.179, 5223.694],
    [753.0, 2.533, 5507.553],
    [505.0, 4.583, 18849.228],
    [492.0, 4.205, 775.523],
    [357.0, 2.92, 0.067],
    [317.0, 5.849, 11790.629],
    [284.0, 1.899, 796.298],
    [271.0, 0.315, 10977.079],
    [243.0, 0.345, 5486.778],
    [206.0, 4.806, 2544.314],
    [205.0, 1.869, 5573.143],
    [202.0, 2.458, 6069.777],
    [156.0, 0.833, 213.299],
    [132.0, 3.411, 2942.463],
    [126.0, 1.083, 20.775],
    [115.0, 0.645, 0.98],
    [103.0, 0.636, 4694.003],
    [102.0, 0.976, 15720.839],
    [102.0, 4.267, 7.114],
    [99.0, 6.21, 2146.17],
    [98.0, 0.68, 155.42],
    [86.0, 5.98, 161000.69],
    [85.0, 1.3, 6275.96],
    [85.0, 3.67, 71430.7],
    [80.0, 1.81, 17260.15],
    [79.0, 3.04, 12036.46],
    [75.0, 1.76, 5088.63],
    [74.0, 3.5, 3154.69],
    [74.0, 4.68, 801.82],
    [70.0, 0.83, 9437.76],
    [62.0, 3.98, 8827.39],
    [61.0, 1.82, 7084.9],
    [57.0, 2.78, 6286.6],
    [56.0, 4.39, 14143.5],
    [56.0, 3.47, 6279.55],
    [52.0, 0.19, 12139.55],
    [52.0, 1.33, 1748.02],
    [51.0, 0.28, 5856.48],
    [49.0, 0.49, 1194.45],
    [41.0, 5.37, 8429.24],
    [41.0, 2.4, 19651.05],
    [39.0, 6.17, 10447.39],
    [37.0, 6.04, 10213.29],
    [37.0, 2.57, 1059.38],
    [36.0, 1.71, 2352.87],
    [36.0, 1.78, 6812.77],
    [33.0, 0.59, 17789.85],
    [30.0, 0.44, 83996.85],
    [30.0, 2.74, 1349.87],
    [25.0, 3.16, 4690.48],
];
/// Table A4.2, term L1: rows (A, B, C), 34 rows.
const L1: [[f64; 3]; 34] = [
    [628331966747.0, 0.0, 0.0],
    [206059.0, 2.678235, 6283.07585],
    [4303.0, 2.6351, 12566.1517],
    [425.0, 1.59, 3.523],
    [119.0, 5.796, 26.298],
    [109.0, 2.966, 1577.344],
    [93.0, 2.59, 18849.23],
    [72.0, 1.14, 529.69],
    [68.0, 1.87, 398.15],
    [67.0, 4.41, 5507.55],
    [59.0, 2.89, 5223.69],
    [56.0, 2.17, 155.42],
    [45.0, 0.4, 796.3],
    [36.0, 0.47, 775.52],
    [29.0, 2.65, 7.11],
    [21.0, 5.34, 0.98],
    [19.0, 1.85, 5486.78],
    [19.0, 4.97, 213.3],
    [17.0, 2.99, 6275.96],
    [16.0, 0.03, 2544.31],
    [16.0, 1.43, 2146.17],
    [15.0, 1.21, 10977.08],
    [12.0, 2.83, 1748.02],
    [12.0, 3.26, 5088.63],
    [12.0, 5.27, 1194.45],
    [12.0, 2.08, 4694.0],
    [11.0, 0.77, 553.57],
    [10.0, 1.3, 6286.6],
    [10.0, 4.24, 1349.87],
    [9.0, 2.7, 242.73],
    [9.0, 5.64, 951.72],
    [8.0, 5.3, 2352.87],
    [6.0, 2.65, 9437.76],
    [6.0, 4.67, 4690.48],
];
/// Table A4.2, term L2: rows (A, B, C), 20 rows.
const L2: [[f64; 3]; 20] = [
    [52919.0, 0.0, 0.0],
    [8720.0, 1.0721, 6283.0758],
    [309.0, 0.867, 12566.152],
    [27.0, 0.05, 3.52],
    [16.0, 5.19, 26.3],
    [16.0, 3.68, 155.42],
    [10.0, 0.76, 18849.23],
    [9.0, 2.06, 77713.77],
    [7.0, 0.83, 775.52],
    [5.0, 4.66, 1577.34],
    [4.0, 1.03, 7.11],
    [4.0, 3.44, 5573.14],
    [3.0, 5.14, 796.3],
    [3.0, 6.05, 5507.55],
    [3.0, 1.19, 242.73],
    [3.0, 6.12, 529.69],
    [3.0, 0.31, 398.15],
    [3.0, 2.28, 553.57],
    [2.0, 4.38, 5223.69],
    [2.0, 3.75, 0.98],
];
/// Table A4.2, term L3: rows (A, B, C), 7 rows.
const L3: [[f64; 3]; 7] = [
    [289.0, 5.844, 6283.076],
    [35.0, 0.0, 0.0],
    [17.0, 5.49, 12566.15],
    [3.0, 5.2, 155.42],
    [1.0, 4.72, 3.52],
    [1.0, 5.3, 18849.23],
    [1.0, 5.97, 242.73],
];
/// Table A4.2, term L4: rows (A, B, C), 3 rows.
const L4: [[f64; 3]; 3] = [
    [114.0, 3.142, 0.0],
    [8.0, 4.13, 6283.08],
    [1.0, 3.84, 12566.15],
];
/// Table A4.2, term L5: rows (A, B, C), 1 rows.
const L5: [[f64; 3]; 1] = [
    [1.0, 3.14, 0.0],
];
/// Table A4.2, term B0: rows (A, B, C), 5 rows.
const B0: [[f64; 3]; 5] = [
    [280.0, 3.199, 84334.662],
    [102.0, 5.422, 5507.553],
    [80.0, 3.88, 5223.69],
    [44.0, 3.7, 2352.87],
    [32.0, 4.0, 1577.34],
];
/// Table A4.2, term B1: rows (A, B, C), 2 rows.
const B1: [[f64; 3]; 2] = [
    [9.0, 3.9, 5507.55],
    [6.0, 1.73, 5223.69],
];
/// Table A4.2, term R0: rows (A, B, C), 40 rows.
const R0: [[f64; 3]; 40] = [
    [100013989.0, 0.0, 0.0],
    [1670700.0, 3.0984635, 6283.07585],
    [13956.0, 3.05525, 12566.1517],
    [3084.0, 5.1985, 77713.7715],
    [1628.0, 1.1739, 5753.3849],
    [1576.0, 2.8469, 7860.4194],
    [925.0, 5.453, 11506.77],
    [542.0, 4.564, 3930.21],
    [472.0, 3.661, 5884.927],
    [346.0, 0.964, 5507.553],
    [329.0, 5.9, 5223.694],
    [307.0, 0.299, 5573.143],
    [243.0, 4.273, 11790.629],
    [212.0, 5.847, 1577.344],
    [186.0, 5.022, 10977.079],
    [175.0, 3.012, 18849.228],
    [110.0, 5.055, 5486.778],
    [98.0, 0.89, 6069.78],
    [86.0, 5.69, 15720.84],
    [86.0, 1.27, 161000.69],
    [65.0, 0.27, 17260.15],
    [63.0, 0.92, 529.69],
    [57.0, 2.01, 83996.85],
    [56.0, 5.24, 71430.7],
    [49.0, 3.25, 2544.31],
    [47.0, 2.58, 775.52],
    [45.0, 5.54, 9437.76],
    [43.0, 6.01, 6275.96],
    [39.0, 5.36, 4694.0],
    [38.0, 2.39, 8827.39],
    [37.0, 0.83, 19651.05],
    [37.0, 4.9, 12139.55],
    [36.0, 1.67, 12036.46],
    [35.0, 1.84, 2942.46],
    [33.0, 0.24, 7084.9],
    [32.0, 0.18, 5088.63],
    [32.0, 1.78, 398.15],
    [28.0, 1.21, 6286.6],
    [28.0, 1.9, 6279.55],
    [26.0, 4.59, 10447.39],
];
/// Table A4.2, term R1: rows (A, B, C), 10 rows.
const R1: [[f64; 3]; 10] = [
    [103019.0, 1.10749, 6283.07585],
    [1721.0, 1.0644, 12566.1517],
    [702.0, 3.142, 0.0],
    [32.0, 1.02, 18849.23],
    [31.0, 2.84, 5507.55],
    [25.0, 1.32, 5223.69],
    [18.0, 1.42, 1577.34],
    [10.0, 5.91, 10977.08],
    [9.0, 1.42, 6275.96],
    [9.0, 0.27, 5486.78],
];
/// Table A4.2, term R2: rows (A, B, C), 6 rows.
const R2: [[f64; 3]; 6] = [
    [4359.0, 5.7846, 6283.0758],
    [124.0, 5.579, 12566.152],
    [12.0, 3.14, 0.0],
    [9.0, 3.63, 77713.77],
    [6.0, 1.87, 5573.14],
    [3.0, 5.47, 18849.23],
];
/// Table A4.2, term R3: rows (A, B, C), 2 rows.
const R3: [[f64; 3]; 2] = [
    [145.0, 4.273, 6283.076],
    [7.0, 3.92, 12566.15],
];
/// Table A4.2, term R4: rows (A, B, C), 1 rows.
const R4: [[f64; 3]; 1] = [
    [4.0, 2.56, 6283.08],
];
/// Table A4.3: rows (Y0, Y1, Y2, Y3, Y4, a, b, c, d); empty cells in the
/// report are 0. 63 rows.
const NUTATION: [[f64; 9]; 63] = [
    [0.0, 0.0, 0.0, 0.0, 1.0, -171996.0, -174.2, 92025.0, 8.9],
    [-2.0, 0.0, 0.0, 2.0, 2.0, -13187.0, -1.6, 5736.0, -3.1],
    [0.0, 0.0, 0.0, 2.0, 2.0, -2274.0, -0.2, 977.0, -0.5],
    [0.0, 0.0, 0.0, 0.0, 2.0, 2062.0, 0.2, -895.0, 0.5],
    [0.0, 1.0, 0.0, 0.0, 0.0, 1426.0, -3.4, 54.0, -0.1],
    [0.0, 0.0, 1.0, 0.0, 0.0, 712.0, 0.1, -7.0, 0.0],
    [-2.0, 1.0, 0.0, 2.0, 2.0, -517.0, 1.2, 224.0, -0.6],
    [0.0, 0.0, 0.0, 2.0, 1.0, -386.0, -0.4, 200.0, 0.0],
    [0.0, 0.0, 1.0, 2.0, 2.0, -301.0, 0.0, 129.0, -0.1],
    [-2.0, -1.0, 0.0, 2.0, 2.0, 217.0, -0.5, -95.0, 0.3],
    [-2.0, 0.0, 1.0, 0.0, 0.0, -158.0, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 0.0, 2.0, 1.0, 129.0, 0.1, -70.0, 0.0],
    [0.0, 0.0, -1.0, 2.0, 2.0, 123.0, 0.0, -53.0, 0.0],
    [2.0, 0.0, 0.0, 0.0, 0.0, 63.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0, 1.0, 63.0, 0.1, -33.0, 0.0],
    [2.0, 0.0, -1.0, 2.0, 2.0, -59.0, 0.0, 26.0, 0.0],
    [0.0, 0.0, -1.0, 0.0, 1.0, -58.0, -0.1, 32.0, 0.0],
    [0.0, 0.0, 1.0, 2.0, 1.0, -51.0, 0.0, 27.0, 0.0],
    [-2.0, 0.0, 2.0, 0.0, 0.0, 48.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, -2.0, 2.0, 1.0, 46.0, 0.0, -24.0, 0.0],
    [2.0, 0.0, 0.0, 2.0, 2.0, -38.0, 0.0, 16.0, 0.0],
    [0.0, 0.0, 2.0, 2.0, 2.0, -31.0, 0.0, 13.0, 0.0],
    [0.0, 0.0, 2.0, 0.0, 0.0, 29.0, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 1.0, 2.0, 2.0, 29.0, 0.0, -12.0, 0.0],
    [0.0, 0.0, 0.0, 2.0, 0.0, 26.0, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 0.0, 2.0, 0.0, -22.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, -1.0, 2.0, 1.0, 21.0, 0.0, -10.0, 0.0],
    [0.0, 2.0, 0.0, 0.0, 0.0, 17.0, -0.1, 0.0, 0.0],
    [2.0, 0.0, -1.0, 0.0, 1.0, 16.0, 0.0, -8.0, 0.0],
    [-2.0, 2.0, 0.0, 2.0, 2.0, -16.0, 0.1, 7.0, 0.0],
    [0.0, 1.0, 0.0, 0.0, 1.0, -15.0, 0.0, 9.0, 0.0],
    [-2.0, 0.0, 1.0, 0.0, 1.0, -13.0, 0.0, 7.0, 0.0],
    [0.0, -1.0, 0.0, 0.0, 1.0, -12.0, 0.0, 6.0, 0.0],
    [0.0, 0.0, 2.0, -2.0, 0.0, 11.0, 0.0, 0.0, 0.0],
    [2.0, 0.0, -1.0, 2.0, 1.0, -10.0, 0.0, 5.0, 0.0],
    [2.0, 0.0, 1.0, 2.0, 2.0, -8.0, 0.0, 3.0, 0.0],
    [0.0, 1.0, 0.0, 2.0, 2.0, 7.0, 0.0, -3.0, 0.0],
    [-2.0, 1.0, 1.0, 0.0, 0.0, -7.0, 0.0, 0.0, 0.0],
    [0.0, -1.0, 0.0, 2.0, 2.0, -7.0, 0.0, 3.0, 0.0],
    [2.0, 0.0, 0.0, 2.0, 1.0, -7.0, 0.0, 3.0, 0.0],
    [2.0, 0.0, 1.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 2.0, 2.0, 2.0, 6.0, 0.0, -3.0, 0.0],
    [-2.0, 0.0, 1.0, 2.0, 1.0, 6.0, 0.0, -3.0, 0.0],
    [2.0, 0.0, -2.0, 0.0, 1.0, -6.0, 0.0, 3.0, 0.0],
    [2.0, 0.0, 0.0, 0.0, 1.0, -6.0, 0.0, 3.0, 0.0],
    [0.0, -1.0, 1.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0],
    [-2.0, -1.0, 0.0, 2.0, 1.0, -5.0, 0.0, 3.0, 0.0],
    [-2.0, 0.0, 0.0, 0.0, 1.0, -5.0, 0.0, 3.0, 0.0],
    [0.0, 0.0, 2.0, 2.0, 1.0, -5.0, 0.0, 3.0, 0.0],
    [-2.0, 0.0, 2.0, 0.0, 1.0, 4.0, 0.0, 0.0, 0.0],
    [-2.0, 1.0, 0.0, 2.0, 1.0, 4.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, -2.0, 0.0, 4.0, 0.0, 0.0, 0.0],
    [-1.0, 0.0, 1.0, 0.0, 0.0, -4.0, 0.0, 0.0, 0.0],
    [-2.0, 1.0, 0.0, 0.0, 0.0, -4.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0, 0.0, -4.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 2.0, 0.0, 3.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, -2.0, 2.0, 2.0, -3.0, 0.0, 0.0, 0.0],
    [-1.0, -1.0, 1.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 1.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0],
    [0.0, -1.0, 1.0, 2.0, 2.0, -3.0, 0.0, 0.0, 0.0],
    [2.0, -1.0, -1.0, 2.0, 2.0, -3.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 3.0, 2.0, 2.0, -3.0, 0.0, 0.0, 0.0],
    [2.0, -1.0, 0.0, 2.0, 2.0, -3.0, 0.0, 0.0, 0.0],
];
