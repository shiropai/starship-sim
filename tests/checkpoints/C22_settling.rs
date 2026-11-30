//! C22 — Low-gravity settling decision (spec §13.3).
//! Pass: the state switches correctly on both sides of the Bond-number
//! threshold, with hysteresis. The threshold is a design parameter; the
//! values here are test inputs.

use starship_core::fluid::settling::{bond_number, Settling, SettlingMonitor};

#[test]
fn c22_bond_number_definition() {
    // Bo = Δρ a L² / σ ; zero or negative acceleration never settles.
    assert_eq!(bond_number(1000.0, 2.0, 0.5, 0.02), 1000.0 * 2.0 * 0.25 / 0.02);
    assert_eq!(bond_number(1000.0, -1.0, 0.5, 0.02), 0.0);
}

#[test]
fn c22_switches_on_both_sides_of_threshold() {
    let thr = 10.0;
    let band = 0.1;
    let mut m = SettlingMonitor::new(thr, band, Settling::Unsettled);
    // Below and inside the band from the unsettled side: stays unsettled.
    for bo in [0.0, 5.0, 9.9, 10.0, 10.9] {
        assert_eq!(m.update(bo), Settling::Unsettled, "Bo = {bo}");
    }
    // Above threshold·(1+band): settles.
    assert_eq!(m.update(11.01), Settling::Settled);
    // Inside the band from the settled side: stays settled (no chatter).
    for bo in [10.5, 10.0, 9.1] {
        assert_eq!(m.update(bo), Settling::Settled, "Bo = {bo}");
    }
    // Below threshold·(1−band): unsettles.
    assert_eq!(m.update(8.99), Settling::Unsettled);
}

#[test]
fn c22_settling_burn_scenario() {
    // A ramped settling acceleration crosses the threshold exactly once.
    let mut m = SettlingMonitor::new(10.0, 0.05, Settling::Unsettled);
    let mut switches = 0;
    let mut last = m.state;
    for i in 0..=1000 {
        let a = 0.002 * i as f64; // m/s², test ramp
        let s = m.update(bond_number(1000.0, a, 0.5, 0.02));
        if s != last {
            switches += 1;
            last = s;
        }
    }
    assert_eq!(switches, 1);
    assert_eq!(m.state, Settling::Settled);
}
