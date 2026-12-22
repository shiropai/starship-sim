// Entry atmosphere set-up shared by the entry tests (Duet D-39, D-39 review 2
// minor fix 1: one copy instead of a copy per test file).
//
// The day inputs are data/entry.yaml space_weather.<flight> (observed F10.7,
// F10.7A and Ap, CelesTrak SW-All, D-39), the day is that flight's structured
// `msis_day` (added by D-97; the f107 note is for people only), the time of day
// is liftoff + the interface t_plus, and the site is Starbase
// (data/vehicle.yaml launch_site). Starbase stands in for the entry site:
// D-39 review 2 ruling, flagged, report only (no sourced entry coordinates).
#![allow(dead_code)]

use starship_core::env::dispersion::{AtmosphereConfig, CvRow, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::nrlmsise00::SpaceWeather;

fn data(path: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../data/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

/// Day of year (1 = 1 January), Gregorian leap rule.
pub fn day_of_year(y: i32, m: u32, d: u32) -> i32 {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    cum[(m - 1) as usize] + d as i32 + i32::from(leap && m > 2)
}

/// The flight's `msis_day` as the ISO string and (year, month, day).
pub fn msis_day(flight: &str) -> (String, (i32, u32, u32)) {
    let e = data("entry.yaml");
    let date = e["space_weather"][flight]["msis_day"].as_str().unwrap_or_else(|| panic!("{flight}: msis_day")).to_string();
    assert_eq!(date.len(), 10, "{flight}: msis_day {date} is not YYYY-MM-DD");
    let ymd = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    (date, ymd)
}

/// NRLMSISE-00 day inputs for the flight's entry interface.
pub fn space_weather(flight: &str) -> SpaceWeather {
    let e = data("entry.yaml");
    let sw = &e["space_weather"][flight];
    let v = |k: &str| sw[k]["value"].as_f64().unwrap();
    let (_, (y, m, d)) = msis_day(flight);
    let t_plus = e["interface_states"][flight]["t_plus"]["value"].as_f64().unwrap();
    let sec = (v("launch_utc_seconds_of_day") + t_plus).rem_euclid(86_400.0);
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

/// The day inputs at the Starbase site (stand-in for the entry site, flagged).
pub fn site(sw: SpaceWeather) -> AtmosphereConfig {
    let v = data("vehicle.yaml");
    let ls = &v["launch_site"];
    AtmosphereConfig {
        space_weather: sw,
        glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(),
        glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap(),
    }
}

/// NASA/TM-2008-215633 Table 3-15 σ(ρ)/ρ rows (data/reference/tm2008_table3_15.yaml).
pub fn density_cv() -> Vec<CvRow> {
    data("reference/tm2008_table3_15.yaml")["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| CvRow { altitude_km: r["altitude_km"].as_f64().unwrap(), cv_percent: r["cv_density_percent"].as_f64().unwrap() })
        .collect()
}

/// Guidance (nominal) and simulation (truth, no density offset) atmospheres
/// for the flight's entry day.
pub fn atmospheres(flight: &str) -> (NominalAtmosphere, TrueAtmosphere) {
    let cfg = site(space_weather(flight));
    (NominalAtmosphere { cfg }, TrueAtmosphere { cfg, density_sigmas: 0.0, rows: density_cv() })
}

/// The nominal atmosphere of Flight 10's entry day, used where a test only
/// needs some valid atmosphere.
pub fn entry_atm() -> NominalAtmosphere {
    NominalAtmosphere { cfg: site(space_weather("flight10")) }
}
