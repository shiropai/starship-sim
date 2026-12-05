//! C80 — Propellant settling from NASA Lewis drop-tower data (spec §16.3).
//! Pass: core::fluid::settling::reorientation reproduces NASA TN D-3789
//! (Salzman & Masica 1967) eq. (1) a_L = 3.8 V0²/R and eq. (2)
//! V0 = 0.48 (aR)^½ [1 − (0.84/Bo)^(Bo/4.7)] against an independent
//! evaluation; V0 → 0 at the critical Bond number 0.84 and → 0.48 (aR)^½ for
//! large Bo; the critical Bond number equals the vehicle.yaml settling
//! threshold (TN D-2267 analog); a geyser case (We ≥ 4) gives no collection
//! time instead of an invented one; the settle time decreases with
//! acceleration. Tank radius, fill depth and leading-edge travel are test
//! inputs; liquid-oxygen density and surface tension come from
//! data/fluid_properties.yaml.

use starship_core::fluid::settling::bond_number;
use starship_core::fluid::settling::reorientation::{leading_edge_accel, settle_time, ullage_velocity, weber, BO_CRIT};

fn y(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}

#[test]
fn c80_tn_d3789_relations() {
    let v = y("vehicle.yaml");
    assert_eq!(v["sim"]["settling_bond_threshold"]["value"].as_f64(), Some(BO_CRIT));
    let f = y("fluid_properties.yaml");
    let o = |k: &str| f["oxygen"][k]["value"].as_f64().unwrap();
    let (rho, sigma) = (o("liquid_density"), o("surface_tension"));
    let drho = rho - o("vapor_density");
    let beta = sigma / rho;
    let r = 4.5; // m, test input (9 m tank)
    // Independent evaluation of eqs. (1)-(2).
    let mut worst = 0.0f64;
    for a in [1e-6, 1e-5, 1e-4, 1e-3] {
        let bo = bond_number(drho, a, r, sigma);
        let v0 = 0.48 * (a * r).powf(0.5) * (1.0 - (0.84 / bo).powf(bo / 4.7));
        worst = worst.max((ullage_velocity(a, r, bo) - v0).abs() / v0);
        worst = worst.max((leading_edge_accel(v0, r) - 3.8 * v0 * v0 / r).abs() / (3.8 * v0 * v0 / r));
    }
    assert!(worst < 1e-12);
    // Limits of eq. (2).
    assert_eq!(ullage_velocity(1e-3, r, BO_CRIT), 0.0);
    assert!(ullage_velocity(1e-3, r, 0.8401) < 1e-3 * 0.48 * (1e-3f64 * r).sqrt());
    let big = ullage_velocity(1e-3, r, 1e4);
    assert!((big / (0.48 * (1e-3f64 * r).sqrt()) - 1.0).abs() < 1e-12);
    // A 9 m LOX tank: report regimes and times for a 2 m leading-edge travel and 1 m depth.
    let mut last = f64::INFINITY;
    for a in [1e-5, 1e-4, 1e-3, 1e-2] {
        let bo = bond_number(drho, a, r, sigma);
        let v0 = ullage_velocity(a, r, bo);
        let we = weber(leading_edge_accel(v0, r), 2.0, r, beta);
        let t = settle_time(a, r, bo, 2.0, 1.0, beta);
        println!("C80: a {a:e} m/s²: Bo {bo:.3e}, V0 {v0:.3e} m/s, We {we:.3e} → settle time {:?}", t);
        if let Some(t) = t {
            assert!(t < last, "settle time must fall with acceleration");
            last = t;
        } else {
            assert!(we >= 4.0, "None only for geysering");
        }
    }
    // Geyser regime gives no collection time.
    assert!(settle_time(1e-3, 0.05, 1e4, 0.5, 0.1, 1e-9).is_none());

    // C95 (external audit §4.2 item 1, verification #23): every acceleration
    // above lies in the geyser regime, so the monotonicity check never ran.
    // Below the geyser limit (We < 4) and above the critical Bond number the
    // same tank has a collection time; there it must fall with acceleration,
    // and the check must actually run (at least three points).
    let mut checked = 0;
    let mut last = f64::INFINITY;
    for a in [1.0e-6, 1.5e-6, 2.0e-6, 2.5e-6] {
        let bo = bond_number(drho, a, r, sigma);
        let v0 = ullage_velocity(a, r, bo);
        let we = weber(leading_edge_accel(v0, r), 2.0, r, beta);
        let t = settle_time(a, r, bo, 2.0, 1.0, beta);
        println!("C80 (C95): a {a:e} m/s²: Bo {bo:.3}, We {we:.3} → settle time {t:?}");
        assert!(bo > BO_CRIT && we < 4.0, "test point must lie in the non-geyser regime");
        let t = t.expect("non-geyser point must have a collection time");
        assert!(t < last, "settle time must fall with acceleration");
        last = t;
        checked += 1;
    }
    assert!(checked >= 3);
}
