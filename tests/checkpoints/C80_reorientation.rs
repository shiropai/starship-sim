//! C80 — Propellant settling from NASA Lewis drop-tower data (spec §16.3).
//! Pass: core::fluid::settling::reorientation (NASA TN D-3789 eqs. 1, 2)
//! reproduces measured NASA Lewis data, not a hand-written copy of itself:
//! - eq. (2) ullage velocity against the measured 1-g penetration rates of
//!   TN D-3005 Table I within the 5 % the report states;
//! - eq. (1) leading-edge acceleration against the two measured drop-tower
//!   runs of TN D-3005 fig. 6 within the stated 10 %;
//! - the Weber chain against the TN D-3789 p.17 worked example and its
//!   geyser regimes;
//! - the critical Bond number 0.84 and the geyser Weber number 4 equal the
//!   reference values and the vehicle.yaml settling threshold.
//! Reference values, pages and tolerances: data/reference/c80/.
//! Each check is a function that the counterexample test feeds with a broken
//! formula and expects to fail.

#[path = "../support/c95_checks.rs"]
mod c95_checks;
use starship_core::fluid::settling::try_bond_number;
use starship_core::fluid::settling::reorientation::{try_leading_edge_accel, try_settle_time, try_ullage_velocity, try_weber, BO_CRIT, WE_GEYSER};

fn y(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}
fn f(v: &serde_yaml::Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or_else(|| panic!("missing number {k}"))
}

/// V0(a, R, Bo) as implemented, or a deliberately broken variant.
type V0Fn = dyn Fn(f64, f64, f64) -> f64;
/// a_L(V0, R).
type AlFn = dyn Fn(f64, f64) -> f64;

/// TN D-3005 Table I: every NASA row within `tolerance_rel` of the measured
/// V0 (the one row flagged `source_exception` only counts toward the mean),
/// and the mean |relative error| over all rows within `mean_abs_tolerance_rel`.
/// Returns the number of rows checked.
fn check_ullage_1g(r: &serde_yaml::Value, v0: &V0Fn) -> Result<usize, String> {
    let t = &r["ullage_velocity_1g"];
    let (a, tol, mean_tol) = (f(t, "acceleration_cm_s2"), f(t, "tolerance_rel"), f(t, "mean_abs_tolerance_rel"));
    let rows = t["rows"].as_sequence().unwrap();
    let mut sum = 0.0;
    for row in rows {
        let (rad, beta, meas) = (f(row, "r_cm"), f(row, "beta"), f(row, "v0_cm_s"));
        let bo = try_bond_number(1.0, a, rad, beta).map_err(|e| format!("{e:?}"))?;
        let pred = v0(a, rad, bo);
        let err = (pred - meas).abs() / meas;
        sum += err;
        let exception = row["source_exception"].as_bool().unwrap_or(false);
        println!("C80 Table I: R {rad} cm, β {beta}, Bo {bo:.2}: V0 {pred:.3} vs measured {meas} cm/s ({:+.1} %){}", 100.0 * (pred - meas) / meas, if exception { " [source exception]" } else { "" });
        if !exception && !(err <= tol) {
            return Err(format!("R {rad} cm, β {beta}: V0 {pred:.3} vs {meas} cm/s, {:.1} % > {:.0} %", 100.0 * err, 100.0 * tol));
        }
    }
    let mean = sum / rows.len() as f64;
    if !(mean <= mean_tol) {
        return Err(format!("mean |error| {:.2} % > {:.0} %", 100.0 * mean, 100.0 * mean_tol));
    }
    Ok(rows.len())
}

/// TN D-3005 fig. 6: eq. (1) from the measured V0 within `tolerance_rel` of
/// the measured leading-edge acceleration.
fn check_leading_edge(r: &serde_yaml::Value, al: &AlFn) -> Result<usize, String> {
    let t = &r["leading_edge_accel_drop_tower"];
    let tol = f(t, "tolerance_rel");
    let runs = t["runs"].as_sequence().unwrap();
    for run in runs {
        let (rad, v0, meas) = (f(run, "r_cm"), f(run, "v0_cm_s"), f(run, "a_l_cm_s2"));
        let pred = al(v0, rad);
        println!("C80 fig. 6: R {rad} cm, V0 {v0}: a_L {pred:.2} vs measured {meas} cm/s² ({:+.1} %)", 100.0 * (pred - meas) / meas);
        if !((pred - meas).abs() <= tol * meas) {
            return Err(format!("R {rad} cm: a_L {pred:.2} vs {meas} cm/s²"));
        }
    }
    Ok(runs.len())
}

/// TN D-3789 p.17 example: We from eqs. (2), (1), (11), (4) with x_L = R,
/// within `tolerance_rel` of the printed value and on the printed side of the
/// regime limits (We < 4 no geyser; We > 30 constant-velocity geyser).
fn check_example(r: &serde_yaml::Value, v0: &V0Fn, al: &AlFn) -> Result<usize, String> {
    let t = &r["geyser_regime_example"];
    let (rad, beta, tol) = (f(t, "r_cm"), f(t, "beta"), f(t, "tolerance_rel"));
    let x_l = f(t, "x_l_over_r") * rad;
    let cases = t["cases"].as_sequence().unwrap();
    for c in cases {
        let (bo, printed) = (f(c, "bo"), f(c, "weber_printed"));
        let a = bo * beta / (rad * rad);
        let we = try_weber(al(v0(a, rad, bo), rad), x_l, rad, beta).map_err(|e| format!("{e:?}"))?;
        println!("C80 TN D-3789 p.17: Bo {bo}: We {we:.3} vs printed {printed}");
        if !((we - printed).abs() <= tol * printed) {
            return Err(format!("Bo {bo}: We {we:.3} vs printed {printed}"));
        }
        let regime_ok = if printed < WE_GEYSER { we < WE_GEYSER } else { we > 30.0 };
        if !regime_ok {
            return Err(format!("Bo {bo}: We {we:.3} in the wrong regime"));
        }
    }
    Ok(cases.len())
}

fn v0_impl(a: f64, r: f64, bo: f64) -> f64 {
    try_ullage_velocity(a, r, bo).unwrap()
}
fn al_impl(v0: f64, r: f64) -> f64 {
    try_leading_edge_accel(v0, r).unwrap()
}

#[test]
fn c80_against_lewis_data() {
    let r = y("reference/c80/lewis_reorientation.yaml");
    let c = &r["constants"];
    // Constants equal the cited values and the vehicle settling threshold.
    assert_eq!(BO_CRIT, f(&c["critical_bond_number"], "value"));
    assert_eq!(WE_GEYSER, f(&c["geyser_weber_number"], "value"));
    let v = y("vehicle.yaml");
    assert_eq!(v["sim"]["settling_bond_threshold"]["value"].as_f64(), Some(BO_CRIT));

    assert_eq!(check_ullage_1g(&r, &v0_impl), Ok(18));
    assert_eq!(check_leading_edge(&r, &al_impl), Ok(2));
    assert_eq!(check_example(&r, &v0_impl, &al_impl), Ok(2));

    // Limits of eq. (2) (TN D-3005 p.5 boundary conditions and eq. 6):
    // V0 = 0 for Bo <= 0.84; V0 = 0.48 (aR)^1/2 in the Taylor region.
    let k = f(&c["taylor_froude_constant"], "value");
    let (a, rad) = (1e-3, 4.5);
    assert_eq!(try_ullage_velocity(a, rad, BO_CRIT).unwrap(), 0.0);
    assert_eq!(try_ullage_velocity(a, rad, 0.5).unwrap(), 0.0);
    assert!(try_ullage_velocity(a, rad, 0.8401).unwrap() > 0.0);
    let taylor = try_ullage_velocity(a, rad, 1e4).unwrap() / (k * (a * rad).sqrt());
    assert!((taylor - 1.0).abs() < 1e-12, "Taylor limit {taylor}");
}

#[test]
fn c80_flight_tank_regimes() {
    let f_ = y("fluid_properties.yaml");
    let o = |k: &str| f_["oxygen"][k]["value"].as_f64().unwrap();
    let (rho, sigma) = (o("liquid_density"), o("surface_tension"));
    let drho = rho - o("vapor_density");
    let beta = sigma / rho;
    let r = 4.5; // m, test input (9 m tank)
    // A 9 m LOX tank, 2 m leading-edge travel and 1 m depth: at these
    // accelerations every case geysers (We >= 4), so there is no collection
    // time (TN D-3789 p.15 gives no collection rate in that regime).
    for a in [1e-5, 1e-4, 1e-3, 1e-2] {
        let bo = try_bond_number(drho, a, r, sigma).unwrap();
        let v0 = try_ullage_velocity(a, r, bo).unwrap();
        let we = try_weber(try_leading_edge_accel(v0, r).unwrap(), 2.0, r, beta).unwrap();
        println!("C80: a {a:e} m/s²: Bo {bo:.3e}, V0 {v0:.3e} m/s, We {we:.3e} (geyser)");
        assert!(we >= WE_GEYSER);
        assert!(try_settle_time(a, r, bo, 2.0, 1.0, beta).unwrap().is_none());
    }

    // C95 (external audit §4.2 item 1, verification #23): below the geyser
    // limit (We < 4) and above the critical Bond number the same tank has a
    // collection time; it must fall with acceleration, and the check must
    // actually run (at least three points).
    let accels = [1.0e-6, 1.5e-6, 2.0e-6, 2.5e-6];
    for &a in &accels {
        let bo = try_bond_number(drho, a, r, sigma).unwrap();
        let v0 = try_ullage_velocity(a, r, bo).unwrap();
        let we = try_weber(try_leading_edge_accel(v0, r).unwrap(), 2.0, r, beta).unwrap();
        println!("C80 (C95): a {a:e} m/s²: Bo {bo:.3}, We {we:.3} → settle time {:?}", try_settle_time(a, r, bo, 2.0, 1.0, beta).unwrap());
        assert!(bo > BO_CRIT && we < WE_GEYSER, "test point must lie in the non-geyser regime");
    }
    // Shared check (C95 feeds it a reversed implementation and expects a failure).
    let n = c95_checks::check_settle_monotone(&accels, |a| try_settle_time(a, r, try_bond_number(drho, a, r, sigma).unwrap(), 2.0, 1.0, beta).unwrap()).unwrap();
    assert!(n >= 3);
}

/// Each check above must fail on a broken formula (D-14 counterexamples).
#[test]
fn c80_checks_reject_broken_physics() {
    let r = y("reference/c80/lewis_reorientation.yaml");
    let eq2 = |c: f64, e: f64, bc: f64| move |a: f64, rad: f64, bo: f64| if bo <= bc { 0.0 } else { c * (a * rad).sqrt() * (1.0 - (bc / bo).powf(bo / e)) };
    // Eq. (2) counterexamples against TN D-3005 Table I.
    let broken_v0: [(&str, Box<V0Fn>); 5] = [
        ("Taylor constant 0.464 (eq. 3) instead of 0.48", Box::new(eq2(0.464, 4.7, 0.84))),
        ("constant 0.52", Box::new(eq2(0.52, 4.7, 0.84))),
        ("exponent Bo/2 instead of Bo/4.7", Box::new(eq2(0.48, 2.0, 0.84))),
        ("critical Bond number 2.0", Box::new(eq2(0.48, 4.7, 2.0))),
        ("(aR)^1/3 instead of ^1/2", Box::new(|a: f64, rad: f64, bo: f64| 0.48 * (a * rad).powf(1.0 / 3.0) * (1.0 - (0.84 / bo).powf(bo / 4.7)))),
    ];
    for (what, v0) in &broken_v0 {
        let res = check_ullage_1g(&r, v0.as_ref());
        println!("C80 counterexample (Table I) {what}: {res:?}");
        assert!(res.is_err(), "Table I check passed a broken eq. (2): {what}");
    }
    // Eq. (1) counterexamples against TN D-3005 fig. 6.
    let broken_al: [(&str, Box<AlFn>); 3] = [
        ("coefficient 3.0 instead of 3.8", Box::new(|v: f64, rad: f64| 3.0 * v * v / rad)),
        ("coefficient 4.6", Box::new(|v: f64, rad: f64| 4.6 * v * v / rad)),
        ("linear in V0", Box::new(|v: f64, rad: f64| 3.8 * v / rad)),
    ];
    for (what, al) in &broken_al {
        let res = check_leading_edge(&r, al.as_ref());
        println!("C80 counterexample (fig. 6) {what}: {res:?}");
        assert!(res.is_err(), "fig. 6 check passed a broken eq. (1): {what}");
    }
    // Weber chain counterexamples against the TN D-3789 p.17 example.
    let al_half = |v: f64, rad: f64| 1.9 * v * v / rad;
    let chain: [(&str, Box<V0Fn>, Box<AlFn>); 3] = [
        ("no Bond correction in eq. (2)", Box::new(|a: f64, rad: f64, _bo: f64| 0.48 * (a * rad).sqrt()), Box::new(al_impl)),
        ("half the leading-edge acceleration", Box::new(v0_impl), Box::new(al_half)),
        ("exponent Bo/2", Box::new(eq2(0.48, 2.0, 0.84)), Box::new(al_impl)),
    ];
    for (what, v0, al) in &chain {
        let res = check_example(&r, v0.as_ref(), al.as_ref());
        println!("C80 counterexample (p.17) {what}: {res:?}");
        assert!(res.is_err(), "p.17 check passed a broken chain: {what}");
    }
}
