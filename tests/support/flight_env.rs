// One flight's air from the repository's data, shared by the C105 and C112
// tests: ERA5 profile, 10 m wind and model levels above 1 hPa
// blended to the liftoff time
// (data/reference/era5/), fairing (data/reference/flight_day_soundings/) and
// the flight's NRLMSISE-00 day inputs (data/entry.yaml).
#![allow(dead_code)]

#[path = "entry_atm.rs"]
mod entry_atm;
use entry_atm::{day_of_year, msis_day, site};
use starship_core::env::dispersion::TrueAtmosphere;
use starship_core::env::earth::Geodetic;
use starship_core::env::flight::FlightEnvironment;
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::env::sounding::{mixing_ratio_from_specific_humidity, time_blend, FlightProfile, MoistProfile, ProfileLevel};
use starship_core::env::wind::{era5_time_blend, surface_wind_level, try_with_surface_wind, try_with_upper_wind, Era5Level, ERA5T_FLAG, ERA5_FLAG};

/// Flights with an ERA5 profile.
pub const FLIGHTS: std::ops::RangeInclusive<u32> = 7..=14;

pub fn read(p: &str) -> String {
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

/// Flights that enter on the UTC day after liftoff: data/entry.yaml holds their
/// liftoff-day indices apart, as flight<N>_liftoff (D-111).
const ENTER_THE_NEXT_DAY: [u32; 2] = [10, 11];

/// NRLMSISE-00 day inputs of the flight (data/entry.yaml) at the liftoff date
/// and time of the ERA5 files.
pub fn space_weather(flight: u32) -> SpaceWeather {
    let name = format!("flight{flight}{}", if ENTER_THE_NEXT_DAY.contains(&flight) { "_liftoff" } else { "" });
    let e: serde_yaml::Value = serde_yaml::from_str(&read("data/entry.yaml")).unwrap();
    let v = |k: &str| e["space_weather"][name.as_str()][k]["value"].as_f64().unwrap();
    let (day, _) = msis_day(&name);
    let liftoff = rows("flight_day_profiles.csv", flight)[0][1].clone();
    assert_eq!(liftoff[..10], day, "Flight {flight}: indices are not for the liftoff day");
    let (y, m, d) = (liftoff[..4].parse::<i32>().unwrap(), liftoff[5..7].parse().unwrap(), liftoff[8..10].parse().unwrap());
    let n = |a: usize| liftoff[a..a + 2].parse::<f64>().unwrap();
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec: n(11) * 3_600.0 + n(14) * 60.0, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

/// EGM2008 geoid undulation at the pad [m] (NGA grid, tools/c126_terrain.py).
pub fn undulation() -> f64 {
    let j: serde_json::Value = serde_json::from_str(&read("data/reference/c126/glo30_starbase.json")).unwrap();
    j["undulation_at_pad_m"].as_f64().unwrap()
}

pub struct Parts {
    /// The 18 model levels at liftoff, the lowest first: the first lie below 1 hPa.
    pub model_levels: Vec<Era5Level>,
    pub atmosphere: TrueAtmosphere,
    pub profile: MoistProfile,
    pub wind: Vec<Era5Level>,
    pub flag: &'static str,
    pub undulation_m: f64,
}

pub fn parts(flight: u32) -> Parts {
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
    // the lowest model level first; on all 18 the pressure is the same at every hour
    let model = rows("flight_day_model_levels.csv", flight);
    let (early, late) = model.split_at(model.len() / 2);
    assert!(early.len() == 18 && late.len() == 18 && early.iter().zip(late).all(|(a, b)| a[2] == first[0][2] && b[2] == second[0][2] && a[3..5] == b[3..5]));
    let above = |h: &[Vec<String>]| -> Vec<Era5Level> { h.iter().map(|c| Era5Level { zh_m: x(c, 5), u: x(c, 7), v: x(c, 8) }).collect() };
    let fixed = era5_time_blend(&winds(first), &winds(second), w);
    let upper = era5_time_blend(&above(early), &above(late), w);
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
        wind: try_with_surface_wind(era5_time_blend(&low[..1], &low[1..], w)[0], &try_with_upper_wind(&fixed, &upper).unwrap()).unwrap(),
        flag,
        model_levels: upper,
        undulation_m: undulation(),
    }
}

pub fn environment(flight: u32) -> FlightEnvironment {
    let p = parts(flight);
    FlightEnvironment::try_new(p.atmosphere, p.profile, p.wind, p.flag, p.undulation_m).unwrap()
}

/// Points of a flight's wind up to 1 hPa: the 10 m wind and the 37 pressure levels.
const UP_TO_1_HPA: usize = 38;

/// The same air with the wind as it was before ruling 151, 0 above 1 hPa, and a geometric
/// height [m] that is surely below that level.
pub fn environment_to_1_hpa(flight: u32) -> (FlightEnvironment, f64) {
    let p = parts(flight);
    let wind = p.wind[..UP_TO_1_HPA].to_vec();
    // the geometric height is larger than the geopotential one at this latitude
    let joint = wind[UP_TO_1_HPA - 1].zh_m;
    (FlightEnvironment::try_new(p.atmosphere, p.profile, wind, p.flag, p.undulation_m).unwrap(), joint)
}

pub fn starbase(h: f64) -> Geodetic {
    let cfg = site(space_weather(13));
    Geodetic { lat: cfg.glat_deg.to_radians(), lon: cfg.glong_deg.to_radians(), h }
}
