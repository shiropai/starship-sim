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
//!    sourced from GFZ and equal the GFZ rows copied to
//!    data/reference/space_weather/gfz/kp_ap_f107_rows_d111.csv (D-111): MSIS
//!    wants the previous day's observed F10.7, the 81-day mean observed F10.7
//!    centred on the entry day (here every one of the 81 days is observed;
//!    compared to the value's one printed decimal) and the daily Ap of the
//!    entry day (NRLMSISE-00 Fortran header, as cited in entry.yaml).
//! 4. Bad settings or altitudes are errors, not numbers.
//!
//! The vehicle numbers below are test inputs 【推導】 (only the comparisons
//! between atmospheres matter here); the entry state is Flight 10's
//! interface state from data/entry.yaml interface_states. The site is
//! Starbase (data/vehicle.yaml launch_site), as in C105 part 1.

#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_atm::{density_cv, msis_day, site, space_weather};
use starship_core::env::dispersion::{try_faired, NominalAtmosphere, TrueAtmosphere};
use starship_core::gnc::entry::{try_density, try_guidance, try_loads, try_predict, try_step, EntryModel, EntryState};

fn yaml(path: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

const FLIGHTS: [&str; 4] = ["flight10", "flight11", "flight13", "flight15"];

fn model() -> EntryModel {
    // Test inputs 【推導】: planform 52.1 m × 9 m (vehicle.yaml), the rest of
    // the order of a belly-first entry; not vehicle data.
    EntryModel { mass: 1.0e5, sref: 52.1 * 9.0, cl: 0.6, cd: 1.2, nose_radius: 4.5, wall_enthalpy: 1.0e6, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal: 0.0 }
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
            let got = try_density(h, &nominal).unwrap();
            assert_eq!(got, try_faired(&cfg, h).unwrap().density, "{f} at {h} m");
        }
        at_120.push(try_density(120_000.0, &nominal).unwrap());
    }
    println!("density at 120 km by entry day {FLIGHTS:?}: {at_120:?}");
    // Counterexample: every day gives a different density above 80 km.
    for i in 0..at_120.len() {
        for j in i + 1..at_120.len() {
            assert!((at_120[i] - at_120[j]).abs() > 100.0 * f64::EPSILON * at_120[i], "days {i} and {j} give the same density");
        }
    }
    // Below 80 km both are US1976: the day does not matter.
    let a = try_density(50_000.0, &NominalAtmosphere { cfg: site(space_weather("flight10")) }).unwrap();
    let b = try_density(50_000.0, &NominalAtmosphere { cfg: site(space_weather("flight15")) }).unwrap();
    assert_eq!(a, b);
}

#[test]
fn c105_entry_guidance_and_truth_are_separate() {
    let m = model();
    let s0 = interface_state();
    let h_flip = 40_000.0; // test input: stop the predictor at 40 km
    let nominal = NominalAtmosphere { cfg: site(space_weather("flight10")) };
    // Target: the nominal model's range at cos σ = 0.5, so the bank is inside (0, π/2).
    let target = try_predict(&s0, 0.5f64.acos(), &m, h_flip, 1.0, &nominal).unwrap().range;
    let bank = try_guidance(&s0, &m, target, h_flip, &nominal).unwrap();
    assert!(bank > 0.0 && bank < std::f64::consts::FRAC_PI_2, "bank {bank}");
    assert!((bank.cos() - 0.5).abs() < 1e-9, "bisection returns cos σ = 0.5: {}", bank.cos());

    // Simulation steps with the truth: a +1σ density changes the step, the
    // guidance answer stays the same bits.
    let rows = density_cv();
    let truth0 = TrueAtmosphere { cfg: site(space_weather("flight10")), density_sigmas: 0.0, rows: rows.clone() };
    let truth1 = TrueAtmosphere { cfg: site(space_weather("flight10")), density_sigmas: 1.0, rows };
    let s_low = EntryState { h: 70_000.0, ..s0 };
    let a = try_step(&s_low, bank, &m, 1.0, &truth0).unwrap();
    let b = try_step(&s_low, bank, &m, 1.0, &truth1).unwrap();
    assert!(b.v < a.v, "denser truth must slow the ship more: {} vs {}", b.v, a.v);
    let (q0, p0) = try_loads(&s_low, &m, &truth0).unwrap();
    let (q1, p1) = try_loads(&s_low, &m, &truth1).unwrap();
    assert!(q1 > q0 && p1 > p0);
    assert_eq!(try_guidance(&s0, &m, target, h_flip, &nominal).unwrap(), bank);

    // Counterexample: another nominal day changes the guidance bank angle.
    let other = NominalAtmosphere { cfg: site(space_weather("flight15")) };
    let bank_other = try_guidance(&s0, &m, target, h_flip, &other).unwrap();
    println!("guidance bank: flight 10 day {:.9} deg, flight 15 day {:.9} deg", bank.to_degrees(), bank_other.to_degrees());
    assert_ne!(bank_other, bank);
}

/// GFZ rows (D-111) by date: (observed F10.7, daily Ap).
fn gfz_rows() -> std::collections::BTreeMap<String, (f64, f64)> {
    let csv = std::fs::read_to_string(format!("{}/../data/reference/space_weather/gfz/kp_ap_f107_rows_d111.csv", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut lines = csv.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
    lines
        .map(|l| {
            let r: Vec<&str> = l.split(',').collect();
            (r[col("date")].to_string(), (r[col("F107obs")].parse().unwrap(), r[col("Ap")].parse().unwrap()))
        })
        .collect()
}

/// Calendar date `n` days after `(y, m, d)` (proleptic Gregorian; Hinnant's
/// civil_from_days), as "YYYY-MM-DD".
fn shift(y: i32, m: u32, d: u32, n: i64) -> String {
    let (yy, mm) = (if m <= 2 { i64::from(y) - 1 } else { i64::from(y) }, i64::from(m));
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (if mm > 2 { mm - 3 } else { mm + 9 }) + 2) / 5 + i64::from(d) - 1;
    let z = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468 + n + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = yoe + era * 400 + i64::from(mm <= 2);
    format!("{yy:04}-{mm:02}-{dd:02}")
}

#[test]
fn c105_entry_indices_are_sourced() {
    let e = yaml("data/entry.yaml");
    let g = gfz_rows();
    let row = |date: &str| *g.get(date).unwrap_or_else(|| panic!("no GFZ row for {date}"));
    for f in FLIGHTS {
        let sw = &e["space_weather"][f];
        for k in ["f107", "f107a", "ap"] {
            assert_eq!(sw[k]["status"].as_str(), Some("sourced"), "{f}.{k}");
            let src: Vec<&str> = sw[k]["sources"].as_sequence().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            assert!(src.contains(&"GFZ_KP_AP_F107"), "{f}.{k} sources {src:?}");
        }
        let (date, (y, m, d)) = msis_day(f);
        let prev = shift(y, m, d, -1);
        let v = |k: &str| sw[k]["value"].as_f64().unwrap();
        assert_eq!(v("f107"), row(&prev).0, "{f}: F10.7 of {prev}");
        let window: Vec<f64> = (-40..=40).map(|n| row(&shift(y, m, d, n)).0).collect();
        assert!(window.iter().all(|x| *x > 0.0), "{f}: a day of the window has no observed F10.7");
        let mean = window.iter().sum::<f64>() / 81.0;
        assert_eq!(v("f107a"), (mean * 10.0).round() / 10.0, "{f}: 81-day observed F10.7 centred on {date}");
        assert_eq!(v("ap"), row(&date).1, "{f}: Ap of {date}");
    }
}

#[test]
fn c105_entry_atmosphere_input_errors() {
    let m = model();
    let s0 = interface_state();
    let good = site(space_weather("flight10"));
    let nominal = NominalAtmosphere { cfg: good };
    assert!(try_density(f64::NAN, &nominal).is_err());
    let mut bad_day = good;
    bad_day.space_weather.iyd = 25_400; // day 400
    let bad = NominalAtmosphere { cfg: bad_day };
    assert!(try_density(100_000.0, &bad).is_err());
    assert!(try_step(&s0, 0.5, &m, 1.0, &bad).is_err());
    assert!(try_loads(&s0, &m, &bad).is_err());
    assert!(try_guidance(&s0, &m, 1.0e6, 40_000.0, &bad).is_err());
    let mut bad_flux = good;
    bad_flux.space_weather.f107 = f64::NAN;
    assert!(try_predict(&s0, 0.5, &m, 40_000.0, 1.0, &NominalAtmosphere { cfg: bad_flux }).is_err());
}
