//! C76 — entry over a rotating Earth (spec §16.3 C76: 旋轉地球).
//! Pass: (1) without aerodynamics or J2 the rotating-frame energy integral
//! v²/2 − μ/r − |Ω×r|²/2 drifts < 1e−10 (relative) over 3,000 s; (2) the same
//! motion integrated in an inertial frame and rotated into ECEF agrees within
//! 1 m in position and 1 mm/s in velocity; (3) with Ω = 0, J2 = 0 and zero
//! bank, the 3-DOF model reproduces the planar entry model of C50
//! (gnc::entry) within 1 m in altitude and range and 1 mm/s in speed after
//! 600 s of an aerodynamic entry; (4) the speed, flight-path-angle and heading
//! rates projected from the vector model equal the spherical equations of Lu
//! & Rao (AIAA 2004-0702, eqs. 4–6, dimensional form, heading from north)
//! within 1e−9 relative, with the centrifugal term of eq. (5) taken as
//! + sin γ cos ψ sin φ (derivation below); the sign printed in the paper (−)
//! is reported, not used; (5) with the real Ω, the planar model with
//! `omega_normal` = Ω reproduces the 3-DOF model flying east along the equator
//! to the tolerances of (3), and leaving the rotation out does not.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_atm::entry_atm;
use nalgebra::Vector3;
use starship_core::env::earth::{EGM2008_GM, WGS84_OMEGA, WGS84_A};
use starship_core::gnc::entry::{try_density, try_step as step2, EntryModel, EntryState};
use starship_core::gnc::entry3d::{deriv, try_from_spherical, try_jacobi_point_mass, try_omega, try_step, Aero3, Env3, State3};
#[path = "../support/gates.rs"]
mod gates;

const NO_AERO: Aero3 = Aero3 { mass: 1.0, sref: 0.0, cl: 0.0, cd: 0.0 };

#[test]
fn c76_energy_integral_in_rotating_frame() {
    let env = Env3 { spin: 1.0, j2: 0.0 };
    let mut s = try_from_spherical(20f64.to_radians(), -100f64.to_radians(), WGS84_A + 400e3, 7300.0, 0.5f64.to_radians(), 70f64.to_radians()).unwrap();
    let e0 = try_jacobi_point_mass(&s, 1.0).unwrap();
    let mut worst = 0.0f64;
    for _ in 0..3000 {
        s = try_step(&s, &NO_AERO, 0.0, env, &|_| 0.0, 1.0).unwrap();
        worst = worst.max(((try_jacobi_point_mass(&s, 1.0).unwrap() - e0) / e0).abs());
    }
    println!("C76: rotating-frame energy integral, worst relative drift over 3000 s: {worst:.1e}");
    gates::gate("C76.rotating_energy_drift", worst);
    assert!(worst < 1e-10);
}

#[test]
fn c76_matches_inertial_integration() {
    let env = Env3 { spin: 1.0, j2: 1.0 };
    let s0 = try_from_spherical(26f64.to_radians(), -97f64.to_radians(), WGS84_A + 120e3, 7400.0, -1f64.to_radians(), 95f64.to_radians()).unwrap();
    let (dt, n) = (0.5, 4000);
    let mut s = s0;
    for _ in 0..n {
        s = try_step(&s, &NO_AERO, 0.0, env, &|_| 0.0, dt).unwrap();
    }
    // Inertial frame coincides with ECEF at t = 0.
    let w = try_omega(1.0).unwrap();
    let (mut r, mut v) = (s0.r, s0.v + w.cross(&s0.r));
    let f = |r: &Vector3<f64>| unwrapped::accel(r);
    for _ in 0..n {
        let (k1r, k1v) = (v, f(&r));
        let (k2r, k2v) = (v + k1v * (0.5 * dt), f(&(r + k1r * (0.5 * dt))));
        let (k3r, k3v) = (v + k2v * (0.5 * dt), f(&(r + k2r * (0.5 * dt))));
        let (k4r, k4v) = (v + k3v * dt, f(&(r + k3r * dt)));
        r += (k1r + (k2r + k3r) * 2.0 + k4r) * (dt / 6.0);
        v += (k1v + (k2v + k3v) * 2.0 + k4v) * (dt / 6.0);
    }
    let t = dt * n as f64;
    let (c, sn) = ((WGS84_OMEGA * t).cos(), (WGS84_OMEGA * t).sin());
    let rot = |x: &Vector3<f64>| Vector3::new(c * x.x + sn * x.y, -sn * x.x + c * x.y, x.z);
    let r_e = rot(&r);
    let v_e = rot(&v) - w.cross(&r_e);
    let (dr, dv) = ((r_e - s.r).norm(), (v_e - s.v).norm());
    println!("C76: rotating vs inertial after {t} s (J2 on): |Δr| {dr:.2e} m, |Δv| {dv:.2e} m/s");
    gates::gate("C76.rotating_vs_inertial_position", dr);
    gates::gate("C76.rotating_vs_inertial_velocity", dv);
    assert!(dr < 1.0 && dv < 1e-3);
}

#[test]
fn c76_reduces_to_planar_model() {
    let (mass, sref, cl, cd) = (100_000.0, 400.0, 0.4, 0.8);
    let planar = EntryModel { mass, sref, cl, cd, nose_radius: 1.0, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal: 0.0 };
    let a = Aero3 { mass, sref, cl, cd };
    let env = Env3 { spin: 0.0, j2: 0.0 };
    let (h0, v0, g0) = (121_920.0, 7400.0, -0.8f64.to_radians());
    let mut p = EntryState { h: h0, range: 0.0, v: v0, gamma: g0 };
    let mut s = try_from_spherical(0.0, 0.0, WGS84_A + h0, v0, g0, 90f64.to_radians()).unwrap();
    let atm = entry_atm();
    let rho = |r: &Vector3<f64>| try_density(r.norm() - WGS84_A, &atm).unwrap();
    let dt = 0.05;
    for _ in 0..12_000 {
        p = step2(&p, 0.0, &planar, dt, &atm).unwrap();
        s = try_step(&s, &a, 0.0, env, &rho, dt).unwrap();
    }
    let h = s.r.norm() - WGS84_A;
    let range = WGS84_A * s.r.y.atan2(s.r.x);
    let (dh, dx, dv) = ((h - p.h).abs(), (range - p.range).abs(), (s.v.norm() - p.v).abs());
    println!("C76: 3-DOF (Ω = 0) vs planar after 600 s: h {:.0} m, v {:.1} m/s; |Δh| {dh:.2e} m, |Δrange| {dx:.2e} m, |Δv| {dv:.2e} m/s", p.h, p.v);
    gates::gate("C76.planar_altitude", dh);
    gates::gate("C76.planar_range", dx);
    gates::gate("C76.planar_speed", dv);
    assert!(dh < 1.0 && dx < 1.0 && dv < 1e-3);
}

/// Differences (altitude, range, speed) between the planar model and the 3-DOF
/// model over the real Earth rotation, flying east along the equator.
fn equator_differences(omega_normal: f64) -> (f64, f64, f64) {
    let (mass, sref, cl, cd) = (100_000.0, 400.0, 0.4, 0.8);
    let planar = EntryModel { mass, sref, cl, cd, nose_radius: 1.0, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal };
    let a = Aero3 { mass, sref, cl, cd };
    let env = Env3 { spin: 1.0, j2: 0.0 };
    let (h0, v0, g0) = (121_920.0, 7400.0, -0.8f64.to_radians());
    let mut p = EntryState { h: h0, range: 0.0, v: v0, gamma: g0 };
    let mut s = try_from_spherical(0.0, 0.0, WGS84_A + h0, v0, g0, 90f64.to_radians()).unwrap();
    let atm = entry_atm();
    let rho = |r: &Vector3<f64>| try_density(r.norm() - WGS84_A, &atm).unwrap();
    let dt = 0.05;
    for _ in 0..12_000 {
        p = step2(&p, 0.0, &planar, dt, &atm).unwrap();
        s = try_step(&s, &a, 0.0, env, &rho, dt).unwrap();
    }
    let range = WGS84_A * s.r.y.atan2(s.r.x);
    ((s.r.norm() - WGS84_A - p.h).abs(), (range - p.range).abs(), (s.v.norm() - p.v).abs())
}

#[test]
fn c76_planar_rotation_terms_match_the_vector_model() {
    let (dh, dx, dv) = equator_differences(WGS84_OMEGA);
    println!("C76: 3-DOF (real Ω) vs planar with rotation terms after 600 s, equator: |Δh| {dh:.2e} m, |Δrange| {dx:.2e} m, |Δv| {dv:.2e} m/s");
    assert!(dh < 1.0 && dx < 1.0 && dv < 1e-3);
    // Counterexample: the same flight without the terms.
    let (dh, dx, _) = equator_differences(0.0);
    println!("C76: without the rotation terms: |Δh| {dh:.0} m, |Δrange| {dx:.0} m");
    assert!(dh > 1000.0 || dx > 1000.0);
}

/// Report only: how far the planar model with Ω cos i is from the 3-DOF model
/// on an orbit plane inclined like Flight 10's (26.5°, unofficial), for entry
/// at different latitudes, flying north-east or south-east. The entry position
/// has no source, so this spread is part of C50's uncertainty.
#[test]
fn c76_planar_rotation_on_an_inclined_path_report() {
    let (mass, sref, cl, cd) = (100_000.0, 400.0, 0.4, 0.8);
    let inclination = 26.5f64.to_radians();
    let planar = EntryModel { mass, sref, cl, cd, nose_radius: 1.0, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal: WGS84_OMEGA * inclination.cos() };
    let a = Aero3 { mass, sref, cl, cd };
    let env = Env3 { spin: 1.0, j2: 0.0 };
    let atm = entry_atm();
    let rho = |r: &Vector3<f64>| try_density(r.norm() - WGS84_A, &atm).unwrap();
    let (h0, v0, g0, dt) = (121_920.0, 7415.5, -0.78f64.to_radians(), 0.05);
    let mut worst = 0.0f64;
    for (lat, north) in [(-25.0f64, true), (-20.0, true), (0.0, true), (0.0, false), (20.0, false), (-20.0, false)] {
        let phi = lat.to_radians();
        // Heading of the inertial velocity from cos i = cos φ sin ψ, then
        // the Earth's surface speed is taken off its east component.
        let sin_psi = inclination.cos() / phi.cos();
        let cos_psi = (1.0 - sin_psi * sin_psi).max(0.0).sqrt() * if north { 1.0 } else { -1.0 };
        let r0 = WGS84_A + h0;
        let surface = WGS84_OMEGA * r0 * phi.cos();
        // Relative speed v0·cos γ along (V sinψ − surface, V cosψ): solve for V.
        let horizontal = v0 * g0.cos();
        let v_in = surface * sin_psi + (horizontal * horizontal - (surface * cos_psi).powi(2)).sqrt();
        let psi = (v_in * sin_psi - surface).atan2(v_in * cos_psi);
        let mut p = EntryState { h: h0, range: 0.0, v: v0, gamma: g0 };
        let mut s = try_from_spherical(phi, 0.0, r0, v0, g0, psi).unwrap();
        let mut path = 0.0;
        for _ in 0..12_000 {
            p = step2(&p, 0.0, &planar, dt, &atm).unwrap();
            let n = try_step(&s, &a, 0.0, env, &rho, dt).unwrap();
            path += WGS84_A * s.r.normalize().cross(&n.r.normalize()).norm();
            s = n;
        }
        let (dh, dx, dv) = (s.r.norm() - WGS84_A - p.h, path - p.range, s.v.norm() - p.v);
        println!("C76: 3-DOF minus planar (Ω cos 26.5°), entry latitude {lat}°, heading {}: after 600 s Δh {dh:.0} m, Δrange {:.1} km of {:.0} km, Δv {dv:.1} m/s", if north { "NE" } else { "SE" }, dx / 1e3, path / 1e3);
        worst = worst.max((dx / path).abs());
    }
    println!("C76: worst range difference {:.2} %", worst * 100.0);
}

/// Speed, flight-path-angle and heading rates from the spherical equations
/// (Lu & Rao 2004 eqs. 4–6 in dimensional form). `sign5` is the sign of the
/// sin γ cos ψ sin φ term of eq. (5).
fn lu_rao(lat: f64, r: f64, v: f64, g: f64, psi: f64, lift: f64, drag: f64, sigma: f64, sign5: f64) -> [f64; 3] {
    let w = WGS84_OMEGA;
    let gr = EGM2008_GM / (r * r);
    let (sg, cg, sp, cp, sf, cf) = (g.sin(), g.cos(), psi.sin(), psi.cos(), lat.sin(), lat.cos());
    let vd = -drag - gr * sg + w * w * r * cf * (sg * cf - cg * sf * cp);
    let gd = (lift * sigma.cos() + (v * v / r - gr) * cg) / v + 2.0 * w * cf * sp + w * w * r * cf * (cg * cf + sign5 * sg * cp * sf) / v;
    let pd = (lift * sigma.sin() / cg + v * v / r * cg * sp * lat.tan()) / v - 2.0 * w * (g.tan() * cp * cf - sf) + w * w * r / (v * cg) * sp * sf * cf;
    [vd, gd, pd]
}

/// The same rates projected from the vector model by finite differences of
/// (V, γ, ψ) along the derivative.
fn projected(lat: f64, lon: f64, r: f64, v: f64, g: f64, psi: f64, a: &Aero3, rho: f64, sigma: f64) -> [f64; 3] {
    let s = try_from_spherical(lat, lon, r, v, g, psi).unwrap();
    let d = deriv(&s, a, sigma, Env3 { spin: 1.0, j2: 0.0 }, &|_| rho);
    let polar = |s: &State3| {
        let up = s.r.normalize();
        let east = Vector3::new(-up.y, up.x, 0.0).normalize();
        let north = up.cross(&east);
        let vn = s.v.norm();
        [vn, (s.v.dot(&up) / vn).asin(), s.v.dot(&east).atan2(s.v.dot(&north))]
    };
    let h = 1e-3;
    let fwd = polar(&State3 { r: s.r + d.r * h, v: s.v + d.v * h });
    let bwd = polar(&State3 { r: s.r - d.r * h, v: s.v - d.v * h });
    [(fwd[0] - bwd[0]) / (2.0 * h), (fwd[1] - bwd[1]) / (2.0 * h), (fwd[2] - bwd[2]) / (2.0 * h)]
}

#[test]
fn c76_vector_model_equals_spherical_equations() {
    // Centrifugal acceleration Ω²r cosφ (cosφ û − sinφ n̂); its component on
    // ∂v̂/∂γ = cosγ û − sinγ (cosψ n̂ + sinψ ê) is Ω²r cosφ (cosγ cosφ + sinγ cosψ sinφ).
    let a = Aero3 { mass: 100_000.0, sref: 400.0, cl: 0.4, cd: 0.8 };
    let (mut worst, mut worst_printed) = (0.0f64, 0.0f64);
    for (k, &(lat, psi, g, sigma)) in [(20.0, 70.0, -1.0, 0.0), (-35.0, 200.0, 3.0, 40.0), (50.0, 320.0, -10.0, -60.0), (5.0, 10.0, 20.0, 90.0)].iter().enumerate() {
        let (lat, psi, g, sigma): (f64, f64, f64, f64) = (f64::to_radians(lat), f64::to_radians(psi), f64::to_radians(g), f64::to_radians(sigma));
        let (r, v, rho) = (WGS84_A + 70e3, 6000.0, 1e-4);
        let q = 0.5 * rho * v * v * a.sref / a.mass;
        let p = projected(lat, 0.3 * k as f64, r, v, g, psi, &a, rho, sigma);
        let l = lu_rao(lat, r, v, g, psi, q * a.cl, q * a.cd, sigma, 1.0);
        let lp = lu_rao(lat, r, v, g, psi, q * a.cl, q * a.cd, sigma, -1.0);
        for i in 0..3 {
            let scale = l[i].abs().max(1e-6);
            worst = worst.max((p[i] - l[i]).abs() / scale);
            worst_printed = worst_printed.max((p[i] - lp[i]).abs() / scale);
        }
    }
    println!("C76: vector model vs Lu & Rao eqs. 4–6 (+ sign in eq. 5): worst relative difference {worst:.1e}; with the printed − sign: {worst_printed:.1e}");
    assert!(worst < 1e-9);
}

