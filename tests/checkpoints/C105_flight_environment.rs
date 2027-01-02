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
//!  7. The vehicle's height is above the ellipsoid, the air's above the geoid:
//!     at ellipsoid height h the air is that of h − N (N = −22.5 m, EGM2008)
//!     bit for bit. Counterexample: N = 0 makes the air at 0 to 12 km denser
//!     by 0.1 % to 0.5 %.
//!  8. Bad profiles, winds, positions and angles are errors.
//!  9. (ruling 151, fixed before the first run of it) For Flights 7–14 the wind up to
//!     1 hPa is that of the pressure levels alone, bit for bit; at every model level
//!     above, its own wind within 1e-9 m/s; from 1 m below 1 hPa to 1 m above it the
//!     wind changes by less than 0.1 m/s; the highest level lies between 74 and 80 km,
//!     and above it the wind is 0 with `NO_DATA_FLAG`. Counterexample: the pressure
//!     levels alone step by more than 10 m/s there on at least one flight. Model levels
//!     that do not rise, leave a gap, end below 1 hPa or are not numbers are errors.
//!  10. (review 2027-01-02-n, limit of ruling 151) For Flights 7–14 the model levels,
//!     taken linearly to the height of 1 hPa, give the wind of that pressure level within
//!     0.5 m/s. Counterexample: with u and v of the model levels exchanged none does.
//! Flight 15 is a held-out flight without a public liftoff time, so it has no
//! ERA5 profile and is not built here.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
#[path = "../support/flight_env.rs"]
mod flight_env;
use flight_env::{environment, parts, starbase, undulation, Parts, FLIGHTS};
use nalgebra::Vector3;
use starship_core::env::earth::{ecef_to_eci, era, geodetic_to_ecef, Geodetic, WGS84_OMEGA};
use starship_core::env::flight::FlightEnvironment;
use starship_core::env::us1976::{self, at_geometric};
use starship_core::env::wind::{try_flight_day_mean_wind, try_with_upper_wind, Era5Level, BELOW_ERA5_FLAG, NO_DATA_FLAG};
use starship_core::gnc::entry::DensityModel;

/// 2026-07-01 0h UT1, any date inside the data's years.
const JD: f64 = 2461222.5;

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
            assert_eq!(a.wind, try_flight_day_mean_wind(&p.wind, p.flag, z, lat()).unwrap(), "Flight {f}, z {z}");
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

/// Points of a profile below the model levels: the 10 m wind and the 37 pressure levels.
const UP_TO_1_HPA: usize = 38;

#[test]
fn c105_model_levels_carry_the_wind_on_above_1_hpa() {
    let speed = |a: &Era5Level, b: &Era5Level| (a.u - b.u).hypot(a.v - b.v);
    let mut steps = Vec::new();
    for f in FLIGHTS {
        let p = parts(f);
        let (below, above) = p.wind.split_at(UP_TO_1_HPA);
        let at = |levels: &[Era5Level], h: f64| {
            let m = try_flight_day_mean_wind(levels, p.flag, unwrapped::geometric_height(h, lat()), lat()).unwrap();
            (Era5Level { zh_m: h, u: m.u, v: m.v }, m.flag)
        };
        let (joint, top) = (below[UP_TO_1_HPA - 1].zh_m, above.last().unwrap().zh_m);
        for k in 0..480 {
            let h = joint * f64::from(k) / 480.0;
            assert_eq!(at(&p.wind, h), at(below, h), "Flight {f} at {h} m'");
        }
        for l in &above[..above.len() - 1] {
            assert!(speed(&at(&p.wind, l.zh_m).0, l) < 1e-9 && at(&p.wind, l.zh_m).1 == p.flag, "Flight {f} at {} m'", l.zh_m);
        }
        let change = |levels: &[Era5Level]| speed(&at(levels, joint - 1.0).0, &at(levels, joint + 1.0).0);
        assert!(change(&p.wind) < 0.1, "Flight {f}: {} m/s in 2 m at 1 hPa", change(&p.wind));
        steps.push(change(below));
        assert!((74e3..80e3).contains(&top) && at(&p.wind, top - 1.0).1 == p.flag);
        assert_eq!(at(&p.wind, top + 1.0), (Era5Level { zh_m: top + 1.0, u: 0.0, v: 0.0 }, NO_DATA_FLAG));
        let fastest = above.iter().map(|l| l.u.hypot(l.v)).fold(0.0, f64::max);
        println!("F{f}: model levels from {:.1} to {:.1} km', wind there up to {fastest:.0} m/s; without them a step of {:.1} m/s at {:.1} km'", above[0].zh_m / 1e3, top / 1e3, change(below), joint / 1e3);
    }
    assert!(steps.iter().any(|s| *s > 10.0), "{steps:?}");
    let l = |zh_m: f64, u: f64| Era5Level { zh_m, u, v: 1.0 };
    let low = [l(0.0, 1.0), l(48e3, 2.0)];
    assert_eq!(try_with_upper_wind(&low, &[l(47e3, 9.0), l(50e3, 3.0), l(70e3, 4.0)]).unwrap(), [low[0], low[1], l(50e3, 3.0), l(70e3, 4.0)]);
    for bad in [&[][..], &[l(49e3, 3.0), l(50e3, 3.0)], &[l(40e3, 3.0), l(47e3, 3.0)], &[l(47e3, 3.0), l(60e3, 3.0), l(50e3, 3.0)], &[l(47e3, 3.0), l(50e3, f64::NAN)], &[l(47e3, 3.0), l(f64::INFINITY, 1.0)]] {
        assert!(try_with_upper_wind(&low, bad).is_err(), "{bad:?}");
    }
    assert!(try_with_upper_wind(&[], &low).is_err() && try_with_upper_wind(&[l(f64::NAN, 1.0)], &low).is_err());
}

#[test]
fn c105_model_levels_and_the_pressure_level_at_1_hpa_are_the_same_wind() {
    for f in FLIGHTS {
        let p = parts(f);
        let (joint, model) = (p.wind[UP_TO_1_HPA - 1], &p.model_levels);
        let k = model.iter().rposition(|l| l.zh_m <= joint.zh_m).unwrap();
        let (a, b) = (model[k], model[k + 1]);
        let w = (joint.zh_m - a.zh_m) / (b.zh_m - a.zh_m);
        let (u, v) = (a.u + w * (b.u - a.u), a.v + w * (b.v - a.v));
        let [off, exchanged] = [(u, v), (v, u)].map(|(u, v)| (u - joint.u).hypot(v - joint.v));
        println!("F{f}: {off:.3} m/s apart at 1 hPa, {exchanged:.1} m/s with u and v exchanged");
        assert!(off < 0.5 && exchanged > 0.5, "Flight {f}: {off} and {exchanged} m/s");
    }
}

/// Geodetic latitude of Starbase [rad] (data/vehicle.yaml), as in the atmosphere
/// model's site.
fn lat() -> f64 {
    let v: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    v["launch_site"]["starbase_latitude"]["value"].as_f64().unwrap().to_radians()
}

/// Height of geopotential height `h` with the gravity of the site (D-112;
/// checked in C105_geopotential_height.rs).
fn geometric(h: f64) -> f64 {
    unwrapped::geometric_height(h, lat())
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
            let at = env.try_at(h - undulation()).unwrap();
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
        let v = Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&r);
        let rel = env.try_relative(&r, &v, theta, &Vector3::zeros()).unwrap();
        let wind = rel.at.wind;
        assert!((enu(&rel.velocity_eci, &g, theta) - Vector3::new(-wind.u, -wind.v, 0.0)).norm() < 1e-6, "Flight {f}");
        assert!((rel.position.h - g.h).abs() < 1e-3);
        // Counterexample: air that did not turn with the Earth.
        let still = v - (v - rel.velocity_eci - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&r));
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
    let (env, g) = (environment(f), starbase(z + undulation()));
    let r = ecef_to_eci(&geodetic_to_ecef(&g).unwrap(), theta).unwrap();
    let ground = Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&r);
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
fn c105_heights_are_taken_from_the_ellipsoid_to_the_geoid() {
    let n = undulation();
    assert!((-22.6..-22.4).contains(&n));
    for f in FLIGHTS {
        let env = environment(f);
        let p = parts(f);
        let flat = FlightEnvironment::try_new(p.atmosphere, p.profile, p.wind, p.flag, 0.0).unwrap();
        for h in [0.0, 3_000.0, 12_000.0] {
            let r = ecef_to_eci(&geodetic_to_ecef(&starbase(h)).unwrap(), 0.0).unwrap();
            let at = |e: &FlightEnvironment| e.try_relative(&r, &Vector3::zeros(), 0.0, &Vector3::zeros()).unwrap();
            let (a, b) = (at(&env), at(&flat));
            assert_eq!(a.at, env.try_at(a.position.h - n).unwrap());
            let denser = b.at.air.density / a.at.air.density - 1.0;
            assert!((1e-3..5e-3).contains(&denser), "Flight {f}, {h} m: {denser}");
        }
    }
}

#[test]
fn c105_flight_environment_rejects_bad_input() {
    let build = |edit: &dyn Fn(&mut Parts)| {
        let mut p = parts(13);
        edit(&mut p);
        FlightEnvironment::try_new(p.atmosphere, p.profile, p.wind, p.flag, p.undulation_m)
    };
    assert!(build(&|_| {}).is_ok());
    assert!(build(&|p| p.wind.clear()).is_err());
    assert!(build(&|p| p.wind.reverse()).is_err());
    assert!(build(&|p| p.wind[3].u = f64::NAN).is_err());
    assert!(build(&|p| p.profile.mixing_ratio.truncate(3)).is_err());
    assert!(build(&|p| p.profile.profile.levels[2].t_k = -1.0).is_err());
    assert!(build(&|p| p.atmosphere.cfg.glat_deg = 91.0).is_err());
    assert!(build(&|p| p.undulation_m = f64::NAN).is_err());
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
