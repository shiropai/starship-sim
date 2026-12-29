//! C76 part 5 — density dispersion for the entry Monte Carlo.
//! Pass: (1) data/reference/tm2008_table3_15.yaml holds the 91 KSC rows of
//! TM-2008-215633 Table 3-15 (0–90 km, 1 km steps, σ(ρ)/ρ ≥ 0), with its
//! pages and two transcription checks; (2) env::dispersion::sigma_rel equals
//! the transcribed σ(ρ)/ρ at every row (the table gives it directly; Duet
//! D-82, D-30 review 1 problem 2) and is linear between rows; (3) outside
//! 0–90 km it returns None (no extrapolation); (4) at the max-q altitude of
//! the dynamic-pressure budget of review 13 R13-1 (sensors.yaml
//! ss_dynamic_pressure.bias_budget) it reproduces the σρ/ρ used there, within
//! 0.05 %. Counterexample: the earlier conversion of the Table 3-14 extremes,
//! max(|max|, |min|)/3, differs from Table 3-15 and is rejected.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::dispersion::{sigma_rel, CvRow};

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}

fn rows() -> Vec<CvRow> {
    let d = yaml("data/reference/tm2008_table3_15.yaml");
    assert_eq!(d["table"].as_str(), Some("3-15"));
    d["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| CvRow { altitude_km: r["altitude_km"].as_f64().unwrap(), cv_percent: r["cv_density_percent"].as_f64().unwrap() })
        .collect()
}

/// The conversion used before D-82: one third of the larger Table 3-14
/// extreme (data/reference/tm2008_ksc_density_extremes.yaml), linear between
/// its rows. Kept only as the counterexample.
fn table_3_14_conversion(h: f64) -> f64 {
    let d = yaml("data/reference/tm2008_ksc_density_extremes.yaml");
    let t: Vec<(f64, f64)> = d["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| (r["altitude_km"].as_f64().unwrap(), r["max_percent"].as_f64().unwrap().abs().max(r["min_percent"].as_f64().unwrap().abs()) / 300.0))
        .collect();
    let w = t.windows(2).find(|w| h <= w[1].0).unwrap();
    w[0].1 + (h - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1)
}

#[test]
fn c76_density_dispersion_table_and_interpolation() {
    let d = yaml("data/reference/tm2008_table3_15.yaml");
    assert_eq!(d["pages"]["0-45"]["report"].as_str(), Some("3-18"));
    assert_eq!(d["pages"]["46-90"]["report"].as_str(), Some("3-19"));
    assert_eq!(d["transcription_checks"].as_sequence().unwrap().len(), 3);
    let r = rows();
    assert_eq!(r.len(), 91);
    for (k, x) in r.iter().enumerate() {
        assert_eq!(x.altitude_km, k as f64);
        assert!(x.cv_percent >= 0.0);
        // (2) equal to the transcribed value at every row (1e-15: the
        // division by 100 is the only operation).
        assert!((sigma_rel(&r, x.altitude_km).unwrap() - x.cv_percent / 100.0).abs() < 1e-15, "{} km", x.altitude_km);
    }
    for w in r.windows(2) {
        let mid = 0.5 * (w[0].altitude_km + w[1].altitude_km);
        let expect = 0.5 * (w[0].cv_percent + w[1].cv_percent) / 100.0;
        assert!((sigma_rel(&r, mid).unwrap() - expect).abs() < 1e-15);
    }
    // (3)
    assert!(sigma_rel(&r, -0.1).is_none() && sigma_rel(&r, 90.1).is_none());
    let peak = r.iter().map(|x| x.cv_percent).fold(0.0, f64::max);
    println!("C76: KSC density sigma (Table 3-15) {:.2}–{:.2} % (0–90 km)", r.iter().map(|x| x.cv_percent).fold(f64::MAX, f64::min), peak);

    // Counterexample: the Table 3-14 conversion is not Table 3-15. At 10 km
    // it gives 6.8 / 3 = 2.27 % against the table's 1.62 % (more than 50
    // times the 0.005 % print rounding of Table 3-15).
    let old = table_3_14_conversion(10.0);
    assert!((old - sigma_rel(&r, 10.0).unwrap()).abs() > 50.0 * 0.00005, "the Table 3-14 conversion should differ at 10 km");
    let mut worse = 0;
    for h in [0.0, 4.0, 8.0, 10.0, 12.0, 16.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0] {
        if (table_3_14_conversion(h) - sigma_rel(&r, h).unwrap()).abs() > 0.00005 {
            worse += 1;
        }
    }
    assert!(worse > 0);

    // (4) The R13-1 budget is evaluated at the Flight 7 max-q altitude (C94).
    let s = yaml("data/sensors.yaml");
    let q = s["sensors"].as_sequence().unwrap().iter().find(|x| x["id"].as_str() == Some("ss_dynamic_pressure")).unwrap();
    let used = q["bias_budget"]["sigma_rho_rel"]["value"].as_f64().unwrap();
    let z_km = q["bias_budget"]["max_q_altitude"]["value"].as_f64().unwrap() / 1000.0;
    assert!((sigma_rel(&r, z_km).unwrap() - used).abs() < 5e-4, "budget sigma_rho_rel {used} vs Table 3-15 at {z_km} km");
    // and not the Table 3-14 conversion there.
    assert!((table_3_14_conversion(z_km) - used).abs() >= 5e-4);
}
