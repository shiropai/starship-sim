//! C81 — Rarefied transitional bridge from Wilmoth, Blanchard & Moss 1998
//! (spec §16.3; NTRS 20040095951).
//! Pass: the bridge is eq. (4) of the paper,
//!   P_b = ½ (1 + erf{ √π/ΔKn · ln(Kn∞/Knm) }),
//! checked against an independent evaluation at many Knudsen numbers; the
//! constants in vehicle.yaml equal the paper's Table 2 entries verbatim
//! (ΔKn = 6.2146 = ln 500, Viking Knm = 0.1805) and are labelled analog with
//! the table cited; P_b(Knm) = ½ exactly; the coefficient blend is eq. (1).
//! C129 (independent reference, spec §16.9): the check above restates eq. (4)
//! with another erf. Eq. (4) says P_b is the cumulative normal distribution in
//! x = ln(Kn∞/Knm) with density (1/ΔKn)·exp(−π x²/ΔKn²) (σ = ΔKn/√(2π);
//! derivative of eq. (4), [推導]), which integrates to 1. Here P_b is rebuilt
//! by integrating that density numerically (no erf at all; composite Simpson
//! from −12σ, convergence by halving) and must match the library to ≤ 1e−10
//! absolute (set before running); a bridge with log10 in place of ln, or
//! without the √π, fed to the same check must fail it.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::bridge;
use starship_core::aero::rarefied::Bridge;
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

/// P_b at `kn` by integrating the normal density of eq. (4) in ln Kn (Simpson, `n` panels).
fn bridge_by_quadrature(kn: f64, b: &Bridge, n: usize) -> f64 {
    let sigma = b.delta_kn / (2.0 * std::f64::consts::PI).sqrt();
    let dens = |x: f64| (-std::f64::consts::PI * x * x / (b.delta_kn * b.delta_kn)).exp() / b.delta_kn;
    let (lo, hi) = (-12.0 * sigma, (kn / b.kn_m).ln());
    if hi <= lo {
        return 0.0;
    }
    let h = (hi - lo) / n as f64;
    let mut s = dens(lo) + dens(hi);
    for i in 1..n {
        s += dens(lo + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

fn worst_vs_quadrature(f: &dyn Fn(f64) -> f64, b: &Bridge) -> (f64, f64) {
    let (mut worst, mut conv) = (0.0f64, 0.0f64);
    for i in 0..=60 {
        let kn = 10f64.powf(-4.0 + 6.0 * i as f64 / 60.0);
        let q = bridge_by_quadrature(kn, b, 4000);
        conv = conv.max((q - bridge_by_quadrature(kn, b, 2000)).abs());
        worst = worst.max((f(kn) - q).abs());
    }
    (worst, conv)
}

#[test]
fn c81_bridge_matches_integrated_normal_density() {
    let b = Bridge { delta_kn: 6.2146, kn_m: 0.1805 };
    let (worst, conv) = worst_vs_quadrature(&|kn| bridge(kn, &b), &b);
    let log10 = |kn: f64| bridge(b.kn_m * (kn / b.kn_m).log10().exp(), &b);
    let no_sqrt_pi = |kn: f64| bridge(b.kn_m * (kn / b.kn_m).powf(1.0 / std::f64::consts::PI.sqrt()), &b);
    let (w_log10, _) = worst_vs_quadrature(&log10, &b);
    let (w_nopi, _) = worst_vs_quadrature(&no_sqrt_pi, &b);
    let total = bridge_by_quadrature(b.kn_m * (24.0 * b.delta_kn).exp(), &b, 8000);
    println!("C81/C129: bridge vs integrated density: worst {worst:.1e} (Simpson 2000→4000 change {conv:.1e}); total probability {total:.12}; broken: log10 {w_log10:.2e}, no √π {w_nopi:.2e}");
    assert!(conv / 15.0 <= 1e-11, "quadrature not converged: {conv:e}");
    assert!(worst <= 1e-10, "bridge disagrees with the integrated density: {worst:e}");
    assert!((total - 1.0).abs() <= 1e-10, "density does not integrate to 1");
    assert!(w_log10 > 1e-10 && w_nopi > 1e-10, "the check would not catch a wrong log base or a missing √π");
}
