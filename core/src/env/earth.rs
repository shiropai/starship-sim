//! C104 part 1 (Duet D-01): Earth model — WGS84 ellipsoid, geodetic ↔ ECEF,
//! Earth Rotation Angle, J2–J4 zonal gravity, low-precision Sun and Moon
//! positions, third-body perturbation and cannonball solar radiation pressure.
//!
//! The only Earth constants in the project (C104 part 2 moved every caller
//! here; C03 checks that no other file defines one). Shape and rotation are
//! WGS84; gravity and orbits use EGM2008's GM, with J2 and the radius that
//! belong to it. Every constant below is also in `data/earth.yaml` with its
//! source; `tests/checkpoints/C104_earth.rs` checks the two are equal.
//!
//! Sources (full citations and page numbers in `data/earth.yaml`):
//!  - WGS84 defining and derived constants: NIMA TR8350.2, 3rd ed. with
//!    amendments 1–2, Table 3.1 (p. 3-5) and Table 3.3 (p. 3-7); excerpts
//!    checked in docs/gemini/deliverables/G-14 items 1–6 (review G-14-review-1).
//!  - ERA: IERS Conventions (2010), TN36, eq. (5.15), p. 52; R(t) = R3(−ERA),
//!    eq. (5.5), p. 48 (G-14 items 8–9).
//!  - Zonal gravity: EGM2008 official coefficient file, tide-free, with its own
//!    GM and reference radius (G-14 items 10–13; IERS TN36 §6.1 p. 79).
//!    Unnormalised C_n0 = √(2n+1) · C̄_n0 (IERS TN36 eqs. 6.2b–6.3, as quoted
//!    in G-14 「給製作端的建議」 1).
//!  - Sun: USNO "Computing Approximate Solar Coordinates" (≈ 1′ within two
//!    centuries of 2000; essentially The Astronomical Almanac p. C5).
//!  - Moon: The Astronomical Almanac 1984 p. D46 as transcribed in NASA
//!    JSC LIBRATE documentation, NTRS 19890007522, Appendix H (PDF p. 43) and
//!    Appendix B (PDF pp. 24–25) 【類比, secondary transcription】. Stated
//!    accuracy: distance 0.2 Earth radii, RA 0.3°, Dec 0.2°.
//!  - Solar irradiance at 1 au: IAU 2015 Resolution B3 nominal value.
//!  - GM of the Sun and Moon, the astronomical unit and the speed of light:
//!    JPL Horizons (DE441) responses saved in data/reference/horizons/
//!    (body data "GM, km^3/s^2" and the "Units conversion" line).
//!  - Geodetic → ECEF: TR8350.2 eqs. (4-14)–(4-15), p. 4-4.
//!
//! Choices not in the sources, marked 【推導】:
//!  - ECEF → geodetic (the inverse of TR8350.2 eq. 4-14, with
//!    b²/a² = 1 − e²): fixed-point iteration on φ
//!    (tan φ = (z + e² N sin φ) / p) until the change is below 1e-14 rad, and
//!    h = p cos φ + z sin φ − a √(1 − e² sin² φ), which stays exact at the poles.
//!  - ERA with the Julian date split in two parts (eq. 5.15 asks for the day
//!    fraction to be kept apart to limit rounding).
//!  - The rotation ECI ↔ ECEF uses ERA only: precession–nutation and polar
//!    motion are omitted (the IERS chain Q P N … W is not built here), so
//!    "ECI" in this module is the frame of the equator of date. The size of
//!    the omission is stated in data/earth.yaml (comment under `frame`).
//!  - TWO RIGHT-ASCENSION ORIGINS, NOT TO BE MIXED: ERA counts from the
//!    celestial intermediate origin (CIO), so the x axis of `eci_to_ecef` is
//!    the CIO; `sun_vector` and `moon_vector` count right ascension from the
//!    equinox of date. The two origins are about 0.34° apart in 2026 (size
//!    only, docs/duet-review/D-01-review-4.md). Passing `sun_vector` straight
//!    to `eci_to_ecef` puts the subsolar point about 37 km off. Call
//!    `equinox_to_cio` first: it rotates by GMST − ERA, the polynomial of IERS
//!    TN36 eq. (5.32), p. 61. The nutation part of the equation of the origins
//!    (Δψ cos ε, below 20″) is left out; it is under the Sun's stated 1′.
//!  - Sun and Moon directions are returned in the mean equator and equinox of
//!    date of their formulas (USNO: obliquity of date; AA D46: fixed
//!    obliquity terms 0.9175/0.3978). The Moon distance in metres uses the
//!    WGS84 equatorial radius for "Earth radius".
//!  - Moon latitude term: Appendix B code prints 60003.18·T, Appendix H prints
//!    6003.18·T; 6003.18 is used because it equals 483202.03 − 477198.85 (the
//!    difference of the two arguments already in the series). The longitude
//!    rate is Appendix B's 481267.883 (Appendix H's 481267.833 is a misprint,
//!    D-01 review 3 item 4).
//!  - UT1 is the caller's time argument; using UTC instead adds at most
//!    |UT1−UTC| < 0.9 s, i.e. an ERA error below 6.6e-5 rad (review 3 item 3).

use crate::check::{finite, finite_all, finite_result, non_negative, positive, InputError};
use crate::env::constants::G0;
use crate::math;
use nalgebra::{Matrix3, Vector3};

// ---- WGS84 (data/earth.yaml wgs84.*) ---------------------------------------

/// Semi-major axis a [m] (TR8350.2 Table 3.1).
pub const WGS84_A: f64 = 6378137.0;
/// Reciprocal of flattening 1/f (TR8350.2 Table 3.1).
pub const WGS84_INV_F: f64 = 298.257223563;
/// Earth's gravitational constant GM, atmosphere included [m³/s²] (Table 3.1).
pub const WGS84_GM: f64 = 3.986004418e14;
/// Angular velocity ω [rad/s] (Table 3.1: 7292115.0 × 10⁻¹¹).
pub const WGS84_OMEGA: f64 = 7.292115e-5;

/// Flattening f = 1 / (1/f).
pub fn wgs84_f() -> f64 {
    1.0 / WGS84_INV_F
}
/// Semi-minor axis b = a(1 − f) [m].
pub fn wgs84_b() -> f64 {
    WGS84_A * (1.0 - wgs84_f())
}
/// First eccentricity squared e² = f(2 − f).
pub fn wgs84_e2() -> f64 {
    let f = wgs84_f();
    f * (2.0 - f)
}

// ---- EGM2008 zonal terms (data/earth.yaml egm2008.*) -----------------------

/// EGM2008 scaling GM [m³/s²] (EGM2008.gfc header; TT-compatible, TN36 §6.1).
pub const EGM2008_GM: f64 = 3.986004415e14;
/// EGM2008 reference radius [m] (EGM2008.gfc header).
pub const EGM2008_A: f64 = 6378136.3;
/// Fully normalised C̄20, tide-free (EGM2008.gfc line 23).
pub const EGM2008_C20: f64 = -0.484165143790815e-3;
/// Fully normalised C̄30 (EGM2008.gfc line 26).
pub const EGM2008_C30: f64 = 0.957161207093473e-6;
/// Fully normalised C̄40 (EGM2008.gfc line 30).
pub const EGM2008_C40: f64 = 0.539965866638991e-6;

/// Fully normalised zonal coefficients C̄_n0 for n = 2, 3, 4.
pub const EGM2008_ZONAL: [f64; 3] = [EGM2008_C20, EGM2008_C30, EGM2008_C40];

/// Unnormalised C_n0 = √(2n+1) C̄_n0 (J_n = −C_n0).
pub fn unnormalised_zonal(n: usize) -> Result<f64, InputError> {
    if !(2..=4).contains(&n) {
        return Err(InputError::OutOfDomain("degree"));
    }
    Ok(((2 * n + 1) as f64).sqrt() * EGM2008_ZONAL[n - 2])
}

/// Unnormalised J2 = −√5 C̄20, to be used with `EGM2008_GM` and `EGM2008_A`.
pub fn egm2008_j2() -> f64 {
    -5f64.sqrt() * EGM2008_C20
}

// ---- Earth Rotation Angle (data/earth.yaml era.*) --------------------------

/// ERA at J2000.0, θ0 [rev] (TN36 Table 1.1, eq. 5.14–5.15).
pub const ERA_THETA0: f64 = 0.7790572732640;
/// Fractional part of the ERA rate, (dθ/dt − 1) [rev/UT1 day] (eq. 5.15).
pub const ERA_RATE_FRAC: f64 = 0.00273781191135448;
/// J2000.0 as a Julian date (eq. 5.14: Tu = JD(UT1) − 2451545.0).
pub const JD_J2000: f64 = 2451545.0;

/// Earth Rotation Angle [rad] in [0, 2π), eq. (5.15), for the UT1 Julian date
/// `jd1 + jd2` (split as the caller likes, e.g. date and day fraction).
pub fn era(jd1: f64, jd2: f64) -> Result<f64, InputError> {
    finite("jd1", jd1)?;
    finite("jd2", jd2)?;
    let tu = (jd1 - JD_J2000) + jd2;
    // UT1 Julian day fraction, kept apart from the large day count.
    let frac = jd1.rem_euclid(1.0) + jd2.rem_euclid(1.0);
    let rev = (frac + ERA_THETA0 + ERA_RATE_FRAC * tu).rem_euclid(1.0);
    let theta = std::f64::consts::TAU * rev;
    finite_result("era", [theta].iter())?;
    Ok(theta)
}

/// R3(θ): rotation of the axes by θ about z.
fn r3(theta: f64) -> Matrix3<f64> {
    let (s, c) = (math::sin(theta), math::cos(theta));
    Matrix3::new(c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0)
}

/// Rotation matrix taking ECI (equator of date, x axis at the CIO) to ECEF:
/// R3(ERA), the inverse of eq. (5.5) R(t) = R3(−ERA). `sun_vector` and
/// `moon_vector` have their x axis at the equinox: use `equinox_to_cio` first.
pub fn eci_to_ecef_matrix(era_rad: f64) -> Result<Matrix3<f64>, InputError> {
    finite("era", era_rad)?;
    Ok(r3(era_rad))
}

/// ECI (x axis at the CIO) → ECEF position. Vectors from `sun_vector` or
/// `moon_vector` go through `equinox_to_cio` first (else 0.34° off in 2026).
pub fn eci_to_ecef(r_eci: &Vector3<f64>, era_rad: f64) -> Result<Vector3<f64>, InputError> {
    finite_all("r_eci", r_eci.iter())?;
    Ok(eci_to_ecef_matrix(era_rad)? * r_eci)
}

/// ECEF → ECI position (x axis at the CIO, not the equinox).
pub fn ecef_to_eci(r_ecef: &Vector3<f64>, era_rad: f64) -> Result<Vector3<f64>, InputError> {
    finite_all("r_ecef", r_ecef.iter())?;
    Ok(eci_to_ecef_matrix(era_rad)?.transpose() * r_ecef)
}

// ---- Equinox → CIO (data/earth.yaml gmst.*) ---------------------------------

/// GMST − ERA polynomial [arcsec, arcsec/cy, … arcsec/cy⁵] in Julian centuries
/// of TT since J2000.0 (IERS TN36 eq. 5.32, p. 61, IAU 2006).
pub const GMST_MINUS_ERA_ARCSEC: [f64; 6] =
    [0.014506, 4612.156534, 1.3915817, -0.00000044, -0.000029956, -0.0000000368];
/// Days in a Julian century.
const DAYS_PER_CENTURY: f64 = 36525.0;
const ARCSEC_PER_DEG: f64 = 3600.0;

/// GMST − ERA [rad] at the TT Julian date `jd_tt`: the right ascension of the
/// CIO measured from the mean equinox of date (accumulated precession).
pub fn gmst_minus_era(jd_tt: f64) -> Result<f64, InputError> {
    finite("jd_tt", jd_tt)?;
    let t = (jd_tt - JD_J2000) / DAYS_PER_CENTURY;
    let arcsec = GMST_MINUS_ERA_ARCSEC.iter().rev().fold(0.0, |acc, c| acc * t + c);
    let angle = (arcsec / ARCSEC_PER_DEG).to_radians();
    finite_result("gmst_minus_era", [&angle])?;
    Ok(angle)
}

/// Vector with right ascension from the equinox of date (`sun_vector`,
/// `moon_vector`) → the ECI axes of `eci_to_ecef` (x axis at the CIO):
/// R3(GMST) = R3(ERA) R3(GMST − ERA).
pub fn equinox_to_cio(v: &Vector3<f64>, jd_tt: f64) -> Result<Vector3<f64>, InputError> {
    finite_all("v", v.iter())?;
    Ok(r3(gmst_minus_era(jd_tt)?) * v)
}

// ---- Geodetic ↔ ECEF -------------------------------------------------------

/// Geodetic position on the WGS84 ellipsoid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geodetic {
    /// Geodetic latitude φ [rad], −π/2 … π/2.
    pub lat: f64,
    /// Longitude λ [rad], east positive.
    pub lon: f64,
    /// Height above the ellipsoid h [m].
    pub h: f64,
}

/// Geodetic → ECEF [m].
pub fn geodetic_to_ecef(g: &Geodetic) -> Result<Vector3<f64>, InputError> {
    finite("lat", g.lat)?;
    finite("lon", g.lon)?;
    finite("h", g.h)?;
    if g.lat.abs() > std::f64::consts::FRAC_PI_2 {
        return Err(InputError::OutOfDomain("lat"));
    }
    let e2 = wgs84_e2();
    let (sp, cp) = (math::sin(g.lat), math::cos(g.lat));
    let (sl, cl) = (math::sin(g.lon), math::cos(g.lon));
    let n = WGS84_A / (1.0 - e2 * sp * sp).sqrt();
    // TR8350.2 eq. (4-14): z = ((b²/a²) N + h) sin φ, b²/a² = 1 − e².
    let r = Vector3::new((n + g.h) * cp * cl, (n + g.h) * cp * sl, (n * (1.0 - e2) + g.h) * sp);
    finite_result("ecef", r.iter())?;
    Ok(r)
}

/// Largest number of fixed-point steps of the inverse (converges in < 10 for
/// heights above −a/2; more means the input is outside the useful domain).
const MAX_ITER: usize = 50;
/// Stop when φ changes by less than this [rad] (≈ 6e-8 m on the surface).
const LAT_TOL: f64 = 1e-14;

/// ECEF [m] → geodetic. Errors at the Earth's centre, where latitude is
/// undefined, and if the iteration does not converge.
pub fn ecef_to_geodetic(r: &Vector3<f64>) -> Result<Geodetic, InputError> {
    finite_all("r_ecef", r.iter())?;
    let p = (r.x * r.x + r.y * r.y).sqrt();
    if p == 0.0 && r.z == 0.0 {
        return Err(InputError::OutOfDomain("r_ecef at the centre"));
    }
    let e2 = wgs84_e2();
    let lon = math::atan2(r.y, r.x);
    let mut lat = math::atan2(r.z, p * (1.0 - e2));
    let mut done = false;
    for _ in 0..MAX_ITER {
        let s = math::sin(lat);
        let n = WGS84_A / (1.0 - e2 * s * s).sqrt();
        let next = math::atan2(r.z + e2 * n * s, p);
        let step = (next - lat).abs();
        lat = next;
        if step < LAT_TOL {
            done = true;
            break;
        }
    }
    if !done {
        return Err(InputError::NonFiniteResult("ecef_to_geodetic did not converge"));
    }
    let (s, c) = (math::sin(lat), math::cos(lat));
    let h = p * c + r.z * s - WGS84_A * (1.0 - e2 * s * s).sqrt();
    finite_result("geodetic", [lat, lon, h].iter())?;
    Ok(Geodetic { lat, lon, h })
}

/// Normal gravity at the equator of the ellipsoid γ_e [m/s²] (TR8350.2 Table 3.4).
pub const WGS84_GAMMA_E: f64 = 9.7803253359;
/// Normal gravity formula constant k = b γ_p / (a γ_e) − 1 (Table 3.4).
pub const WGS84_K: f64 = 0.00193185265241;
/// m = ω² a² b / GM (Table 3.4).
pub const WGS84_M: f64 = 0.00344978650684;

/// Normal gravity γ [m/s²] on the ellipsoid at geodetic latitude `lat` [rad]:
/// Somigliana's closed formula, TR8350.2 eq. (4-1), p. 4-1.
pub(crate) fn normal_gravity(lat: f64) -> f64 {
    let s2 = math::sin(lat) * math::sin(lat);
    WGS84_GAMMA_E * (1.0 + WGS84_K * s2) / (1.0 - wgs84_e2() * s2).sqrt()
}

/// Geopotential height [m'] at height `z` [m] above mean sea level (geoid) and
/// geodetic latitude `lat` [rad]: ∫γ dz / 9.80665, the quantity in ERA5 and
/// radiosonde files (US1976 instead uses gravity near latitude 45.5°
/// everywhere). γ_h is TR8350.2 eq. (4-3), p. 4-2, integrated term by term:
///
///   H = γ/g₀ [z − (1 + f + m − 2f sin²φ) z²/a + z³/a²].
///
/// The series is taken from sea level; the undulation (tens of metres) changes
/// γ by 1e-5. The first term left out is of order z⁴/a³: 0.02 m at 46 km, 1 m
/// at 120 km.
pub(crate) fn geopotential_height(z: f64, lat: f64) -> f64 {
    let s2 = math::sin(lat) * math::sin(lat);
    let f = 1.0 / WGS84_INV_F;
    let x = z / WGS84_A;
    normal_gravity(lat) / G0 * z * (1.0 - (1.0 + f + WGS84_M - 2.0 * f * s2) * x + x * x)
}

/// Height above mean sea level [m] of geopotential height `h` [m'] at `lat`:
/// `geopotential_height` inverted by Newton's method (the slope is γ/g₀ within
/// 4 % up to 120 km, so the error shrinks by 25 or more per iteration).
pub(crate) fn geometric_height(h: f64, lat: f64) -> f64 {
    let slope = normal_gravity(lat) / G0;
    (0..INVERSE_ITERATIONS).fold(h / slope, |z, _| z + (h - geopotential_height(z, lat)) / slope)
}

fn check_latitude(lat: f64) -> Result<(), InputError> {
    finite("lat", lat)?;
    if lat.abs() <= core::f64::consts::FRAC_PI_2 { Ok(()) } else { Err(InputError::OutOfDomain("lat")) }
}

/// Range the series of [`geopotential_height`] and its inverse are stated for [m].
const HEIGHT_SERIES_LIMIT: f64 = 120e3;

fn check_height(name: &'static str, x: f64) -> Result<(), InputError> {
    finite(name, x)?;
    if x.abs() <= HEIGHT_SERIES_LIMIT { Ok(()) } else { Err(InputError::OutOfDomain(name)) }
}

/// Checked [`normal_gravity`]: |lat| ≤ π/2.
pub fn try_normal_gravity(lat: f64) -> Result<f64, InputError> {
    check_latitude(lat)?;
    Ok(normal_gravity(lat))
}

/// Checked [`geopotential_height`].
pub fn try_geopotential_height(z: f64, lat: f64) -> Result<f64, InputError> {
    check_height("z", z)?;
    check_latitude(lat)?;
    Ok(geopotential_height(z, lat))
}

/// Checked [`geometric_height`].
pub fn try_geometric_height(h: f64, lat: f64) -> Result<f64, InputError> {
    check_height("h", h)?;
    check_latitude(lat)?;
    Ok(geometric_height(h, lat))
}

/// 120 km × 0.04^14 is far below the rounding of a height in metres.
const INVERSE_ITERATIONS: u32 = 14;

/// Columns: local east, north and up unit vectors in ECEF at `g`.
pub(crate) fn enu_to_ecef(g: &Geodetic) -> Matrix3<f64> {
    let (sp, cp, sl, cl) = (math::sin(g.lat), math::cos(g.lat), math::sin(g.lon), math::cos(g.lon));
    Matrix3::from_columns(&[Vector3::new(-sl, cl, 0.0), Vector3::new(-sp * cl, -sp * sl, cp), Vector3::new(cp * cl, cp * sl, sp)])
}

// ---- Gravity ----------------------------------------------------------------

/// Point-mass acceleration −GM r / |r|³ with the EGM2008 GM [m/s²].
pub fn point_mass(r: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
    crate::check::nonzero("r", r)?;
    let rn = r.norm();
    let a = -EGM2008_GM / (rn * rn * rn) * r;
    finite_result("point_mass", a.iter())?;
    Ok(a)
}

/// Legendre polynomials P_0 … P_4 and their derivatives at u (Bonnet's
/// recurrence n P_n = (2n−1) u P_{n−1} − (n−1) P_{n−2}, and
/// P_n' = P_{n−2}' + (2n−1) P_{n−1}).
fn legendre(u: f64) -> ([f64; 5], [f64; 5]) {
    let mut p = [0.0; 5];
    let mut dp = [0.0; 5];
    p[0] = 1.0;
    p[1] = u;
    dp[1] = 1.0;
    for n in 2..5 {
        let nf = n as f64;
        p[n] = ((2.0 * nf - 1.0) * u * p[n - 1] - (nf - 1.0) * p[n - 2]) / nf;
        dp[n] = dp[n - 2] + (2.0 * nf - 1.0) * p[n - 1];
    }
    (p, dp)
}

/// Zonal perturbing acceleration of degrees 2 … `nmax` (nmax ∈ 2..=4) [m/s²]
/// at `r` in an Earth-fixed or equator-of-date frame (zonal terms are
/// axisymmetric, so the rotation about z does not enter). Gradient of
/// V_n = GM a^n C_n0 P_n(z/r) / r^(n+1):
/// a_n = GM a^n C_n0 / r^(n+2) [ −(n+1) P_n r̂ + P_n'(u) (ẑ − u r̂) ].
pub fn zonal_perturbation(r: &Vector3<f64>, nmax: usize) -> Result<Vector3<f64>, InputError> {
    crate::check::nonzero("r", r)?;
    if !(2..=4).contains(&nmax) {
        return Err(InputError::OutOfDomain("nmax"));
    }
    let rn = r.norm();
    let rh = r / rn;
    let u = rh.z;
    let (p, dp) = legendre(u);
    let zhat = Vector3::z();
    let mut a = Vector3::zeros();
    let mut ar = EGM2008_A / rn;
    for n in 2..=nmax {
        ar *= EGM2008_A / rn;
        let k = EGM2008_GM * ar * unnormalised_zonal(n)? / (rn * rn);
        a += k * (-((n + 1) as f64) * p[n] * rh + dp[n] * (zhat - u * rh));
    }
    finite_result("zonal_perturbation", a.iter())?;
    Ok(a)
}

// ---- Sun (data/earth.yaml sun.*) --------------------------------------------

/// Low-precision Sun: apparent right ascension and declination of date [rad]
/// and distance [au] for Julian date `jd` (USNO algorithm; time scale TT or
/// UT, the difference is far below the 1′ accuracy).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPosition {
    pub ra: f64,
    pub dec: f64,
    pub r_au: f64,
}

pub fn sun_position(jd: f64) -> Result<SunPosition, InputError> {
    finite("jd", jd)?;
    let d = jd - JD_J2000;
    let g = (357.529 + 0.98560028 * d).to_radians();
    let q = 280.459 + 0.98564736 * d;
    let l = (q + 1.915 * math::sin(g) + 0.020 * math::sin(2.0 * g)).to_radians();
    let r_au = 1.00014 - 0.01671 * math::cos(g) - 0.00014 * math::cos(2.0 * g);
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = math::atan2(math::cos(e) * math::sin(l), math::cos(l)).rem_euclid(std::f64::consts::TAU);
    let dec = math::asin(math::sin(e) * math::sin(l));
    finite_result("sun_position", [ra, dec, r_au].iter())?;
    Ok(SunPosition { ra, dec, r_au })
}

// ---- Moon (data/earth.yaml moon.*) ------------------------------------------

/// Low-precision Moon: right ascension and declination of date [rad] and
/// geocentric distance [Earth radii] for Julian date `jd` (TT).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonPosition {
    pub ra: f64,
    pub dec: f64,
    pub r_earth_radii: f64,
}

/// One term amplitude · trig(phase + rate T), all in degrees.
fn term(f: fn(f64) -> f64, amp: f64, phase: f64, rate: f64, t: f64) -> f64 {
    amp * f((phase + rate * t).to_radians())
}

pub fn moon_position(jd: f64) -> Result<MoonPosition, InputError> {
    finite("jd", jd)?;
    let t = (jd - JD_J2000) / DAYS_PER_CENTURY;
    let s = math::sin;
    let c = math::cos;
    let lam = 218.32 + 481267.883 * t
        + term(s, 6.29, 134.9, 477198.85, t)
        - term(s, 1.27, 259.2, -413335.38, t)
        + term(s, 0.66, 235.7, 890534.23, t)
        + term(s, 0.21, 269.9, 954397.70, t)
        - term(s, 0.19, 357.5, 35999.05, t)
        - term(s, 0.11, 186.6, 966404.05, t);
    let beta = term(s, 5.13, 93.3, 483202.03, t)
        + term(s, 0.28, 228.2, 960400.87, t)
        - term(s, 0.28, 318.3, 6003.18, t)
        - term(s, 0.17, 217.6, -407332.20, t);
    let pie = 0.9508
        + term(c, 0.0518, 134.9, 477198.85, t)
        + term(c, 0.0095, 259.2, -413335.38, t)
        + term(c, 0.0078, 235.7, 890534.23, t)
        + term(c, 0.0028, 269.9, 954397.70, t);
    let (lam, beta, pie) = (lam.to_radians(), beta.to_radians(), pie.to_radians());
    let l = c(beta) * c(lam);
    let m = 0.9175 * c(beta) * s(lam) - 0.3978 * s(beta);
    let n = 0.3978 * c(beta) * s(lam) + 0.9175 * s(beta);
    let ra = math::atan2(m, l).rem_euclid(std::f64::consts::TAU);
    let dec = math::asin(n);
    let r_earth_radii = 1.0 / s(pie);
    finite_result("moon_position", [ra, dec, r_earth_radii].iter())?;
    Ok(MoonPosition { ra, dec, r_earth_radii })
}

/// Unit vector from right ascension and declination.
pub fn unit_from_ra_dec(ra: f64, dec: f64) -> Result<Vector3<f64>, InputError> {
    finite("ra", ra)?;
    finite("dec", dec)?;
    Ok(Vector3::new(math::cos(dec) * math::cos(ra), math::cos(dec) * math::sin(ra), math::sin(dec)))
}

/// Moon position vector [m] (distance × WGS84 a) in the equator and EQUINOX of
/// date. Use `equinox_to_cio` before `eci_to_ecef`, whose x axis is the CIO.
pub fn moon_vector(jd: f64) -> Result<Vector3<f64>, InputError> {
    let m = moon_position(jd)?;
    Ok(m.r_earth_radii * WGS84_A * unit_from_ra_dec(m.ra, m.dec)?)
}

// ---- Third body and solar radiation pressure --------------------------------

/// Third-body perturbing acceleration on a satellite at `r` from a body of
/// gravitational parameter `gm` at `s` (both geocentric, same frame):
/// a = GM [ (s − r)/|s − r|³ − s/|s|³ ].
pub fn third_body(r: &Vector3<f64>, s: &Vector3<f64>, gm: f64) -> Result<Vector3<f64>, InputError> {
    finite_all("r", r.iter())?;
    crate::check::nonzero("s", s)?;
    positive("gm", gm)?;
    let d = s - r;
    let dn = d.norm();
    if dn == 0.0 {
        return Err(InputError::OutOfDomain("r at the body"));
    }
    let sn = s.norm();
    let a = gm * (d / (dn * dn * dn) - s / (sn * sn * sn));
    finite_result("third_body", a.iter())?;
    Ok(a)
}

/// Nominal total solar irradiance at 1 au [W/m²] (IAU 2015 B3, exact).
pub const SOLAR_IRRADIANCE_1AU: f64 = 1361.0;
/// Astronomical unit [m] (Horizons: "1 au= 149597870.700 km").
pub const AU: f64 = 149597870700.0;
/// Speed of light [m/s] (Horizons: "c= 299792.458 km/s").
pub const C_LIGHT: f64 = 299792458.0;
/// GM of the Sun [m³/s²] (Horizons body data: 132712440041.93938 km³/s²).
pub const GM_SUN: f64 = 1.3271244004193938e20;
/// GM of the Moon [m³/s²] (Horizons body data: 4902.800066 km³/s²).
pub const GM_MOON: f64 = 4.902800066e12;

/// Sun position vector [m] (distance × au) in the equator and EQUINOX of date.
/// Use `equinox_to_cio` before `eci_to_ecef`, whose x axis is the CIO.
pub fn sun_vector(jd: f64) -> Result<Vector3<f64>, InputError> {
    let s = sun_position(jd)?;
    Ok(s.r_au * AU * unit_from_ra_dec(s.ra, s.dec)?)
}

/// Cannonball solar radiation pressure acceleration [m/s²] on a body at `r`
/// with the Sun at `r_sun` (same frame and length unit as `au`):
/// a = (S/c) (au/d)² C_r (A/m) d̂, d = r − r_sun [m], pointing away from the
/// Sun. No shadow model: the caller decides whether the body is lit.
pub fn solar_radiation_pressure(
    r: &Vector3<f64>,
    r_sun: &Vector3<f64>,
    cr: f64,
    area_to_mass: f64,
) -> Result<Vector3<f64>, InputError> {
    finite_all("r", r.iter())?;
    finite_all("r_sun", r_sun.iter())?;
    non_negative("cr", cr)?;
    non_negative("area_to_mass", area_to_mass)?;
    let d = r - r_sun;
    let dn = d.norm();
    if dn == 0.0 {
        return Err(InputError::OutOfDomain("r at the Sun"));
    }
    let p = SOLAR_IRRADIANCE_1AU / C_LIGHT * (AU / dn) * (AU / dn);
    let a = p * cr * area_to_mass * d / dn;
    finite_result("solar_radiation_pressure", a.iter())?;
    Ok(a)
}
