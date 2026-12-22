//! C127 (Duet D-109): the SP-8072 method-1 module of D-49
//! (core/src/acoustics/eldred.rs) against Starship Super Heavy's measured
//! far-field launch noise (Gee, Pulsipher, Kellison and Hart, Proceedings of
//! ACOUSTICS 2025, paper 126).
//!
//! The stations, the ±4 dB tolerance, the primary (printed eq. 1, 1.0 %) and
//! secondary (0.5 %) efficiency, the geometry and the counterexample were
//! committed before this file (data/reference/c127_starship_noise/README.md,
//! measurements.yaml, inputs.yaml). This file computes the levels; the
//! outcome is reported as it is, pass or miss, and nothing is fitted.
//!
//! Checks:
//! 1. The committed report is what this file computes
//!    (UPDATE_C127_STARSHIP=1 rewrites it).
//! 2. The report's criteria are the pre-registered ones (tolerance, stations,
//!    measured levels, band limits) read from the data files.
//! 3. Counterexample: carrying the predicted 1 km level out with a 1/r law
//!    (−10 log r) misses the 10 km measurement by more than the tolerance,
//!    so a wrong distance decay fails the same criterion.

use serde_json::{json, Value};
use starship_core::acoustics::eldred::{source_distance_diameters, spectrum_at, Exhaust};

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(root(p)).unwrap()).unwrap()
}

fn at<'a>(v: &'a serde_yaml::Value, path: &str) -> &'a serde_yaml::Value {
    path.split('.').fold(v, |v, k| &v[k])
}

fn f(v: &serde_yaml::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v:?}"))
}

struct Setup {
    exhaust: Exhaust,
    ground_db: f64,
    step_m: f64,
    tolerance_db: f64,
    secondary_db: f64,
    bands: Vec<f64>,
}

fn setup() -> Setup {
    let inp = yaml("data/reference/c127_starship_noise/inputs.yaml");
    let veh = yaml("data/vehicle.yaml");
    let n = f(&inp["engine_count"]["value"]) as u32;
    assert_eq!(f64::from(n), f(at(&veh, "super_heavy.engine_count.value")), "engine count");
    let thrust = f(&at(&veh, inp["thrust_per_engine"]["path"].as_str().unwrap())["value"]);
    let d = f(&at(&veh, inp["exit_diameter"]["path"].as_str().unwrap())["value"]);
    let prim = f(&inp["efficiency_primary"]["value"]);
    let sec = f(&inp["efficiency_secondary"]["value"]);
    Setup {
        exhaust: Exhaust { thrust_n: thrust, exit_velocity_m_s: f(&inp["exit_velocity"]["value"]), exit_diameter_m: d, nozzle_count: n },
        ground_db: f(&inp["ground_reflection_db"]["value"]),
        step_m: f(&inp["altitude_step_m"]),
        tolerance_db: f(&inp["tolerance_db"]["value"]),
        secondary_db: 10.0 * (sec / prim).log10(),
        bands: (0..=33).map(|k| 10f64.powf(f64::from(k) / 10.0)).collect(),
    }
}

/// Altitudes of the nozzle exit scanned for one horizontal range: from the
/// lowest at which every band's source is above the ground to the highest at
/// which every band is still at least 20° off the flow axis (fig. 10).
fn scan(s: &Setup, range_m: f64) -> (f64, f64) {
    let de = (f64::from(s.exhaust.nozzle_count)).sqrt() * s.exhaust.exit_diameter_m;
    let x: Vec<f64> = s.bands.iter().map(|&fc| source_distance_diameters(fc * de / s.exhaust.exit_velocity_m_s).unwrap() * de).collect();
    let xmax = x.iter().cloned().fold(f64::MIN, f64::max);
    let xmin = x.iter().cloned().fold(f64::MAX, f64::min);
    let lo = (xmax / s.step_m).ceil() * s.step_m;
    let hi = ((xmin + range_m / 20f64.to_radians().tan()) / s.step_m).floor() * s.step_m;
    assert!(lo < hi, "empty altitude range at {range_m} m");
    (lo, hi)
}

/// Predicted OASPL_max (primary efficiency, with the ground term) and the
/// nozzle-exit altitude where it occurs.
fn max_level(s: &Setup, range_m: f64) -> (f64, f64) {
    let (lo, hi) = scan(s, range_m);
    let mut best = (f64::MIN, lo);
    let steps = ((hi - lo) / s.step_m).round() as usize;
    for i in 0..=steps {
        let h = lo + i as f64 * s.step_m;
        let l = spectrum_at(&s.exhaust, h, range_m, &s.bands).unwrap().oaspl_db + s.ground_db;
        if l > best.0 {
            best = (l, h);
        }
    }
    best
}

/// Measured OASPL_max of the pre-registered station at `range_m`.
fn measured_at(m: &serde_yaml::Value, range_m: f64) -> f64 {
    let st = m["stations"].as_sequence().unwrap().iter().find(|s| f(&s["horizontal_range_m"]) == range_m).unwrap_or_else(|| panic!("no station at {range_m} m"));
    f(&st["oaspl_max_db"])
}

fn r(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

fn report() -> Value {
    let s = setup();
    let m = yaml("data/reference/c127_starship_noise/measurements.yaml");
    let mut stations = Vec::new();
    for st in m["stations"].as_sequence().unwrap() {
        let range = f(&st["horizontal_range_m"]);
        let meas = f(&st["oaspl_max_db"]);
        let (pred, h) = max_level(&s, range);
        let (lo, hi) = scan(&s, range);
        let sec = pred + s.secondary_db;
        stations.push(json!({
            "id": st["id"].as_str().unwrap(),
            "horizontal_range_m": range,
            "flight": f(&st["flight"]),
            "measured_db": meas,
            "primary_1_0_percent": { "predicted_db": r(pred, 2), "difference_db": r(pred - meas, 2), "pass": (pred - meas).abs() <= s.tolerance_db },
            "secondary_0_5_percent": { "predicted_db": r(sec, 2), "difference_db": r(sec - meas, 2), "within_tolerance": (sec - meas).abs() <= s.tolerance_db },
            "nozzle_exit_altitude_at_max_m": h,
            "elevation_of_nozzle_exit_at_max_deg": r(h.atan2(range).to_degrees(), 2),
            "altitude_scan_m": [lo, hi],
        }));
    }
    // Spectrum at 10.5 km at the altitude of the predicted maximum.
    let sp = &m["spectrum"];
    let range = f(&sp["horizontal_range_m"]);
    let (oaspl, h) = max_level(&s, range);
    let spec = spectrum_at(&s.exhaust, h, range, &s.bands).unwrap();
    let peak = spec.bands.iter().cloned().fold(spec.bands[0], |a, b| if b.spl_db > a.spl_db { b } else { a });
    let (flo, fhi) = (f(&sp["peak_band_low_hz"]), f(&sp["peak_band_high_hz"]));
    // Band centres 10^(k/10) carry nominal names 4 … 16 Hz for k = 6 … 12.
    let k = (10.0 * peak.centre_hz.log10()).round();
    let spectrum_pass = (10.0 * flo.log10()).round() <= k && k <= (10.0 * fhi.log10()).round();
    // Counterexample: 1 km prediction carried out with a 1/r law.
    let (p1, _) = max_level(&s, 1000.0);
    let wrong_10km = p1 - 10.0 * (10_000f64 / 1000.0).log10();
    let m10 = measured_at(&m, 10_000.0);
    // Report-only stations, added after the results (D-109 review 1).
    let ro: Vec<Value> = m["report_only_stations"].as_sequence().unwrap().iter().map(|st| {
        let range = f(&st["horizontal_range_m"]);
        let meas = f(&st["oaspl_max_db"]);
        let (pred, h) = max_level(&s, range);
        json!({
            "id": st["id"].as_str().unwrap(),
            "horizontal_range_m": range,
            "measured_db_approximate": meas,
            "primary_1_0_percent": { "predicted_db": r(pred, 2), "difference_db": r(pred - meas, 2) },
            "secondary_0_5_percent": { "predicted_db": r(pred + s.secondary_db, 2), "difference_db": r(pred + s.secondary_db - meas, 2) },
            "nozzle_exit_altitude_at_max_m": h,
            "in_decision": false,
        })
    }).collect();
    json!({
        "_doc": "C127 / Duet D-109: NASA SP-8072 method 1 (core/src/acoustics/eldred.rs, D-49) against Starship Super Heavy far-field OASPL_max (Gee et al., ACOUSTICS 2025 paper 126, p. 5). Criteria pre-registered in data/reference/c127_starship_noise/README.md before this was computed. Pass or miss is reported as it comes out; nothing is fitted. Written by tests/checkpoints/C127_starship_noise.rs (UPDATE_C127_STARSHIP=1).",
        "inputs": {
            "engine_count": s.exhaust.nozzle_count,
            "thrust_per_engine_n": s.exhaust.thrust_n,
            "exit_diameter_m": s.exhaust.exit_diameter_m,
            "exit_diameter_flag": "【類比】 2019 Raptor booster engine",
            "exit_velocity_m_s": s.exhaust.exit_velocity_m_s,
            "exit_velocity_flag": "【推導】 the U Gee et al. assume (p. 5)",
            "ground_reflection_db": s.ground_db,
            "altitude_step_m": s.step_m,
            "bands": "one-third octaves, centres 10^(k/10) Hz, k = 0..33",
            "secondary_minus_primary_db": r(s.secondary_db, 3),
        },
        "tolerance_db": s.tolerance_db,
        "stations": stations,
        "primary_all_pass": stations_pass(&s, &m),
        "report_only_10_5_km": ro,
        "note_after_results": "D-109 review 1: OASPL_max is the maximum 1-s OASPL (paper p. 2). The paper's Flight 5 levels differ by about 3.8 dB between 10 km (125.2 dB, p. 5) and 10.5 km (about 121 dB, p. 2) beyond what distance explains (0.4 dB), as large as the 4 dB tolerance. The model's maximum falls at a vehicle elevation of 36-42 degrees; the paper puts peak emission at 20 degrees (p. 5). Report-only stations are not part of the decision.",
        "spectrum_10_5_km": {
            "measured_peak_band_hz": [flo, fhi],
            "nozzle_exit_altitude_at_max_m": h,
            "predicted_oaspl_max_db": r(oaspl, 2),
            "predicted_peak_band_centre_hz": r(peak.centre_hz, 3),
            "pass": spectrum_pass,
            "bands_db": spec.bands.iter().map(|b| json!([r(b.centre_hz, 3), r(b.spl_db + s.ground_db, 2)])).collect::<Vec<_>>(),
        },
        "counterexample_1_over_r": {
            "predicted_1km_db": r(p1, 2),
            "carried_to_10km_db": r(wrong_10km, 2),
            "measured_10km_db": m10,
            "miss_db": r(wrong_10km - m10, 2),
        },
    })
}

fn stations_pass(s: &Setup, m: &serde_yaml::Value) -> bool {
    m["stations"].as_sequence().unwrap().iter().all(|st| (max_level(s, f(&st["horizontal_range_m"])).0 - f(&st["oaspl_max_db"])).abs() <= s.tolerance_db)
}

#[test]
fn c127_starship_noise_report_is_current() {
    let text = serde_json::to_string_pretty(&report()).unwrap() + "\n";
    let path = root("data/reports/c127_starship_noise.json");
    if std::env::var("UPDATE_C127_STARSHIP").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    println!("{text}");
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "data/reports/c127_starship_noise.json is out of date (UPDATE_C127_STARSHIP=1)");
}

#[test]
fn c127_starship_noise_criteria_are_the_preregistered_ones() {
    let m = yaml("data/reference/c127_starship_noise/measurements.yaml");
    let inp = yaml("data/reference/c127_starship_noise/inputs.yaml");
    assert_eq!(f(&inp["tolerance_db"]["value"]), 4.0);
    assert_eq!(f(&inp["efficiency_primary"]["value"]), 0.01);
    assert_eq!(f(&inp["efficiency_secondary"]["value"]), 0.005);
    let got: Vec<(f64, f64)> = m["stations"].as_sequence().unwrap().iter().map(|s| (f(&s["horizontal_range_m"]), f(&s["oaspl_max_db"]))).collect();
    assert_eq!(got, vec![(1000.0, 145.7), (5000.0, 131.5), (10000.0, 125.2)]);
    assert_eq!((f(&m["spectrum"]["peak_band_low_hz"]), f(&m["spectrum"]["peak_band_high_hz"])), (4.0, 16.0));
    // Printed eq. (1) is 1.0 % of the mechanical power; 0.5 % is 3.01 dB lower.
    let s = setup();
    assert!((s.secondary_db + 3.0103).abs() < 1e-3);
    let w = starship_core::acoustics::eldred::overall_power_w(&s.exhaust).unwrap();
    let mech = 0.5 * f64::from(s.exhaust.nozzle_count) * s.exhaust.thrust_n * s.exhaust.exit_velocity_m_s;
    assert!((w / mech - 0.01).abs() < 1e-12, "eq. (1) is {} of the mechanical power", w / mech);
}

#[test]
fn c127_wrong_distance_decay_fails() {
    let s = setup();
    let (p1, _) = max_level(&s, 1000.0);
    let wrong = p1 - 10.0 * 10f64.log10();
    let m10 = measured_at(&yaml("data/reference/c127_starship_noise/measurements.yaml"), 10_000.0);
    assert!((wrong - m10).abs() > s.tolerance_db, "a 1/r decay from the 1 km prediction gives {wrong} dB at 10 km");
}
