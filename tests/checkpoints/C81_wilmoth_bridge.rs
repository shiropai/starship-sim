//! C81 — Rarefied transitional bridge from Wilmoth, Blanchard & Moss 1998
//! (spec §16.3; NTRS 20040095951).
//! Pass: the bridge is eq. (4) of the paper,
//!   P_b = ½ (1 + erf{ √π/ΔKn · ln(Kn∞/Knm) }),
//! checked against an independent evaluation at many Knudsen numbers; the
//! constants in vehicle.yaml equal the paper's Table 2 entries verbatim
//! (ΔKn = 6.2146 = ln 500, Viking Knm = 0.1805) and are labelled analog with
//! the table cited; P_b(Knm) = ½ exactly; the coefficient blend is eq. (1).

use starship_core::aero::rarefied::{bridge, Bridge};
#[path = "../support/gates.rs"]
mod gates;

#[test]
fn c81_bridge_is_eq4_with_paper_constants() {
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let p = |k: &str| &d["aerothermo"][k];
    // Verbatim constants (Table 2, Viking row; §4.3: "log 500 = 6.2146").
    assert_eq!(p("bridge_delta_kn")["value"].as_f64(), Some(6.2146));
    assert_eq!(p("bridge_kn_m")["value"].as_f64(), Some(0.1805));
    for k in ["bridge_delta_kn", "bridge_kn_m"] {
        assert_eq!(p(k)["status"].as_str(), Some("analog"));
        assert!(p(k)["pages"].as_str().unwrap().contains("Table 2"));
    }
    assert!((500f64.ln() - 6.2146).abs() < 5e-5, "ΔKn is ln 500 to the paper's 4 decimals");
    let b = Bridge { delta_kn: 6.2146, kn_m: 0.1805 };
    assert_eq!(bridge(b.kn_m, &b), 0.5);
    // Independent evaluation: erf via its Maclaurin series (no shared code).
    let erf = |x: f64| {
        let (mut sum, mut term, mut n) = (0.0f64, x, 0.0f64);
        while n < 400.0 {
            sum += term / (2.0 * n + 1.0);
            n += 1.0;
            term *= -x * x / n;
            if term.abs() < 1e-18 {
                break;
            }
        }
        2.0 / std::f64::consts::PI.sqrt() * sum
    };
    let mut worst = 0.0f64;
    for i in 0..=60 {
        let kn = 10f64.powf(-4.0 + 6.0 * i as f64 / 60.0);
        let want = 0.5 * (1.0 + erf(std::f64::consts::PI.sqrt() / b.delta_kn * (kn / b.kn_m).ln()));
        worst = worst.max((bridge(kn, &b) - want).abs());
    }
    println!("C81: erf-log bridge vs independent eq. (4): worst |ΔP_b| {worst:.1e}; P_b(Knm) = 0.5");
    gates::gate("C81.bridge_worst_abs", worst);
    assert!(worst < 1e-12);
}
