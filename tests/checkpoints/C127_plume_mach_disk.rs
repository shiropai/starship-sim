//! C127 (D-36): plume shock structure from simulator pressures.
//!
//! Pass: Prandtl–Meyer angle, isentropic Mach number and initial boundary
//! angle agree with NACA 1135 Table II within the rounding of its printed
//! digits; every case outside the tested range and every overexpanded exit
//! returns OutsideCorrelation; illegal inputs return errors; the Mach disk
//! keeps its "unverified" status and flags. The Mach disk distance itself is
//! report only: no source gives a tolerance.
//!
//! What is checked:
//! (1) Mach disk distance vs the sonic-nozzle measurements of NASA TR R-6
//!     Fig. 8(a) (digitized 【推導】, data/reference/c127/tr_r6_fig8a.yaml)
//!     over p0/p_a in [5, 201]: REPORT ONLY. Neither TR R-6 nor J. Fluid
//!     Mech. 1000 A60 gives a tolerance, so the Mach disk is unverified
//!     (MACH_DISK_VALIDATION; supervisor D-36 review 1, question 2).
//!     The ±15 % band below is a REGRESSION check that protects the current
//!     behaviour; it is not a validation threshold (it was chosen after the
//!     ratios had been seen). Its detection resolution is printed.
//! (2) Inputs outside the tested range (p0/p_a, exit Mach, gamma) return
//!     OutsideCorrelation, never a number; every supersonic exit, so every
//!     Raptor 3 exit, is outside and a drawn Mach disk carries the art flag.
//! (3) Prandtl–Meyer angle, isentropic Mach and initial jet-boundary angle
//!     vs NACA Report 1135 Table II (data/reference/c127/naca1135_table2.yaml),
//!     within the table's printing precision.
//! (4) Overexpanded exits return OutsideCorrelation.
//! (5) Illegal inputs (NaN, inf, <= 0, gamma <= 1, half angle >= 90 deg)
//!     return Input errors.
//! All models are closed forms; there is no discretisation to converge.
use starship_core::effects::plume::{
    initial_boundary_angle, mach_disk_distance, mach_from_pressure_ratio, prandtl_meyer, PlumeError, CRIST_1966_STATUS, ETA0_MAX, ETA0_MIN,
    MACH_DISK_ART_FLAG, MACH_DISK_DIVISOR, MACH_DISK_SOURCE_FLAG, MACH_DISK_VALIDATION,
};
use starship_core::gnc::check::InputError;

/// REGRESSION band, not a validation threshold: |model/TR R-6 - 1| of the
/// current implementation. 【推導】 It was fixed after the ratios had been
/// looked at and no source gives a tolerance (supervisor D-36 review 1).
const REGRESSION_BAND: f64 = 0.15;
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
fn c127_mach_disk_vs_tr_r6_report_only() {
    // Report only: printed ratios, no pass/fail on agreement.
    let pts = tr_r6();
    let n = pts.iter().filter(|(e, _)| in_range(*e)).count();
    assert!(n >= 20, "only {n} TR R-6 points in range");
    let imp = |eta0: f64| mach_disk_distance(1.0, 1.0, eta0, 1.0, 1.4).unwrap();
    let (mut lo, mut hi) = (f64::MAX, 0.0f64);
    for (e, l) in pts.iter().filter(|(e, _)| in_range(*e)) {
        let r = imp(*e) / l;
        lo = lo.min(r);
        hi = hi.max(r);
        println!("C127 p0/pa {e:7.2}  TR R-6 l/d {l:.3}  model {:.3}  ratio {r:.3}", imp(*e));
    }
    println!("C127 Mach disk vs TR R-6 Fig. 8(a), {n} points: ratio {lo:.3} to {hi:.3} (report only; {MACH_DISK_VALIDATION})");
    // Distance scales with the diameter (a property of the form, not data).
    let a = mach_disk_distance(0.03, 1.0, 50.0e5, 1.0e5, 1.4).unwrap();
    let b = mach_disk_distance(0.06, 1.0, 50.0e5, 1.0e5, 1.4).unwrap();
    assert!((b / a - 2.0).abs() <= 1e-12);
}

#[test]
fn c127_mach_disk_regression_not_validation() {
    // Regression, not validation: keeps the implementation where it is now.
    let imp = |eta0: f64| mach_disk_distance(1.0, 1.0, eta0, 1.0, 1.4).unwrap();
    let w = worst(&imp);
    assert!(w <= REGRESSION_BAND, "regression: worst |ratio - 1| = {w:.3} > {REGRESSION_BAND}");
    // Wrong laws the regression check must reject.
    let broken: [(&str, Box<dyn Fn(f64) -> f64>); 4] = [
        ("constant 0.5", Box::new(|e: f64| 0.5 * e.sqrt())),
        ("exponent 0.45", Box::new(|e: f64| (1.0 / 2.4f64).sqrt() * e.powf(0.45))),
        ("exponent 0.55", Box::new(|e: f64| (1.0 / 2.4f64).sqrt() * e.powf(0.55))),
        ("exit static p_j in place of p0", Box::new(|e: f64| (e / p0_over_pj() / 2.4).sqrt())),
    ];
    for (name, law) in &broken {
        let wb = worst(law.as_ref());
        assert!(wb > REGRESSION_BAND, "counterexample '{name}' stays inside the band ({wb:.3})");
    }
    // Detection resolution (as in C133, D-52): the smallest scaling of the
    // constant, and the smallest change of the exponent 1/2, that the band
    // catches on these points.
    let ratios: Vec<f64> = tr_r6().iter().filter(|(e, _)| in_range(*e)).map(|(e, l)| imp(*e) / l).collect();
    let hi = ratios.iter().cloned().fold(0.0, f64::max);
    let lo = ratios.iter().cloned().fold(f64::MAX, f64::min);
    let (up, down) = ((1.0 + REGRESSION_BAND) / hi, (1.0 - REGRESSION_BAND) / lo);
    let exp_step = |sign: f64| -> f64 {
        let mut d = 0.0;
        while d < 0.5 {
            d += 1e-4;
            let k = 0.5 + sign * d;
            if worst(&|e: f64| (1.0 / MACH_DISK_DIVISOR).sqrt() * e.powf(k)) > REGRESSION_BAND {
                return d;
            }
        }
        f64::NAN
    };
    let (eu, ed) = (exp_step(1.0), exp_step(-1.0));
    println!("C127 regression band catches a constant scaled by ≥ {up:.3} or ≤ {down:.3}, an exponent off by ≥ +{eu:.4} or −{ed:.4}");
    assert!(up > 1.0 && down < 1.0 && eu.is_finite() && ed.is_finite());
}

#[test]
fn c127_mach_disk_source_and_art_flags() {
    // Supervisor D-36 review 1, question 1: divisor from the JFM restatement,
    // the 1966 primary cited but not read; a Mach disk drawn outside the
    // correlation is art direction.
    assert_eq!(MACH_DISK_DIVISOR, 2.4);
    assert!(((1.0 / MACH_DISK_DIVISOR).sqrt() - 0.645).abs() < 5e-4);
    assert!(MACH_DISK_SOURCE_FLAG.contains("【二手重述】"));
    assert_eq!(CRIST_1966_STATUS, "primary_cited_not_yet_read");
    assert!(MACH_DISK_VALIDATION.starts_with("unverified"));
    assert!(MACH_DISK_ART_FLAG.contains("【美術設定】"));
    // Every supersonic exit (all Raptor 3 nozzles are supersonic bells) is
    // outside the sonic-air range, whatever the pressure ratio.
    for m in [1.01, 2.0, 3.0, 4.0, 5.0] {
        for eta0 in [5.0, 50.0, 200.0] {
            assert_eq!(outside(mach_disk_distance(1.3, m, eta0, 1.0, 1.4)), "exit_mach");
        }
    }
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
