//! C107 (part 1) — Shuttle flight-derived rarefied bridging (spec §16.9
//! C107; Gemini G-05, supervisor review G-05-review-2).
//! Pass (fixed before the run): (1) with the bridging constants of
//! data/vehicle.yaml (aerothermo.bridge_shuttle_cn / _ca, Blanchard, Larman &
//! Moats 1994 eqs. 15-16) and the Fig. 11 end values at alpha 40 deg
//! (continuum C_N 1.108787, C_A 0.054915; free molecular C_N 1.456293,
//! C_A 1.608540, test inputs from the G-05 deliverable, recomputed by the
//! supervisor), C_N/C_A at Kn = 1e-5 ... 1e1 equals the seven values the
//! deliverable computed with the same constants (G-05 says they agree with
//! the Fig. 11 curve), 19.38, 16.13, 9.35, 4.06, 1.86, 1.11, 0.90, to 0.005
//! (their rounding). This is a regression check of the implementation, not
//! independent evidence for the constants (code review 19, R19-2); that
//! evidence is the TM-107698 text layer and the 1994 page images;
//! (2) the bridge is 1 at and above log10 Kn = b, below 1 under it, and
//! monotone in Kn; (3) a non-positive or non-finite Kn returns None;
//! (4) the Orion DSMC reference table (Moss et al. 2006, transcribed from
//! the page images) has 20 rows from Kn 111 to 0.0003 with C_D rising
//! towards free-molecular flow and Cm,cg going from -0.177 at 250 km to
//! -0.0003 at 75 km (the order Mehta et al. 2015 reversed).

use starship_core::aero::rarefied::blanchard_bridge;

fn vehicle() -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn abc(v: &serde_yaml::Value, key: &str) -> (f64, f64, f64) {
    let g = |k: &str| {
        let x = &v["aerothermo"][key][k];
        assert_eq!(x["status"].as_str(), Some("analog"), "{key}.{k}");
        x["value"].as_f64().unwrap()
    };
    (g("a"), g("b"), g("c"))
}

#[test]
fn c107_fig11_ratio_points() {
    let v = vehicle();
    let (an, bn, cn) = abc(&v, "bridge_shuttle_cn");
    let (aa, ba, ca) = abc(&v, "bridge_shuttle_ca");
    let (cn_c, ca_c, cn_f, ca_f) = (1.108787, 0.054915, 1.456293, 1.608540);
    let want = [19.38, 16.13, 9.35, 4.06, 1.86, 1.11, 0.90];
    for (i, w) in want.iter().enumerate() {
        let kn = 10f64.powi(i as i32 - 5);
        let n = cn_c + (cn_f - cn_c) * blanchard_bridge(kn, an, bn, cn).unwrap();
        let a = ca_c + (ca_f - ca_c) * blanchard_bridge(kn, aa, ba, ca).unwrap();
        println!("C107: Kn 1e{}: C_N/C_A {:.3} (G-05 computed {w})", i as i32 - 5, n / a);
        assert!((n / a - w).abs() <= 0.005, "Kn 1e{}: {} vs {w}", i as i32 - 5, n / a);
    }
}

#[test]
fn c107_bridge_limits_and_bad_input() {
    let v = vehicle();
    let (a, b, c) = abc(&v, "bridge_shuttle_cn");
    assert_eq!(blanchard_bridge(10f64.powf(b), a, b, c), Some(1.0));
    assert_eq!(blanchard_bridge(1e3, a, b, c), Some(1.0));
    let mut last = 0.0;
    for e in -60..=13 {
        let x = blanchard_bridge(10f64.powf(e as f64 / 10.0), a, b, c).unwrap();
        assert!(x >= last && x <= 1.0, "Kn 1e{}", e as f64 / 10.0);
        last = x;
    }
    for kn in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(blanchard_bridge(kn, a, b, c).is_none(), "{kn}");
    }
}

#[test]
fn c107_orion_reference_table() {
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/aero/orion_moss2006.yaml")).unwrap()).unwrap();
    let rows = d["rows"].as_sequence().unwrap();
    assert_eq!(rows.len(), 20);
    let f = |r: &serde_yaml::Value, i: usize| r[i].as_f64().unwrap();
    assert_eq!(f(&rows[0], 1), 111.0);
    assert_eq!(f(&rows[19], 1), 0.0003);
    assert_eq!(f(&rows[0], 6), -0.177);
    assert_eq!(f(&rows[19], 6), -0.0003);
    for w in rows.windows(2) {
        assert!(f(&w[0], 1) > f(&w[1], 1), "Kn must fall with altitude");
        assert!(f(&w[0], 7) >= f(&w[1], 7), "C_D must fall towards continuum");
    }
}
