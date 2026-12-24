//! C126 part 2 (D-37): sea-level Rayleigh optical depth against the reference
//! table. Source: P. Kiedron and S. Stierle, "Rayleigh optical depths used by
//! Brewer", NOAA-EPA Brewer Network (NEUBrew), RayleighInBrewer.pdf, created
//! 5/29/09, page 1, Table 1 (λ, τ-HT, τ-Bod, and τ-HT at λ − 1.07 nm).
//! Tolerance rule (from how the table is printed): τ is printed to 4 decimals
//! (half a unit is 5e-5) and λ to 0.1 nm (0.01 nm in the shifted column), so
//! the check allows 5e-5 plus |dτ/dλ| times half the λ print step, with
//! dτ/dλ taken by a central difference over that half step.
//! Pass: every optical depth and every ratio of Table 1 within that allowance;
//! wavelengths outside the formulas' domain are refused. This file covers the
//! sea-level Rayleigh optical depth only, not the whole of C126.
use starship_core::check::InputError;
use starship_core::env::sky::{try_rayleigh_tau_bodhaine, try_rayleigh_tau_hansen_travis};

/// Table 1: λ [nm], τ-HT, τ-Bod.
const TABLE1: [(f64, f64, f64); 5] = [
    (306.3, 1.1051, 1.1122),
    (310.1, 1.0485, 1.0548),
    (313.5, 1.0010, 1.0066),
    (316.8, 0.9574, 0.9625),
    (320.1, 0.9163, 0.9208),
];
/// Table 1 last two columns: λi − 1.07 [nm], τ-HT.
const SHIFTED: [(f64, f64); 5] = [(305.23, 1.1217), (309.03, 1.0641), (312.43, 1.0157), (315.73, 0.9713), (319.03, 0.9294)];

fn allowance(f: fn(f64) -> Result<f64, InputError>, lambda_nm: f64, half_step_nm: f64) -> f64 {
    let lo = f((lambda_nm - half_step_nm) / 1000.0).unwrap();
    let hi = f((lambda_nm + half_step_nm) / 1000.0).unwrap();
    5e-5 + (hi - lo).abs() / 2.0
}

#[test]
fn table1_hansen_travis_and_bodhaine() {
    for (l, ht, bod) in TABLE1 {
        let t_ht = try_rayleigh_tau_hansen_travis(l / 1000.0).unwrap();
        let t_bod = try_rayleigh_tau_bodhaine(l / 1000.0).unwrap();
        let a_ht = allowance(try_rayleigh_tau_hansen_travis, l, 0.05);
        let a_bod = allowance(try_rayleigh_tau_bodhaine, l, 0.05);
        assert!((t_ht - ht).abs() <= a_ht, "HT {l}: {t_ht} vs {ht} (allow {a_ht:e})");
        assert!((t_bod - bod).abs() <= a_bod, "Bod {l}: {t_bod} vs {bod} (allow {a_bod:e})");
    }
    for (l, ht) in SHIFTED {
        let t = try_rayleigh_tau_hansen_travis(l / 1000.0).unwrap();
        let a = allowance(try_rayleigh_tau_hansen_travis, l, 0.005);
        assert!((t - ht).abs() <= a, "HT {l}: {t} vs {ht} (allow {a:e})");
    }
}

#[test]
fn table1_ratio_bodhaine_over_hansen_travis() {
    // The ratio of the two columns hardly moves with λ, so the λ rounding
    // that dominates the check above drops out and the two formulas are
    // tested against each other at the 4-decimal print: the allowance is the
    // ratio's change over ±0.05 nm plus the print's half unit in both columns.
    for (l, ht, bod) in TABLE1 {
        let r = |x: f64| try_rayleigh_tau_bodhaine(x / 1000.0).unwrap() / try_rayleigh_tau_hansen_travis(x / 1000.0).unwrap();
        let printed = bod / ht;
        let a = (r(l + 0.05) - r(l - 0.05)).abs() / 2.0 + printed * (5e-5 / ht + 5e-5 / bod);
        assert!((r(l) - printed).abs() <= a, "ratio {l}: {} vs {printed} (allow {a:e})", r(l));
    }
}

#[test]
fn invalid_wavelengths_are_refused() {
    for f in [try_rayleigh_tau_hansen_travis as fn(f64) -> Result<f64, InputError>, try_rayleigh_tau_bodhaine] {
        assert_eq!(f(0.0), Err(InputError::OutOfDomain("lambda_um")));
        assert_eq!(f(-0.3), Err(InputError::OutOfDomain("lambda_um")));
        assert_eq!(f(f64::NAN), Err(InputError::NotFinite("lambda_um")));
        assert_eq!(f(f64::INFINITY), Err(InputError::NotFinite("lambda_um")));
    }
    // At and below the pole of the Bodhaine denominator (λ ≈ 0.1178 µm).
    assert_eq!(try_rayleigh_tau_bodhaine(0.1), Err(InputError::OutOfDomain("lambda_um")));
    assert_eq!(try_rayleigh_tau_bodhaine(0.05), Err(InputError::OutOfDomain("lambda_um")));
    assert!(try_rayleigh_tau_bodhaine(0.2).unwrap() > 0.0);
}
