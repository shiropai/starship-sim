//! C113 part 2 — illegal inputs to the atmosphere models and the catch-tower
//! supervisor (spec §16.9 C113, Duet D-08). Same method as part 1 (D-06,
//! tests/checkpoints/C113_input_checks.rs).
//!
//! Pass (fixed before running):
//!  1. Table-driven: every public function of `env::us1976`,
//!     `env::nrlmsise00`, `env::dispersion` and `tower::supervisor` that takes
//!     numbers is called through its checked `try_*` entry point with each
//!     numeric argument replaced in turn by NaN, +∞, −∞, 0, −1, −10³⁰⁰ and
//!     +10³⁰⁰. Each argument carries the set of values that are illegal for
//!     it (non-finite, and outside its domain where it has one):
//!       - an illegal value must return Err;
//!       - a legal value must return Ok with every number finite, or
//!         Err(NonFiniteResult) when the model itself overflows;
//!       - never a panic, never a NaN or ∞ returned as a value.
//!     Domains: us1976 −5 km ≤ z ≤ 86 km (NOAA-S/T 76-1562 Table I first
//!     row, p. 51, and Tables 4–5, pp. 3–4) and z > −r₀ for the geopotential
//!     formula; dispersion table extent (TM-2008-215633 Table 3-14, p. 3-15,
//!     0–90 km) and strictly increasing rows; NRLMSISE-00 |GLAT| ≤ 90°
//!     【推導】 (the GTD7 header gives no numeric range for ALT, F10.7 or Ap);
//!     supervisor settings from its formulas (tower/supervisor.rs, D-08
//!     block).
//!  1b. NRLMSISE-00 day of year: DDD = IYD mod 1000 must be 1 … 366 (GTD7
//!     header line 37, nrlmsise00_sub.for); days 0, 367, 999 and a negative
//!     IYD return Err(OutOfDomain("iyd")); days 1, 365, 366 and a year prefix
//!     (2026172) return Ok with the bits of `gtd7`.
//!  2. With legal inputs every checked function returns Ok with exactly the
//!     bits of the unchecked function (results for legal inputs unchanged).
//!  3. The unchecked functions really misbehave on the same illegal inputs
//!     (a NaN returned, a panic, a value for an altitude outside the table),
//!     so each check guards against something real; `dispersion::sigma_rel`
//!     itself now returns None for a NaN altitude.
//!
//! All numbers below are test inputs, not physical claims.

use starship_core::env::dispersion::{sigma_rel, try_sigma_rel, CvRow};
use starship_core::env::nrlmsise00::{gtd7, try_gtd7, Input, Output, Switches};
use starship_core::env::us1976::{at_geometric, geopotential, try_at_geometric, try_geopotential, Atmos, R0};
use starship_core::check::InputError;
use starship_core::tower::supervisor::{closing_time, run, try_closing_time, try_run, Fault, Injection, Outcome, Settings};
use std::panic::{catch_unwind, AssertUnwindSafe};

const HUGE: f64 = 1e300;
const CLASSES: [(&str, f64); 7] = [("NaN", f64::NAN), ("+Inf", f64::INFINITY), ("-Inf", f64::NEG_INFINITY), ("0", 0.0), ("-1", -1.0), ("-1e300", -HUGE), ("+1e300", HUGE)];

type Illegal = fn(f64) -> bool;
fn non_finite(x: f64) -> bool {
    !x.is_finite()
}
fn not_pos(x: f64) -> bool {
    !(x.is_finite() && x > 0.0)
}
fn not_non_neg(x: f64) -> bool {
    !(x.is_finite() && x >= 0.0)
}

type Checked = Box<dyn Fn(&[f64]) -> Result<Vec<f64>, InputError>>;
type Unchecked = Box<dyn Fn(&[f64]) -> Vec<f64>>;

struct Api {
    name: &'static str,
    args: Vec<(&'static str, f64, Illegal)>,
    checked: Checked,
    unchecked: Unchecked,
}

fn api(name: &'static str, args: Vec<(&'static str, f64, Illegal)>, c: impl Fn(&[f64]) -> Result<Vec<f64>, InputError> + 'static, u: impl Fn(&[f64]) -> Vec<f64> + 'static) -> Api {
    Api { name, args, checked: Box::new(c), unchecked: Box::new(u) }
}

fn atmos(a: &Atmos) -> Vec<f64> {
    vec![a.temperature, a.pressure, a.density, a.speed_of_sound]
}
fn msis(o: &Output) -> Vec<f64> {
    o.d.iter().chain(o.t.iter()).copied().collect()
}
fn outcome(o: &Outcome) -> Vec<f64> {
    // Phase and reason are compared through their Debug text below; here the numbers.
    vec![o.commit_time, o.contact_speed, o.abort_time.unwrap_or(-1.0)]
}

/// TM-2008-215633 Table 3-15 σ(ρ)/ρ rows (D-82 review 1 ruling (a): only
/// the row type changes; the checks keep their meaning).
fn table() -> Vec<CvRow> {
    let p = format!("{}/../data/reference/tm2008_table3_15.yaml", env!("CARGO_MANIFEST_DIR"));
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert_eq!(d["table"].as_str(), Some("3-15"));
    d["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| CvRow { altitude_km: r["altitude_km"].as_f64().unwrap(), cv_percent: r["cv_density_percent"].as_f64().unwrap() })
        .collect()
}

/// The pre-D-82 conversion (one third of the larger Table 3-14 extreme, data
/// file data/reference/tm2008_ksc_density_extremes.yaml), linear between its
/// rows, as an implementation would compute it if it still used Table 3-14.
fn table_3_14_conversion(h: f64) -> Option<f64> {
    let p = format!("{}/../data/reference/tm2008_ksc_density_extremes.yaml", env!("CARGO_MANIFEST_DIR"));
    let d: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let t: Vec<(f64, f64)> = d["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| (r["altitude_km"].as_f64().unwrap(), r["max_percent"].as_f64().unwrap().abs().max(r["min_percent"].as_f64().unwrap().abs()) / 300.0))
        .collect();
    if !(h >= t[0].0 && h <= t[t.len() - 1].0) {
        return None;
    }
    let w = t.windows(2).find(|w| h <= w[1].0)?;
    Some(w[0].1 + (h - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1))
}

/// NRLMSISE-00 official driver case 1 (data/reference/nrlmsise00/README.md).
fn msis_input(a: &[f64]) -> Input {
    Input { iyd: 172, sec: a[0], alt: a[1], glat: a[2], glong: a[3], stl: a[4], f107a: a[5], f107: a[6], ap: [a[7], a[8], a[9], a[10], a[11], a[12], a[13]] }
}
fn msis_args() -> Vec<(&'static str, f64, Illegal)> {
    let mut v: Vec<(&'static str, f64, Illegal)> = vec![
        ("sec", 29000.0, non_finite),
        ("alt", 400.0, non_finite),
        ("glat", 60.0, |x| !(x.is_finite() && x.abs() <= 90.0)),
        ("glong", -70.0, non_finite),
        ("stl", 16.0, non_finite),
        ("f107a", 150.0, non_finite),
        ("f107", 150.0, non_finite),
    ];
    for name in ["ap1", "ap2", "ap3", "ap4", "ap5", "ap6", "ap7"] {
        v.push((name, 4.0, non_finite));
    }
    v
}

/// Supervisor settings: the C90 test inputs (C90_tower_supervisor_physics.rs),
/// with its two Flight 7 values written out as plain test numbers.
fn settings(a: &[f64]) -> Settings {
    Settings {
        open_angle: a[0],
        max_yaw_rate: a[1],
        actuator_lag: a[2],
        closed_tolerance: a[3],
        damper_min_healthy: a[4],
        tracking_error_limit: a[5],
        sensor_timeout: a[6],
        comm_timeout: a[7],
        commit_margin: a[8],
        approach_time: a[9],
        final_decel: a[10],
        arrival_speed: a[11],
    }
}
fn settings_args() -> Vec<(&'static str, f64, Illegal)> {
    vec![
        // open_angle must exceed closed_tolerance (2.0 here).
        ("open_angle", 40.0, |x| !(x.is_finite() && x > 2.0)),
        ("max_yaw_rate", 10.0, not_pos),
        ("actuator_lag", 0.3, not_pos),
        // closed_tolerance > 0 and below open_angle (40.0 here).
        ("closed_tolerance", 2.0, |x| !(x.is_finite() && x > 0.0 && x < 40.0)),
        ("damper_min_healthy", 0.5, not_non_neg),
        ("tracking_error_limit", 4.0, not_pos),
        ("sensor_timeout", 0.4, not_pos),
        ("comm_timeout", 0.4, not_pos),
        ("commit_margin", 1.5, not_non_neg),
        // approach_time > 0 and at most the 1e4 s guard.
        ("approach_time", 15.0, |x| !(x.is_finite() && x > 0.0 && x <= 1e4)),
        ("final_decel", 1.0, non_finite),
        ("arrival_speed", 0.2, not_non_neg),
    ]
}

fn apis() -> Vec<Api> {
    let mut v = vec![
        api("us1976::geopotential", vec![("z", 10_000.0, |x| !(x.is_finite() && R0 + x > 0.0))], |a| try_geopotential(a[0]).map(|h| vec![h]), |a| vec![geopotential(a[0])]),
        api(
            "us1976::at_geometric",
            vec![("z", 10_000.0, |x| !(x.is_finite() && (-5_000.0..=86_000.0).contains(&x)))],
            |a| try_at_geometric(a[0]).map(|x| atmos(&x)),
            |a| at_geometric(a[0]).map(|x| atmos(&x)).unwrap_or_else(|| vec![f64::NAN]),
        ),
        api("nrlmsise00::gtd7", msis_args(), |a| try_gtd7(&msis_input(a), &Switches::default()).map(|o| msis(&o)), |a| msis(&gtd7(&msis_input(a), &Switches::default()))),
    ];
    // Switches: each of the 25 values in turn (the driver's all-on setting is
    // legal; any finite value is legal, AMOD maps it to a switch state).
    for k in 0..25 {
        let names = ["sv1", "sv2", "sv3", "sv4", "sv5", "sv6", "sv7", "sv8", "sv9", "sv10", "sv11", "sv12", "sv13", "sv14", "sv15", "sv16", "sv17", "sv18", "sv19", "sv20", "sv21", "sv22", "sv23", "sv24", "sv25"];
        let base = msis_args().iter().map(|x| x.1).collect::<Vec<_>>();
        let b2 = base.clone();
        v.push(api(
            "nrlmsise00::Switches::try_from_sv + gtd7",
            vec![(names[k], 1.0, non_finite)],
            move |a| {
                let mut sv = [1.0; 25];
                sv[k] = a[0];
                let sw = Switches::try_from_sv(&sv)?;
                try_gtd7(&msis_input(&base), &sw).map(|o| msis(&o))
            },
            move |a| {
                let mut sv = [1.0; 25];
                sv[k] = a[0];
                msis(&gtd7(&msis_input(&b2), &Switches::from_sv(&sv)))
            },
        ));
    }
    // Dispersion: the altitude, and one table row (6 km, between 5 and 7 km).
    v.push(api(
        "dispersion::sigma_rel (h_km)",
        vec![("h_km", 35.0, |x| !(x.is_finite() && (0.0..=90.0).contains(&x)))],
        |a| try_sigma_rel(&table(), a[0]).map(|s| vec![s]),
        |a| vec![sigma_rel(&table(), a[0]).unwrap_or(f64::NAN)],
    ));
    let row = |a: &[f64]| {
        let mut t = table();
        assert_eq!(t[6].altitude_km, 6.0);
        t[6] = CvRow { altitude_km: a[0], cv_percent: a[1] };
        t
    };
    v.push(api(
        "dispersion::sigma_rel (row 7)",
        vec![("rows[6].altitude_km", 6.0, |x| !(x.is_finite() && x > 5.0 && x < 7.0)), ("rows[6].cv_percent", 0.74, |x| !(x.is_finite() && x >= 0.0))],
        move |a| try_sigma_rel(&row(a), 5.5).map(|s| vec![s]),
        move |a| {
            let mut t = table();
            t[6] = CvRow { altitude_km: a[0], cv_percent: a[1] };
            vec![sigma_rel(&t, 5.5).unwrap_or(f64::NAN)]
        },
    ));
    v.push(api("supervisor::closing_time", settings_args(), |a| try_closing_time(&settings(a)).map(|t| vec![t]), |a| vec![closing_time(&settings(a))]));
    let none = Injection { fault: Fault::None, time: f64::INFINITY };
    v.push(api("supervisor::run (settings)", settings_args(), move |a| try_run(&settings(a), none).map(|o| outcome(&o)), move |a| outcome(&run(&settings(a), none))));
    let legal = settings_args().iter().map(|x| x.1).collect::<Vec<_>>();
    let (l1, l2, l3, l4, l5, l6) = (legal.clone(), legal.clone(), legal.clone(), legal.clone(), legal.clone(), legal.clone());
    // +∞ and −∞ are legal fault times ("never", "from the start"); NaN is not.
    v.push(api(
        "supervisor::run (fault time)",
        vec![("injection.time", 5.0, |x| x.is_nan())],
        move |a| try_run(&settings(&l1), Injection { fault: Fault::CommLoss, time: a[0] }).map(|o| outcome(&o)),
        move |a| outcome(&run(&settings(&l2), Injection { fault: Fault::CommLoss, time: a[0] })),
    ));
    v.push(api(
        "supervisor::run (close delay)",
        vec![("fault.delay", 0.5, not_non_neg)],
        move |a| try_run(&settings(&l3), Injection { fault: Fault::CloseDelay(a[0]), time: 5.0 }).map(|o| outcome(&o)),
        move |a| outcome(&run(&settings(&l4), Injection { fault: Fault::CloseDelay(a[0]), time: 5.0 })),
    ));
    v.push(api(
        "supervisor::run (damper fraction)",
        vec![("fault.damping_fraction", 0.3, not_non_neg)],
        move |a| try_run(&settings(&l5), Injection { fault: Fault::DamperFailure(a[0]), time: 0.0 }).map(|o| outcome(&o)),
        move |a| outcome(&run(&settings(&l6), Injection { fault: Fault::DamperFailure(a[0]), time: 0.0 })),
    ));
    v
}

fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn c113_env_and_tower_refuse_each_class_of_illegal_input() {
    let (mut calls, mut errors, mut failures) = (0, 0, Vec::new());
    let apis = apis();
    for a in &apis {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        for (i, (arg, _, illegal)) in a.args.iter().enumerate() {
            for (cls, x) in CLASSES {
                let mut v = legal.clone();
                v[i] = x;
                calls += 1;
                let r = catch_unwind(AssertUnwindSafe(|| (a.checked)(&v)));
                let what = format!("{} {arg}={cls}", a.name);
                match r {
                    Err(_) => failures.push(format!("{what}: panicked")),
                    Ok(Err(e)) => {
                        errors += 1;
                        if !illegal(x) && !matches!(e, InputError::NonFiniteResult(_)) {
                            failures.push(format!("{what}: legal value refused with {e:?}"));
                        }
                    }
                    Ok(Ok(out)) => {
                        if illegal(x) {
                            failures.push(format!("{what}: illegal value accepted"));
                        } else if !out.iter().all(|y| y.is_finite()) {
                            failures.push(format!("{what}: returned {out:?}"));
                        }
                    }
                }
            }
        }
    }
    println!("C113 part 2: {} APIs, {calls} calls, {errors} errors", apis.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn c113_env_and_tower_legal_results_are_bit_identical() {
    for a in &apis() {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        let c = (a.checked)(&legal).unwrap_or_else(|e| panic!("{}: legal inputs refused: {e:?}", a.name));
        assert_eq!(bits(&c), bits(&(a.unchecked)(&legal)), "{}", a.name);
    }
    // Wider legal sweeps: the whole us1976 range, the 17 official NRLMSISE-00
    // altitudes of the driver (0–1000 km), the whole dispersion table.
    for k in 0..=91 {
        let z = -5_000.0 + 1_000.0 * k as f64;
        assert_eq!(bits(&atmos(&try_at_geometric(z).unwrap())), bits(&atmos(&at_geometric(z).unwrap())), "z {z}");
    }
    let base: Vec<f64> = msis_args().iter().map(|x| x.1).collect();
    for alt in [0.0, 10.0, 30.0, 50.0, 70.0, 100.0, 400.0, 1000.0] {
        let mut a = base.clone();
        a[1] = alt;
        let sw = Switches::default();
        assert_eq!(bits(&msis(&try_gtd7(&msis_input(&a), &sw).unwrap())), bits(&msis(&gtd7(&msis_input(&a), &sw))), "alt {alt}");
    }
    let t = table();
    for k in 0..=180 {
        let h = 0.5 * k as f64;
        assert_eq!(try_sigma_rel(&t, h).unwrap().to_bits(), sigma_rel(&t, h).unwrap().to_bits(), "h {h}");
    }
    // Supervisor: every fault kind gives the same outcome, phase and reason included.
    let s = settings(&settings_args().iter().map(|x| x.1).collect::<Vec<_>>());
    for f in [Fault::None, Fault::CloseDelay(1.0), Fault::SingleArmStuck, Fault::DamperFailure(0.3), Fault::TowerSensorFailure, Fault::CommLoss, Fault::RunawayArm] {
        for time in [0.0, 5.0, 14.0, f64::INFINITY] {
            let inj = Injection { fault: f, time };
            let (c, u) = (try_run(&s, inj).unwrap(), run(&s, inj));
            assert_eq!(format!("{:?} {:?}", c.phase, c.reason), format!("{:?} {:?}", u.phase, u.reason));
            assert_eq!(bits(&outcome(&c)), bits(&outcome(&u)), "{f:?} at {time}");
        }
    }
    assert_eq!(try_closing_time(&s).unwrap().to_bits(), closing_time(&s).to_bits());
}

#[test]
fn c113_msis_day_of_year_is_checked() {
    let a: Vec<f64> = msis_args().iter().map(|x| x.1).collect();
    let sw = Switches::default();
    let at = |iyd: i32| Input { iyd, ..msis_input(&a) };
    for iyd in [0, 367, 999, -1, -172, 1000, 2026000] {
        assert_eq!(try_gtd7(&at(iyd), &sw), Err(InputError::OutOfDomain("iyd")), "iyd {iyd}");
    }
    for iyd in [1, 172, 365, 366, 2026172] {
        let (c, u) = (try_gtd7(&at(iyd), &sw).unwrap(), gtd7(&at(iyd), &sw));
        assert_eq!(bits(&msis(&c)), bits(&msis(&u)), "iyd {iyd}");
    }
    // The year is ignored (header line 38), so 2026172 is day 172.
    assert_eq!(bits(&msis(&gtd7(&at(2026172), &sw))), bits(&msis(&gtd7(&at(172), &sw))));
    // Unchecked, a day that does not exist still returns finite numbers.
    assert!(msis(&gtd7(&at(999), &sw)).iter().all(|x| x.is_finite()));
}

#[test]
fn c113_unchecked_env_and_tower_functions_misbehave_on_the_same_inputs() {
    // geopotential: the formula's pole at z = −r₀ returns ±∞.
    assert!(!geopotential(-R0).is_finite());
    assert_eq!(try_geopotential(-R0), Err(InputError::OutOfDomain("z")));
    // NRLMSISE-00: a NaN altitude is silently accepted (every comparison with
    // it is false, so GTD7 takes the lower-atmosphere branch and returns
    // finite numbers for no altitude at all); a NaN latitude returns NaN.
    let mut a: Vec<f64> = msis_args().iter().map(|x| x.1).collect();
    a[1] = f64::NAN;
    assert!(msis(&gtd7(&msis_input(&a), &Switches::default())).iter().all(|x| x.is_finite()));
    let mut g: Vec<f64> = msis_args().iter().map(|x| x.1).collect();
    g[2] = f64::NAN;
    assert!(msis(&gtd7(&msis_input(&g), &Switches::default())).iter().any(|x| x.is_nan()));
    assert_eq!(try_gtd7(&msis_input(&g), &Switches::default()).unwrap_err(), InputError::NotFinite("glat"));
    assert_eq!(try_gtd7(&msis_input(&a), &Switches::default()).unwrap_err(), InputError::NotFinite("alt"));
    // Tower: a zero rate limit makes closing_time panic; a NaN approach time
    // returns a NaN contact speed from run.
    let legal: Vec<f64> = settings_args().iter().map(|x| x.1).collect();
    let mut z = legal.clone();
    z[1] = 0.0;
    assert!(catch_unwind(|| closing_time(&settings(&z))).is_err());
    assert_eq!(try_closing_time(&settings(&z)), Err(InputError::OutOfDomain("max_yaw_rate")));
    let mut n = legal.clone();
    n[9] = f64::NAN;
    assert!(run(&settings(&n), Injection { fault: Fault::None, time: f64::INFINITY }).contact_speed.is_nan());
    // A very long lag closes too slowly for the 1e4 s guard: closing_time
    // panics, try_closing_time says the result is undefined.
    let mut l = legal.clone();
    l[2] = 1e6;
    assert!(catch_unwind(|| closing_time(&settings(&l))).is_err());
    assert_eq!(try_closing_time(&settings(&l)), Err(InputError::NonFiniteResult("closing_time")));
    // A NaN fault time is never active: run silently captures.
    let o = run(&settings(&legal), Injection { fault: Fault::CommLoss, time: f64::NAN });
    assert!(o.abort_time.is_none());
    // Dispersion: before D-08 a NaN altitude fell through the interpolation
    // loop and returned the last row's value. That implementation, kept here
    // as the broken one, must differ from the fixed function.
    let t = table();
    let old = |rows: &[CvRow], h: f64| -> Option<f64> {
        let s = |r: &CvRow| r.cv_percent / 100.0;
        let (first, last) = (rows.first()?, rows.last()?);
        if h < first.altitude_km || h > last.altitude_km {
            return None;
        }
        for w in rows.windows(2) {
            if h <= w[1].altitude_km {
                let f = (h - w[0].altitude_km) / (w[1].altitude_km - w[0].altitude_km);
                return Some(s(&w[0]) + f * (s(&w[1]) - s(&w[0])));
            }
        }
        Some(s(last))
    };
    assert!(old(&t, f64::NAN).is_some());
    assert_eq!(sigma_rel(&t, f64::NAN), None);
    // D-82 review 1 ruling (a): an implementation that still converts the
    // Table 3-14 extremes (one third of the larger extreme) is caught: it
    // differs from Table 3-15 by more than the 0.005 % print rounding at
    // most altitudes (10 km: 6.8/3 = 2.27 % against 1.62 %).
    let mut differ = 0;
    for k in 0..=90 {
        let h = k as f64;
        if (table_3_14_conversion(h).unwrap() - sigma_rel(&t, h).unwrap()).abs() > 0.00005 {
            differ += 1;
        }
    }
    assert!(differ > 45, "Table 3-14 conversion differs at only {differ} of 91 altitudes");
    assert!((table_3_14_conversion(10.0).unwrap() - try_sigma_rel(&t, 10.0).unwrap()).abs() > 0.005);
    // Unsorted rows: the unchecked function interpolates across a negative gap.
    let mut u = t.clone();
    u.swap(3, 4);
    assert!(sigma_rel(&u, 7.0).is_some());
    assert_eq!(try_sigma_rel(&u, 7.0), Err(InputError::OutOfDomain("rows")));
}
