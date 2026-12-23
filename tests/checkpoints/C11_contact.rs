//! C11 — Contact model: vehicle at rest and bouncing (spec §13.3).
//! Pass: mechanical energy never increases; 0.1 ms sub-stepping is stable.
//! Reference: energy conservation (a passive contact can only dissipate).
//! All masses, stiffnesses and damping values are test inputs (design).

use nalgebra::{Matrix3, Vector3};
use starship_core::env::constants::G0;
use starship_core::physics::{contact_gaps, contact_signature, try_derivative, plane_contact, try_rk4_substeps_events, BodyState, ContactParams, Loads, Plane};
use starship_core::PHYSICS_DT;

const SUBSTEPS: u32 = 10; // 0.1 ms

struct Case {
    m: f64,
    inertia: Matrix3<f64>,
    points: Vec<Vector3<f64>>,
    params: ContactParams,
}

fn ground() -> Plane {
    Plane { n: Vector3::z(), d0: 0.0 }
}

fn energy(c: &Case, s: &BodyState) -> f64 {
    let ke = 0.5 * s.m * s.v.norm_squared() + s.try_rotational_energy(&c.inertia).unwrap();
    let pe = s.m * G0 * s.r.z;
    ke + pe + plane_contact(s, &c.points, &ground(), &c.params).map_or(f64::NAN, |l| l.stored_energy)
}

/// Runs and returns (final state, max energy increase over any single step, energy history).
fn run(c: &Case, mut s: BodyState, seconds: f64, substeps: u32) -> (BodyState, f64, Vec<f64>) {
    let inv = c.inertia.try_inverse().unwrap();
    let steps = (seconds / PHYSICS_DT) as usize;
    let mut e_prev = energy(c, &s);
    let mut max_rise = f64::NEG_INFINITY;
    let mut hist = vec![e_prev];
    for i in 0..steps {
        let t = i as f64 * PHYSICS_DT;
        // A diverging step is now an error instead of a non-finite state
        // (C92, D-15): treat it as the divergence it is.
        let Ok((next, _)) = try_rk4_substeps_events(
            t,
            &s,
            PHYSICS_DT,
            substeps,
            |_, x| {
                let cl = plane_contact(x, &c.points, &ground(), &c.params)?;
                let loads = Loads {
                    force_eci: cl.force_eci,
                    accel_eci: Vector3::new(0.0, 0.0, -G0),
                    torque_body: cl.torque_body,
                    mdot: 0.0,
                };
                try_derivative(x, &c.inertia, &inv, &loads)
            },
            |x| contact_signature(x, &c.points, &ground(), &c.params),
            |x| contact_gaps(x, &c.points, &ground()),
        ) else {
            return (s, f64::INFINITY, hist);
        };
        s = next;
        let e = energy(c, &s);
        if !e.is_finite() {
            return (s, f64::INFINITY, hist);
        }
        max_rise = max_rise.max(e - e_prev);
        e_prev = e;
        hist.push(e);
    }
    (s, max_rise, hist)
}

fn box_case(k: f64, c: f64) -> Case {
    let m = 1000.0;
    let (a, b, h) = (2.0, 2.0, 1.0);
    Case {
        m,
        inertia: Matrix3::from_diagonal(&Vector3::new(m * (b * b + h * h) / 12.0, m * (a * a + h * h) / 12.0, m * (a * a + b * b) / 12.0)),
        points: vec![
            Vector3::new(1.0, 1.0, -0.5),
            Vector3::new(1.0, -1.0, -0.5),
            Vector3::new(-1.0, 1.0, -0.5),
            Vector3::new(-1.0, -1.0, -0.5),
        ],
        params: ContactParams { k, c, mu: 0.5, v_slip: 0.01 },
    }
}

/// Energy may only rise by floating-point noise relative to the energy scale.
fn tol(c: &Case) -> f64 {
    1e-9 * c.m * G0 * 1.0
}

#[test]
fn c11_resting_vehicle_settles_to_static_equilibrium() {
    let (k, c) = (1.0e7, 2.0e5);
    let case = box_case(k, c);
    let s0 = BodyState::try_new(Vector3::new(0.0, 0.0, 0.5 + 0.01), Vector3::zeros(), case.m).unwrap();
    let (s, max_rise, _) = run(&case, s0, 5.0, SUBSTEPS);
    // Four identical springs share the weight: δ = m g / (4 k).
    let z_eq = 0.5 - case.m * G0 / (4.0 * k);
    let err = (s.r.z - z_eq).abs();
    println!("C11 rest: z = {:.9} m, analytic {:.9} m, |err| = {err:.2e} m, |v| = {:.2e} m/s, max ΔE per step = {max_rise:.2e} J", s.r.z, z_eq, s.v.norm());
    assert!(max_rise <= tol(&case), "energy increased by {max_rise} J");
    assert!(err < 1e-6);
    assert!(s.v.norm() < 1e-6);
    assert!(s.w.norm() < 1e-6);
}

#[test]
fn c11_bouncing_and_tumbling_never_gains_energy() {
    let case = box_case(1.0e7, 2.0e4);
    let mut s0 = BodyState::try_new(Vector3::new(0.0, 0.0, 2.0), Vector3::new(1.0, 0.0, 0.0), case.m).unwrap();
    s0.w = Vector3::new(0.8, -0.5, 0.3); // lands on one corner, then the others
    let (s, max_rise, hist) = run(&case, s0, 10.0, SUBSTEPS);
    let lost = hist[0] - *hist.last().unwrap();
    println!("C11 bounce: E0 = {:.1} J, E_end = {:.1} J (lost {lost:.1} J), max ΔE per step = {max_rise:.2e} J, z_end = {:.4}", hist[0], hist.last().unwrap(), s.r.z);
    assert!(max_rise <= tol(&case), "energy increased by {max_rise} J");
    assert!(lost > 0.0);
}

#[test]
fn c11_substeps_keep_stiff_contact_stable() {
    // Per corner k/m = 1e10 / 250 kg → ω ≈ 6.3e3 rad/s, light damping ζ = 0.05.
    // RK4 is unstable for ωh ≳ 2.8, so a plain 1 ms step (ωh ≈ 6.3) diverges,
    // while 0.1 ms sub-steps (ωh ≈ 0.63) must stay stable and dissipative.
    let k: f64 = 1.0e10;
    let m_corner = 250.0;
    let c = 2.0 * 0.05 * (k * m_corner).sqrt();
    let case = box_case(k, c);
    let s0 = BodyState::try_new(Vector3::new(0.0, 0.0, 0.6), Vector3::zeros(), case.m).unwrap();
    let (s_sub, rise_sub, _) = run(&case, s0, 2.0, SUBSTEPS);
    let (_, rise_plain, _) = run(&case, s0, 2.0, 1);
    let z_eq = 0.5 - case.m * G0 / (4.0 * k);
    println!(
        "C11 stiff: 0.1 ms max ΔE per step = {rise_sub:.2e} J, z_end − z_eq = {:.2e} m; 1 ms max ΔE per step = {rise_plain:.2e} J",
        s_sub.r.z - z_eq
    );
    assert!(rise_sub <= tol(&case), "0.1 ms sub-steps gained {rise_sub} J");
    assert!((s_sub.r.z - z_eq).abs() < 1e-6, "did not settle");
    assert!(!(rise_plain <= tol(&case)), "1 ms was expected to be unstable here");
}
