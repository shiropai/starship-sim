//! C105 part 3 (Duet D-39): the planar entry model reads its atmosphere from
//! the caller (core/src/gnc/entry.rs, `*_in` functions) instead of the fixed
//! NRLMSISE day inputs: guidance gets the onboard `NominalAtmosphere`, the
//! simulation the `TrueAtmosphere`, each from its own `SpaceWeather`.
//!
//! Checks:
//! 1. The density the entry model uses is the faired atmosphere of the
//!    configured day, bit for bit, for each flight's entry day; changing the
//!    day inputs changes it above 80 km (counterexample: a model that ignored
//!    the settings would give the same number for every day).
//! 2. Guidance and simulation atmospheres are separate: changing the truth's
//!    settings leaves the guidance answer's bits alone; changing the nominal
//!    day changes the guidance bank angle (counterexample).
//! 3. Each flight day's F10.7, 81-day F10.7 and Ap in data/entry.yaml are
//!    sourced and equal the CelesTrak SW-All rows copied to
//!    data/reference/space_weather/celestrak_sw_rows.csv (MSIS wants the
//!    previous day's F10.7_OBS, the 81-day F10.7_OBS_CENTER81 and the daily
//!    AP_AVG of the entry day; NRLMSISE-00 Fortran header, as cited in
//!    entry.yaml).
//! 4. Bad settings or altitudes are errors, not numbers.
//!
//! The vehicle numbers below are test inputs 【推導】 (only the comparisons
//! between atmospheres matter here); the entry state is Flight 10's
//! interface state from data/entry.yaml interface_states. The site is
//! Starbase (data/vehicle.yaml launch_site), as in C105 part 1.

use starship_core::env::dispersion::{try_faired, AtmosphereConfig, ExtremeRow, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::gnc::entry::{try_density_in, try_guidance_in, try_loads_in, try_predict_in, try_step_in, EntryModel, EntryState};

fn yaml(path: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

fn day_of_year(y: i32, m: u32, d: u32) -> i32 {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    cum[(m - 1) as usize] + d as i32 + i32::from(leap && m > 2)
}

/// Entry date (from the f107 note, "... the day before the entry day
/// YYYY-MM-DD UTC") and the day before it, as ISO strings.
fn entry_dates(e: &serde_yaml::Value, flight: &str) -> (String, (i32, u32, u32)) {
    let note = e["space_weather"][flight]["f107"]["note"].as_str().unwrap();
    let i = note.find("entry day ").expect("f107 note names the entry day") + "entry day ".len();
    let date = note[i..i + 10].to_string();
    let ymd = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    (date, ymd)
}

fn space_weather(flight: &str) -> SpaceWeather {
    let e = yaml("data/entry.yaml");
    let sw = &e["space_weather"][flight];
    let v = |k: &str| sw[k]["value"].as_f64().unwrap();
    let (_, (y, m, d)) = entry_dates(&e, flight);
    let t_plus = e["interface_states"][flight]["t_plus"]["value"].as_f64().unwrap();
    let sec = (v("launch_utc_seconds_of_day") + t_plus).rem_euclid(86_400.0);
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

fn site(sw: SpaceWeather) -> AtmosphereConfig {
    let v = yaml("data/vehicle.yaml");
    let ls = &v["launch_site"];
    AtmosphereConfig {
        space_weather: sw,
        glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(),
        glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap(),
    }
}

fn extremes() -> Vec<ExtremeRow> {
    let y = yaml("data/reference/tm2008_ksc_density_extremes.yaml");
    y["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| ExtremeRow {
            altitude_km: r["altitude_km"].as_f64().unwrap(),
            max_percent: r["max_percent"].as_f64().unwrap(),
            min_percent: r["min_percent"].as_f64().unwrap(),
        })
        .collect()
}

const FLIGHTS: [&str; 4] = ["flight10", "flight11", "flight13", "flight15"];

fn model() -> EntryModel {
    // Test inputs 【推導】: planform 52.1 m × 9 m (vehicle.yaml), the rest of
    // the order of a belly-first entry; not vehicle data.
    EntryModel { mass: 1.0e5, sref: 52.1 * 9.0, cl: 0.6, cd: 1.2, nose_radius: 4.5, wall_enthalpy: 1.0e6, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0 }
}

fn interface_state() -> EntryState {
    let e = yaml("data/entry.yaml");
    let f = &e["interface_states"]["flight10"];
    let alt = e["interface_states"]["interface_altitude"]["value"].as_f64().unwrap();
    EntryState { h: alt, range: 0.0, v: f["speed"]["value"].as_f64().unwrap(), gamma: f["flight_path_angle"]["value"].as_f64().unwrap().to_radians() }
}

#[test]
fn c105_entry_density_comes_from_settings() {
    let mut at_120 = Vec::new();
    for f in FLIGHTS {
        let cfg = site(space_weather(f));
        let nominal = NominalAtmosphere { cfg };
        for h in [50_000.0, 84_000.0, 100_000.0, 120_000.0] {
            let got = try_density_in(h, &nominal).unwrap();
            assert_eq!(got, try_faired(&cfg, h).unwrap().density, "{f} at {h} m");
        }
        at_120.push(try_density_in(120_000.0, &nominal).unwrap());
    }
    println!("density at 120 km by entry day {FLIGHTS:?}: {at_120:?}");
    // Counterexample: every day gives a different density above 80 km.
    for i in 0..at_120.len() {
        for j in i + 1..at_120.len() {
            assert!((at_120[i] - at_120[j]).abs() > 100.0 * f64::EPSILON * at_120[i], "days {i} and {j} give the same density");
        }
    }
    // Below 80 km both are US1976: the day does not matter.
    let a = try_density_in(50_000.0, &NominalAtmosphere { cfg: site(space_weather("flight10")) }).unwrap();
    let b = try_density_in(50_000.0, &NominalAtmosphere { cfg: site(space_weather("flight15")) }).unwrap();
    assert_eq!(a, b);
}

#[test]
fn c105_entry_guidance_and_truth_are_separate() {
    let m = model();
    let s0 = interface_state();
    let h_flip = 40_000.0; // test input: stop the predictor at 40 km
    let nominal = NominalAtmosphere { cfg: site(space_weather("flight10")) };
    // Target: the nominal model's range at cos σ = 0.5, so the bank is inside (0, π/2).
    let target = try_predict_in(&s0, 0.5f64.acos(), &m, h_flip, 1.0, &nominal).unwrap().range;
    let bank = try_guidance_in(&s0, &m, target, h_flip, &nominal).unwrap();
    assert!(bank > 0.0 && bank < std::f64::consts::FRAC_PI_2, "bank {bank}");
    assert!((bank.cos() - 0.5).abs() < 1e-9, "bisection returns cos σ = 0.5: {}", bank.cos());

    // Simulation steps with the truth: a +1σ density changes the step, the
    // guidance answer stays the same bits.
    let rows = extremes();
    let truth0 = TrueAtmosphere { cfg: site(space_weather("flight10")), density_sigmas: 0.0, rows: rows.clone() };
    let truth1 = TrueAtmosphere { cfg: site(space_weather("flight10")), density_sigmas: 1.0, rows };
    let s_low = EntryState { h: 70_000.0, ..s0 };
    let a = try_step_in(&s_low, bank, &m, 1.0, &truth0).unwrap();
    let b = try_step_in(&s_low, bank, &m, 1.0, &truth1).unwrap();
    assert!(b.v < a.v, "denser truth must slow the ship more: {} vs {}", b.v, a.v);
    let (q0, p0) = try_loads_in(&s_low, &m, &truth0).unwrap();
    let (q1, p1) = try_loads_in(&s_low, &m, &truth1).unwrap();
    assert!(q1 > q0 && p1 > p0);
    assert_eq!(try_guidance_in(&s0, &m, target, h_flip, &nominal).unwrap(), bank);

    // Counterexample: another nominal day changes the guidance bank angle.
    let other = NominalAtmosphere { cfg: site(space_weather("flight15")) };
    let bank_other = try_guidance_in(&s0, &m, target, h_flip, &other).unwrap();
    println!("guidance bank: flight 10 day {:.9} deg, flight 15 day {:.9} deg", bank.to_degrees(), bank_other.to_degrees());
    assert_ne!(bank_other, bank);
}

#[test]
fn c105_entry_indices_are_sourced() {
    let e = yaml("data/entry.yaml");
    let csv = std::fs::read_to_string(format!("{}/../data/reference/space_weather/celestrak_sw_rows.csv", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut lines = csv.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
    let rows: Vec<Vec<String>> = lines.map(|l| l.split(',').map(String::from).collect()).collect();
    let row = |date: &str| rows.iter().find(|r| r[0] == date).unwrap_or_else(|| panic!("no CSV row for {date}")).clone();
    for f in FLIGHTS {
        let sw = &e["space_weather"][f];
        for k in ["f107", "f107a", "ap"] {
            assert_eq!(sw[k]["status"].as_str(), Some("sourced"), "{f}.{k}");
            let src: Vec<&str> = sw[k]["sources"].as_sequence().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            assert!(src.contains(&"CELESTRAK_SW"), "{f}.{k} sources {src:?}");
        }
        let (date, (y, m, d)) = entry_dates(&e, f);
        // Day before the entry day.
        let (py, pm, pd) = if d > 1 {
            (y, m, d - 1)
        } else if m > 1 {
            let dim = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
            (y, m - 1, dim[(m - 2) as usize] + u32::from(leap && m - 1 == 2))
        } else {
            (y - 1, 12, 31)
        };
        let prev = format!("{py:04}-{pm:02}-{pd:02}");
        let v = |k: &str| sw[k]["value"].as_f64().unwrap();
        let num = |r: &Vec<String>, c: &str| r[col(c)].parse::<f64>().unwrap();
        assert_eq!(v("f107"), num(&row(&prev), "F10.7_OBS"), "{f}: F10.7 of {prev}");
        assert_eq!(v("f107a"), num(&row(&date), "F10.7_OBS_CENTER81"), "{f}: 81-day F10.7 of {date}");
        assert_eq!(v("ap"), num(&row(&date), "AP_AVG"), "{f}: Ap of {date}");
    }
}

#[test]
fn c105_entry_atmosphere_input_errors() {
    let m = model();
    let s0 = interface_state();
    let good = site(space_weather("flight10"));
    let nominal = NominalAtmosphere { cfg: good };
    assert!(try_density_in(f64::NAN, &nominal).is_err());
    let mut bad_day = good;
    bad_day.space_weather.iyd = 25_400; // day 400
    let bad = NominalAtmosphere { cfg: bad_day };
    assert!(try_density_in(100_000.0, &bad).is_err());
    assert!(try_step_in(&s0, 0.5, &m, 1.0, &bad).is_err());
    assert!(try_loads_in(&s0, &m, &bad).is_err());
    assert!(try_guidance_in(&s0, &m, 1.0e6, 40_000.0, &bad).is_err());
    let mut bad_flux = good;
    bad_flux.space_weather.f107 = f64::NAN;
    assert!(try_predict_in(&s0, 0.5, &m, 40_000.0, 1.0, &NominalAtmosphere { cfg: bad_flux }).is_err());
}
