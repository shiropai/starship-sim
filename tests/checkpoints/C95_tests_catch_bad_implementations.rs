//! C95 — the fixed tests can fail (spec §16.9 C95; review 18 R18-2).
//! Pass: each check C95 repaired rejects a deliberately broken
//! implementation fed to it, while accepting the real one:
//! (1) C30: a filter assuming the noise 100× too small or too large, or the
//! position σ 3× too small or too large, leaves the χ² interval at some epoch
//! (the correct filter stays inside); (2) C50: the old one-sided band (above
//! if peak > limit) gives a nominal verdict different from the committed
//! report, which the C50 snapshot check would reject; (3) C80: a settle time
//! that grows with acceleration, or a missing time, fails the shared
//! monotonicity check; (4) C82: the shared reader refuses an unverified
//! value that carries a stand-in number.

#[path = "C30_ekf_nees.rs"]
mod c30;
#[path = "../support/c95_checks.rs"]
mod c95_checks;

#[test]
fn c95_c30_rejects_wrong_noise_models() {
    let (lo, hi) = c30::interval();
    let (good, _) = c30::anees(1.0, 1.0);
    assert!(good.iter().all(|x| *x > lo && *x < hi));
    for (psd, sr) in [(0.01, 1.0), (100.0, 1.0), (1.0, 1.0 / 3.0), (1.0, 3.0)] {
        let (a, _) = c30::anees(psd, sr);
        assert!(a.iter().any(|x| *x <= lo || *x >= hi), "PSD x{psd}, sigma_r x{sr}: wrong noise model not caught");
    }
}

/// Synthetic peaks (ruling 33): the check must not depend on where C50's own
/// results happen to lie.
#[test]
fn c95_c50_one_sided_band_is_caught() {
    let lim = 358_000.0;
    let one_sided = |q: f64| if 1.25 * q <= lim { "below" } else if q > lim { "above" } else { "within band" };
    for (factor, expected) in [(0.55, "below"), (0.7, "within band"), (1.2, "within band"), (1.5, "above")] {
        assert_eq!(c95_checks::heat_verdict(factor * lim, lim), expected, "{factor} times the limit");
    }
    assert_eq!(one_sided(1.2 * lim), "above", "the old one-sided band would not be caught");
    assert_eq!(one_sided(0.7 * lim), "below", "the old lower side would not be caught");
}

/// Every verdict and count in the committed C50 report is what the shared
/// check gives for the peak stored next to it.
#[test]
fn c95_c50_report_verdicts_are_recomputed() {
    let r: serde_json::Value = serde_json::from_str(include_str!("../../data/reports/c50_entry_heat.json")).unwrap();
    let lim = r["heat_limit_W_m2"].as_f64().unwrap();
    let cases = r["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 18);
    for model in ["barrel", "sphere"] {
        let peak = format!("{model}_peak_heat_W_m2");
        let heat = r["draw_columns"].as_array().unwrap().iter().position(|c| *c == peak.as_str()).unwrap();
        for c in cases {
            assert_eq!(c["nominal"][format!("{model}_heat_verdict")].as_str().unwrap(), c95_checks::heat_verdict(c["nominal"][&peak].as_f64().unwrap(), lim));
            let peaks: Vec<f64> = c["draws"].as_array().unwrap().iter().map(|d| d[heat].as_f64().unwrap()).collect();
            assert_eq!(peaks.len() as u64, r["runs_per_case"].as_u64().unwrap());
            for (key, verdict) in [("below", "below"), ("within_band", "within band"), ("above", "above")] {
                let n = peaks.iter().filter(|q| c95_checks::heat_verdict(**q, lim) == verdict).count() as u64;
                assert_eq!(c["monte_carlo"][format!("{model}_heat_{key}")].as_u64(), Some(n), "{model} {key}");
            }
        }
    }
}

#[test]
fn c95_c80_reversed_or_missing_settle_time_is_caught() {
    let accels = [1.0e-6, 1.5e-6, 2.0e-6, 2.5e-6];
    assert!(c95_checks::check_settle_monotone(&accels, |a| Some(1.0 / a)).is_ok());
    assert!(c95_checks::check_settle_monotone(&accels, Some).is_err(), "growing settle time not caught");
    assert!(c95_checks::check_settle_monotone(&accels, |a| if a > 2e-6 { None } else { Some(1.0 / a) }).is_err(), "missing time not caught");
    assert!(c95_checks::check_settle_monotone(&accels[..2], |a| Some(1.0 / a)).is_err(), "fewer than 3 points not caught");
}

#[test]
fn c95_c82_unverified_read_is_caught() {
    let bad: serde_yaml::Value = serde_yaml::from_str("{ value: null, unit: s, status: unverified, kind: physical }").unwrap();
    assert!(c95_checks::checked_value(&bad, "x").is_err());
    let good: serde_yaml::Value = serde_yaml::from_str("{ value: 3, unit: s, status: analog, kind: physical }").unwrap();
    assert_eq!(c95_checks::checked_value(&good, "x"), Ok(3.0));
}
