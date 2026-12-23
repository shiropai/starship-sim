//! C83 — Configuration selector in the simulation core (spec §16.7).
//! Pass: a new Sim starts in V3 (code 1; the page shows V3 only, Nicholas
//! 12/4) and reports it in the snapshot; the core can still load the internal
//! Block 2 set (code 0) for calibration and switch back; an unknown id is
//! rejected and leaves the configuration unchanged; the codes match the
//! `configs` section of data/vehicle.yaml (default v3).

use starship_core::{Sim, CONFIG_BLOCK2, CONFIG_V3, SNAPSHOT_LEN};

#[test]
fn c83_default_is_v3_block2_internal() {
    let doc: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    assert_eq!(doc["configs"]["default"].as_str(), Some("v3"));
    let mut sim = Sim::new();
    let mut snap = vec![0.0; SNAPSHOT_LEN];
    sim.try_snapshot_into(&mut snap).unwrap();
    assert_eq!(sim.config(), CONFIG_V3);
    assert_eq!(snap[3], CONFIG_V3 as f64);
    assert!(sim.set_config(CONFIG_BLOCK2));
    sim.try_snapshot_into(&mut snap).unwrap();
    assert_eq!(snap[3], CONFIG_BLOCK2 as f64);
    assert!(!sim.set_config(7));
    assert_eq!(sim.config(), CONFIG_BLOCK2);
    assert!(sim.set_config(CONFIG_V3));
    assert_eq!(sim.config(), CONFIG_V3);
    println!("C83: core default V3 (1); internal Block 2 set (0) loadable; unknown id rejected");
}
