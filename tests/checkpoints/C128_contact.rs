//! C128 — Contact model (C90b of ruling 22; spec §16.9; Duet D-26).
//! Pass: a body resting on the rotating ground has zero velocity relative to
//! it; static friction holds on a slope up to tan θ = μ (closed form) and
//! slides beyond it at g(sin θ − μ cos θ); a graze inside one sub-step is
//! detected; separation never raises the energy, and points coming from
//! behind or from the side get no force; a body stuck on a turning plate
//! stops relative to it; after a C32 abort the arm–vehicle clearance is
//! computed geometrically with a vehicle deviation model, for the test
//! dimensions here only (all unverified; review D-26-1 §3.1: the report says
//! "with these test dimensions", never "no contact after a C32 abort", and
//! C77 must be rerun with measured or inferred ranges); the existing contact
//! functions are unchanged (C11, C42).
//!
//! Friction: vector Dahl bristle model of C. W. Russell, J. S. Orr et al.,
//! "Gimbal Bearing Friction in the SLS Core Stage Thrust Vector Control
//! System", AAS 23-155, NASA MSFC 2023, NTRS 20230000439 (PDF sha256
//! 9d222d3146553cf17698ea98f746a491111acdf78b73c1dd7d787bcadef5cf9e),
//! eqs. (4), (5) on PDF p. 7 and (8) on PDF p. 8. Coefficients μ = 0.5 and 0.97 are the dry
//! steel-on-steel ends in data/tower.yaml contact.friction_dry_air_low/high
//! (NASA TN D-5916, analog); both are run, none is picked.
//! The critical slope tan θ = μ and the sliding acceleration g(sin θ − μ cos θ)
//! are the Coulomb closed forms. Ground site: data/vehicle.yaml
//! launch_site.pad2_site_latitude/longitude (unofficial stand-in).
//! Contact stiffness, damping, bristle stiffness and damping, masses and every
//! arm dimension and divert value are test inputs (no public value).

use nalgebra::{Matrix3, Quaternion, Vector3};
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::contact_signature;
use unwrapped::supervisor::{closing_time, run, Fault, Injection, Phase};
use starship_core::env::constants::G0;
use starship_core::env::earth::{point_mass, Geodetic, WGS84_OMEGA};
use starship_core::physics::contact_geometry::{
    try_front_flags, try_hull_arm_distance, try_min_clearance, try_rk4_stick_substeps, try_stick_contact, ArmFace, BodyRhs, Divert, MovingPlane, Rect, StickLoads, StickParams, StickState, VehicleHull,
};
use starship_core::physics::{plane_contact, try_derivative, BodyDeriv, BodyState, ContactParams, InputError, Loads, Plane};

#[path = "../support/tower_settings.rs"]
mod tower_settings;

fn yaml(rel: &str) -> serde_yaml::Value {
    let p = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn friction_ends() -> [f64; 2] {
    let d = yaml("data/tower.yaml");
    let get = |k: &str| {
        assert_eq!(d["contact"][k]["status"].as_str(), Some("analog"));
        d["contact"][k]["value"].as_f64().unwrap()
    };
    [get("friction_dry_air_low"), get("friction_dry_air_high")]
}

fn body(m: f64, r: Vector3<f64>, v: Vector3<f64>) -> BodyState {
    let mut s = BodyState::try_new(r, v, m).unwrap();
    s.w = Vector3::zeros();
    s
}

/// Body derivative with a uniform acceleration plus contact loads.
fn rhs_with<'a>(inertia: Matrix3<f64>, accel: impl Fn(&BodyState) -> Vector3<f64> + 'a) -> Box<BodyRhs<'a>> {
    let inv = inertia.try_inverse().unwrap();
    Box::new(move |_t: f64, x: &BodyState, l: &StickLoads| -> Result<BodyDeriv, InputError> {
        let loads = Loads { force_eci: l.force_eci, accel_eci: accel(x), torque_body: l.torque_body, mdot: 0.0 };
        try_derivative(x, &inertia, &inv, &loads)
    })
}

// ---------------------------------------------------------------------------
// Static friction on a slope.

/// A particle (one contact point at the mass centre) on a fixed plane tilted
/// by θ about x; gravity −z. Returns (final speed, displacement in the last
/// second, mean acceleration over the last second along the slope).
fn slope(theta: f64, mu: f64, seconds: f64) -> (f64, f64, f64) {
    let m = 100.0;
    let n = Vector3::new(0.0, -theta.sin(), theta.cos());
    let p = StickParams { k: 1.0e7, c: 2.0e4, mu, sigma0: 1.0e6, sigma1: 2.0e3 };
    let delta0 = m * G0 * theta.cos() / p.k;
    let plane = move |_t: f64| MovingPlane { origin: Vector3::zeros(), n, v: Vector3::zeros(), w: Vector3::zeros(), rect: None, max_depth: 1.0 };
    let mut x = StickState::try_new(body(m, -n * delta0, Vector3::zeros()), &[Vector3::zeros()], &plane(0.0)).unwrap();
    let mut rhs = rhs_with(Matrix3::identity(), |_| Vector3::new(0.0, 0.0, -G0));
    let dt = 1.0e-3;
    let steps = (seconds / dt) as usize;
    let down = Vector3::new(0.0, -theta.cos(), -theta.sin());
    let (mut pos_1s, mut v_1s) = (0.0, 0.0);
    for k in 0..steps {
        if k == steps - 1000 {
            pos_1s = x.body.r.dot(&down);
            v_1s = x.body.v.dot(&down);
        }
        x = try_rk4_stick_substeps(k as f64 * dt, &x, dt, 10, &[Vector3::zeros()], &plane, &p, rhs.as_mut()).unwrap().0;
    }
    (x.body.v.norm(), x.body.r.dot(&down) - pos_1s, x.body.v.dot(&down) - v_1s)
}

#[test]
fn c128_static_friction_critical_slope() {
    for mu in friction_ends() {
        let crit = mu.atan();
        // Near the limit the bristle is nearly saturated and the last motion
        // dies out slowly; the speed must keep falling (5 s against 10 s)
        // and end at rest.
        let (v_5, _, _) = slope((0.98 * mu).atan(), mu, 5.0);
        let (v_s, d_s, _) = slope((0.98 * mu).atan(), mu, 10.0);
        let (v_l, _, a_l) = slope((1.02 * mu).atan(), mu, 4.0);
        let th = (1.02 * mu).atan();
        let a_exact = G0 * (th.sin() - mu * th.cos());
        println!("C128: μ = {mu}: critical θ = {:.4}°; at tan θ = 0.98 μ speed {v_5:.2e} m/s at 5 s, {v_s:.2e} m/s at 10 s, last-second drift {d_s:.2e} m; at 1.02 μ speed {v_l:.4} m/s, acceleration {a_l:.6} m/s² (closed form {a_exact:.6})", crit.to_degrees());
        assert!(v_s < 1e-8 && d_s.abs() < 1e-7 && v_s < 1e-2 * v_5, "μ = {mu}: should stick below tan θ = μ");
        assert!((a_l - a_exact).abs() < 1e-3 * a_exact.max(1e-3), "μ = {mu}: sliding acceleration");
    }
}

/// Counterexample: the regularised Coulomb friction of contact.rs (no
/// static state) creeps down a slope it should hold.
#[test]
fn c128_regularised_coulomb_creeps() {
    let mu = friction_ends()[0];
    let theta = (0.9 * mu).atan();
    let n = Vector3::new(0.0, -theta.sin(), theta.cos());
    let p = ContactParams { k: 1.0e7, c: 2.0e4, mu, v_slip: 1.0e-3 };
    let plane = Plane { n, d0: 0.0 };
    let m = 100.0;
    let mut s = body(m, -n * (m * G0 * theta.cos() / p.k), Vector3::zeros());
    let inertia = Matrix3::identity();
    let dt = 1.0e-4;
    for _ in 0..20000 {
        s = starship_core::physics::try_rk4_step(0.0, &s, dt, |_, x| {
            let l = plane_contact(x, &[Vector3::zeros()], &plane, &p)?;
            try_derivative(x, &inertia, &inertia, &Loads { force_eci: l.force_eci, accel_eci: Vector3::new(0.0, 0.0, -G0), torque_body: l.torque_body, mdot: 0.0 })
        })
        .unwrap();
    }
    let v = s.v.norm();
    println!("C128: regularised Coulomb on tan θ = 0.9 μ: creep speed {v:.3e} m/s after 2 s");
    assert!(v > 1e-5);
}

// ---------------------------------------------------------------------------
// Resting on the rotating ground (ECEF).

#[test]
fn c128_rest_on_rotating_ground() {
    let d = yaml("data/vehicle.yaml");
    let lat = d["launch_site"]["pad2_site_latitude"]["value"].as_f64().unwrap().to_radians();
    let lon = d["launch_site"]["pad2_site_longitude"]["value"].as_f64().unwrap().to_radians();
    let site = Geodetic { lat, lon, h: 0.0 };
    let era0 = 1.2;
    let plane = move |t: f64| MovingPlane::try_ground_ecef(&site, era0 + WGS84_OMEGA * t, 1.0).unwrap();
    let pl0 = plane(0.0);
    let n0 = pl0.n.normalize();
    // A 2 m cube, 1 t, four bottom corners; resting with the static
    // penetration, moving with the ground.
    let m = 1000.0;
    let a = 1.0;
    let corners: Vec<Vector3<f64>> = [(-a, -a), (a, -a), (a, a), (-a, a)].iter().map(|&(x, y)| Vector3::new(x, y, -a)).collect();
    let p = StickParams { k: 5.0e6, c: 1.0e5, mu: friction_ends()[0], sigma0: 1.0e6, sigma1: 1.0e3 };
    let delta0 = m * 9.79 / (4.0 * p.k);
    // Body z axis along the plane normal.
    let zb = Vector3::z();
    let axis = zb.cross(&n0);
    let ang = zb.dot(&n0).acos();
    let q = nalgebra::UnitQuaternion::from_axis_angle(&nalgebra::Unit::new_normalize(axis), ang);
    let r0 = pl0.origin + n0 * (a - delta0);
    let mut s0 = body(m, r0, pl0.surface_velocity(&r0));
    s0.q = *q.quaternion();
    s0.w = q.inverse() * pl0.w;
    let inertia = Matrix3::identity() * (m * (2.0 * a) * (2.0 * a) / 6.0);
    let mut x = StickState::try_new(s0, &corners, &pl0).unwrap();
    let mut rhs = rhs_with(inertia, |b: &BodyState| point_mass(&b.r).unwrap());
    let dt = 1.0e-3;
    let rel = |x: &StickState, t: f64| {
        let l = try_stick_contact(&x.body, &corners, &plane(t), &p, &x.z, &x.front).unwrap();
        (x.body.v - plane(t).surface_velocity(&x.body.r)).norm().max(l.slip_velocity.iter().map(|v| v.norm()).fold(0.0, f64::max))
    };
    let start_offset = x.body.r - plane(0.0).origin;
    let mut worst_late = 0.0f64;
    let steps = 5000;
    for k in 0..steps {
        let t = k as f64 * dt;
        x = try_rk4_stick_substeps(t, &x, dt, 10, &corners, &plane, &p, rhs.as_mut()).unwrap().0;
        if k >= steps - 1000 {
            worst_late = worst_late.max(rel(&x, t + dt));
        }
    }
    let t_end = steps as f64 * dt;
    // Offset from the plane origin seen in the turning frame (turn back by ω t about z).
    let back = nalgebra::Rotation3::from_axis_angle(&Vector3::z_axis(), -WGS84_OMEGA * t_end);
    let drift = (back * (x.body.r - plane(t_end).origin) - start_offset).norm();
    println!("C128: rest on the rotating ground at the pad site: ground speed {:.3} m/s; worst relative speed in the last second {worst_late:.3e} m/s; position drift relative to the ground {drift:.3e} m", pl0.v.norm());
    assert!(worst_late < 1e-6, "relative velocity should vanish");
    assert!(drift < 1e-4);
    // Counterexample: the same body against a plane fixed in ECI sees the
    // ground speed (≈ 417 m/s at 26° N) as slip.
    let fixed = MovingPlane { v: Vector3::zeros(), w: Vector3::zeros(), ..pl0 };
    let l = try_stick_contact(&s0, &corners, &fixed, &p, &[Vector3::zeros(); 4], &[true; 4]).unwrap();
    assert!(l.slip_velocity[0].norm() > 400.0);
}

// ---------------------------------------------------------------------------
// Grazing.

#[test]
fn c128_graze_inside_one_substep_is_detected() {
    // A point 0.1 µm above a plane moving up at 1 cm/s; the body accelerates
    // away at 300 m/s². The gap g(t) = 1e-7 − 0.01 t + 150 t² dips to −6.7e-8 m
    // at 33 µs and is +6e-7 m at the end of a single 100 µs step.
    let p = StickParams { k: 1.0e5, c: 10.0, mu: 0.5, sigma0: 1.0e6, sigma1: 0.0 };
    let plane = |t: f64| MovingPlane { origin: Vector3::new(0.0, 0.0, 0.01 * t), n: Vector3::z(), v: Vector3::new(0.0, 0.0, 0.01), w: Vector3::zeros(), rect: None, max_depth: 1.0 };
    let x0 = StickState::try_new(body(1.0, Vector3::new(0.0, 0.0, 1e-7), Vector3::zeros()), &[Vector3::zeros()], &plane(0.0)).unwrap();
    let mut rhs = rhs_with(Matrix3::identity(), |_| Vector3::new(0.0, 0.0, 300.0));
    let (x, events) = try_rk4_stick_substeps(0.0, &x0, 1.0e-4, 1, &[Vector3::zeros()], &plane, &p, rhs.as_mut()).unwrap();
    let free_v = 300.0 * 1.0e-4;
    println!("C128: graze: {events} events; v_z after the step {:.9} m/s (free flight {free_v:.9})", x.body.v.z);
    assert!(events >= 1, "graze missed");
    assert!(x.body.v.z > free_v, "the contact should have pushed the body");
}

// ---------------------------------------------------------------------------
// Energy: bouncing and sliding with friction on a finite plane.

#[test]
fn c128_separation_never_adds_energy() {
    let a = 0.5;
    let corners: Vec<Vector3<f64>> = [(-a, -a), (a, -a), (a, a), (-a, a)].iter().map(|&(x, y)| Vector3::new(x, y, -a)).collect();
    let m = 50.0;
    let inertia = Matrix3::identity() * (m * (2.0 * a) * (2.0 * a) / 6.0);
    let plane = |_t: f64| MovingPlane {
        origin: Vector3::zeros(),
        n: Vector3::new(0.0, 0.05, 1.0),
        v: Vector3::zeros(),
        w: Vector3::zeros(),
        rect: Some(Rect { axis_u: Vector3::x(), half_u: 20.0, half_v: 20.0 }),
        max_depth: 0.2,
    };
    for mu in friction_ends() {
        let p = StickParams { k: 2.0e6, c: 2.0e3, mu, sigma0: 5.0e5, sigma1: 3.0e2 };
        let mut s0 = body(m, Vector3::new(0.0, 0.0, 1.2), Vector3::new(1.5, -0.4, -1.0));
        s0.w = Vector3::new(0.8, -1.1, 2.0);
        s0.q = Quaternion::new(0.95, 0.1, -0.2, 0.15).normalize();
        let mut x = StickState::try_new(s0, &corners, &plane(0.0)).unwrap();
        let mut rhs = rhs_with(inertia, |_| Vector3::new(0.0, 0.0, -G0));
        let energy = |x: &StickState| {
            let l = try_stick_contact(&x.body, &corners, &plane(0.0), &p, &x.z, &x.front).unwrap();
            0.5 * m * x.body.v.norm_squared() + 0.5 * x.body.w.dot(&(inertia * x.body.w)) + m * G0 * x.body.r.z + l.stored_energy
        };
        let mut e_prev = energy(&x);
        let e0 = e_prev;
        let mut rise: f64 = 0.0;
        let mut releases = 0;
        let mut sig_prev = 0u64;
        for k in 0..4000 {
            x = try_rk4_stick_substeps(k as f64 * 1e-3, &x, 1e-3, 10, &corners, &plane, &p, rhs.as_mut()).unwrap().0;
            let e = energy(&x);
            rise = rise.max(e - e_prev);
            e_prev = e;
            let sig = try_stick_contact(&x.body, &corners, &plane(0.0), &p, &x.z, &x.front).unwrap().signature;
            releases += (sig_prev & !sig).count_ones();
            sig_prev = sig;
        }
        println!("C128: μ = {mu}: energy {e0:.3} → {e_prev:.3} J, largest rise over a 1 ms step {rise:.3e} J, {releases} point releases");
        assert!(releases > 4, "the case should separate several times");
        assert!(rise <= 1e-9 * e0.abs(), "energy rose by {rise} J");
    }
}

// ---------------------------------------------------------------------------
// Normal checks and the existing functions.

#[test]
fn c128_normal_checks() {
    let p = StickParams { k: 1.0e6, c: 0.0, mu: 0.5, sigma0: 1.0e5, sigma1: 0.0 };
    let base = MovingPlane { origin: Vector3::zeros(), n: Vector3::z(), v: Vector3::zeros(), w: Vector3::zeros(), rect: Some(Rect { axis_u: Vector3::x(), half_u: 1.0, half_v: 1.0 }), max_depth: 0.1 };
    let s = |x: f64, z: f64| body(1.0, Vector3::new(x, 0.0, z), Vector3::zeros());
    let f = |s: &BodyState, pl: &MovingPlane| try_stick_contact(s, &[Vector3::zeros()], pl, &p, &[Vector3::zeros()], &[true]).unwrap().force_eci;
    assert!(f(&s(0.0, -0.01), &base).z > 0.0, "inside: pushes");
    assert_eq!(f(&s(1.5, -0.01), &base), Vector3::zeros(), "outside the rectangle: no force");
    assert_eq!(f(&s(0.0, -0.2), &base), Vector3::zeros(), "behind the plate: no force");
    // A non-unit normal gives the same loads.
    let scaled = MovingPlane { n: Vector3::new(0.0, 0.0, 5.0), ..base };
    assert!((f(&s(0.0, -0.01), &scaled) - f(&s(0.0, -0.01), &base)).norm() < 1e-9);
    // Zero or non-finite normal, bad rectangle and parameters are errors.
    let bad = |pl: MovingPlane| try_stick_contact(&s(0.0, 0.0), &[Vector3::zeros()], &pl, &p, &[Vector3::zeros()], &[true]);
    assert!(matches!(bad(MovingPlane { n: Vector3::zeros(), ..base }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(bad(MovingPlane { n: Vector3::new(f64::NAN, 0.0, 1.0), ..base }), Err(InputError::NotFinite(_))));
    assert!(matches!(bad(MovingPlane { rect: Some(Rect { axis_u: Vector3::z(), half_u: 1.0, half_v: 1.0 }), ..base }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(bad(MovingPlane { max_depth: 0.0, ..base }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_stick_contact(&s(0.0, 0.0), &[Vector3::zeros()], &base, &StickParams { sigma0: 0.0, ..p }, &[Vector3::zeros()], &[true]), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_stick_contact(&s(0.0, 0.0), &[Vector3::zeros()], &base, &p, &[], &[true]), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_stick_contact(&s(0.0, 0.0), &[Vector3::zeros()], &base, &p, &[Vector3::zeros()], &[]), Err(InputError::OutOfDomain(_))));
}

#[test]
fn c128_existing_contact_unchanged() {
    // plane_contact and contact_signature give the same bits as before this
    // change (one state with three points pushing).
    let params = ContactParams { k: 2.0e5, c: 3.0e3, mu: 0.6, v_slip: 0.05 };
    let plane = Plane { n: Vector3::z(), d0: 0.0 };
    let points = [Vector3::new(1.0, 1.0, -1.0), Vector3::new(-1.0, 1.0, -1.0), Vector3::new(0.0, -1.0, -1.0)];
    let mut s = body(500.0, Vector3::new(0.1, -0.2, 0.98), Vector3::new(0.3, 0.1, -0.5));
    s.w = Vector3::new(0.2, -0.1, 0.05);
    let l = plane_contact(&s, &points, &plane, &params).unwrap();
    let bits: Vec<u64> = [l.force_eci.x, l.force_eci.y, l.force_eci.z, l.torque_body.x, l.torque_body.y, l.torque_body.z, l.stored_energy].iter().map(|v| v.to_bits()).collect();
    println!("C128: plane_contact bits {bits:x?}, signature {:b}", contact_signature(&s, &points, &plane, &params));
    assert_eq!(bits, EXPECTED_BITS.to_vec());
    assert_eq!(contact_signature(&s, &points, &plane, &params), 0b111);
}

/// Recorded with contact.rs as on origin/main 8b8d4fb (this change does not
/// touch that file; the test guards it from now on).
const EXPECTED_BITS: [u64; 7] = [0xc0bd6fc468c2a7a6, 0xc0b6a347d5506002, 0x40cf0e0000000006, 0xc0a05e8faaa0bffc, 0x40bfc7c468c2a7a6, 0x40946c07b29ceeae, 0x405e00000000000f];

// ---------------------------------------------------------------------------
// C32 abort: arm–vehicle clearance, computed geometrically for the test
// dimensions (unverified; reported only).

/// Both arm angles (deg open) during one C32 approach and after its abort,
/// with the plant rules of tower/supervisor.rs `run` (first-order lag with a
/// rate limit, 10 ms steps; command open before the commit time, closed
/// after it, open again from the abort; close delay: no motion for the delay;
/// stuck arm: no motion; runaway arm: twice the rate; communication loss:
/// commands frozen at the last value, so arms that were closing keep
/// closing). Index k is time k·0.01 s from tracking start.
fn arm_history(s: &starship_core::tower::supervisor::Settings, inj: Injection, abort: f64, commit: f64, until: f64) -> [Vec<f64>; 2] {
    let dt = 0.01;
    let step = |ang: f64, cmd: f64, rate: f64| ang + ((cmd - ang) / s.actuator_lag).clamp(-rate, rate) * dt;
    let (mut a, mut cmd) = ([s.open_angle; 2], [s.open_angle; 2]);
    let mut out = [vec![a[0]], vec![a[1]]];
    let n = (until / dt).round() as usize;
    for k in 1..=n {
        let t = k as f64 * dt;
        let active = t >= inj.time;
        let target = if t >= commit && t < abort { 0.0 } else { s.open_angle };
        if !(active && inj.fault == Fault::CommLoss) {
            cmd = [target; 2];
        }
        let delayed = matches!(inj.fault, Fault::CloseDelay(d) if active && t < inj.time + d);
        if !delayed {
            a[0] = step(a[0], cmd[0], s.max_yaw_rate);
            if active && inj.fault == Fault::RunawayArm {
                a[1] = step(a[1], cmd[1], 2.0 * s.max_yaw_rate);
            } else if !(active && inj.fault == Fault::SingleArmStuck) {
                a[1] = step(a[1], cmd[1], s.max_yaw_rate);
            }
        }
        out[0].push(a[0]);
        out[1].push(a[1]);
    }
    out
}

/// Test geometry (no public chopstick dimensions): two arms whose closed
/// faces stand 0.5 m off the hull on either side, pivots 15 m behind.
fn arms(hull_r: f64) -> [ArmFace; 2] {
    let gap = 0.5;
    let face = |side: f64| ArmFace { pivot: [-15.0, side * (hull_r + gap)], closed_yaw: 0.0, open_sign: side, length: 25.0, z_bottom: -2.0, z_top: 1.0 };
    [face(1.0), face(-1.0)]
}

#[test]
fn c128_no_contact_after_abort_is_geometric() {
    let s = tower_settings::settings();
    let commit = s.approach_time - closing_time(&s);
    let d = yaml("data/vehicle.yaml");
    assert_eq!(d["super_heavy"]["diameter"]["status"].as_str(), Some("sourced"));
    let hull_r = d["super_heavy"]["diameter"]["value"].as_f64().unwrap() / 2.0;
    let hull = VehicleHull { radius: hull_r, z_bottom: -20.0, z_top: 20.0 };
    let arm = arms(hull_r);
    // Deviation model ends (test inputs): offset at the abort 0 and 0.4 m
    // (towards each arm and away), divert acceleration away from the tower
    // 0 and 1 m/s².
    let faults: Vec<(&str, Fault, f64)> = vec![
        ("close delay 2 s", Fault::CloseDelay(2.0), commit),
        ("single arm stuck", Fault::SingleArmStuck, commit),
        ("runaway arm", Fault::RunawayArm, commit),
        ("damper failure", Fault::DamperFailure(0.2), 0.0),
        ("tower sensor failure late", Fault::TowerSensorFailure, commit + 0.5),
        ("communication loss while closing", Fault::CommLoss, commit + 0.5),
    ];
    for (name, f, at) in faults {
        let inj = Injection { fault: f, time: at };
        let o = run(&s, inj);
        assert_eq!(o.phase, Phase::Abort, "{name}");
        let t_abort = o.abort_time.unwrap();
        let remaining = s.approach_time - t_abort;
        let hist = arm_history(&s, inj, t_abort, commit, t_abort + remaining + 3.0);
        let k0 = (t_abort / 0.01).round() as usize;
        let angle = |i: usize, tau: f64| hist[i][(k0 + (tau / 0.01).round() as usize).min(hist[i].len() - 1)];
        let descent_speed = s.arrival_speed + s.final_decel * remaining;
        let height0 = descent_speed * remaining - 0.5 * s.final_decel * remaining * remaining;
        let mut line = String::new();
        let mut worst_div = f64::INFINITY;
        for acc in [0.0, 1.0] {
            let mut worst = f64::INFINITY;
            for e0 in [[0.0, 0.0], [0.0, 0.4], [0.0, -0.4], [-0.4, 0.0]] {
                let divert = Divert { offset0: e0, accel: [acc, 0.0], descent_speed, descent_decel: s.final_decel, height0 };
                let (dmin, _) = try_min_clearance(&hull, &arm, &divert, &angle, remaining + 3.0, 0.01).unwrap();
                worst = worst.min(dmin);
            }
            line += &format!(" divert {acc} m/s²: {worst:+.3} m ({} with these test dimensions);", if worst > 0.0 { "no contact" } else { "CONTACT" });
            if acc > 0.0 {
                worst_div = worst;
            }
        }
        println!("C128: {name:<34}: abort at {t_abort:.2} s, arms {:.2}°/{:.2}° open then;{line}", hist[0][k0], hist[1][k0]);
        if f == Fault::CommLoss {
            // The arms cannot be commanded open (frozen commands) and keep
            // closing to 0°: the clearance is then the closed-face gap less
            // the offset. The 0.10 m checked here is only 0.5 − 0.4 worked
            // once with this test geometry's inputs; it is not a physical
            // result. Ruling in review D-26-1 §3.2: this case stays "cannot
            // be decided" (both numbers have no source), C90 and the
            // supervisor rules are not changed, and it moves to C36 until
            // C77 has arm dimensions.
            assert!((worst_div - 0.1).abs() < 2e-3, "{name}: closed-arm clearance {worst_div}");
            continue;
        }
        assert!(worst_div > 0.0, "{name}: contact after the abort with the vehicle diverting");
    }
    // Counterexample: the geometric check does see contact when the vehicle
    // drifts 0.6 m into a closed arm.
    let d_hit = try_hull_arm_distance(&hull, &arm[0], 0.0, 0.0, 0.6, 0.0).unwrap();
    assert!(d_hit < 0.0, "{d_hit}");
    // Sampling evidence: halving the time step changes the minimum < 1 mm.
    let inj = Injection { fault: Fault::CommLoss, time: commit + 0.5 };
    let o = run(&s, inj);
    let t_abort = o.abort_time.unwrap();
    let remaining = s.approach_time - t_abort;
    let hist = arm_history(&s, inj, t_abort, commit, t_abort + remaining + 3.0);
    let k0 = (t_abort / 0.01).round() as usize;
    let opening = |i: usize, tau: f64| hist[i][(k0 + (tau / 0.01).round() as usize).min(hist[i].len() - 1)];
    let descent_speed = s.arrival_speed + s.final_decel * remaining;
    let divert = Divert { offset0: [0.0, 0.4], accel: [1.0, 0.0], descent_speed, descent_decel: s.final_decel, height0: descent_speed * remaining - 0.5 * s.final_decel * remaining * remaining };
    let a = try_min_clearance(&hull, &arm, &divert, &opening, remaining + 3.0, 0.02).unwrap().0;
    let b = try_min_clearance(&hull, &arm, &divert, &opening, remaining + 3.0, 0.01).unwrap().0;
    let c = try_min_clearance(&hull, &arm, &divert, &opening, remaining + 3.0, 0.005).unwrap().0;
    println!("C128: clearance at dt 0.02/0.01/0.005 s: {a:.6} {b:.6} {c:.6} m");
    assert!((b - c).abs() < 1e-3);
}

// ---------------------------------------------------------------------------
// Review D-26-1 (2026-12-27).

/// A point mass with one contact point, no gravity, no damping: kinetic
/// energy before and after it passes a 10 m × 10 m plate (normal +z, at z = 0,
/// k = 1e6 N/m, max_depth 0.1 m), and the largest normal force seen.
fn pass_plate(r0: Vector3<f64>, v0: Vector3<f64>, seconds: f64) -> (f64, f64, f64) {
    let m = 1000.0;
    let p = StickParams { k: 1.0e6, c: 0.0, mu: 0.5, sigma0: 1.0e6, sigma1: 0.0 };
    let plane = |_t: f64| MovingPlane { origin: Vector3::zeros(), n: Vector3::z(), v: Vector3::zeros(), w: Vector3::zeros(), rect: Some(Rect { axis_u: Vector3::x(), half_u: 5.0, half_v: 5.0 }), max_depth: 0.1 };
    let pts = [Vector3::zeros()];
    let mut x = StickState::try_new(body(m, r0, v0), &pts, &plane(0.0)).unwrap();
    let mut rhs = rhs_with(Matrix3::identity(), |_| Vector3::zeros());
    let e0 = 0.5 * m * x.body.v.norm_squared();
    let dt = 1.0e-3;
    let mut fmax = 0.0f64;
    for k in 0..(seconds / dt) as usize {
        x = try_rk4_stick_substeps(k as f64 * dt, &x, dt, 10, &pts, &plane, &p, rhs.as_mut()).unwrap().0;
        let l = try_stick_contact(&x.body, &pts, &plane(0.0), &p, &x.z, &x.front).unwrap();
        fmax = fmax.max(l.normal_force[0]);
    }
    (e0, 0.5 * m * x.body.v.norm_squared(), fmax)
}

#[test]
fn c128_review1_no_energy_from_behind_or_the_side() {
    // From 0.2 m below the plate moving up at 1 m/s (500 J): the first
    // version pushed it out with 5,500 J. It must pass with no force.
    let (e0, e1, f) = pass_plate(Vector3::new(0.0, 0.0, -0.2), Vector3::new(0.0, 0.0, 1.0), 0.5);
    println!("C128 review 1: from behind: {e0:.3} J → {e1:.3} J, largest normal force {f:.3} N");
    assert!(e1 <= e0 * (1.0 + 1e-12) && f == 0.0);
    // From the side at 0.05 m depth, sliding in at 1 m/s (first version:
    // 1,394 J).
    let (e0, e1, f) = pass_plate(Vector3::new(-6.0, 0.0, -0.05), Vector3::new(1.0, 0.0, 0.0), 3.0);
    println!("C128 review 1: from the side: {e0:.3} J → {e1:.3} J, largest normal force {f:.3} N");
    assert!(e1 <= e0 * (1.0 + 1e-12) && f == 0.0);
    // Counterexample: from the front (0.05 m above, coming down at 1 m/s) the
    // plate does push, and with c = 0 the bounce returns the same energy.
    let (e0, e1, f) = pass_plate(Vector3::new(0.0, 0.0, 0.05), Vector3::new(0.0, 0.0, -1.0), 0.5);
    println!("C128 review 1: from the front: {e0:.3} J → {e1:.6} J, largest normal force {f:.1} N");
    assert!(f > 0.0 && (e1 / e0 - 1.0).abs() < 1e-6);
    // The flags themselves: behind and beside are not front, above is.
    let plane = MovingPlane { origin: Vector3::zeros(), n: Vector3::z(), v: Vector3::zeros(), w: Vector3::zeros(), rect: Some(Rect { axis_u: Vector3::x(), half_u: 5.0, half_v: 5.0 }), max_depth: 0.1 };
    let flags = |z: f64, x: f64| try_front_flags(&body(1.0, Vector3::new(x, 0.0, z), Vector3::zeros()), &[Vector3::zeros()], &plane).unwrap()[0];
    assert!(flags(0.1, 0.0) && !flags(-0.2, 0.0) && !flags(-0.05, -6.0) && flags(-0.05, 0.0));
}

#[test]
fn c128_review1_stuck_on_a_turning_plate() {
    // A 1 t point on a horizontal plate turning at 0.05 rad/s about the
    // vertical through the point; gravity −z and a tangential load of 0.3 mg
    // that turns with the plate (below μ mg with μ = 0.5). Stuck, the speed
    // relative to the plate must go to 0 (the first version slid 0.74 mm
    // every 5 s relative to the plate, without stopping).
    let (m, wz) = (1000.0, 0.05);
    let p = StickParams { k: 1.0e7, c: 2.0e5, mu: 0.5, sigma0: 1.0e7, sigma1: 1.0e4 };
    let plane = move |_t: f64| MovingPlane { origin: Vector3::zeros(), n: Vector3::z(), v: Vector3::zeros(), w: Vector3::new(0.0, 0.0, wz), rect: None, max_depth: 0.1 };
    let pts = [Vector3::zeros()];
    let delta0 = m * G0 / p.k;
    let mut x = StickState::try_new(body(m, Vector3::new(0.0, 0.0, -delta0), Vector3::zeros()), &pts, &plane(0.0)).unwrap();
    let dt = 1.0e-3;
    let steps = 20_000;
    let mut t_now = 0.0;
    let (mut rel_late, mut pos_15) = (0.0f64, Vector3::zeros());
    for k in 0..steps {
        let t = k as f64 * dt;
        t_now = t;
        let mut rhs = rhs_with(Matrix3::identity(), move |_b: &BodyState| {
            // The load turns with the plate; the RK4 stages see the step's
            // start angle (the load moves 5e-5 rad per step).
            let th = wz * t;
            Vector3::new(0.3 * G0 * th.cos(), 0.3 * G0 * th.sin(), -G0)
        });
        x = try_rk4_stick_substeps(t, &x, dt, 10, &pts, &plane, &p, rhs.as_mut()).unwrap().0;
        let rel = x.body.v - plane(t + dt).surface_velocity(&x.body.r);
        if k == steps - 5000 {
            // Position in the plate frame at 15 s.
            pos_15 = nalgebra::Rotation3::from_axis_angle(&Vector3::z_axis(), -wz * (t + dt)) * x.body.r;
        }
        if k >= steps - 5000 {
            rel_late = rel_late.max(rel.norm());
        }
    }
    let t_end = t_now + dt;
    let pos_end = nalgebra::Rotation3::from_axis_angle(&Vector3::z_axis(), -wz * t_end) * x.body.r;
    let drift = (pos_end - pos_15).xy().norm();
    println!("C128 review 1: turning plate: largest speed relative to the plate over the last 5 s {rel_late:.3e} m/s; motion relative to the plate over the last 5 s {drift:.3e} m");
    assert!(drift < 1e-5, "creeps {drift} m in 5 s");
    assert!(rel_late < 1e-5);
}

#[test]
fn c128_review1_arm_history_matches_closing_time() {
    // arm_history copies the plant rules of tower/supervisor.rs; with no
    // fault and no abort, the arms must reach the closed tolerance after
    // `closing_time` from the commit time (to one 10 ms step).
    let s = tower_settings::settings();
    let commit = s.approach_time - closing_time(&s);
    let inj = Injection { fault: Fault::None, time: 0.0 };
    let hist = arm_history(&s, inj, f64::INFINITY, commit, s.approach_time + 1.0);
    let k_commit = (0..hist[0].len()).find(|&k| k as f64 * 0.01 >= commit).unwrap();
    let k_closed = (0..hist[0].len()).find(|&k| hist[0][k] < s.closed_tolerance && hist[1][k] < s.closed_tolerance).unwrap();
    let t = (k_closed - k_commit + 1) as f64 * 0.01;
    println!("C128 review 1: arm_history closes in {t:.2} s; supervisor closing_time {:.2} s", closing_time(&s));
    assert!((t - closing_time(&s)).abs() <= 0.01 + 1e-9);
}
