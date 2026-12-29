//! C06 — J2 nodal precession (spec §13.3).
//! Pass: secular RAAN rate within 1 % of the analytic
//!   Ω̇ = −(3/2) n J2 (Rₑ/p)² cos i.
//! Reference: J2, Rₑ and μ of EGM2008 (data/earth.yaml egm2008.*).
//!
//! Orbit (test input): a = 7000 km, e = 0, i = 45°, propagated 10 days.
//! Ω is sampled at every ascending-node crossing and a straight line is fitted,
//! which removes the short-period J2 oscillation.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::accel;
use nalgebra::{Matrix3, Vector3};
use starship_core::env::earth::{egm2008_j2, EGM2008_A, EGM2008_GM};
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};

fn raan(s: &BodyState) -> f64 {
    let h = s.r.cross(&s.v);
    h.x.atan2(-h.y)
}

#[test]
fn c06_j2_nodal_precession() {
    let a = 7_000_000.0;
    let inc = 45f64.to_radians();
    let v = (EGM2008_GM / a).sqrt();
    let inertia = Matrix3::identity();
    let mut s = BodyState::try_new(
        Vector3::new(a, 0.0, 0.0),
        Vector3::new(0.0, v * inc.cos(), v * inc.sin()),
        1.0,
    ).unwrap();
    let h = 1.0;
    let t_end = 10.0 * 86_400.0;
    let steps = (t_end / h) as usize;

    let mut samples: Vec<(f64, f64)> = Vec::new();
    let mut t = 0.0;
    let mut unwrap = 0.0;
    let mut last_raan: Option<f64> = None;
    for i in 0..steps {
        let prev = s;
        s = try_rk4_step(t, &s, h, |_, x| {
            let loads = Loads { accel_eci: accel(&x.r), ..Default::default() };
            try_derivative(x, &inertia, &inertia, &loads)
        }).unwrap();
        let t_new = (i + 1) as f64 * h;
        if prev.r.z < 0.0 && s.r.z >= 0.0 {
            // Linear interpolation to the crossing time; Ω from the new state.
            let f = -prev.r.z / (s.r.z - prev.r.z);
            let tc = t + f * h;
            let mut om = raan(&s) + unwrap;
            if let Some(l) = last_raan {
                while om - l > std::f64::consts::PI { unwrap -= 2.0 * std::f64::consts::PI; om -= 2.0 * std::f64::consts::PI; }
                while om - l < -std::f64::consts::PI { unwrap += 2.0 * std::f64::consts::PI; om += 2.0 * std::f64::consts::PI; }
            }
            last_raan = Some(om);
            samples.push((tc, om));
        }
        t = t_new;
    }

    // Least-squares slope.
    let n = samples.len() as f64;
    let (st, so) = samples.iter().fold((0.0, 0.0), |(a, b), (t, o)| (a + t, b + o));
    let (mt, mo) = (st / n, so / n);
    let (num, den) = samples.iter().fold((0.0, 0.0), |(nu, de), (t, o)| (nu + (t - mt) * (o - mo), de + (t - mt).powi(2)));
    let rate_sim = num / den;

    let nmean = (EGM2008_GM / a.powi(3)).sqrt();
    let rate_exact = -1.5 * nmean * egm2008_j2() * (EGM2008_A / a).powi(2) * inc.cos();
    let rel = ((rate_sim - rate_exact) / rate_exact).abs();
    println!(
        "C06: {} node crossings, Ω̇ sim = {:.6e} rad/s ({:.4} °/day), analytic = {:.6e} rad/s ({:.4} °/day), rel err = {:.3e}",
        samples.len(), rate_sim, rate_sim.to_degrees() * 86400.0, rate_exact, rate_exact.to_degrees() * 86400.0, rel
    );
    assert!(samples.len() > 100);
    assert!(rel < 0.01);
}
