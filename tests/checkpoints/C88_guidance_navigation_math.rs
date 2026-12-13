//! C88 — guidance and navigation math fixes (spec §16.9 C88, external audit
//! #2 and #5). Thresholds set before the first run.
//! Pass: (1) closed-loop ascent guidance reaches non-zero burn-out
//! flight-path angles (+5° and −3°): radius within 1 m, speed within
//! 0.01 m/s, γ within 1e−6 rad, and the osculating apogee/perigee equal the
//! values computed analytically from (r, v, γ) by vis-viva and angular
//! momentum within 1 m; the cutoff out-of-plane speed is below 1e−6 m/s and,
//! started in the plane, the inclination is below 1e−9 rad (re-audit #18); (2) the EKF process noise is a PSD in m²/s³: from
//! P = 0, the velocity variance after T seconds is q·T and the position
//! variance q·T³/3 (relative 1e−6, far from Earth so the gravity gradient is
//! negligible), independent of the step size (1 s vs 0.01 s); (3) a singular
//! innovation covariance makes `update_position` return false without
//! panicking and leaves the state and covariance unchanged.
//! The vehicle and states are test inputs, not Starship values.

use nalgebra::{Matrix6, Vector3, Vector4};
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::gnc::ascent::{try_frame, try_initial_guess_cutoff, try_orbit, try_predict, try_solve_cutoff, Cutoff, State, Vehicle};
use starship_core::gnc::ekf::{try_psd_from_sample_sigma, Ekf, State as NavState};

fn fly(cut: &Cutoff, v_out: f64) -> State {
    let veh = Vehicle { thrust: 1.5e6, mdot: 1.5e6 / (370.0 * 9.80665) };
    let r0 = R_EARTH_EQ + 120e3;
    let mut s = State { r: Vector3::new(r0, 0.0, 0.0), v: Vector3::new(100.0, 3000.0, v_out), m: 1.0e5 };
    let n = Vector3::new(0.0, 0.0, 1.0);
    let (cycle, dt) = (2.0, 0.1);
    let mut p: Vector4<f64> = try_initial_guess_cutoff(&s, &n, cut, &veh).unwrap();
    let mut t = 0.0;
    loop {
        p = try_solve_cutoff(&s, &n, cut, &veh, p, dt).unwrap().expect("guidance failed to converge");
        let fr = try_frame(&s, &n).unwrap();
        if p[3] <= cycle {
            return try_predict(&s, &fr, &p, p[3], &veh, dt).unwrap();
        }
        s = try_predict(&s, &fr, &p, cycle, &veh, dt).unwrap();
        t += cycle;
        p[0] += p[1] * cycle;
        p[3] -= cycle;
        assert!(t < 2000.0);
    }
}

#[test]
fn c88_ascent_reaches_non_zero_flight_path_angles() {
    for gamma_deg in [5.0f64, -3.0] {
        let cut = Cutoff { r: R_EARTH_EQ + 200e3, v: 7600.0, gamma: gamma_deg.to_radians() };
        let s = fly(&cut, 20.0);
        let rn = s.r.norm();
        let vr = s.v.dot(&s.r) / rn;
        let gamma = (vr / s.v.norm()).asin();
        // Analytic orbit from (r, v, γ): a from vis-viva, h = r v cos γ.
        let a = 1.0 / (2.0 / cut.r - cut.v * cut.v / MU_EARTH);
        let h = cut.r * cut.v * cut.gamma.cos();
        let e = (1.0 - h * h / (MU_EARTH * a)).sqrt();
        let (ra_an, rp_an) = (a * (1.0 + e), a * (1.0 - e));
        let (ra, rp, inc) = try_orbit(&s).unwrap();
        println!(
            "C88: target γ {gamma_deg}°: r err {:.3} m, v err {:.4} m/s, γ err {:.2e} rad; apogee err {:.3} m, perigee err {:.3} m (analytic {:.1} / {:.1} km)",
            rn - cut.r, s.v.norm() - cut.v, gamma - cut.gamma, ra - ra_an, rp - rp_an,
            (ra_an - R_EARTH_EQ) / 1e3, (rp_an - R_EARTH_EQ) / 1e3
        );
        assert!((rn - cut.r).abs() < 1.0);
        assert!((s.v.norm() - cut.v).abs() < 0.01);
        assert!((gamma - cut.gamma).abs() < 1e-6);
        assert!((ra - ra_an).abs() < 1.0 && (rp - rp_an).abs() < 1.0);
        // Re-audit #18: the cutoff velocity lies in the target plane (the
        // out-of-plane speed is driven to zero) ...
        assert!(s.v.z.abs() < 1e-6, "out-of-plane speed {}", s.v.z);
        // ... and with no initial out-of-plane motion the orbit plane is the
        // target plane itself (normal +z, inclination 0).
        let (_, _, inc0) = try_orbit(&fly(&cut, 0.0)).unwrap();
        println!("C88: out-of-plane speed at cutoff {:.1e} m/s (start 20 m/s; inclination {inc:.2e} rad because the position left the plane); start in plane: inclination {inc0:.1e} rad", s.v.z);
        assert!(inc0.abs() < 1e-9);
    }
}

#[test]
fn c88_process_noise_is_a_psd() {
    let sigma = 0.01; // m/s² per sample at 0.1 s → q in m²/s³
    let q = try_psd_from_sample_sigma(sigma, 0.1).unwrap();
    assert!((q - 1e-5).abs() < 1e-20);
    let t_end = 10.0;
    for dt in [1.0f64, 0.01] {
        let mut f = Ekf { x: NavState::new(1e9, 0.0, 0.0, 0.0, 0.0, 0.0), p: Matrix6::zeros(), accel_psd: q, sigma_r: 1.0 };
        let steps = (t_end / dt).round() as usize;
        for _ in 0..steps {
            f.try_predict(&Vector3::zeros(), dt).unwrap();
        }
        let (pv, pr) = (f.p[(3, 3)], f.p[(0, 0)]);
        let (ev, er) = (pv / (q * t_end) - 1.0, pr / (q * t_end.powi(3) / 3.0) - 1.0);
        println!("C88: dt {dt} s: velocity variance / qT − 1 = {ev:.1e}, position variance / (qT³/3) − 1 = {er:.1e}");
        assert!(ev.abs() < 1e-6 && er.abs() < 1e-6);
    }
}

#[test]
fn c88_singular_innovation_covariance_returns_false() {
    let x = NavState::new(R_EARTH_EQ, 0.0, 0.0, 0.0, 7000.0, 0.0);
    let mut f = Ekf { x, p: Matrix6::zeros(), accel_psd: 0.0, sigma_r: 0.0 };
    let ok = f.try_update_position(&Vector3::new(R_EARTH_EQ + 5.0, 0.0, 0.0)).is_ok();
    assert!(!ok);
    assert_eq!(f.x, x);
    assert_eq!(f.p, Matrix6::zeros());
    // Re-audit #17: a NaN or indefinite innovation covariance is refused too.
    let mut g = Ekf { x, p: Matrix6::identity() * f64::NAN, accel_psd: 0.0, sigma_r: 1.0 };
    assert!(!g.try_update_position(&Vector3::new(R_EARTH_EQ, 0.0, 0.0)).is_ok());
    let mut h = Ekf { x, p: -Matrix6::identity() * 100.0, accel_psd: 0.0, sigma_r: 1.0 };
    assert!(!h.try_update_position(&Vector3::new(R_EARTH_EQ, 0.0, 0.0)).is_ok());
}
