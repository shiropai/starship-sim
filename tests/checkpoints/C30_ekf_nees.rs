//! C30 — EKF consistency, Monte Carlo (spec §13.3).
//! Pass: the average normalised estimation error squared (ANEES) over N
//! independent runs lies inside the two-sided 95 % χ² interval
//! [χ²_{0.025}(N·n), χ²_{0.975}(N·n)] / N at every checked epoch
//! (Bar-Shalom, Li & Kirubarajan, "Estimation with Applications to Tracking
//! and Navigation", §5.4). χ² quantiles via the Wilson–Hilferty approximation.
//! Scenario (test inputs): LEO at 400 km, accelerometer noise 0.01 m/s²,
//! 1 Hz position fixes with σ = 10 m, 600 s.

use nalgebra::{Matrix6, Vector3};
use starship_core::determinism::SplitMix64;
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::gnc::ekf::{propagate, Ekf, State};

/// χ² quantile (Wilson–Hilferty); z is the standard-normal quantile.
fn chi2_quantile(k: f64, z: f64) -> f64 {
    let a = 2.0 / (9.0 * k);
    k * (1.0 - a + z * a.sqrt()).powi(3)
}

#[test]
fn c30_anees_inside_95_percent_interval() {
    let runs = 50;
    let n = 6.0;
    let (sigma_a, sigma_r, dt): (f64, f64, f64) = (0.01, 10.0, 0.1);
    let steps = 6000; // 600 s
    let r0 = R_EARTH_EQ + 400e3;
    let x_nom = State::new(r0, 0.0, 0.0, 0.0, (MU_EARTH / r0).sqrt(), 0.0);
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
        let mut f = Ekf { x: x_nom, p: p0, sigma_a, sigma_r };
        let mut ci = 0;
        for k in 1..=steps {
            // Truth: deterministic propagation plus the exact discrete increment of
            // continuous white acceleration noise (covariance q[dt³/3, dt²/2; dt²/2, dt]),
            // i.e. the process model the filter assumes.
            truth = propagate(&truth, &Vector3::zeros(), dt);
            let q = sigma_a * sigma_a;
            let (c11, c21) = ((q * dt * dt * dt / 3.0).sqrt(), q * dt * dt / 2.0);
            let c21 = c21 / c11;
            let c22 = (q * dt - c21 * c21).sqrt();
            for ax in 0..3 {
                let (g1, g2) = (rng.gaussian(), rng.gaussian());
                truth[ax] += c11 * g1;
                truth[ax + 3] += c21 * g1 + c22 * g2;
            }
            f.predict(&Vector3::zeros(), dt);
            if k % 10 == 0 {
                let z = Vector3::new(truth[0], truth[1], truth[2]) + Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian()) * sigma_r;
                f.update_position(&z);
            }
            if ci < checks.len() && k == checks[ci] {
                let e = truth - f.x;
                sums[ci] += (e.transpose() * f.p.try_inverse().unwrap() * e)[(0, 0)];
                ci += 1;
            }
        }
    }
    let lo = chi2_quantile(runs as f64 * n, -1.959964) / runs as f64;
    let hi = chi2_quantile(runs as f64 * n, 1.959964) / runs as f64;
    for (i, s) in sums.iter().enumerate() {
        let anees = s / runs as f64;
        println!("C30: t = {:>4} s: ANEES {anees:.3} (95 % interval [{lo:.3}, {hi:.3}])", checks[i] / 10);
        assert!(anees > lo && anees < hi, "ANEES {anees} outside [{lo}, {hi}] at step {}", checks[i]);
    }
}
