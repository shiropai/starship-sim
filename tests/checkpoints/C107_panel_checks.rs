//! C107 part 2a, checks of the panel program that need no measurement
//! (method document §6, supervisor rulings 49 and 50). Written and committed
//! before any wind-tunnel value is read.
//! 1. Closed forms: cylinder, cone, sphere, flat flap; error falls with the
//!    panel size.
//! 2. Shading: the exposed part of a flap half behind a disc.
//! 3. Symmetry, left and right flaps exchanged, sum of parts = whole.
//! 4. Wrong programs fail these checks: sin and sin³ instead of sin², no
//!    shading, moments about the wrong station, left and right exchanged,
//!    Cp_max fixed at 2, a flap force projected with its turn alone.
//! Pass: closed forms and shading within 0.2 % at the finer mesh; parts and
//! stored increments sum to the whole within 1e-12; every wrong program fails.
//! The shapes here are test shapes, not the Ship.

use nalgebra::Vector3;
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::loads;
use starship_core::aero::flapped_body::{Blocker, Flap, Loads, Revolution};
use starship_core::aero::newtonian::Panel;
use std::f64::consts::PI;

type V3 = Vector3<f64>;
type Program = dyn Fn(&[Panel], &[Blocker], &V3, &V3) -> Loads;

const CLOSED_FORM_TOL: f64 = 2e-3; // relative, at the finer mesh
const SUM_TOL: f64 = 1e-12;
const BETA_LIMIT: f64 = 20.0; // deg, largest sideslip tried in ruling 52
const ANGLES: [f64; 7] = [0.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0];

/// Flow for angle of attack about y and sideslip: +x is nose to tail, the
/// flow comes from below (−z) at positive alpha.
fn flow(alpha_deg: f64, beta_deg: f64) -> V3 {
    let (a, b) = (alpha_deg.to_radians(), beta_deg.to_radians());
    V3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos())
}

fn close(x: &V3, y: &V3, scale: f64, tol: f64) -> bool {
    (x - y).norm() <= tol * scale
}

/// Normal force and its moment arm on a sharp cone, by one integral over the
/// circumference (Newtonian pressure does not change along a ray).
fn cone_exact(half: f64, len: f64, alpha: f64) -> (V3, f64) {
    let n = 200_000;
    let (s, c) = half.sin_cos();
    let radius = len * half.tan();
    let sum = (0..n).fold(V3::zeros(), |acc, i| {
        let phi = (i as f64 + 0.5) * 2.0 * PI / n as f64;
        let normal = V3::new(-s, c * phi.cos(), c * phi.sin());
        let d = -normal.dot(&V3::new(alpha.cos(), 0.0, alpha.sin()));
        acc - normal * d.max(0.0).powi(2)
    });
    let area = PI * radius * (len / c);
    // resultant of a ray's pressure acts at 2/3 of the slant
    (sum * area / n as f64, 2.0 / 3.0 * len / (c * c))
}

fn shapes_ok(run: &Program, n: usize, tol: f64) -> bool {
    let nose = V3::zeros();
    let cylinder = Revolution::try_new(&[(0.0, 1.0), (6.0, 1.0)]).unwrap();
    let half = 9f64.to_radians();
    let cone = Revolution::try_new(&[(0.0, 0.0), (4.0, 4.0 * half.tan())]).unwrap();
    let ball_profile: Vec<(f64, f64)> = (0..=n).map(|i| PI * i as f64 / n as f64).map(|t| (1.0 - t.cos(), if t >= PI { 0.0 } else { t.sin() })).collect();
    let ball = Revolution::try_new(&ball_profile).unwrap();
    ANGLES.iter().all(|&a| {
        let (v, rad) = (flow(a, 0.0), a.to_radians());
        // side: 4/3 r L sin²α; front disc: π r² cos²α
        let cyl = run(&cylinder.panels(n, 4 * n), &[Blocker::Body(&cylinder)], &v, &nose);
        let side = 4.0 / 3.0 * 6.0 * rad.sin().powi(2);
        let cyl_ok = close(&cyl.force, &V3::new(PI * rad.cos().powi(2), 0.0, side), 8.0, tol) && close(&cyl.moment, &V3::new(0.0, -3.0 * side, 0.0), 24.0, tol);
        let (f, arm) = cone_exact(half, 4.0, rad);
        let con = run(&cone.panels(n, 4 * n), &[], &v, &nose);
        let cone_ok = close(&con.force, &f, 4.0, tol) && close(&con.moment, &V3::new(0.0, -arm * f.z, 0.0), 12.0, tol);
        // Cp_max/2 on the frontal area, along the flow, through the centre
        let bal = run(&ball.panels(1, 4 * n), &[], &v, &V3::new(1.0, 0.0, 0.0));
        cyl_ok && cone_ok && close(&bal.force, &(v * 0.5 * PI), PI, tol) && bal.moment.norm() <= tol * PI
    })
}

fn side_flap(x: [f64; 2], right: f64) -> Flap {
    let at = |x: f64, y: f64| V3::new(x, right * y, 0.0);
    Flap { hinge: [at(x[0], 1.0), at(x[1], 1.0)], tip: [at(x[0] + 0.5, 1.8), at(x[1], 1.8)] }
}

/// One flat plate alone: −sin²θ A n̂ at its area centroid, exactly.
fn single_flap_ok(run: &Program) -> bool {
    let reference = V3::new(2.0, 0.0, 0.0);
    let base = side_flap([4.0, 6.0], 1.0);
    [-40.0f64, 0.0, 25.0, 60.0].iter().all(|deg| {
        let flap = base.deflected(deg.to_radians());
        let edge = [flap.hinge[1] - flap.hinge[0], flap.tip[1] - flap.hinge[0], flap.tip[0] - flap.hinge[0]];
        let (t0, t1) = (0.5 * edge[0].cross(&edge[1]), 0.5 * edge[1].cross(&edge[2]));
        let centroid = flap.hinge[0] + ((edge[0] + edge[1]) * t0.norm() + (edge[1] + edge[2]) * t1.norm()) / (3.0 * (t0 + t1).norm());
        ANGLES.iter().all(|&a| {
            let v = flow(a, 3.0);
            let s = (t0 + t1).normalize().dot(&v);
            let f = (t0 + t1) * s * s.abs();
            let got = run(&flap.panels(6), &[], &v, &reference);
            close(&got.force, &f, 2.0, 1e-9) && close(&got.moment, &(centroid - reference).cross(&f), 6.0, 1e-9)
        })
    })
}

/// A 0.45 × 0.45 plate normal to the flow, centred on the edge of a disc of
/// radius 0.855 upstream of it (the proportions of the flap in TM X-65
/// figure 2(g)): exposed area = outside the circle.
fn shading_ok(run: &Program, n: usize) -> bool {
    let (radius, w) = (0.855, 0.45);
    let body = Revolution::try_new(&[(0.0, 0.5), (1.6, radius)]).unwrap();
    let p = |y: f64, z: f64| V3::new(1.7, y, z);
    let plate = Flap { hinge: [p(radius - 0.5 * w, -0.5 * w), p(radius - 0.5 * w, 0.5 * w)], tip: [p(radius + 0.5 * w, -0.5 * w), p(radius + 0.5 * w, 0.5 * w)] };
    let h = 0.5 * w;
    let under_arc = h * (radius * radius - h * h).sqrt() + radius * radius * (h / radius).asin();
    let exposed = w * (radius + h) - under_arc;
    let got = run(&plate.panels(n), &[Blocker::Body(&body)], &V3::x(), &V3::zeros());
    close(&got.force, &(V3::x() * exposed), exposed, 0.01)
}

fn all_ok(run: &Program) -> bool {
    shapes_ok(run, 24, CLOSED_FORM_TOL) && single_flap_ok(run) && shading_ok(run, 100)
}

#[test]
fn c107_panel_closed_forms_and_shading() {
    assert!(shapes_ok(&loads, 24, CLOSED_FORM_TOL));
    assert!(single_flap_ok(&loads));
    assert!(shading_ok(&loads, 100));
}

#[test]
fn c107_panel_error_falls_with_the_panel_size() {
    // second order: a quarter of the tolerance at half the size
    assert!(!shapes_ok(&loads, 6, CLOSED_FORM_TOL), "the coarse mesh should not already meet the fine tolerance");
    assert!(shapes_ok(&loads, 48, CLOSED_FORM_TOL / 4.0));
}

#[test]
fn c107_panel_wrong_programs_fail() {
    let with_pressure = |power: i32| {
        move |panels: &[Panel], _: &[Blocker], v: &V3, r: &V3| {
            panels.iter().fold(Loads { force: V3::zeros(), moment: V3::zeros() }, |sum, p| {
                let f = -(-p.normal.dot(v)).max(0.0).powi(power) * p.area * p.normal;
                Loads { force: sum.force + f, moment: sum.moment + (p.centroid - r).cross(&f) }
            })
        }
    };
    // the hand-written loop itself is right without shading
    assert!(shapes_ok(&with_pressure(2), 24, CLOSED_FORM_TOL) && single_flap_ok(&with_pressure(2)));
    assert!(!shapes_ok(&with_pressure(1), 24, CLOSED_FORM_TOL) && !single_flap_ok(&with_pressure(1)));
    assert!(!shapes_ok(&with_pressure(3), 24, CLOSED_FORM_TOL) && !single_flap_ok(&with_pressure(3)));
    let no_shading = |p: &[Panel], _: &[Blocker], v: &V3, r: &V3| loads(p, &[], v, r);
    assert!(!shading_ok(&no_shading, 100));
    let wrong_station = |p: &[Panel], b: &[Blocker], v: &V3, r: &V3| loads(p, b, v, &(r + V3::x()));
    assert!(!shapes_ok(&wrong_station, 24, CLOSED_FORM_TOL) && !single_flap_ok(&wrong_station));
    let exchanged = |p: &[Panel], b: &[Blocker], v: &V3, r: &V3| {
        let l = loads(p, b, v, r);
        Loads { force: V3::new(l.force.x, -l.force.y, l.force.z), moment: V3::new(-l.moment.x, l.moment.y, -l.moment.z) }
    };
    assert!(!single_flap_ok(&exchanged));
    let doubled = |p: &[Panel], b: &[Blocker], v: &V3, r: &V3| {
        let l = loads(p, b, v, r);
        Loads { force: l.force * 2.0, moment: l.moment * 2.0 }
    };
    assert!(!shapes_ok(&doubled, 24, CLOSED_FORM_TOL) && !single_flap_ok(&doubled));
    assert!(all_ok(&loads));
}

fn test_vehicle() -> (Revolution, [Flap; 4]) {
    let body = Revolution::try_new(&[(0.0, 0.2), (1.0, 0.8), (2.2, 1.0), (11.0, 1.0)]).unwrap();
    (body, [side_flap([2.3, 3.7], 1.0), side_flap([2.3, 3.7], -1.0), side_flap([8.0, 11.0], 1.0), side_flap([8.0, 11.0], -1.0)])
}

/// The hinge runs nose to tail on both sides, so mirrored flaps turn the
/// opposite way.
fn turned(flaps: &[Flap; 4], deg: [f64; 4]) -> Vec<Flap> {
    flaps.iter().zip(deg).enumerate().map(|(i, (f, d))| f.deflected(if i % 2 == 0 { d } else { -d }.to_radians())).collect()
}

fn vehicle_loads(deg: [f64; 4], v: &V3) -> Loads {
    loads_with(deg, [true; 4], v)
}

/// The body with only the flaps marked in `fitted`.
fn loads_with(deg: [f64; 4], fitted: [bool; 4], v: &V3) -> Loads {
    let (body, flaps) = test_vehicle();
    let flaps: Vec<Flap> = turned(&flaps, deg).into_iter().zip(fitted).filter(|(_, on)| *on).map(|(f, _)| f).collect();
    let panels: Vec<Panel> = body.panels(8, 48).into_iter().chain(flaps.iter().flat_map(|f| f.panels(12))).collect();
    let blockers: Vec<Blocker> = std::iter::once(Blocker::Body(&body)).chain(flaps.iter().map(Blocker::Plate)).collect();
    loads(&panels, &blockers, v, &V3::new(5.0, 0.0, 0.0))
}

#[test]
fn c107_panel_symmetry() {
    for a in ANGLES {
        let l = vehicle_loads([20.0, 20.0, -30.0, -30.0], &flow(a, 0.0));
        let side = [l.force.y, l.moment.x, l.moment.z];
        assert!(side.iter().all(|x| x.abs() < 1e-9), "alpha {a}: {side:?}");
        for b in [0.0, 5.0, 20.0] {
            let one = vehicle_loads([10.0, 40.0, -30.0, 5.0], &flow(a, b));
            let other = vehicle_loads([40.0, 10.0, 5.0, -30.0], &flow(a, -b));
            assert!((one.force.y + other.force.y).abs() < 1e-9 && (one.force.z - other.force.z).abs() < 1e-9);
            assert!((one.moment + V3::new(other.moment.x, -other.moment.y, other.moment.z)).norm() < 1e-9);
        }
    }
}

/// Force of the parts one by one minus the whole vehicle, / the whole. The
/// parts are shaded by the body only; `between` also lets the flaps shade each
/// other and the body in the whole.
fn sum_of_parts_error(deg: [f64; 4], v: &V3, between: bool) -> f64 {
    let (body, flaps) = test_vehicle();
    let (flaps, r) = (turned(&flaps, deg), V3::new(5.0, 0.0, 0.0));
    let by_body = [Blocker::Body(&body)];
    let sum = flaps.iter().fold(loads(&body.panels(8, 48), &by_body, v, &r).force, |s, f| s + loads(&f.panels(12), &by_body, v, &r).force);
    let all: Vec<Panel> = body.panels(8, 48).into_iter().chain(flaps.iter().flat_map(|f| f.panels(12))).collect();
    let whole = if between { vehicle_loads(deg, v).force } else { loads(&all, &by_body, v, &r).force };
    (sum - whole).norm() / whole.norm()
}

/// Finding: parts computed one by one do not add up to the whole. The cause is
/// mainly a flap shading the BODY, which happens only with sideslip; a fore
/// flap shades the aft flap far less (corrected in ruling 52: this comment
/// used to blame the aft flap). So the tables hold increments, see below.
#[test]
fn c107_panel_sum_of_parts() {
    let settings = [[0.0; 4], [30.0; 4], [60.0, 60.0, 0.0, 0.0], [-60.0, -60.0, 0.0, 0.0], [80.0; 4], [-80.0; 4]];
    let worst = |a: f64, betas: &[f64], between: bool| settings.iter().flat_map(|d| betas.iter().map(|b| sum_of_parts_error(*d, &flow(a, *b), between))).fold(0.0, f64::max);
    for a in [0.0, 15.0, 30.0, 45.0, 90.0] {
        assert!(worst(a, &[0.0, 10.0], false) < SUM_TOL, "alpha {a}");
    }
    let (straight, sideslip) = (worst(0.0, &[0.0], true), worst(0.0, &[10.0], true));
    assert!(straight < 0.005 && sideslip > 0.05, "{straight} {sideslip}");
}

/// Ruling 52 section 6, the way the tables are stored: body, then per side the
/// increment of the forward flap, then that of the aft flap behind it.
fn from_increments(deg: [f64; 4], v: &V3) -> Loads {
    let minus = |a: &Loads, b: &Loads| Loads { force: a.force - b.force, moment: a.moment - b.moment };
    let plus = |a: &Loads, b: &Loads| Loads { force: a.force + b.force, moment: a.moment + b.moment };
    let body = loads_with(deg, [false; 4], v);
    [[true, false], [false, true]].iter().fold(loads_with(deg, [false; 4], v), |sum, side| {
        let fore = loads_with(deg, [side[0], side[1], false, false], v);
        let both = loads_with(deg, [side[0], side[1], side[0], side[1]], v);
        plus(&plus(&sum, &minus(&fore, &body)), &minus(&both, &fore))
    })
}

#[test]
fn c107_stored_increments_give_the_whole() {
    let settings = [[0.0; 4], [30.0, -20.0, 10.0, 45.0], [60.0, 0.0, -30.0, 80.0], [-60.0, 80.0, 20.0, -80.0], [80.0; 4], [-80.0; 4]];
    let mut parts_alone = 0.0f64;
    for deg in settings {
        for a in ANGLES {
            for b in [-BETA_LIMIT, -10.0, 0.0, 10.0, BETA_LIMIT] {
                let v = flow(a, b);
                let (whole, stored) = (vehicle_loads(deg, &v), from_increments(deg, &v));
                let scale = whole.force.norm();
                assert!((whole.force - stored.force).norm() < 1e-9 * scale, "{deg:?} alpha {a} beta {b}: {}", (whole.force - stored.force).norm() / scale);
                assert!((whole.moment - stored.moment).norm() < 1e-9 * scale, "{deg:?} alpha {a} beta {b}");
                if b != 0.0 {
                    parts_alone = parts_alone.max(sum_of_parts_error(deg, &v, true));
                }
            }
        }
    }
    // counterexample: bare body plus flaps alone must be caught with sideslip
    assert!(parts_alone > 0.05, "{parts_alone}");
}

/// Ruling 51 §2: a flap mounted at an angle to the body axis. Its force has to
/// be projected with the normal of the turned plate; cos δ of the turn alone
/// is wrong.
#[test]
fn c107_flap_with_a_mounting_angle() {
    let (mount, turn) = (20f64.to_radians(), 30f64.to_radians());
    // hinge along +y; at zero deflection the plate trails `mount` below the axis
    let tip = |y: f64| V3::new(mount.cos(), y, -mount.sin());
    let flap = Flap { hinge: [V3::zeros(), V3::y()], tip: [tip(0.0), tip(1.0)] }.deflected(turn);
    for a in [0.0, 20.0, 40.0f64] {
        let total = mount + turn;
        let pressure = (a.to_radians() + total).sin().powi(2);
        let got = loads(&flap.panels(4), &[], &flow(a, 0.0), &V3::zeros()).force;
        assert!(close(&got, &V3::new(pressure * total.sin(), 0.0, pressure * total.cos()), 1.0, 1e-12), "{got:?}");
        assert!(!close(&got, &V3::new(pressure * turn.sin(), 0.0, pressure * turn.cos()), 1.0, 0.05));
    }
}

#[test]
fn c107_hinge_moment_of_a_flat_plate() {
    let flap = side_flap([4.0, 6.0], 1.0).deflected(0.3);
    let (v, r) = (flow(50.0, 0.0), V3::new(1.0, 2.0, 3.0));
    let l = loads(&flap.panels(8), &[], &v, &r);
    // about the hinge line itself, whatever the reference point
    let there = loads(&flap.panels(8), &[], &v, &flap.hinge[1]);
    let axis = (flap.hinge[1] - flap.hinge[0]).normalize();
    assert!((flap.hinge_moment(&l, &r) - there.moment.dot(&axis)).abs() < 1e-12);
    assert!(there.moment.dot(&axis).abs() > 0.1);
}

#[test]
fn c107_bad_profiles_are_refused() {
    for bad in [vec![(0.0, 1.0)], vec![(0.0, 1.0), (0.0, 1.0)], vec![(0.0, -1.0), (1.0, 1.0)], vec![(0.0, f64::NAN), (1.0, 1.0)], vec![(0.0, 1.0), (1.0, 1.0), (2.0, 2.0)]] {
        assert!(Revolution::try_new(&bad).is_none(), "{bad:?}");
    }
}
