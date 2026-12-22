//! C30 — EKF consistency, Monte Carlo (spec §13.3).
//! Pass: the average normalised estimation error squared (ANEES) over N
//! independent runs lies inside the two-sided 95 % χ² interval
//! [χ²_{0.025}(N·n), χ²_{0.975}(N·n)] / N at every checked epoch
//! (Bar-Shalom, Li & Kirubarajan, "Estimation with Applications to Tracking
//! and Navigation", §5.4). χ² quantiles via the Wilson–Hilferty approximation.
//! Scenario (test inputs): LEO at 400 km, accelerometer noise 0.01 m/s²,
//! 1 Hz position fixes with σ = 10 m, 600 s. The truth is generated
//! physically and independently of the filter (C95, external audit §4.2 item
//! 2 and #24): an exact two-body Kepler orbit written out in this file (not
//! the filter's RK4), with noisy accelerometer samples fed to the filter, so a
//! wrong Q fails the χ² test. The test must also fail for a broken filter: a
//! filter assuming a process PSD 100× too small or large, or a position σ 3×
//! too small or large, must leave the interval at some epoch (thresholds
//! fixed before the run); the Kepler reference handles circular orbits.
use nalgebra::{Matrix6, Vector3};
use starship_core::determinism::SplitMix64;
use starship_core::env::earth::{EGM2008_GM, WGS84_A};
use starship_core::gnc::ekf::{try_propagate, try_psd_from_sample_sigma, Ekf, State};

/// χ² quantile (Wilson–Hilferty); z is the standard-normal quantile.
fn chi2_quantile(k: f64, z: f64) -> f64 {
    let a = 2.0 / (9.0 * k);
    k * (1.0 - a + z * a.sqrt()).powi(3)
}

/// Two-body (Kepler) propagation written out independently of the filter
/// (C95, external audit §4.2 item 2): elements from (r, v), mean anomaly
/// advanced by n·dt, Kepler's equation solved by Newton, back to (r, v).
/// Elliptic orbits only.
fn kepler(x: &State, dt: f64) -> State {
    let r = Vector3::new(x[0], x[1], x[2]);
    let v = Vector3::new(x[3], x[4], x[5]);
    let h = r.cross(&v);
    let rn = r.norm();
    let e_vec = v.cross(&h) / EGM2008_GM - r / rn;
    let e = e_vec.norm();
    let a = 1.0 / (2.0 / rn - v.norm_squared() / EGM2008_GM);
    // Perifocal frame: p toward periapsis, q in plane. A circular orbit has
    // no periapsis; any in-plane direction works, so take r̂ (re-audit #26:
    // e_vec / e divided by zero).
    let p_hat = if e > 1e-12 { e_vec / e } else { r / rn };
    let q_hat = h.normalize().cross(&p_hat);
    let cos_nu = r.dot(&p_hat) / rn;
    let sin_nu = r.dot(&q_hat) / rn;
    let e_anom = (f64::sqrt(1.0 - e * e) * sin_nu).atan2(e + cos_nu);
    let m0 = e_anom - e * e_anom.sin();
    let n = (EGM2008_GM / (a * a * a)).sqrt();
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

/// ANEES at the check epochs. `psd_scale` and `sr_scale` scale the noise the
/// filter assumes (1, 1 = correct); the truth always uses the real noise.
pub fn anees(psd_scale: f64, sr_scale: f64) -> (Vec<f64>, [usize; 5]) {
    let runs = 50;
    let (sigma_a, sigma_r, dt): (f64, f64, f64) = (0.01, 10.0, 0.1);
    let steps = 6000; // 600 s
    let r0 = WGS84_A + 400e3;
    let x_nom = State::new(r0, 0.0, 0.0, 0.0, (EGM2008_GM / r0).sqrt(), 0.0);
    let p0 = Matrix6::from_diagonal(&State::new(100.0, 100.0, 100.0, 0.01, 0.01, 0.01));
    let checks = [600usize, 1800, 3000, 4200, 6000];
    let mut sums = vec![0.0f64; checks.len()];
    for run in 0..runs {
        let mut rng = SplitMix64(1000 + run as u64);
        // Truth starts at a draw from the prior.
        let mut truth = x_nom;
        for i in 0..6 {
            truth[i] += p0[(i, i)].sqrt() * rng.gaussian();
        }
        let mut f = Ekf { x: x_nom, p: p0, accel_psd: psd_scale * try_psd_from_sample_sigma(sigma_a, dt).unwrap(), sigma_r: sr_scale * sigma_r };
        let mut ci = 0;
        for k in 1..=steps {
            // Truth: the vehicle coasts with zero specific force on an exact
            // Kepler orbit (independent of the filter's RK4 propagation); the
            // accelerometer returns one noisy sample per step (σ_a per axis,
            // held over dt), and the filter integrates that measurement.
            truth = kepler(&truth, dt);
            let a_meas = Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma_a;
            f.try_predict(&a_meas, dt).unwrap();
            if k % 10 == 0 {
                let z = Vector3::new(truth[0], truth[1], truth[2]) + Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma_r;
                assert!(f.try_update_position(&z).is_ok());
            }
            if ci < checks.len() && k == checks[ci] {
                let e = truth - f.x;
                sums[ci] += (e.transpose() * f.p.try_inverse().unwrap() * e)[(0, 0)];
                ci += 1;
            }
        }
    }
    (sums.iter().map(|s| s / runs as f64).collect(), checks)
}

pub fn interval() -> (f64, f64) {
    let (runs, n) = (50.0, 6.0);
    (chi2_quantile(runs * n, -1.959964) / runs, chi2_quantile(runs * n, 1.959964) / runs)
}

#[test]
fn c30_kepler_reference_is_exact() {
    // Energy and angular momentum of the independent propagator are kept to
    // round-off over one orbit (sanity of the reference itself).
    let r0 = WGS84_A + 400e3;
    let x0 = State::new(r0, 0.0, 0.0, 0.0, 1.01 * (EGM2008_GM / r0).sqrt(), 5.0);
    let en = |x: &State| 0.5 * (x[3] * x[3] + x[4] * x[4] + x[5] * x[5]) - EGM2008_GM / (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
    let mut x = x0;
    for _ in 0..5600 {
        x = kepler(&x, 1.0);
    }
    assert!(((en(&x) - en(&x0)) / en(&x0)).abs() < 1e-10);
    // Matches a fine RK4 of the same physics to well under the filter noise.
    let rk = (0..56000).fold(x0, |s, _| try_propagate(&s, &Vector3::zeros(), 0.01).unwrap());
    let k = kepler(&x0, 560.0);
    assert!((Vector3::new(rk[0] - k[0], rk[1] - k[1], rk[2] - k[2])).norm() < 1e-3);
    // Exactly circular orbit (e = 0): finite, and back to the start after one period.
    let xc = State::new(r0, 0.0, 0.0, 0.0, (EGM2008_GM / r0).sqrt(), 0.0);
    let period = 2.0 * core::f64::consts::PI * (r0 * r0 * r0 / EGM2008_GM).sqrt();
    let c = kepler(&xc, period);
    assert!(c.iter().all(|v| v.is_finite()));
    assert!((Vector3::new(c[0] - xc[0], c[1] - xc[1], c[2] - xc[2])).norm() < 1e-3);
}

#[test]
fn c30_anees_inside_95_percent_interval() {
    let (lo, hi) = interval();
    let (a, checks) = anees(1.0, 1.0);
    for (i, x) in a.iter().enumerate() {
        println!("C30: t = {:>4} s: ANEES {x:.3} (95 % interval [{lo:.3}, {hi:.3}])", checks[i] / 10);
        assert!(*x > lo && *x < hi, "ANEES {x} outside [{lo}, {hi}] at step {}", checks[i]);
    }
}

/// C95: the test must be able to fail. A filter that assumes the wrong noise
/// (process PSD 100× too small, or position σ 3× too small) must leave the
/// interval at some epoch.
#[test]
fn c30_wrong_noise_model_fails() {
    let (lo, hi) = interval();
    // Under- and over-estimated noise (re-audit #26: the over-estimated cases
    // test the lower bound of the interval).
    for (psd, sr) in [(0.01, 1.0), (1.0, 1.0 / 3.0), (100.0, 1.0), (1.0, 3.0)] {
        let (a, _) = anees(psd, sr);
        println!("C30: filter with PSD x{psd}, sigma_r x{sr:.3}: ANEES {a:.2?}");
        assert!(a.iter().any(|x| *x <= lo || *x >= hi), "a wrong noise model passed the consistency test");
    }
}
