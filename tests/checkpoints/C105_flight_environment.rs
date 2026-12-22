//! C105: one flight's air for the simulation loop (core/src/env/flight.rs).
//!
//! Pass conditions, fixed before the first run:
//!  1. For Flights 7–14 (each with its own ERA5 profile, 10 m wind and space
//!     weather) density, temperature and mean wind equal the parts they come
//!     from, bit for bit, from the ground to 120 km, with the parts' flags.
//!     Counterexample: another flight's environment gives other numbers.
//!  2. The velocity of the air, v − v_rel, equals the numerical time
//!     derivative of the position of an air parcel that drifts with the wind
//!     over the turning Earth, computed from the Earth Rotation Angle alone
//!     (no ω × r), within 1e-5 m/s. The bound covers the difference between
//!     the rounded WGS84 ω and the ERA rate (1.467e-12 rad/s, 9.5e-6 m/s at
//!     100 km over the equator) and the central-difference error ω³ r Δt²/6 =
//!     4e-7 m/s at Δt = 1 s, which has the opposite sign. (The first version
//!     of this note gave the ω difference ten times too small; the bound was
//!     not changed.)
//!  3. A vehicle standing on the pad moves relative to the air at minus the
//!     wind, within 1e-6 m/s. Counterexample: without the turning of the air
//!     the same vehicle would have an airspeed above 400 m/s.
//!  4. Wind from the west lowers the airspeed of a vehicle flying east.
//!  5. The gust is added to the mean wind in the same axes.
//!  6. At every level of the profile below the fairing band the pressure is the
//!     stored pressure level within 1e-9; above 86 km it stays below 0.4 Pa.
//!     Counterexample: the dry-air law is more than 0.5 % off at the ground of
//!     the most humid flight. For dry air pressure and speed of sound are
//!     those of US1976 at the same temperature and density.
//!  7. Bad profiles, winds, positions and angles are errors.
//! Flight 15 is a held-out flight without a public liftoff time, so it has no
//! ERA5 profile and is not built here.

#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_atm::{day_of_year, msis_day, site};
use nalgebra::Vector3;
use starship_core::env::constants::OMEGA_EARTH;
use starship_core::env::dispersion::TrueAtmosphere;
use starship_core::env::earth::{ecef_to_eci, era, geodetic_to_ecef, Geodetic};
use starship_core::env::flight::FlightEnvironment;
use starship_core::env::us1976::{self, at_geometric};
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::env::sounding::{mixing_ratio_from_specific_humidity, time_blend, FlightProfile, MoistProfile, ProfileLevel};
use starship_core::env::wind::{
    era5_time_blend, surface_wind_level, try_flight_day_mean_wind, try_with_surface_wind, Era5Level, BELOW_ERA5_FLAG, ERA5T_FLAG, ERA5_FLAG, NO_DATA_FLAG,
};
use starship_core::gnc::entry::DensityModel;

const FLIGHTS: std::ops::RangeInclusive<u32> = 7..=14;
/// 2026-07-01 0h UT1, any date inside the data's years.
const JD: f64 = 2461222.5;

fn read(p: &str) -> String {
    std::fs::read_to_string(format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Rows of one flight as strings, header dropped.
fn rows(file: &str, flight: u32) -> Vec<Vec<String>> {
    read(&format!("data/reference/era5/{file}")).lines().skip(1).map(|l| l.split(',').map(String::from).collect::<Vec<_>>()).filter(|c| c[0] == flight.to_string()).collect()
}

/// Minutes after the hour of the first analysis; the two analyses are one
/// hour apart and the liftoff lies between them.
fn liftoff_weight(row: &[String]) -> f64 {
    row[1][14..16].parse::<f64>().unwrap() / 60.0
}

/// Flights whose F10.7 and Ap in data/entry.yaml are those of the entry day,
/// the UTC day after liftoff (entry falls after midnight). Their liftoff-day
/// indices are not in data/ 【找不到】, so the entry-day ones are used for the
/// whole flight. The NRLMSISE-00 source calls these effects small below 80 km
/// (env::dispersion), i.e. for the whole ascent up to hot staging.
const ENTRY_DAY_INDICES: [u32; 2] = [10, 11];

/// NRLMSISE-00 day inputs of the flight (data/entry.yaml) at the liftoff date
/// and time of the ERA5 files.
fn space_weather(flight: u32) -> SpaceWeather {
    let name = format!("flight{flight}");
    let e: serde_yaml::Value = serde_yaml::from_str(&read("data/entry.yaml")).unwrap();
    let v = |k: &str| e["space_weather"][name.as_str()][k]["value"].as_f64().unwrap();
    let (day, _) = msis_day(&name);
    let liftoff = rows("flight_day_profiles.csv", flight)[0][1].clone();
    assert_eq!(liftoff[..10] != day, ENTRY_DAY_INDICES.contains(&flight), "Flight {flight}: liftoff {liftoff}, indices for {day}");
    let (y, m, d) = (liftoff[..4].parse::<i32>().unwrap(), liftoff[5..7].parse().unwrap(), liftoff[8..10].parse().unwrap());
    let n = |a: usize| liftoff[a..a + 2].parse::<f64>().unwrap();
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec: n(11) * 3_600.0 + n(14) * 60.0, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

struct Parts {
    atmosphere: TrueAtmosphere,
    profile: MoistProfile,
    wind: Vec<Era5Level>,
    flag: &'static str,
}

fn parts(flight: u32) -> Parts {
    let x = |c: &[String], i: usize| c[i].parse::<f64>().unwrap();
    let mut prof = rows("flight_day_profiles.csv", flight);
    prof.sort_by(|a, b| (&a[2], -x(a, 3)).partial_cmp(&(&b[2], -x(b, 3))).unwrap());
    let (first, second) = prof.split_at(prof.len() / 2);
    assert!(first.iter().all(|c| c[2] == first[0][2]) && second.iter().all(|c| c[2] == second[0][2]) && first[0][2] < second[0][2]);
    let hour = |t: &str| t[11..13].parse::<u32>().unwrap();
    assert_eq!(hour(&first[0][1]), hour(&first[0][2]), "Flight {flight}: liftoff within the first analysis hour");
    assert_eq!((hour(&first[0][2]) + 1) % 24, hour(&second[0][2]), "Flight {flight}: analyses one hour apart");
    let w = liftoff_weight(&first[0]);
    let air = |h: &[Vec<String>]| -> Vec<ProfileLevel> { h.iter().map(|c| ProfileLevel { p_pa: x(c, 3) * 100.0, zh_m: x(c, 4), t_k: x(c, 5) }).collect() };
    let winds = |h: &[Vec<String>]| -> Vec<Era5Level> { h.iter().map(|c| Era5Level { zh_m: x(c, 4), u: x(c, 6), v: x(c, 7) }).collect() };
    let mixing = |c: &[String]| mixing_ratio_from_specific_humidity(x(c, 8));
    let sfc = rows("flight_day_surface.csv", flight);
    assert!(sfc.len() == 2 && sfc[0][2] == first[0][2] && sfc[1][2] == second[0][2]);
    let low: Vec<Era5Level> = sfc.iter().map(|c| surface_wind_level(x(c, 3), x(c, 6), x(c, 7))).collect();
    let fairing: serde_yaml::Value = serde_yaml::from_str(&read("data/reference/flight_day_soundings/fairing.yaml")).unwrap();
    let f = |k: &str| fairing[k]["value"].as_f64().unwrap();
    let flag = if flight >= 12 { ERA5T_FLAG } else { ERA5_FLAG };
    Parts {
        atmosphere: TrueAtmosphere { cfg: site(space_weather(flight)), density_sigmas: 0.0, rows: Vec::new() },
        profile: MoistProfile {
            profile: FlightProfile { levels: time_blend(&air(first), &air(second), w).unwrap(), band_m: f("band_m"), below_lowest_m: f("below_lowest_m"), flag },
            mixing_ratio: first.iter().zip(second).map(|(a, b)| mixing(a) + w * (mixing(b) - mixing(a))).collect(),
        },
        wind: try_with_surface_wind(era5_time_blend(&low[..1], &low[1..], w)[0], &era5_time_blend(&winds(first), &winds(second), w)).unwrap(),
        flag,
    }
}

fn environment(flight: u32) -> FlightEnvironment {
    let p = parts(flight);
    FlightEnvironment::try_new(p.atmosphere, p.profile, p.wind, p.flag).unwrap()
}

fn starbase(h: f64) -> Geodetic {
    let cfg = site(space_weather(13));
    Geodetic { lat: cfg.glat_deg.to_radians(), lon: cfg.glong_deg.to_radians(), h }
}

/// East, north, up components of an ECI vector at `g`, from the definition of
/// the directions (east = ẑ × up), not from the module's matrix.
fn enu(v_eci: &Vector3<f64>, g: &Geodetic, theta: f64) -> Vector3<f64> {
    let up = Vector3::new(g.lat.cos() * g.lon.cos(), g.lat.cos() * g.lon.sin(), g.lat.sin());
    let east = Vector3::z().cross(&up).normalize();
    let north = up.cross(&east);
    let e = |a: &Vector3<f64>| ecef_to_eci(a, theta).unwrap().dot(v_eci);
    Vector3::new(e(&east), e(&north), e(&up))
}

#[test]
fn c105_flight_environment_joins_the_parts_unchanged() {
    let mut at_ground = Vec::new();
    for f in FLIGHTS {
        let (p, env) = (parts(f), environment(f));
        let mut flags = std::collections::BTreeSet::new();
        for i in 0..=480 {
            let z = 250.0 * f64::from(i);
            let a = env.try_at(z).unwrap();
            assert_eq!(a.air, p.atmosphere.try_at_moist_profile(&p.profile, z).unwrap(), "Flight {f}, z {z}");
            assert_eq!(a.wind, try_flight_day_mean_wind(&p.wind, p.flag, z).unwrap(), "Flight {f}, z {z}");
            assert_eq!(env.try_density(z).unwrap().to_bits(), a.air.density.to_bits());
            flags.insert(a.air.flag);
            flags.insert(a.wind.flag);
        }
        let expected = [p.flag, "NRLMSISE-00", BELOW_ERA5_FLAG, NO_DATA_FLAG].into_iter().collect();
        assert_eq!(flags, expected, "Flight {f}");
        let a = env.try_at(1_000.0).unwrap();
        println!("C105 flight environment: F{f} at 1 km: {:.4} kg/m3, {:.2} K, wind u {:+.1} v {:+.1} m/s", a.air.density, a.air.temperature, a.wind.u, a.wind.v);
        at_ground.push((a.air.density.to_bits(), a.wind.u.to_bits()));
    }
    at_ground.sort_unstable();
    at_ground.dedup();
    assert_eq!(at_ground.len(), FLIGHTS.count(), "every flight has its own air");
}

/// Geometric height of geopotential height `h` (US1976 eq. 18 inverted).
fn geometric(h: f64) -> f64 {
    us1976::R0 * h / (us1976::R0 - h)
}

#[test]
fn c105_pressure_belongs_to_the_profile() {
    let mut driest_law: f64 = 0.0;
    let mut worst: f64 = 0.0;
    for f in FLIGHTS {
        let (p, env) = (parts(f), environment(f));
        let levels = &p.profile.profile.levels;
        let top = levels[levels.len() - 1].zh_m - p.profile.profile.band_m;
        let inside: Vec<_> = levels.iter().filter(|l| l.zh_m < top).collect();
        assert!(inside.len() > 20, "Flight {f}");
        for l in inside {
            let a = env.try_at(geometric(l.zh_m)).unwrap();
            worst = worst.max((a.pressure / l.p_pa - 1.0).abs());
            let dry = a.air.density * us1976::R_STAR * a.air.temperature / us1976::m0();
            driest_law = driest_law.max((dry / l.p_pa - 1.0).abs());
        }
        for z in [86_000.0, 100_000.0, 120_000.0] {
            let a = env.try_at(z).unwrap();
            assert!(a.pressure > 0.0 && a.pressure < 0.4, "Flight {f}: {} Pa at {z} m", a.pressure);
        }
    }
    println!("C105 flight environment: pressure at the levels within {worst:.1e}; dry-air law off by {driest_law:.2e}");
    assert!(worst < 1e-9, "{worst}");
    assert!(driest_law > 5e-3, "{driest_law}");
    // Dry air: the same law as US1976, at its own temperature.
    let a = at_geometric(5_000.0).unwrap();
    assert_eq!(us1976::speed_of_sound(a.temperature).to_bits(), a.speed_of_sound.to_bits());
    assert!((a.density * us1976::R_STAR * a.temperature / us1976::m0() / a.pressure - 1.0).abs() < 1e-14);
}

#[test]
fn c105_air_velocity_is_the_motion_of_an_air_parcel() {
    const DT: f64 = 1.0;
    const LIMIT: f64 = 1e-5;
    let env = environment(13);
    let mut worst: f64 = 0.0;
    for h in [0.0, 1_500.0, 12_000.0, 45_000.0, 100_000.0] {
        for (lat, lon) in [(0.0, 0.0), (0.4532, -1.6955), (-0.9, 2.5), (1.2, -3.0)] {
            let g = Geodetic { lat, lon, h };
            let r_ecef = geodetic_to_ecef(&g).unwrap();
            let up = Vector3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());
            let east = Vector3::z().cross(&up).normalize();
            let north = up.cross(&east);
            let at = env.try_at(h).unwrap();
            let drift = at.wind.u * east + at.wind.v * north;
            let position = |t: f64| ecef_to_eci(&(r_ecef + t * drift), era(JD, t / 86_400.0).unwrap()).unwrap();
            let expected = (position(DT) - position(-DT)) / (2.0 * DT);
            let v = Vector3::new(1_000.0, -2_000.0, 500.0);
            let rel = env.try_relative(&position(0.0), &v, era(JD, 0.0).unwrap(), &Vector3::zeros()).unwrap();
            worst = worst.max((v - rel.velocity_eci - expected).norm());
        }
    }
    println!("C105 flight environment: air velocity against the parcel's motion: {worst:.2e} m/s");
    assert!(worst <= LIMIT, "{worst} m/s");
}

#[test]
fn c105_vehicle_on_the_pad_feels_only_the_wind() {
    let theta = era(JD, 0.3).unwrap();
    for f in FLIGHTS {
        let (env, g) = (environment(f), starbase(20.0));
        let r = ecef_to_eci(&geodetic_to_ecef(&g).unwrap(), theta).unwrap();
        let v = Vector3::new(0.0, 0.0, OMEGA_EARTH).cross(&r);
        let rel = env.try_relative(&r, &v, theta, &Vector3::zeros()).unwrap();
        let wind = rel.at.wind;
        assert!((enu(&rel.velocity_eci, &g, theta) - Vector3::new(-wind.u, -wind.v, 0.0)).norm() < 1e-6, "Flight {f}");
        assert!((rel.position.h - g.h).abs() < 1e-3);
        // Counterexample: air that did not turn with the Earth.
        let still = v - (v - rel.velocity_eci - Vector3::new(0.0, 0.0, OMEGA_EARTH).cross(&r));
        assert!(still.norm() > 400.0, "Flight {f}: {} m/s", still.norm());
    }
}

#[test]
fn c105_wind_sign_and_gust() {
    let theta = era(JD, 0.0).unwrap();
    // The strongest west wind of the flights' profiles, wherever it is.
    let (f, z, u) = FLIGHTS
        .flat_map(|f| parts(f).wind.into_iter().map(move |l| (f, l.zh_m, l.u)))
        .fold((0, 0.0, f64::MIN), |b, x| if x.2 > b.2 { x } else { b });
    assert!(u > 10.0);
    let (env, g) = (environment(f), starbase(z));
    let r = ecef_to_eci(&geodetic_to_ecef(&g).unwrap(), theta).unwrap();
    let ground = Vector3::new(0.0, 0.0, OMEGA_EARTH).cross(&r);
    let east = ground.normalize();
    let speed = 300.0;
    let none = Vector3::zeros();
    let east_bound = env.try_relative(&r, &(ground + speed * east), theta, &none).unwrap().velocity_eci.norm();
    let west_bound = env.try_relative(&r, &(ground - speed * east), theta, &none).unwrap().velocity_eci.norm();
    println!("C105 flight environment: F{f} west wind {u:.1} m/s at {z:.0} m: airspeed east {east_bound:.1}, west {west_bound:.1} m/s at 300 m/s over the ground");
    assert!(east_bound < speed && west_bound > speed);
    let gust = Vector3::new(3.0, -2.0, 1.5);
    let calm = env.try_relative(&r, &ground, theta, &none).unwrap().velocity_eci;
    let gusty = env.try_relative(&r, &ground, theta, &gust).unwrap().velocity_eci;
    assert!((enu(&(calm - gusty), &g, theta) - gust).norm() < 1e-9);
}

#[test]
fn c105_flight_environment_rejects_bad_input() {
    let build = |edit: &dyn Fn(&mut Parts)| {
        let mut p = parts(13);
        edit(&mut p);
        FlightEnvironment::try_new(p.atmosphere, p.profile, p.wind, p.flag)
    };
    assert!(build(&|_| {}).is_ok());
    assert!(build(&|p| p.wind.clear()).is_err());
    assert!(build(&|p| p.wind.reverse()).is_err());
    assert!(build(&|p| p.wind[3].u = f64::NAN).is_err());
    assert!(build(&|p| p.profile.mixing_ratio.truncate(3)).is_err());
    assert!(build(&|p| p.profile.profile.levels[2].t_k = -1.0).is_err());
    assert!(build(&|p| p.atmosphere.cfg.glat_deg = 91.0).is_err());
    let env = environment(13);
    let (r, v, z) = (Vector3::new(6.4e6, 0.0, 1.0e5), Vector3::new(0.0, 465.0, 0.0), Vector3::zeros());
    assert!(env.try_relative(&r, &v, 0.0, &z).is_ok());
    let nan = Vector3::new(f64::NAN, 0.0, 0.0);
    assert!(env.try_relative(&nan, &v, 0.0, &z).is_err());
    assert!(env.try_relative(&r, &nan, 0.0, &z).is_err());
    assert!(env.try_relative(&r, &v, f64::NAN, &z).is_err());
    assert!(env.try_relative(&r, &v, 0.0, &nan).is_err());
    assert!(env.try_relative(&Vector3::zeros(), &v, 0.0, &z).is_err());
    assert!(env.try_at(f64::INFINITY).is_err());
}
