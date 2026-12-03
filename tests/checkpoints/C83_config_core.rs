//! C83 — Configuration selector in the simulation core (spec §16.7).
//! Pass: a new Sim starts in V2 (Block 2, code 0) and reports it in the
//! snapshot; set_config switches to V3 (code 1) and back; an unknown id is
//! rejected and leaves the configuration unchanged; the codes match the
//! `configs` section of data/vehicle.yaml (default block2).

use starship_core::{Sim, CONFIG_BLOCK2, CONFIG_V3, SNAPSHOT_LEN};

#[test]
fn c83_default_is_v2_and_switches() {
    let doc: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    assert_eq!(doc["configs"]["default"].as_str(), Some("block2"));
    let mut sim = Sim::new();
    let mut snap = vec![0.0; SNAPSHOT_LEN];
    sim.snapshot_into(&mut snap);
    assert_eq!(sim.config(), CONFIG_BLOCK2);
    assert_eq!(snap[3], CONFIG_BLOCK2 as f64);
    assert!(sim.set_config(CONFIG_V3));
    sim.snapshot_into(&mut snap);
    assert_eq!(snap[3], CONFIG_V3 as f64);
    assert!(!sim.set_config(7));
    assert_eq!(sim.config(), CONFIG_V3);
    assert!(sim.set_config(CONFIG_BLOCK2));
    assert_eq!(sim.config(), CONFIG_BLOCK2);
    println!("C83: core default V2 (0), V3 (1) selectable, unknown id rejected");
}
