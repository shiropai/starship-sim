//! C22 — Low-gravity settling decision (spec §13.3).
//! Pass: the state switches correctly on both sides of the Bond-number
//! threshold, with hysteresis. The threshold is a design parameter; the
//! values here are test inputs.

use starship_core::fluid::settling::{try_bond_number, Settling, SettlingMonitor};

#[test]
fn c22_bond_number_definition() {
    // Bo = Δρ a L² / σ ; zero or negative acceleration never settles.
    assert_eq!(try_bond_number(1000.0, 2.0, 0.5, 0.02).unwrap(), 1000.0 * 2.0 * 0.25 / 0.02);
    assert_eq!(try_bond_number(1000.0, -1.0, 0.5, 0.02).unwrap(), 0.0);
}

#[test]
fn c22_switches_on_both_sides_of_threshold() {
    let thr = 10.0;
    let band = 0.1;
    let mut m = SettlingMonitor::try_new(thr, band, Settling::Unsettled).unwrap();
    // Below and inside the band from the unsettled side: stays unsettled.
    for bo in [0.0, 5.0, 9.9, 10.0, 10.9] {
        assert_eq!(m.try_update(bo).unwrap(), Settling::Unsettled, "Bo = {bo}");
    }
    // Above threshold·(1+band): settles.
    assert_eq!(m.try_update(11.01).unwrap(), Settling::Settled);
    // Inside the band from the settled side: stays settled (no chatter).
    for bo in [10.5, 10.0, 9.1] {
        assert_eq!(m.try_update(bo).unwrap(), Settling::Settled, "Bo = {bo}");
    }
    // Below threshold·(1−band): unsettles.
    assert_eq!(m.try_update(8.99).unwrap(), Settling::Unsettled);
}

#[test]
fn c22_settling_burn_scenario() {
    // A ramped settling acceleration crosses the threshold exactly once.
    let mut m = SettlingMonitor::try_new(10.0, 0.05, Settling::Unsettled).unwrap();
    let mut switches = 0;
    let mut last = m.state;
    for i in 0..=1000 {
        let a = 0.002 * i as f64; // m/s², test ramp
        let s = m.try_update(try_bond_number(1000.0, a, 0.5, 0.02).unwrap()).unwrap();
        if s != last {
            switches += 1;
            last = s;
        }
    }
    assert_eq!(switches, 1);
    assert_eq!(m.state, Settling::Settled);
}

#[test]
fn c22_geyser_regime_is_reported_unverified() {
    // Code review 10 R10-2: in the geyser regime (We >= 4) NASA TN D-3789 has
    // no liquid-collection relation; the burn must be listed as
    // "settling not verified" and never treated as settled. Test inputs:
    // a 4.5 m radius LOX tank (9 m diameter), liquid travel and depth of a
    // few metres, LOX specific surface tension 1.15e-5 m3/s2 (13.2 mN/m /
    // 1141 kg/m3, data/fluid_properties.yaml order of magnitude).
    use starship_core::fluid::settling::reorientation::{try_burn_settling, BurnSettling, SettlingLog};
    let (r, x_l, h, beta) = (4.5, 4.0, 2.0, 1.15e-5);
    let mut log = SettlingLog::default();
    for (i, a) in [1e-5, 1e-4, 1e-3, 1e-2].into_iter().enumerate() {
        // Radius-based Bond number Bo = a R^2 / beta.
        let bo = a * r * r / beta;
        let v = try_burn_settling(a, r, bo, x_l, h, beta).unwrap();
        assert!(matches!(v, BurnSettling::Unverified { weber } if weber >= 4.0), "a = {a}: {v:?}");
        assert!(!log.record(&format!("burn {i}"), v), "an unverified burn must not count as settled");
    }
    assert_eq!(log.unverified.len(), 4);
    // Below the critical Bond number nothing reorients; also not settled.
    assert!(!log.record("tiny", try_burn_settling(1e-9, r, 0.5, x_l, h, beta).unwrap()));
    // A small tank at low Weber number settles with a time and is not listed.
    let (r2, a2) = (0.05, 0.01);
    let v2 = try_burn_settling(a2, r2, a2 * r2 * r2 / beta, 0.02, 0.01, beta).unwrap();
    assert!(matches!(v2, BurnSettling::Settled { time } if time > 0.0), "{v2:?}");
    assert!(log.record("small tank", v2));
    assert_eq!(log.unverified.len(), 5);
}
