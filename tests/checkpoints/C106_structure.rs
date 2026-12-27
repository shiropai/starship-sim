//! C106 — Structure terms: TVC engine inertia, first bending mode, pogo
//! report (spec §16.9; Duet D-27).
//!
//! Sources:
//! - A. L. Greensite, "Analysis and Design of Space Vehicle Flight Control
//!   Systems, Vol. I: Short Period Dynamics", NASA CR-820, 1967,
//!   NTRS 19670020656, https://ntrs.nasa.gov/citations/19670020656
//!   (PDF sha256 5d7064a7767784c6e1016ee704fae40da872dd1fd26e2fdcaa548ee3d6ce7ab9):
//!   eq. (103) p. 29 (engine inertia force term M_R ℓ_R δ̈), eqs. (106), (109)
//!   pp. 29-30 (torque term (I_R + M_R ℓ_R ℓ_c) δ̈), symbol list p. vii
//!   (I_R = I_o + M_R ℓ_R² about the swivel point), eqs. (58)-(61) p. 14
//!   (bending mode), eqs. (147), (150) p. 39 (gyro sees θ + σ q).
//! - "Effects of Structural Flexibility on Launch Vehicle Control Systems",
//!   NASA SP-8036, 1970, NTRS 19700030458 (PDF sha256
//!   2f1dbfb1b7dbc0de413f2520231af2e430af813be4fe5a4536100802e4c7f04b):
//!   printed p. 15 (lateral force in phase with the gimbal angle below the
//!   tail-wags-dog frequency, with the gimbal acceleration above it, 180°
//!   change), printed p. 32 (modal gain).
//! - "Prevention of Coupled Structure-Propulsion Instability (Pogo)",
//!   NASA SP-8055, 1970 (record pogo_prevention_criteria in
//!   data/reference/c106/sources.yaml): structural damping ≤ 1 % of critical
//!   (printed p. 22) and the damping margin examples A = 20 log10(ζ/ζ_N)
//!   (printed p. 27: ζ = 0.01 with ζ_N = 0.005 → +6 dB, ζ_N = 0.02 → −6 dB).
//! - Saturn V AS-503 first lateral mode, data/reference/c106/
//!   saturn_v_as503_modes.yaml (analog: Starship values are not public).
//! Engine masses, inertias, arms and thrust are test inputs (not Raptor 3).
//!
//! Pass (this part only; it does not tick C106): the reaction torque of a
//! swinging engine equals (I_R + M_R ℓ_R ℓ_c) δ̈ to 1e-12 and agrees with the
//! angular-momentum rate to 1e-3 with the error falling at each refinement;
//! the lateral force changes sign at the tail-wags-dog frequency; the
//! bending mode's free decay follows the exact solution at 4th order
//! (> 3.8), its forced response within 0.1 %, and the damping margins match
//! SP-8055 as printed; sensor and modal gain match the hand values; invalid
//! inputs are rejected; pogo is report-only (no number).

use nalgebra::{Matrix3, Rotation3, Vector3};
use starship_core::check::InputError;
use starship_core::physics::structure::{
    pogo_report, try_generalized_force, try_modal_gain, try_sensed_angle, try_tail_wags_dog_frequency, BendingMode, GimballedEngine,
};

fn yaml(rel: &str) -> serde_yaml::Value {
    let p = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{p}"))).unwrap()
}

/// Engine below the vehicle mass centre on −x (aft): gimbal at −ℓ_c, engine
/// c.g. a further ℓ_R aft. Test inputs.
const MR: f64 = 1500.0;
const LR: f64 = 1.3;
const LC: f64 = 25.0;

fn engine() -> GimballedEngine {
    GimballedEngine {
        mass: MR,
        inertia_cg: Matrix3::from_diagonal(&Vector3::new(250.0, 900.0, 900.0)),
        gimbal: Vector3::new(-LC, 0.0, 0.0),
        gimbal_to_cg: Vector3::new(-LR, 0.0, 0.0),
    }
}

#[test]
fn c106_tvc_torque_is_greensite_coefficient() {
    let e = engine();
    let io = e.inertia_cg[(1, 1)];
    let ir = io + MR * LR * LR; // Greensite symbol list: I_R about the swivel point
    let greensite = ir + MR * LR * LC; // eqs. (106), (109): (I_R + M_R ℓ_R ℓ_c)
    for axis in [Vector3::y(), Vector3::z()] {
        let dd = axis * 0.8; // rad/s²
        let t = e.try_reaction_torque(&dd).unwrap();
        let f = e.try_reaction_force(&dd).unwrap();
        println!("C106: δ̈ = {dd:?}: torque {t:?}, force {f:?}; Greensite (I_R + M_R ℓ_R ℓ_c) δ̈ = {:.6}", greensite * 0.8);
        assert!((t.norm() - greensite * 0.8).abs() < 1e-12 * greensite);
        assert!((t.normalize() + axis).norm() < 1e-12, "reaction opposes the swing");
        assert!((f.norm() - MR * LR * 0.8).abs() < 1e-12 * MR, "Greensite eq. (103) term M_R ℓ_R δ̈");
    }
    // Counterexample: the engine's own inertia about its c.g. alone, or about
    // the swivel point alone, is not Greensite's coefficient.
    assert!((io - greensite).abs() > 0.5 * greensite && (ir - greensite).abs() > 0.5 * greensite);
}

/// The vector form against the rate of the engine's angular momentum about
/// the vehicle mass centre for a tilted engine swung from rest with a
/// constant angular acceleration about a skew axis; the engine is moved by an
/// exact rotation (Rodrigues) and differentiated numerically.
#[test]
fn c106_tvc_torque_matches_angular_momentum_rate() {
    let e = GimballedEngine {
        mass: MR,
        inertia_cg: Matrix3::new(300.0, 20.0, -10.0, 20.0, 850.0, 5.0, -10.0, 5.0, 870.0),
        gimbal: Vector3::new(-LC, 0.6, -0.4),
        gimbal_to_cg: Vector3::new(-1.2, 0.3, 0.2),
    };
    let dd = Vector3::new(0.1, 0.7, -0.5);
    let h_at = |t: f64| {
        let rot = Rotation3::new(dd * (0.5 * t * t));
        let w = dd * t; // engine angular velocity relative to the vehicle
        let rho = rot * e.gimbal_to_cg;
        let r_e = e.gimbal + rho;
        let v_e = w.cross(&rho);
        let i_t = rot.matrix() * e.inertia_cg * rot.matrix().transpose();
        i_t * w + r_e.cross(&v_e) * MR
    };
    let expect = -e.try_reaction_torque(&dd).unwrap();
    let mut errs = vec![];
    for dt in [1e-2, 5e-3, 2.5e-3] {
        let rate = (h_at(dt) - h_at(0.0)) / dt;
        errs.push((rate - expect).norm() / expect.norm());
    }
    println!("C106: tilted engine dh/dt vs reaction torque: errors {errs:?}");
    // Forward difference from rest: error ∝ dt (centripetal and δ̇ terms).
    assert!(errs[2] < errs[1] && errs[1] < errs[0] && errs[2] < 1e-3);
}

#[test]
fn c106_tail_wags_dog_phase_reversal() {
    // SP-8036 p. 15: lateral force = thrust component T δ + engine inertia
    // reaction; for δ = δ₀ sin Ωt the reaction is in phase with δ̈ = −Ω² δ.
    let e = engine();
    let thrust = 2.0e6;
    let w_twd = try_tail_wags_dog_frequency(thrust, MR, LR).unwrap();
    let delta0 = 0.01;
    let lateral = |w: f64| {
        let dd = Vector3::new(0.0, -w * w * delta0, 0.0);
        let inertia = e.try_reaction_force(&dd).unwrap().z;
        // Thrust along +x turned by δ about +y: lateral component −T sin δ on z.
        let thrust_z = -thrust * delta0.sin();
        thrust_z + inertia
    };
    let (below, at, above) = (lateral(0.5 * w_twd), lateral(w_twd), lateral(2.0 * w_twd));
    println!("C106: tail-wags-dog Ω = {w_twd:.4} rad/s ({:.3} Hz): lateral force below {below:.3} N, at {at:.3e} N, above {above:.3} N", w_twd / (2.0 * std::f64::consts::PI));
    assert!(below.signum() == (-thrust * delta0).signum(), "below: in phase with the thrust component");
    assert!(above.signum() == -below.signum(), "above: phase reversed");
    // At Ω_twd the two cancel up to sin δ ≈ δ (δ₀ = 0.01 rad: relative 1.7e-5).
    assert!(at.abs() < 2e-5 * thrust * delta0);
    assert!(matches!(try_tail_wags_dog_frequency(0.0, MR, LR), Err(InputError::OutOfDomain(_))));
}

// ---------------------------------------------------------------------------
// Bending mode.

/// RK4 for q̈ = mode.try_accel(q, q̇, Q(t)).
fn integrate<F: Fn(f64) -> f64>(mode: &BendingMode, q0: f64, v0: f64, t_end: f64, n: usize, force: F) -> Vec<(f64, f64)> {
    let h = t_end / n as f64;
    let f = |t: f64, q: f64, v: f64| (v, mode.try_accel(q, v, force(t)).unwrap());
    let (mut q, mut v) = (q0, v0);
    let mut out = vec![(q, v)];
    for i in 0..n {
        let t = i as f64 * h;
        let k1 = f(t, q, v);
        let k2 = f(t + h / 2.0, q + k1.0 * h / 2.0, v + k1.1 * h / 2.0);
        let k3 = f(t + h / 2.0, q + k2.0 * h / 2.0, v + k2.1 * h / 2.0);
        let k4 = f(t + h, q + k3.0 * h, v + k3.1 * h);
        q += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        v += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        out.push((q, v));
    }
    out
}

/// Saturn V AS-503 first lateral mode near liftoff (analog) and SP-8055's
/// largest assumed structural damping.
fn analog_mode() -> BendingMode {
    let modes = yaml("data/reference/c106/saturn_v_as503_modes.yaml");
    let first = &modes["first_lateral_mode_measured"][0];
    let (t, f_hz) = (first[0].as_f64().unwrap(), first[1].as_f64().unwrap());
    let src = yaml("data/reference/c106/sources.yaml");
    let rec = src["records"].as_sequence().unwrap().iter().find(|r| r["id"] == "pogo_prevention_criteria").unwrap();
    let damp = rec["values"].as_sequence().unwrap().iter().find(|v| v["name"] == "max_assumed_structural_damping").unwrap()["value"].as_f64().unwrap();
    println!("C106: analog mode: Saturn V AS-503 first lateral mode {f_hz} Hz at range time {t} s; SP-8055 damping {damp} % of critical");
    BendingMode::try_new(2.0 * std::f64::consts::PI * f_hz, damp / 100.0, 1.0e5).unwrap()
}

#[test]
fn c106_bending_free_decay_exact() {
    let m = analog_mode();
    let (q0, t_end) = (0.02, 20.0);
    let wd = m.omega * (1.0 - m.zeta * m.zeta).sqrt();
    let exact = |t: f64| q0 * (-m.zeta * m.omega * t).exp() * ((wd * t).cos() + m.zeta * m.omega / wd * (wd * t).sin());
    let mut e = vec![];
    for n in [1000, 2000, 4000, 8000] {
        let tr = integrate(&m, q0, 0.0, t_end, n, |_| 0.0);
        let h = t_end / n as f64;
        e.push(tr.iter().enumerate().map(|(k, (q, _))| (q - exact(k as f64 * h)).abs()).fold(0.0, f64::max) / q0);
    }
    let o: Vec<f64> = e.windows(2).map(|p| (p[0] / p[1]).log2()).collect();
    println!("C106: bending free decay: errors {e:?}, orders {o:.3?}");
    assert!(o.iter().all(|&x| x > 3.8), "{o:?}");
    assert!(e[3] < 3e-7); // measured 2.5e-8 at the finest step
}

/// Steady-state amplitude under a harmonic generalized force against the
/// closed-form magnitude 1 / (M √((ω² − Ω²)² + (2ζωΩ)²)), and the resonant
/// peaks for three damping values against SP-8055's ±6 dB examples.
#[test]
fn c106_bending_forced_response_and_sp8055_margins() {
    let base = analog_mode();
    let amp = |m: &BendingMode, w_f: f64| {
        let q0 = 1000.0; // generalized force amplitude [N]
        let t_end = 12.0 / (m.zeta * m.omega); // 12 time constants
        let n = (t_end / 1e-3) as usize;
        let tr = integrate(m, 0.0, 0.0, t_end, n, |t| q0 * (w_f * t).sin());
        let tail = &tr[tr.len() - (2.0 * 2.0 * std::f64::consts::PI / w_f / 1e-3) as usize..];
        let measured = tail.iter().map(|(q, _)| q.abs()).fold(0.0, f64::max);
        let exact = q0 / (m.gen_mass * ((m.omega * m.omega - w_f * w_f).powi(2) + (2.0 * m.zeta * m.omega * w_f).powi(2)).sqrt());
        (measured, exact)
    };
    for ratio in [0.6, 1.0, 1.7] {
        let (meas, ex) = amp(&base, ratio * base.omega);
        println!("C106: forced Ω/ω = {ratio}: amplitude {meas:.6e}, closed form {ex:.6e}");
        assert!((meas - ex).abs() < 1e-3 * ex);
    }
    // SP-8055 printed p. 27: A = 20 log10(ζ/ζ_N); ζ = 0.01 against ζ_N = 0.005
    // is +6 dB and against 0.02 is −6 dB. The resonant peaks of the mode
    // with ζ_N against ζ give the same ratio (peak ∝ 1/ζ).
    let (p01, _) = amp(&base, base.omega);
    for (zn, printed) in [(0.005, 6.0), (0.02, -6.0)] {
        let m = BendingMode { zeta: zn, ..base };
        let (p, _) = amp(&m, m.omega * (1.0 - 2.0 * zn * zn).sqrt());
        let db = 20.0 * (p / p01).log10();
        println!("C106: ζ_N = {zn}: peak ratio {db:.3} dB (SP-8055 prints {printed} dB)");
        assert!((db - printed).abs() < 0.05, "SP-8055 prints whole dB; 20 log10 2 = 6.02");
    }
}

#[test]
fn c106_bending_sensor_and_modal_gain() {
    // Greensite eq. (58), (60): a 2 kN gimbal force at φ = 1.0 and a 500 N
    // aero force at φ = −0.4 (test inputs).
    let q = try_generalized_force(&[(2000.0, 1.0), (500.0, -0.4)]).unwrap();
    assert_eq!(q, 2000.0 - 200.0);
    // Eqs. (147), (150): the gyro sees θ + σ q; SP-8036 p. 32 modal gain φσ/M.
    assert_eq!(try_sensed_angle(0.01, -0.03, 0.2).unwrap(), 0.01 - 0.006);
    assert_eq!(try_modal_gain(1.0, -0.03, 1.0e5).unwrap(), -0.03 / 1.0e5);
    // Errors.
    assert!(matches!(BendingMode::try_new(0.0, 0.01, 1.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(BendingMode::try_new(6.0, -0.01, 1.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(BendingMode::try_new(6.0, 0.01, f64::NAN), Err(InputError::NotFinite(_))));
    assert!(matches!(try_modal_gain(1.0, 1.0, 0.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_generalized_force(&[(f64::INFINITY, 1.0)]), Err(InputError::NotFinite(_))));
    let mut e = engine();
    e.mass = -1.0;
    assert!(matches!(e.try_reaction_torque(&Vector3::y()), Err(InputError::OutOfDomain(_))));
    assert!(matches!(engine().try_reaction_force(&Vector3::new(f64::NAN, 0.0, 0.0)), Err(InputError::NotFinite(_))));
}

#[test]
fn c106_pogo_is_report_only() {
    let r = pogo_report();
    println!("C106: pogo: modelled = {}, {}; missing {:?}", r.modelled, r.reason, r.missing);
    assert!(!r.modelled);
    assert!(r.missing.len() >= 4);
    // The record it points to exists and has no number (unverified).
    let src = yaml("data/reference/c106/sources.yaml");
    let rec = src["records"].as_sequence().unwrap().iter().find(|x| x["id"] == "starship_v3_structural_dynamics").expect("record");
    assert_eq!(rec["status"].as_str(), Some("unverified"));
    assert!(rec.get("values").is_none());
    assert!(r.record.contains("starship_v3_structural_dynamics"));
}
