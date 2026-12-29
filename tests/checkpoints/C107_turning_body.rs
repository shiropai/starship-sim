//! C107 part 2e, checks of the panel program for a turning body (method
//! document C107_2e_damping_method.md section 3, items 5 and 6). They check
//! the program, not the theory: no measurement is used.
//! 1. Cone, half angle 10° and 20°: pitch-rate derivatives against the
//!    Newtonian closed form of NACA TN 3788, equations 70 (centre at the tip),
//!    and against its transfer to other centres.
//! 2. No rotation: the same bits as the static loads.
//! 3. Wrong programs fail: turning the other way, turning about the wrong
//!    station, and the velocity of the axis instead of that of the surface.
//! Pass: cone derivatives within 0.2 % at the finer mesh, and the error falls
//! at least threefold when the panel size is halved; no rotation bit for bit.

use nalgebra::Vector3;
use starship_core::aero::flapped_body::{try_loads, try_loads_turning, Blocker, Loads, Revolution};
use starship_core::aero::newtonian::Panel;
use std::f64::consts::PI;

type V3 = Vector3<f64>;

fn loads(panels: &[Panel], blockers: &[Blocker], v: &V3, centre: &V3) -> Loads {
    try_loads(panels, blockers, v, centre).unwrap()
}

fn loads_turning(panels: &[Panel], blockers: &[Blocker], v: &V3, turn: &V3, centre: &V3) -> Loads {
    try_loads_turning(panels, blockers, v, turn, centre).unwrap()
}
type Program = dyn Fn(&[Panel], &V3, &V3, &V3) -> Loads;

const TOL: f64 = 2e-3; // relative, the tolerance of C107_panel_checks
const LENGTH: f64 = 4.0;
const RATE: f64 = 0.01; // q l / V, small enough that no panel turns leeward
const HALF_ANGLES: [f64; 2] = [10.0, 20.0];
const CENTRES: [f64; 4] = [0.0, 0.4, 0.7, 1.0]; // of the length

fn cone(half_deg: f64) -> Revolution {
    Revolution::try_new(&[(0.0, 0.0), (LENGTH, LENGTH * half_deg.to_radians().tan())]).unwrap()
}

/// C_Nq and C_mq per q l / V, moment about the centre of rotation `a`
/// (fraction of the length from the tip). At a = 0 these are 4/3 and
/// −(1 + τ²) of TN 3788 (70). For other centres the surface point's velocity
/// and its arm both change from x / cos δ to x / cos δ − a cos δ.
fn exact(half_deg: f64, a: f64) -> (f64, f64) {
    let cos2 = half_deg.to_radians().cos().powi(2);
    (4.0 / 3.0 - 2.0 * a * cos2, -(1.0 / cos2 - 8.0 / 3.0 * a + 2.0 * a * a * cos2))
}

/// The same two numbers from the panels, by a central difference.
fn derivatives(run: &Program, half_deg: f64, a: f64, n: usize) -> (f64, f64) {
    let body = cone(half_deg);
    // the flat base looks downstream and carries nothing
    let panels = body.panels(n, 4 * n);
    let centre = V3::new(a * LENGTH, 0.0, 0.0);
    let at = |rate: f64| run(&panels, &V3::x(), &V3::new(0.0, rate / LENGTH, 0.0), &centre);
    let (up, down) = (at(RATE), at(-RATE));
    let base = PI * (LENGTH * half_deg.to_radians().tan()).powi(2);
    // the loads are for Cp_max = 1, the report's impact theory has 2
    let scale = 2.0 / (2.0 * RATE * base);
    ((up.force.z - down.force.z) * scale, (up.moment.y - down.moment.y) * scale / LENGTH)
}

/// Largest error over the cones and centres, relative to the value at the tip.
fn worst(run: &Program, n: usize) -> f64 {
    let cases = HALF_ANGLES.iter().flat_map(|h| CENTRES.iter().map(move |a| (*h, *a)));
    cases.fold(0.0, |w, (h, a)| {
        let (got, want, size) = (derivatives(run, h, a, n), exact(h, a), exact(h, 0.0));
        w.max(((got.0 - want.0) / size.0).abs()).max(((got.1 - want.1) / size.1).abs())
    })
}

fn program(panels: &[Panel], v: &V3, turn: &V3, centre: &V3) -> Loads {
    loads_turning(panels, &[], v, turn, centre)
}

#[test]
fn c107_turning_cone_meets_the_closed_form() {
    let (tip10, tip20) = (exact(10.0, 0.0), exact(20.0, 0.0));
    // TN 3788 (70): τ = tan δ
    assert!((tip10.1 + 1.0 + 10f64.to_radians().tan().powi(2)).abs() < 1e-12);
    assert!((tip20.1 + 1.0 + 20f64.to_radians().tan().powi(2)).abs() < 1e-12);
    let (coarse, fine) = (worst(&program, 24), worst(&program, 48));
    println!("largest error: {coarse:.2e} with 24, {fine:.2e} with 48 panels along the cone");
    assert!(coarse <= TOL && fine * 3.0 <= coarse, "{coarse} {fine}");
}

#[test]
fn c107_without_rotation_the_static_bits() {
    let body = Revolution::try_new(&[(0.0, 0.2), (1.0, 0.8), (2.2, 1.0), (11.0, 1.0)]).unwrap();
    let panels = body.panels(8, 48);
    let bits = |l: &Loads| [l.force, l.moment].map(|v| [v.x, v.y, v.z].map(f64::to_bits));
    for alpha in [0.0, 15.0, 30.0, 60.0, 75.0, 90.0f64] {
        for beta in [0.0, 10.0f64] {
            let (a, b) = (alpha.to_radians(), beta.to_radians());
            let v = V3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            let (blockers, centre) = ([Blocker::Body(&body)], V3::new(5.0, 0.0, 0.0));
            let still = loads(&panels, &blockers, &v, &centre);
            assert_eq!(bits(&still), bits(&loads_turning(&panels, &blockers, &v, &V3::zeros(), &centre)));
            assert_ne!(bits(&still), bits(&loads_turning(&panels, &blockers, &v, &V3::new(0.0, 1e-3, 0.0), &centre)));
        }
    }
}

#[test]
fn c107_wrong_turning_programs_fail() {
    let other_way = |p: &[Panel], v: &V3, t: &V3, c: &V3| loads_turning(p, &[], v, &-t, c);
    assert!(worst(&other_way, 48) > 10.0 * TOL);
    let wrong_station = |p: &[Panel], v: &V3, t: &V3, c: &V3| {
        let there = loads_turning(p, &[], v, t, &(c + V3::x()));
        Loads { force: there.force, moment: there.moment + V3::x().cross(&there.force) }
    };
    assert!(worst(&wrong_station, 48) > 10.0 * TOL);
    // forgets that the surface lies off the axis
    let axis_only = |p: &[Panel], v: &V3, t: &V3, c: &V3| {
        p.iter().fold(Loads { force: V3::zeros(), moment: V3::zeros() }, |sum, q| {
            let on_axis = V3::new(q.centroid.x, 0.0, 0.0);
            let s = (-q.normal.dot(&(v - t.cross(&(on_axis - c))))).max(0.0);
            let f = -s * s * q.area * q.normal;
            Loads { force: sum.force + f, moment: sum.moment + (q.centroid - c).cross(&f) }
        })
    };
    assert!(worst(&axis_only, 48) > 10.0 * TOL);
}
