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

#[path = "../support/c95_checks.rs"]
mod c95_checks;
use starship_core::fluid::settling::try_bond_number;
use starship_core::fluid::settling::reorientation::{try_leading_edge_accel, try_settle_time, try_ullage_velocity, try_weber, BO_CRIT};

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
        let bo = try_bond_number(drho, a, r, sigma).unwrap();
        let v0 = 0.48 * (a * r).powf(0.5) * (1.0 - (0.84 / bo).powf(bo / 4.7));
        worst = worst.max((try_ullage_velocity(a, r, bo).unwrap() - v0).abs() / v0);
        worst = worst.max((try_leading_edge_accel(v0, r).unwrap() - 3.8 * v0 * v0 / r).abs() / (3.8 * v0 * v0 / r));
    }
    assert!(worst < 1e-12);
    // Limits of eq. (2).
    assert_eq!(try_ullage_velocity(1e-3, r, BO_CRIT).unwrap(), 0.0);
    assert!(try_ullage_velocity(1e-3, r, 0.8401).unwrap() < 1e-3 * 0.48 * (1e-3f64 * r).sqrt());
    let big = try_ullage_velocity(1e-3, r, 1e4).unwrap();
    assert!((big / (0.48 * (1e-3f64 * r).sqrt()) - 1.0).abs() < 1e-12);
    // A 9 m LOX tank, 2 m leading-edge travel and 1 m depth: at these
    // accelerations every case geysers (We ≥ 4), so there is no collection
    // time; the monotonicity check is the non-geyser block below (re-audit #27).
    for a in [1e-5, 1e-4, 1e-3, 1e-2] {
        let bo = try_bond_number(drho, a, r, sigma).unwrap();
        let v0 = try_ullage_velocity(a, r, bo).unwrap();
        let we = try_weber(try_leading_edge_accel(v0, r).unwrap(), 2.0, r, beta).unwrap();
        println!("C80: a {a:e} m/s²: Bo {bo:.3e}, V0 {v0:.3e} m/s, We {we:.3e} (geyser)");
        assert!(we >= 4.0);
        assert!(try_settle_time(a, r, bo, 2.0, 1.0, beta).unwrap().is_none());
    }
    // Geyser regime gives no collection time.
    assert!(try_settle_time(1e-3, 0.05, 1e4, 0.5, 0.1, 1e-9).unwrap().is_none());

    // C95 (external audit §4.2 item 1, verification #23): every acceleration
    // above lies in the geyser regime, so the monotonicity check never ran.
    // Below the geyser limit (We < 4) and above the critical Bond number the
    // same tank has a collection time; there it must fall with acceleration,
    // and the check must actually run (at least three points).
    let accels = [1.0e-6, 1.5e-6, 2.0e-6, 2.5e-6];
    for &a in &accels {
        let bo = try_bond_number(drho, a, r, sigma).unwrap();
        let v0 = try_ullage_velocity(a, r, bo).unwrap();
        let we = try_weber(try_leading_edge_accel(v0, r).unwrap(), 2.0, r, beta).unwrap();
        println!("C80 (C95): a {a:e} m/s²: Bo {bo:.3}, We {we:.3} → settle time {:?}", try_settle_time(a, r, bo, 2.0, 1.0, beta).unwrap());
        assert!(bo > BO_CRIT && we < 4.0, "test point must lie in the non-geyser regime");
    }
    // Shared check (C95 feeds it a reversed implementation and expects a failure).
    let n = c95_checks::check_settle_monotone(&accels, |a| try_settle_time(a, r, try_bond_number(drho, a, r, sigma).unwrap(), 2.0, 1.0, beta).unwrap()).unwrap();
    assert!(n >= 3);
}
