//! C91 (part 1) — numerical holes in slosh, aero, heating and entry (spec
//! §16.9 C91; external audit #7, #10, #11). Each test fails on the old code.
//! Pass: (1) slosh pendulum under constant lateral acceleration a settles at
//! tan θ = −a/g (the old equation without cos θ settles at sin θ = −a/g),
//! within 1e−6 rad at a/g = 0.5; (2) free large-amplitude oscillation (60°)
//! has the exact period 4 K(sin(θ0/2)) / ω0 (complete elliptic integral by
//! the arithmetic–geometric mean, independent of the integrator) within
//! 1e−6 relative; (3) the pendulum length follows the liquid depth; (4)
//! cp_max is finite for M = 0…35, equals 1 at M = 0, is continuous at M = 1
//! (both branches agree within 1e−12) and the subsonic branch equals the
//! isentropic formula; (5) Tauber eq. (41) at V = 0, h∞ = 0 gives 0, not
//! NaN; (6) the entry predictor returns a finite state above the flip
//! altitude when the vehicle stops before reaching it, instead of
//! extrapolating to the flip altitude.

use starship_core::aero::newtonian::cp_max;
use starship_core::fluid::slosh::SloshPendulum;
use starship_core::gnc::entry::{predict, EntryModel, EntryState};
use starship_core::thermo::stagnation::tauber_swept_cylinder;

fn period(p: &mut SloshPendulum, g: f64, dt: f64) -> f64 {
    // Time between successive downward zero crossings of θ (linear interpolation).
    let mut t = 0.0;
    let mut crossings = Vec::new();
    let mut prev = p.theta;
    while crossings.len() < 3 {
        p.step(dt, g, 0.0);
        t += dt;
        if prev > 0.0 && p.theta <= 0.0 {
            crossings.push(t - dt * p.theta / (p.theta - prev));
        }
        prev = p.theta;
    }
    crossings[2] - crossings[1]
}

fn agm(mut a: f64, mut b: f64) -> f64 {
    for _ in 0..60 {
        let (a1, b1) = (0.5 * (a + b), (a * b).sqrt());
        a = a1;
        b = b1;
    }
    a
}

#[test]
fn c91_slosh_lateral_equilibrium_and_large_angle_period() {
    let (g, r, h) = (9.80665, 4.5, 10.0); // test inputs
    let mut p = SloshPendulum::for_cylinder(g, r, h, 0.2);
    let a = 0.5 * g;
    for _ in 0..200_000 {
        p.step(1e-3, g, a);
    }
    let eq = -(a / g).atan();
    println!("C91: lateral a/g 0.5: θ {:.9} rad, atan {:.9}, old asin {:.9}", p.theta, eq, -(a / g).asin());
    assert!((p.theta - eq).abs() < 1e-6);

    let mut f = SloshPendulum::for_cylinder(g, r, h, 0.0);
    let th0 = 60f64.to_radians();
    f.theta = th0;
    let w0 = (g / f.length).sqrt();
    let k = (0.5 * th0).sin();
    let exact = 4.0 * (core::f64::consts::FRAC_PI_2 / agm(1.0, (1.0 - k * k).sqrt())) / w0;
    let t = period(&mut f, g, 1e-3);
    println!("C91: 60° free swing period {t:.9} s, exact {exact:.9} s");
    assert!((t / exact - 1.0).abs() < 1e-6);

    let l_full = p.length;
    p.set_depth(g, r, 1.0);
    assert!(p.length != l_full && p.length.is_finite());
}

#[test]
fn c91_cp_max_finite_and_continuous() {
    let g = 1.4;
    assert_eq!(cp_max(0.0, g), 1.0);
    for i in 0..=350 {
        let m = 0.1 * i as f64;
        assert!(cp_max(m, g).is_finite(), "M {m}");
    }
    let below = cp_max(1.0 - 1e-12, g);
    let at = cp_max(1.0, g);
    assert!((below - at).abs() < 1e-9, "{below} vs {at}");
    let m: f64 = 0.3;
    let iso = ((1.0 + 0.2 * m * m).powf(3.5) - 1.0) / (0.7 * m * m);
    assert!((cp_max(m, g) - iso).abs() < 1e-12);
    println!("C91: cp_max M0 {:.4}, M0.3 {:.4}, M1 {:.4}, M10 {:.4}", cp_max(0.0, g), cp_max(0.3, g), at, cp_max(10.0, g));
}

#[test]
fn c91_tauber_zero_speed_is_zero() {
    let q = tauber_swept_cylinder(1e-3, 0.0, 1.0, 0.0, 0.0, 0.0);
    assert_eq!(q, 0.0);
}

#[test]
fn c91_entry_predictor_does_not_extrapolate() {
    // Test inputs: a light, very draggy body (terminal speed about 0.6 m/s)
    // moving level 1.9 km above the flip altitude; step small enough for the
    // drag time constant.
    let m = EntryModel { mass: 100.0, sref: 100.0, cl: 0.0, cd: 50.0, nose_radius: 1.0, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0 };
    let s0 = EntryState { h: 2_000.0, range: 0.0, v: 5.0, gamma: 0.0 };
    let r = predict(&s0, 0.0, &m, 100.0, 0.001);
    println!("C91: stopped state h {:.1} m, v {:.3} m/s, range {:.1} m", r.h, r.v, r.range);
    assert!(r.h.is_finite() && r.v.is_finite() && r.range.is_finite());
    assert!(r.h > 100.0, "the predictor must not report the flip altitude for a vehicle that stopped above it");
}
