//! C127 (D-36): plume shock structure from simulator pressures.
//!
//! What is checked, each against a source independent of the code:
//! (1) Mach disk distance vs the sonic-nozzle measurements of NASA TR R-6
//!     Fig. 8(a) (digitized 【推導】, data/reference/c127/tr_r6_fig8a.yaml)
//!     over the accepted range p0/p_a in [5, 201]; wrong laws must fail.
//! (2) Inputs outside the tested range (p0/p_a, exit Mach, gamma) return
//!     OutsideCorrelation, never a number.
//! (3) Prandtl–Meyer angle, isentropic Mach and initial jet-boundary angle
//!     vs NACA Report 1135 Table II (data/reference/c127/naca1135_table2.yaml),
//!     within the table's printing precision.
//! (4) Overexpanded exits return OutsideCorrelation.
//! (5) Illegal inputs (NaN, inf, <= 0, gamma <= 1, half angle >= 90 deg)
//!     return Input errors.
//! All models are closed forms; there is no discretisation to converge.
use starship_core::effects::plume::{
    initial_boundary_angle, mach_disk_distance, mach_from_pressure_ratio, prandtl_meyer, PlumeError, ETA0_MAX, ETA0_MIN,
};
use starship_core::gnc::check::InputError;

/// Accepted |prediction/measurement - 1| for the Mach disk. 【推導】 No
/// tolerance is published with the correlation or the data; see capture.md
/// (fixed after the ratios had been looked at; disclosed in the PR).
const BAND: f64 = 0.15;
/// p0/p_j of a sonic exit, gamma 1.4: (1 + 0.2)^3.5.
fn p0_over_pj() -> f64 { 1.2f64.powf(3.5) }

fn yaml(name: &str) -> serde_yaml::Value {
    let p = format!("{}/../data/reference/c127/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

/// (p0/p_a, l/d) for every TR R-6 sonic point.
fn tr_r6() -> Vec<(f64, f64)> {
    let y = yaml("tr_r6_fig8a.yaml");
    assert_eq!(y["gamma_j"].as_f64(), Some(1.4));
    assert_eq!(y["exit_mach"].as_f64(), Some(1.0));
    y["points"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| {
            let r = r.as_sequence().unwrap();
            (r[0].as_f64().unwrap() * p0_over_pj(), r[1].as_f64().unwrap())
        })
        .collect()
}

fn in_range(eta0: f64) -> bool { eta0 >= ETA0_MIN && eta0 <= ETA0_MAX }

/// Worst |law/measurement - 1| over the in-range points; d = 1 m, p_a = 1 Pa.
fn worst(law: &dyn Fn(f64) -> f64) -> f64 {
    tr_r6().iter().filter(|(e, _)| in_range(*e)).map(|(e, l)| (law(*e) / l - 1.0).abs()).fold(0.0, f64::max)
}

#[test]
fn c127_mach_disk_vs_tr_r6_sonic_jets() {
    let pts = tr_r6();
    let n = pts.iter().filter(|(e, _)| in_range(*e)).count();
    assert!(n >= 20, "only {n} TR R-6 points in range");
    let imp = |eta0: f64| mach_disk_distance(1.0, 1.0, eta0, 1.0, 1.4).unwrap();
    // Wrong laws the comparison must reject.
    let broken: [(&str, Box<dyn Fn(f64) -> f64>); 4] = [
        ("constant 0.5", Box::new(|e: f64| 0.5 * e.sqrt())),
        ("exponent 0.45", Box::new(|e: f64| (1.0 / 2.4f64).sqrt() * e.powf(0.45))),
        ("exponent 0.55", Box::new(|e: f64| (1.0 / 2.4f64).sqrt() * e.powf(0.55))),
        ("exit static p_j in place of p0", Box::new(|e: f64| (e / p0_over_pj() / 2.4).sqrt())),
    ];
    for (name, law) in &broken {
        let w = worst(law.as_ref());
        assert!(w > BAND, "counterexample '{name}' stays inside the band ({w:.3})");
    }
    for (e, l) in pts.iter().filter(|(e, _)| in_range(*e)) {
        let r = imp(*e) / l;
        println!("C127 p0/pa {e:7.2}  TR R-6 l/d {l:.3}  model {:.3}  ratio {r:.3}", imp(*e));
    }
    let w = worst(&imp);
    assert!(w <= BAND, "Mach disk vs TR R-6: worst |ratio - 1| = {w:.3} > {BAND}");
    // Distance scales with the diameter.
    let a = mach_disk_distance(0.03, 1.0, 50.0e5, 1.0e5, 1.4).unwrap();
    let b = mach_disk_distance(0.06, 1.0, 50.0e5, 1.0e5, 1.4).unwrap();
    assert!((b / a - 2.0).abs() <= 1e-12);
}

fn outside(r: Result<f64, PlumeError>) -> &'static str {
    match r {
        Err(PlumeError::OutsideCorrelation { quantity, .. }) => quantity,
        other => panic!("expected OutsideCorrelation, got {other:?}"),
    }
}

#[test]
fn c127_mach_disk_outside_tested_range_is_an_error() {
    // TR R-6 points below p0/pa 5 (focal points of intersecting shocks).
    for (e, _) in tr_r6().iter().filter(|(e, _)| *e < ETA0_MIN) {
        assert_eq!(outside(mach_disk_distance(1.0, 1.0, *e, 1.0, 1.4)), "p0/p_ambient");
    }
    assert_eq!(outside(mach_disk_distance(1.0, 1.0, 4.99, 1.0, 1.4)), "p0/p_ambient");
    assert_eq!(outside(mach_disk_distance(1.0, 1.0, 350.0, 1.0, 1.4)), "p0/p_ambient");
    assert!(mach_disk_distance(1.0, 1.0, ETA0_MIN, 1.0, 1.4).is_ok());
    assert!(mach_disk_distance(1.0, 1.0, ETA0_MAX, 1.0, 1.4).is_ok());
    // Supersonic exit or another gas: not covered by the sonic air data.
    assert_eq!(outside(mach_disk_distance(1.0, 3.0, 100.0, 1.0, 1.4)), "exit_mach");
    assert_eq!(outside(mach_disk_distance(1.0, 1.0, 100.0, 1.0, 1.2)), "gamma");
}

#[test]
fn c127_mach_disk_illegal_inputs() {
    let ok = [0.1, 1.0, 1.0e6, 1.0e5, 1.4];
    let names = ["throat_diameter", "exit_mach", "p0", "p_ambient", "gamma"];
    for i in 0..5 {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
            let mut a = ok;
            a[i] = bad;
            let r = mach_disk_distance(a[0], a[1], a[2], a[3], a[4]);
            match r {
                Err(PlumeError::Input(InputError::NotFinite(n))) | Err(PlumeError::Input(InputError::OutOfDomain(n))) => {
                    assert_eq!(n, names[i])
                }
                other => panic!("{} = {bad}: {other:?}", names[i]),
            }
        }
    }
    assert_eq!(mach_disk_distance(0.1, 1.0, 1.0e6, 1.0e5, 0.9), Err(PlumeError::Input(InputError::OutOfDomain("gamma"))));
    // p0/pa overflows to inf.
    assert!(matches!(mach_disk_distance(0.1, 1.0, f64::MAX, 1.0e-300, 1.4), Err(PlumeError::Input(InputError::NonFiniteResult(_)))));
}

struct Row {
    mach: f64,
    p: f64,
    nu: f64,
}

fn table() -> Vec<Row> {
    let y = yaml("naca1135_table2.yaml");
    assert_eq!(y["gamma"].as_f64(), Some(1.4));
    y["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| Row { mach: r["mach"].as_f64().unwrap(), p: r["p_over_pt"].as_f64().unwrap(), nu: r["nu_deg"].as_f64().unwrap() })
        .collect()
}

/// Half a unit in the 4th significant digit of a printed p/p_t.
fn p_round(p: f64) -> f64 { 0.5 * 10f64.powi(p.log10().floor() as i32 - 3) }
/// Mach error caused by p/p_t rounding: dM = (1 + 0.2 M^2)/(2*0.2*3.5*M) * dp/p.
fn mach_from_p_round(m: f64, p: f64) -> f64 { (1.0 + 0.2 * m * m) / (1.4 * m) * p_round(p) / p }
/// dnu/dM [deg] for gamma 1.4.
fn dnu_dm(m: f64) -> f64 { ((m * m - 1.0).sqrt() / (m * (1.0 + 0.2 * m * m))).to_degrees() }
const NU_ROUND: f64 = 0.0005; // 3 decimals in degrees

#[test]
fn c127_prandtl_meyer_and_isentropic_vs_naca1135() {
    let rows = table();
    assert!(rows.len() >= 5);
    for r in &rows {
        let nu = prandtl_meyer(r.mach, 1.4).unwrap().to_degrees();
        assert!((nu - r.nu).abs() <= NU_ROUND + 1e-9, "nu({}) {nu} vs {}", r.mach, r.nu);
        let m = mach_from_pressure_ratio(r.p, 1.4).unwrap();
        let tol = mach_from_p_round(r.mach, r.p) * 1.01;
        assert!((m - r.mach).abs() <= tol, "M(p/pt {}) {m} vs {} (tol {tol:.2e})", r.p, r.mach);
    }
    // A wrong gamma must leave the table's precision.
    let r = &rows[2];
    assert!((prandtl_meyer(r.mach, 1.3).unwrap().to_degrees() - r.nu).abs() > 100.0 * NU_ROUND);
    assert_eq!(prandtl_meyer(1.0, 1.4).unwrap(), 0.0);
}

#[test]
fn c127_initial_boundary_angle_vs_naca1135() {
    let rows = table();
    // Sonic exit, theta_N = 0: delta = nu(M_b), with p_a/p0 the table's p/p_t at M_b.
    for r in &rows {
        let d = initial_boundary_angle(1.0, 0.0, 1.0, r.p, 1.4).unwrap().to_degrees();
        let tol = NU_ROUND + dnu_dm(r.mach) * mach_from_p_round(r.mach, r.p) * 1.01;
        assert!((d - r.nu).abs() <= tol, "delta at p/pt {}: {d} vs {} (tol {tol:.4})", r.p, r.nu);
    }
    // M_e = 1.5, theta_N = 10 deg, expanded to the M = 3 pressure:
    // delta = nu(3) - nu(1.5) + 10 deg (TR R-6 p. 7: theta_N is added).
    let (m15, m3) = (&rows[1], &rows[4]);
    assert_eq!((m15.mach, m3.mach), (1.5, 3.0));
    let d = initial_boundary_angle(1.5, 10f64.to_radians(), 1.0, m3.p, 1.4).unwrap().to_degrees();
    let want = m3.nu - m15.nu + 10.0;
    let tol = 2.0 * NU_ROUND + dnu_dm(3.0) * mach_from_p_round(3.0, m3.p) * 1.01;
    assert!((d - want).abs() <= tol, "{d} vs {want}");
    // The boundary turns further out as ambient pressure falls.
    let mut last = -1.0;
    for pa in [0.5, 0.2, 0.1, 0.01, 1e-4] {
        let d = initial_boundary_angle(1.0, 0.0, 1.0, pa, 1.4).unwrap();
        assert!(d > last);
        last = d;
    }
    // Perfectly expanded: delta = theta_N.
    let pe = (1.0f64 + 0.2 * 1.5 * 1.5).powf(-3.5);
    assert!((initial_boundary_angle(1.5, 0.1, 1.0, pe, 1.4).unwrap() - 0.1).abs() < 1e-6);
}

#[test]
fn c127_overexpanded_exit_is_outside_the_model() {
    // Sonic exit: p_e/p0 = 0.5283; ambient above that is overexpanded.
    assert_eq!(outside(initial_boundary_angle(1.0, 0.0, 1.0, 0.6, 1.4)), "p_ambient/p0");
    // M_e = 3: p_e/p0 = 0.02722 (NACA 1135); ambient 0.05 p0 is overexpanded.
    assert_eq!(outside(initial_boundary_angle(3.0, 0.0, 1.0, 0.05, 1.4)), "p_ambient/p0");
}

#[test]
fn c127_boundary_illegal_inputs() {
    let e = |r: Result<f64, PlumeError>| match r {
        Err(PlumeError::Input(x)) => x,
        other => panic!("expected Input error, got {other:?}"),
    };
    assert_eq!(e(initial_boundary_angle(f64::NAN, 0.0, 1.0, 0.1, 1.4)), InputError::NotFinite("mach"));
    assert_eq!(e(initial_boundary_angle(0.8, 0.0, 1.0, 0.1, 1.4)), InputError::OutOfDomain("mach"));
    assert_eq!(e(initial_boundary_angle(2.0, -0.1, 1.0, 0.01, 1.4)), InputError::OutOfDomain("nozzle_half_angle"));
    assert_eq!(e(initial_boundary_angle(2.0, std::f64::consts::FRAC_PI_2, 1.0, 0.01, 1.4)), InputError::OutOfDomain("nozzle_half_angle"));
    assert_eq!(e(initial_boundary_angle(2.0, 0.0, 0.0, 0.01, 1.4)), InputError::OutOfDomain("p0"));
    assert_eq!(e(initial_boundary_angle(2.0, 0.0, 1.0, f64::INFINITY, 1.4)), InputError::NotFinite("p_ambient"));
    assert_eq!(e(initial_boundary_angle(2.0, 0.0, 1.0, 0.01, 1.0)), InputError::OutOfDomain("gamma"));
    assert_eq!(e(initial_boundary_angle(2.0, 0.0, 1.0, 0.01, 1.8)), InputError::OutOfDomain("gamma"));
    assert_eq!(e(mach_from_pressure_ratio(1.2, 1.4)), InputError::OutOfDomain("p_over_p0"));
    assert_eq!(e(mach_from_pressure_ratio(0.0, 1.4)), InputError::OutOfDomain("p_over_p0"));
}
