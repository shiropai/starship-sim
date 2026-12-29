//! C05 — Orbit conservation: circular orbit, 100 revolutions, point-mass
//! gravity only (spec §13.3). Pass: relative drift of specific energy and
//! angular momentum < 1e−4. Reference: Kepler problem invariants.
//!
//! The test orbit radius is an arbitrary test input (design), not a vehicle
//! value. The step is 1 s rather than the sim's 1 ms so 100 revolutions run in
//! seconds; RK4 truncation error shrinks as h⁴, so passing at 1 s is the
//! stricter test of the scheme.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::point_mass;
use nalgebra::{Matrix3, Vector3};
use starship_core::env::earth::EGM2008_GM;
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};
#[path = "../support/gates.rs"]
mod gates;

fn energy(s: &BodyState) -> f64 {
    0.5 * s.v.norm_squared() - EGM2008_GM / s.r.norm()
}

#[test]
fn c05_circular_orbit_100_revs() {
    let r0 = 6_778_137.0; // test input
    let v0 = (EGM2008_GM / r0).sqrt();
    let period = 2.0 * std::f64::consts::PI * (r0.powi(3) / EGM2008_GM).sqrt();
    let h = 1.0;
    let steps = (100.0 * period / h).ceil() as usize;

    let inertia = Matrix3::identity();
    let mut s = BodyState::try_new(Vector3::new(r0, 0.0, 0.0), Vector3::new(0.0, v0, 0.0), 1.0).unwrap();
    let e0 = energy(&s);
    let h0 = s.r.cross(&s.v).norm();
    let (mut de_max, mut dh_max) = (0.0f64, 0.0f64);
    let mut t = 0.0;
    for i in 0..steps {
        s = try_rk4_step(t, &s, h, |_, x| {
            let loads = Loads { accel_eci: point_mass(&x.r), ..Default::default() };
            try_derivative(x, &inertia, &inertia, &loads)
        }).unwrap();
        t = (i + 1) as f64 * h;
        de_max = de_max.max(((energy(&s) - e0) / e0).abs());
        dh_max = dh_max.max(((s.r.cross(&s.v).norm() - h0) / h0).abs());
    }
    println!("C05: {steps} steps, {:.2} revs, max |ΔE/E| = {de_max:.3e}, max |Δh/h| = {dh_max:.3e}", t / period);
    gates::gate("C05.energy_rel_drift", de_max);
    gates::gate("C05.angmom_rel_drift", dh_max);
    assert!(de_max < 1e-4);
    assert!(dh_max < 1e-4);
}
