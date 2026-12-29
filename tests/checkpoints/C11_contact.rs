//! C11 — Contact model: vehicle at rest and bouncing (spec §13.3).
//! Pass: mechanical energy never increases; 0.1 ms sub-stepping is stable.
//! Reference: energy conservation (a passive contact can only dissipate).
//! All masses, stiffnesses and damping values are test inputs (design).

use nalgebra::{Matrix3, Vector3};
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::contact_signature;
use starship_core::env::constants::G0;
use starship_core::physics::{contact_gaps, try_derivative, plane_contact, try_rk4_substeps_events, BodyState, ContactParams, Loads, Plane};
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

/// Force, torque, signature and gaps written out point by point in inertial
/// axes, straight from the definitions in `physics::contact`'s header.
/// `body_torque` false leaves the torque in inertial axes (the broken version).
fn by_definition(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams, body_torque: bool) -> (Vector3<f64>, Vector3<f64>, u64, Vec<(f64, f64)>) {
    let rot = s.try_attitude().unwrap();
    let (mut force, mut torque, mut signature, mut gaps) = (Vector3::zeros(), Vector3::zeros(), 0u64, Vec::new());
    for (i, b) in points.iter().enumerate() {
        let arm = rot * b;
        let vel = s.v + (rot * s.w).cross(&arm);
        let (gap, rate) = (plane.n.dot(&(s.r + arm)) - plane.d0, plane.n.dot(&vel));
        gaps.push((gap, rate));
        let push = -p.k * gap - p.c * rate;
        if gap >= 0.0 || push <= 0.0 {
            continue;
        }
        signature |= 1 << i;
        let slip = vel - plane.n * rate;
        let speed = slip.norm();
        let friction = if speed > 0.0 { -slip / speed * p.mu * push * (speed / p.v_slip).min(1.0) } else { Vector3::zeros() };
        let f = plane.n * push + friction;
        force += f;
        torque += arm.cross(&f);
    }
    (force, if body_torque { rot.inverse() * torque } else { torque }, signature, gaps)
}

/// The contact code works in body axes (C48); it must agree with the
/// definition in inertial axes for tilted, spinning bodies and tilted planes.
#[test]
fn c11_contact_agrees_with_its_definition_in_inertial_axes() {
    const RELATIVE: f64 = 1e-10; // rounding: about 1e-15 m on gaps of 1e-3 m and more
    let p = ContactParams { k: 1e8, c: 1e6, mu: 0.3, v_slip: 0.01 };
    let points = [Vector3::new(2.0, 1.5, 0.0), Vector3::new(2.0, -1.5, 0.0), Vector3::new(-2.0, 0.0, 1.5), Vector3::new(-2.0, 0.0, -1.5)];
    let (mut pushing, mut apart, mut broken) = (0, 0, 0);
    for i in 0..500 {
        let u = |j: u32| ((i * 7 + j) as f64 * 0.618_033_988_749_895 + j as f64 * 0.37).fract() * 2.0 - 1.0;
        let mut s = BodyState::try_new(Vector3::new(u(1), u(2), 2.0 + 2.0 * u(3)), Vector3::new(u(4), u(5), u(6)), 1e5).unwrap();
        s.q = nalgebra::Quaternion::new(u(7), u(8), u(9), u(10) + 1.5);
        s.w = Vector3::new(u(11), u(12), u(13));
        let plane = Plane { n: Vector3::new(0.3 * u(14), 0.3 * u(15), 1.0).normalize(), d0: 0.2 * u(16) };
        let (force, torque, signature, gaps) = by_definition(&s, &points, &plane, &p, true);
        let got = plane_contact(&s, &points, &plane, &p).unwrap();
        let scale = force.norm().max(p.k * 1e-3);
        assert!((got.force_eci - force).norm() <= RELATIVE * scale, "case {i}: force {:?} {force:?}", got.force_eci);
        assert!((got.torque_body - torque).norm() <= RELATIVE * scale * 4.0, "case {i}: torque {:?} {torque:?}", got.torque_body);
        assert_eq!(contact_signature(&s, &points, &plane, &p), signature, "case {i}");
        assert_eq!(got.in_contact, signature.count_ones() as usize, "case {i}");
        for (a, b) in contact_gaps(&s, &points, &plane).iter().zip(&gaps) {
            assert!((a.0 - b.0).abs() < 1e-13 && (a.1 - b.1).abs() < 1e-13, "case {i}: {a:?} {b:?}");
        }
        if signature == 0 { apart += 1 } else { pushing += 1 }
        let wrong = by_definition(&s, &points, &plane, &p, false).1;
        broken += usize::from((got.torque_body - wrong).norm() > RELATIVE * scale * 4.0);
    }
    assert!(pushing > 100 && apart > 50, "{pushing} {apart}");
    assert!(broken > 100, "a torque left in inertial axes must be caught: {broken}");
}
