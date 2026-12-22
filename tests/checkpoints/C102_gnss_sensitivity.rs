//! C102 — GNSS noise sensitivity, report only (Duet D-05; G-06-review-1 item 1).
//! Pass (report only, nothing ticked on it): the file's sigma is a / sqrt 3, the
//! C79 budget terms reproduce from it, and the report for the three readings of
//! the bound matches the committed data/reports file.
//!
//! The TruTrak-M HDA spec sheet L31349 p. 1 gives Position < 20 m and
//! Velocity < 0.9 m/s without saying which statistic (G-06-review-1).
//! data/sensors.yaml uses sigma = a / sqrt 3 (GUM JCGM 100:2008 §4.3.7, a
//! bound with no further information). This test re-runs two consumers of
//! that sigma with sigma taken at three readings of the same bound:
//!   - a / 2       【推導】 if the bound were a 95 % (2 sigma) value
//!   - a / sqrt 3  the file's value (11.55 m, 0.52 m/s)
//!   - a           【推導】 the bound read as 1 sigma (G-06-review-1 item 1,
//!                 the conservative end; vertical error larger than
//!                 horizontal is covered by this case)
//! and writes the results to data/reports/c102_gnss_sensitivity.json:
//!   1. C79 dynamic-pressure budget: speed-noise term rho v sigma_v and the
//!      root-sum-square total with the file's wind and density terms
//!      (formula and inputs as in tests/checkpoints/C79_dynamic_pressure_budget.test.ts).
//!   2. EKF consistency: ANEES of the C30 filter when the true GNSS position
//!      noise is the case sigma while the filter keeps assuming the file's
//!      11.55 m; C30's scenario (400 km LEO coast, accelerometer 0.01 m/s²,
//!      50 runs, 600 s) with fixes at the datasheet PVT rate, 10 Hz.
//!      Truth is the same exact two-body Kepler propagation as C30, copied
//!      here (C30's file holds #[test] functions, so it cannot be included).
//!
//! Nothing here is a threshold: the outcome numbers are only reported (D-05).
//! The test fails only if the report on disk is not what this code produces
//! from the current sensors.yaml (regenerate with tools/c102_gnss_sensitivity.sh,
//! i.e. UPDATE_C102=1), or if the file's nominal inputs no longer reproduce
//! the C79 budget written in sensors.yaml (an input sanity check).
use nalgebra::{Matrix6, Vector3};
use serde_json::json;
use starship_core::determinism::SplitMix64;
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::gnc::ekf::{try_psd_from_sample_sigma, Ekf, State};

/// L31349 p. 1 (G-06-review-1, read word for word by the supervisor).
const POS_BOUND_M: f64 = 20.0;
const VEL_BOUND_M_S: f64 = 0.9;
const PVT_HZ: f64 = 10.0;

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn num(v: &serde_yaml::Value, path: &[&str]) -> f64 {
    let mut x = v;
    for k in path {
        x = &x[*k];
    }
    x.as_f64().unwrap_or_else(|| panic!("{} is not a number", path.join(".")))
}

fn sensor<'a>(doc: &'a serde_yaml::Value, id: &str) -> &'a serde_yaml::Value {
    doc["sensors"].as_sequence().unwrap().iter().find(|s| s["id"].as_str() == Some(id)).unwrap_or_else(|| panic!("sensor {id} missing"))
}

/// Exact two-body propagation, identical to tests/checkpoints/C30_ekf_nees.rs.
fn kepler(x: &State, dt: f64) -> State {
    let r = Vector3::new(x[0], x[1], x[2]);
    let v = Vector3::new(x[3], x[4], x[5]);
    let h = r.cross(&v);
    let rn = r.norm();
    let e_vec = v.cross(&h) / MU_EARTH - r / rn;
    let e = e_vec.norm();
    let a = 1.0 / (2.0 / rn - v.norm_squared() / MU_EARTH);
    let p_hat = if e > 1e-12 { e_vec / e } else { r / rn };
    let q_hat = h.normalize().cross(&p_hat);
    let cos_nu = r.dot(&p_hat) / rn;
    let sin_nu = r.dot(&q_hat) / rn;
    let e_anom = (f64::sqrt(1.0 - e * e) * sin_nu).atan2(e + cos_nu);
    let m0 = e_anom - e * e_anom.sin();
    let n = (MU_EARTH / (a * a * a)).sqrt();
    let m = m0 + n * dt;
    let mut ea = m;
    for _ in 0..50 {
        ea -= (ea - e * ea.sin() - m) / (1.0 - e * ea.cos());
    }
    let b = a * (1.0 - e * e).sqrt();
    let (c, s) = (ea.cos(), ea.sin());
    let r_new = p_hat * (a * (c - e)) + q_hat * (b * s);
    let rdot = n * a / (1.0 - e * c);
    let v_new = p_hat * (-a * s * rdot / a) + q_hat * (b * c * rdot / a);
    State::new(r_new.x, r_new.y, r_new.z, v_new.x, v_new.y, v_new.z)
}

const RUNS: usize = 50;
const CHECKS: [usize; 5] = [600, 1800, 3000, 4200, 6000];

/// ANEES at the check epochs: truth GNSS noise `sigma_true`, filter assumes `sigma_filter`.
fn anees(sigma_true: f64, sigma_filter: f64) -> Vec<f64> {
    let (sigma_a, dt) = (0.01, 1.0 / PVT_HZ);
    let r0 = R_EARTH_EQ + 400e3;
    let x_nom = State::new(r0, 0.0, 0.0, 0.0, (MU_EARTH / r0).sqrt(), 0.0);
    let p0 = Matrix6::from_diagonal(&State::new(100.0, 100.0, 100.0, 0.01, 0.01, 0.01));
    let mut sums = vec![0.0f64; CHECKS.len()];
    for run in 0..RUNS {
        let mut rng = SplitMix64(1000 + run as u64);
        let mut truth = x_nom;
        for i in 0..6 {
            truth[i] += p0[(i, i)].sqrt() * rng.gaussian();
        }
        let mut f = Ekf { x: x_nom, p: p0, accel_psd: try_psd_from_sample_sigma(sigma_a, dt).unwrap(), sigma_r: sigma_filter };
        let mut ci = 0;
        for k in 1..=CHECKS[CHECKS.len() - 1] {
            truth = kepler(&truth, dt);
            let a_meas = Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma_a;
            f.try_predict(&a_meas, dt).unwrap();
            let z = Vector3::new(truth[0], truth[1], truth[2]) + Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma_true;
            assert!(f.try_update_position(&z).is_ok());
            if ci < CHECKS.len() && k == CHECKS[ci] {
                let e = truth - f.x;
                sums[ci] += (e.transpose() * f.p.try_inverse().unwrap() * e)[(0, 0)];
                ci += 1;
            }
        }
    }
    sums.iter().map(|s| s / RUNS as f64).collect()
}

/// Two-sided 95 % interval for ANEES over RUNS runs of a 6-state filter
/// (Wilson–Hilferty, as in C30).
fn interval() -> (f64, f64) {
    let k = RUNS as f64 * 6.0;
    let q = |z: f64| {
        let a = 2.0 / (9.0 * k);
        k * (1.0 - a + z * a.sqrt()).powi(3) / RUNS as f64
    };
    (q(-1.959964), q(1.959964))
}

fn r(x: f64, d: i32) -> f64 {
    let s = 10f64.powi(d);
    (x * s).round() / s
}

fn report() -> serde_json::Value {
    let doc: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(root("data/sensors.yaml")).unwrap()).unwrap();
    let speed = sensor(&doc, "ss_nav_speed");
    let alt = sensor(&doc, "ss_nav_altitude");
    let b = &sensor(&doc, "ss_dynamic_pressure")["bias_budget"];
    let (sv_file, sr_file) = (num(speed, &["noise_sigma", "value"]), num(alt, &["noise_sigma", "value"]));
    let (rho, v) = (num(b, &["rho", "value"]), num(b, &["speed", "value"]));
    let q = 0.5 * rho * v * v;
    let wind = rho * v * num(b, &["sigma_wind", "value"]);
    let dens = q * num(b, &["sigma_rho_rel", "value"]);
    let total = |sv: f64| (rho * v * sv).hypot(wind).hypot(dens);

    // Input sanity: the file's nominal sigma reproduces its own C79 budget
    // (written rounded to 0.1 Pa and 1 Pa) and is the a / sqrt 3 of the bounds.
    assert!((rho * v * sv_file - num(b, &["terms", "speed_noise", "value"])).abs() <= 0.05 + 1e-9);
    assert!((total(sv_file) - num(b, &["terms", "total", "value"])).abs() <= 0.5);
    assert_eq!(r(POS_BOUND_M / 3f64.sqrt(), 2), sr_file);
    assert_eq!(r(VEL_BOUND_M_S / 3f64.sqrt(), 2), sv_file);

    let base = total(sv_file);
    let (lo, hi) = interval();
    let cases = [
        ("a/2", "【推導】 bound read as a 95 % (2 sigma) value", 2.0),
        ("a/sqrt3", "file value: GUM §4.3.7 uniform reading of a bound with no statistic", 3f64.sqrt()),
        ("a", "【推導】 bound read as 1 sigma (G-06-review-1 item 1, conservative end)", 1.0),
    ];
    let mut out = Vec::new();
    let mut one_sigma: Option<(Vec<f64>, f64)> = None;
    for (name, basis, div) in cases {
        // The file's rounded values stand for the a / sqrt 3 case.
        let (sr, sv) = if name == "a/sqrt3" { (sr_file, sv_file) } else { (POS_BOUND_M / div, VEL_BOUND_M_S / div) };
        let a = anees(sr, sr_file);
        let t = total(sv);
        if name == "a" {
            one_sigma = Some((a.clone(), t - base));
        }
        println!("C102 {name}: sigma_r {sr:.2} m, sigma_v {sv:.3} m/s; q total {t:.1} Pa ({:+.1} Pa); ANEES {a:.3?} (95 % interval [{lo:.3}, {hi:.3}])", t - base);
        out.push(json!({
            "case": name,
            "basis": basis,
            "sigma_position_m": r(sr, 3),
            "sigma_velocity_m_s": r(sv, 4),
            "c79_dynamic_pressure": {
                "speed_noise_pa": r(rho * v * sv, 1),
                "total_pa": r(t, 1),
                "total_change_pa": r(t - base, 1),
                "total_percent_of_q": r(100.0 * t / q, 2),
            },
            "ekf_anees": {
                "filter_assumes_sigma_position_m": sr_file,
                "epochs_s": CHECKS.iter().map(|k| *k as f64 / PVT_HZ).collect::<Vec<_>>(),
                "anees": a.iter().map(|x| r(*x, 3)).collect::<Vec<_>>(),
                "inside_95_percent_interval": a.iter().map(|x| *x > lo && *x < hi).collect::<Vec<_>>(),
            },
        }));
    }
    // Supervisor note on D-05 (Duet.md, 2026-12-11; docs/duet-review/D-05-review-1.md):
    // the report states what the 1 sigma reading would mean for the EKF and for
    // C30's model limits. Every number in the text comes from the run above.
    let (a1, dq1) = one_sigma.expect("case a");
    let (amin, amax) = a1.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(m, n), x| (m.min(*x), n.max(*x)));
    let all_above = a1.iter().all(|x| *x >= hi);
    let ekf_text = if all_above {
        format!(
            "If the datasheet's {POS_BOUND_M} m is a 1 sigma value, the EKF's current setting (sigma_r = {sr_file} m, the GUM §4.3.7 reading) is overconfident: ANEES is {:.1}–{:.1} at every epoch, {:.1}–{:.1} times the upper end ({:.3}) of the 95 % interval.",
            amin, amax, amin / hi, amax / hi, hi
        )
    } else {
        format!("If the datasheet's {POS_BOUND_M} m is a 1 sigma value, ANEES ranges {:.1}–{:.1} against the 95 % interval [{:.3}, {:.3}]; not above the interval at every epoch.", amin, amax, lo, hi)
    };
    let findings = json!({
        "ekf_if_bound_is_1_sigma": ekf_text,
        "c30_model_limit": format!(
            "C30's NEES consistency holds only under the a/sqrt3 reading of the {POS_BOUND_M} m bound; the spec sheet states no statistic, so C30 does not show that the filter is consistent if the bound is 1 sigma. Until the statistic is known, C30's model limits should say so."
        ),
        "c79_if_bound_is_1_sigma": format!("The C79 dynamic-pressure budget changes by {:+.1} Pa ({:+.1} % of the a/sqrt3 total of {:.1} Pa).", dq1, 100.0 * dq1 / base, base),
        "who_writes_c30_limit": "The C30 model-limit text lives in docs/CHECKPOINTS.md, outside Duet's files; this report carries the statement for the producer to copy.",
    });
    json!({
        "checkpoint": "C102",
        "findings": findings,
        "generator": "tests/checkpoints/C102_gnss_sensitivity.rs via tools/c102_gnss_sensitivity.sh (UPDATE_C102=1)",
        "report_only": "No number here is a pass threshold (Duet D-05).",
        "datasheet": {
            "source": "L3HARRIS_TRUTRAK_M_HDA (L31349 p. 1, G-06-review-1)",
            "position_bound_m": POS_BOUND_M,
            "velocity_bound_m_s": VEL_BOUND_M_S,
            "pvt_rate_hz": PVT_HZ,
            "statistic": "not stated in the spec sheet",
        },
        "c79_inputs": {
            "state": "Flight 7 max-q state from sensors.yaml ss_dynamic_pressure.bias_budget (V2 ascent; the V3 state is not yet simulated)",
            "rho_kg_m3": rho,
            "speed_m_s": v,
            "q_pa": r(q, 1),
            "wind_term_pa": r(wind, 1),
            "density_term_pa": r(dens, 1),
            "file_total_pa": r(base, 1),
        },
        "ekf_scenario": {
            "from": "C30 scenario (tests/checkpoints/C30_ekf_nees.rs) with GNSS fixes at the datasheet PVT rate",
            "orbit": "400 km circular LEO coast, exact two-body truth",
            "accelerometer_sigma_m_s2": 0.01,
            "runs": RUNS,
            "duration_s": CHECKS[CHECKS.len() - 1] as f64 / PVT_HZ,
            "anees_95_percent_interval": [r(lo, 3), r(hi, 3)],
        },
        "cases": out,
    })
}

#[test]
fn c102_gnss_sensitivity_report_is_current() {
    let text = serde_json::to_string_pretty(&report()).unwrap() + "\n";
    let path = root("data/reports/c102_gnss_sensitivity.json");
    if std::env::var("UPDATE_C102").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "data/reports/c102_gnss_sensitivity.json is out of date (tools/c102_gnss_sensitivity.sh)");
}
