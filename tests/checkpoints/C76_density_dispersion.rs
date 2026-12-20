//! C76 part 5 — density dispersion for the entry Monte Carlo.
//! Pass: (1) data/reference/tm2008_ksc_density_extremes.yaml holds the 17 KSC
//! rows of TM-2008-215633 Table 3-14 (0–90 km), sorted, with max ≥ 0 ≥ min;
//! (2) env::dispersion::sigma_rel equals max(|max|, |min|)/3 % at every row
//! and is linear between rows; (3) outside 0–90 km it returns None (no
//! extrapolation); (4) at 12.8 km it reproduces the σρ/ρ = 2.8 % used for the
//! dynamic-pressure budget of review 13 R13-1 (sensors.yaml), within 0.05 %.

use starship_core::env::dispersion::{sigma_rel, ExtremeRow};

fn rows() -> Vec<ExtremeRow> {
    let p = format!("{}/../data/reference/tm2008_ksc_density_extremes.yaml", env!("CARGO_MANIFEST_DIR"));
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert_eq!(d["table"].as_str(), Some("3-14"));
    d["rows"]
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

#[test]
fn c76_density_dispersion_table_and_interpolation() {
    let r = rows();
    assert_eq!(r.len(), 17);
    assert_eq!(r[0].altitude_km, 0.0);
    assert_eq!(r[16].altitude_km, 90.0);
    for w in r.windows(2) {
        assert!(w[1].altitude_km > w[0].altitude_km);
    }
    for x in &r {
        assert!(x.max_percent >= 0.0 && x.min_percent <= 0.0);
        let s = sigma_rel(&r, x.altitude_km).unwrap();
        // 自我驗證，待 Table 3-15 取代 (D-30 review 1, problem 2): this compares
        // sigma_rel with the same max(|max|, |min|)/3 conversion it is built
        // from; TM-2008-215633 Table 3-15 gives σ(ρ)/ρ directly.
        assert!((s - x.max_percent.abs().max(x.min_percent.abs()) / 300.0).abs() < 1e-15);
    }
    for w in r.windows(2) {
        let mid = 0.5 * (w[0].altitude_km + w[1].altitude_km);
        let expect = 0.5 * (sigma_rel(&r, w[0].altitude_km).unwrap() + sigma_rel(&r, w[1].altitude_km).unwrap());
        assert!((sigma_rel(&r, mid).unwrap() - expect).abs() < 1e-15);
    }
    assert!(sigma_rel(&r, -0.1).is_none() && sigma_rel(&r, 90.1).is_none());
    let peak = r.iter().map(|x| sigma_rel(&r, x.altitude_km).unwrap()).fold(0.0, f64::max);
    println!("C76: KSC density sigma 1.07–{:.2} % (0–90 km)", peak * 100.0);

    let s: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/sensors.yaml", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    let q = s["sensors"].as_sequence().unwrap().iter().find(|x| x["id"].as_str() == Some("ss_dynamic_pressure")).unwrap();
    let used = q["bias_budget"]["sigma_rho_rel"]["value"].as_f64().unwrap();
    // C94: the budget is evaluated at the Flight 7 max-q altitude (webcast).
    let z_km = q["bias_budget"]["max_q_altitude"]["value"].as_f64().unwrap() / 1000.0;
    assert!((sigma_rel(&r, z_km).unwrap() - used).abs() < 5e-4);
}
