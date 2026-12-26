//! C01 — Build: Rust core compiles and its test harness runs (spec §13.3).
//! Pass criterion: `cargo test` green. This file also checks the fixed-step
//! clock, which C02 relies on.

use starship_core::{Sim, PHYSICS_DT, SNAPSHOT_LEN};

#[test]
fn c01_core_builds_and_clock_advances() {
    let mut sim = Sim::new();
    assert_eq!(sim.time(), 0.0);
    sim.try_step(1000).unwrap();
    assert!((sim.time() - 1000.0 * PHYSICS_DT).abs() < 1e-12);

    let mut buf = vec![0.0; SNAPSHOT_LEN];
    sim.try_snapshot_into(&mut buf).unwrap();
    assert_eq!(buf[0], 4.0, "snapshot version (v3 adds the booster flight, C112)");
    assert_eq!(buf[1], sim.time());
    assert_eq!(buf[2], 1000.0);
    assert_eq!(buf[3], 1.0, "default configuration V3 (C83, Nicholas 12/4)");
}
