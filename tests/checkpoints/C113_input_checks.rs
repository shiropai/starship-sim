//! C113 part 1 — illegal inputs to guidance, rigid-body and fluid APIs (spec
//! §16.9 C113, Duet D-06).
//!
//! Pass (fixed before running):
//!  1. Table-driven: for every public function in `gnc::{ascent, ekf, entry,
//!     entry3d}`, `physics::rigid_body` and `fluid::{pipe, settling, slosh}`
//!     the checked `try_*` entry point is called with each numeric argument
//!     replaced in turn by NaN, +∞, −∞, 0, −1, −10³⁰⁰ and +10³⁰⁰:
//!       - NaN and ±∞ must return Err;
//!       - 0 must return Err where the argument must be > 0 (mass, dt,
//!         radius, σ, ...); −1 and −10³⁰⁰ must return Err where it must be ≥ 0
//!         (this is where negative mass and negative time steps are checked);
//!       - +10³⁰⁰ (and −10³⁰⁰ where any sign is legal) must return Err or a
//!         result whose every number is finite: never a NaN or ∞ returned as
//!         a value, never a panic.
//!  2. With the legal inputs every checked function returns Ok with exactly
//!     the bits of the unchecked function (results for legal inputs are
//!     unchanged, D-06).
//!  3. Cases a single number cannot express: zero vectors and parallel
//!     vectors, a zero quaternion, apogee below perigee, a band of 1, a burn
//!     that uses up the mass or needs more than MAX_PREDICT_STEPS steps, a
//!     density callback returning NaN, and state left unchanged on error
//!     (EKF, slosh pendulum, settling monitor).
//!  4. The unchecked functions really misbehave on the same inputs (a NaN
//!     returned, a panic or a silently kept state), so each check above
//!     guards against something real; `Ekf::update_position` itself now
//!     refuses a NaN fix (it used to accept it and write NaN into the state).
//!
//! All numbers below are test inputs, not physical claims.

use nalgebra::{Matrix3, Matrix6, Quaternion, Vector3, Vector4};
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::fluid::pipe::{friction_factor, pressure_drop, try_friction_factor, try_pressure_drop};
use starship_core::fluid::settling::reorientation::{
    burn_settling, leading_edge_accel, settle_time, try_burn_settling, try_leading_edge_accel, try_settle_time, try_ullage_velocity, try_weber, ullage_velocity, weber, BurnSettling,
};
use starship_core::fluid::settling::{bond_number, try_bond_number, Settling, SettlingMonitor};
use starship_core::fluid::slosh::{first_mode_omega, try_first_mode_omega, SloshPendulum};
use starship_core::gnc::{ascent, ekf, entry, entry3d};
use starship_core::physics::rigid_body::{derivative, try_derivative, BodyDeriv, BodyState, Loads};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, PartialEq)]
enum Dom {
    /// Any finite value is legal.
    Any,
    /// Must be ≥ 0.
    NonNeg,
    /// Must be > 0.
    Pos,
}

type Checked = Box<dyn Fn(&[f64]) -> Result<Vec<f64>, String>>;
type Unchecked = Box<dyn Fn(&[f64]) -> Vec<f64>>;

struct Api {
    name: &'static str,
    args: Vec<(&'static str, f64, Dom)>,
    checked: Checked,
    unchecked: Unchecked,
}

fn api(name: &'static str, args: &[(&'static str, f64, Dom)], checked: impl Fn(&[f64]) -> Result<Vec<f64>, String> + 'static, unchecked: impl Fn(&[f64]) -> Vec<f64> + 'static) -> Api {
    Api { name, args: args.to_vec(), checked: Box::new(checked), unchecked: Box::new(unchecked) }
}

fn e<T: std::fmt::Debug>(x: T) -> String {
    format!("{x:?}")
}

const HUGE: f64 = 1e300;

/// Bad values for one argument and whether each must be an error.
fn classes(dom: Dom) -> Vec<(&'static str, f64, bool)> {
    vec![
        ("NaN", f64::NAN, true),
        ("+Inf", f64::INFINITY, true),
        ("-Inf", f64::NEG_INFINITY, true),
        ("0", 0.0, dom == Dom::Pos),
        ("-1", -1.0, dom != Dom::Any),
        ("-1e300", -HUGE, dom != Dom::Any),
        ("+1e300", HUGE, false),
    ]
}

// ---- legal test inputs -----------------------------------------------------

fn v3(a: &[f64], i: usize) -> Vector3<f64> {
    Vector3::new(a[i], a[i + 1], a[i + 2])
}

const R0: f64 = R_EARTH_EQ + 200e3;

fn circ() -> f64 {
    (MU_EARTH / R0).sqrt()
}

/// Ascent: state (r, v, m), vehicle (thrust, mdot), target radii.
fn ascent_state(a: &[f64]) -> ascent::State {
    ascent::State { r: v3(a, 0), v: v3(a, 3), m: a[6] }
}

fn ascent_state_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("r.x", R0, Dom::Any), ("r.y", 0.0, Dom::Any), ("r.z", 0.0, Dom::Any), ("v.x", 0.0, Dom::Any), ("v.y", 0.9 * circ(), Dom::Any), ("v.z", 0.0, Dom::Any), ("m", 1.0e5, Dom::Pos)]
}

fn target(a: &[f64]) -> ascent::Target {
    ascent::Target { r_apogee: a[0], r_perigee: a[1], inclination: a[2], r_cutoff: a[3] }
}

fn target_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("r_apogee", R_EARTH_EQ + 250e3, Dom::Pos), ("r_perigee", R_EARTH_EQ + 200e3, Dom::Pos), ("inclination", 0.5, Dom::Any), ("r_cutoff", R_EARTH_EQ + 200e3, Dom::Pos)]
}

fn entry_state(a: &[f64]) -> entry::EntryState {
    entry::EntryState { h: a[0], range: a[1], v: a[2], gamma: a[3] }
}

fn entry_state_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("h", 80e3, Dom::Any), ("range", 0.0, Dom::Any), ("v", 6000.0, Dom::Pos), ("gamma", -0.02, Dom::Any)]
}

fn entry_model(a: &[f64]) -> entry::EntryModel {
    entry::EntryModel { mass: a[0], sref: a[1], cl: a[2], cd: a[3], nose_radius: a[4], wall_enthalpy: a[5], density_scale: a[6], aero_scale_l: a[7], aero_scale_d: a[8] }
}

fn entry_model_args() -> Vec<(&'static str, f64, Dom)> {
    vec![
        ("mass", 1.0e5, Dom::Pos),
        ("sref", 400.0, Dom::NonNeg),
        ("cl", 0.4, Dom::Any),
        ("cd", 1.2, Dom::NonNeg),
        ("nose_radius", 4.0, Dom::Pos),
        ("wall_enthalpy", 1.0e6, Dom::Any),
        ("density_scale", 1.0, Dom::NonNeg),
        ("aero_scale_l", 1.0, Dom::Any),
        ("aero_scale_d", 1.0, Dom::NonNeg),
    ]
}

fn s3(a: &[f64]) -> entry3d::State3 {
    entry3d::State3 { r: v3(a, 0), v: v3(a, 3) }
}

fn s3_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("r.x", R_EARTH_EQ + 100e3, Dom::Any), ("r.y", 1.0e5, Dom::Any), ("r.z", 2.0e5, Dom::Any), ("v.x", -100.0, Dom::Any), ("v.y", 7000.0, Dom::Any), ("v.z", 300.0, Dom::Any)]
}

fn aero3(a: &[f64]) -> entry3d::Aero3 {
    entry3d::Aero3 { mass: a[0], sref: a[1], cl: a[2], cd: a[3] }
}

fn aero3_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("mass", 1.0e5, Dom::Pos), ("sref", 400.0, Dom::NonNeg), ("cl", 0.4, Dom::Any), ("cd", 1.2, Dom::NonNeg)]
}

fn body(a: &[f64]) -> BodyState {
    BodyState { r: v3(a, 0), v: v3(a, 3), q: Quaternion::new(a[6], a[7], a[8], a[9]), w: v3(a, 10), m: a[13] }
}

fn body_args() -> Vec<(&'static str, f64, Dom)> {
    vec![
        ("r.x", R0, Dom::Any),
        ("r.y", 1.0, Dom::Any),
        ("r.z", 2.0, Dom::Any),
        ("v.x", 3.0, Dom::Any),
        ("v.y", 7000.0, Dom::Any),
        ("v.z", 5.0, Dom::Any),
        ("q.w", 0.9, Dom::Any),
        ("q.i", 0.1, Dom::Any),
        ("q.j", 0.3, Dom::Any),
        ("q.k", 0.2, Dom::Any),
        ("w.x", 0.01, Dom::Any),
        ("w.y", -0.02, Dom::Any),
        ("w.z", 0.03, Dom::Any),
        ("m", 2.0e5, Dom::Pos),
    ]
}

fn inertia() -> Matrix3<f64> {
    Matrix3::from_diagonal(&Vector3::new(1.0e6, 2.0e7, 2.1e7))
}

fn ekf_filter(a: &[f64]) -> ekf::Ekf {
    ekf::Ekf {
        x: ekf::State::new(a[0], a[1], a[2], a[3], a[4], a[5]),
        p: Matrix6::from_diagonal(&ekf::State::new(100.0, 100.0, 100.0, 0.01, 0.01, 0.01)),
        accel_psd: a[6],
        sigma_r: a[7],
    }
}

fn ekf_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("x.rx", R0, Dom::Any), ("x.ry", 0.0, Dom::Any), ("x.rz", 0.0, Dom::Any), ("x.vx", 0.0, Dom::Any), ("x.vy", circ(), Dom::Any), ("x.vz", 0.0, Dom::Any), ("accel_psd", 1.0e-5, Dom::NonNeg), ("sigma_r", 10.0, Dom::Pos)]
}

fn cat(parts: &[Vec<(&'static str, f64, Dom)>]) -> Vec<(&'static str, f64, Dom)> {
    parts.concat()
}

fn flat_body(s: &BodyState) -> Vec<f64> {
    s.r.iter().chain(s.v.iter()).chain(s.q.coords.iter()).chain(s.w.iter()).copied().chain([s.m]).collect()
}

fn flat_deriv(d: &BodyDeriv) -> Vec<f64> {
    d.dr.iter().chain(d.dv.iter()).chain(d.dq.coords.iter()).chain(d.dw.iter()).copied().chain([d.dm]).collect()
}

fn burn(x: &BurnSettling) -> Vec<f64> {
    match x {
        BurnSettling::Settled { time } => vec![0.0, *time],
        BurnSettling::NoReorientation => vec![1.0],
        BurnSettling::Unverified { weber } => vec![2.0, *weber],
    }
}

fn apis() -> Vec<Api> {
    let mut v = Vec::new();
    // ---- gnc::ascent -------------------------------------------------------
    v.push(api(
        "ascent::Target::try_cutoff_conditions",
        &target_args(),
        |a| target(a).try_cutoff_conditions().map(|(x, y)| vec![x, y]).map_err(e),
        |a| {
            let (x, y) = target(a).cutoff_conditions();
            vec![x, y]
        },
    ));
    v.push(api(
        "ascent::Target::try_cutoff",
        &target_args(),
        |a| target(a).try_cutoff().map(|c| vec![c.r, c.v, c.gamma]).map_err(e),
        |a| {
            let c = target(a).cutoff();
            vec![c.r, c.v, c.gamma]
        },
    ));
    let tpn_args = cat(&[ascent_state_args()[..6].to_vec(), vec![("inc", 0.5, Dom::Any)]]);
    v.push(api(
        "ascent::try_target_plane_normal",
        &tpn_args,
        |a| ascent::try_target_plane_normal(&v3(a, 0), &v3(a, 3), a[6]).map(|n| n.iter().copied().collect()).map_err(e),
        |a| ascent::target_plane_normal(&v3(a, 0), &v3(a, 3), a[6]).iter().copied().collect(),
    ));
    let frame_args = vec![("h.x", 0.0, Dom::Any), ("h.y", 1.0, Dom::Any), ("h.z", 0.0, Dom::Any), ("r.x", 1.0, Dom::Any), ("r.y", 0.0, Dom::Any), ("r.z", 0.0, Dom::Any), ("n.x", 0.0, Dom::Any), ("n.y", 0.0, Dom::Any), ("n.z", 1.0, Dom::Any)];
    let fr = |a: &[f64]| (v3(a, 0), v3(a, 3), v3(a, 6));
    let p_args = vec![("p0", 0.1, Dom::Any), ("p1", -0.001, Dom::Any), ("p2", 0.01, Dom::Any), ("p3", 100.0, Dom::Any)];
    let p4 = |a: &[f64], i: usize| Vector4::new(a[i], a[i + 1], a[i + 2], a[i + 3]);
    v.push(api(
        "ascent::try_steer",
        &cat(&[frame_args.clone(), p_args.clone(), vec![("tau", 10.0, Dom::Any)]]),
        move |a| ascent::try_steer(&fr(a), &p4(a, 9), a[13]).map(|u| u.iter().copied().collect()).map_err(e),
        move |a| ascent::steer(&fr(a), &p4(a, 9), a[13]).iter().copied().collect(),
    ));
    let veh_args = vec![("thrust", 3.0e6, Dom::NonNeg), ("mdot", 900.0, Dom::NonNeg)];
    let veh = |a: &[f64], i: usize| ascent::Vehicle { thrust: a[i], mdot: a[i + 1] };
    let flat_s = |s: ascent::State| -> Vec<f64> { s.r.iter().chain(s.v.iter()).copied().chain([s.m]).collect() };
    // ascent::predict: state 0..7, frame 7..16, p 16..20, t 20, vehicle 21..23, dt 23.
    let pred_args = cat(&[ascent_state_args(), frame_args.clone(), p_args.clone(), vec![("t", 20.0, Dom::NonNeg)], veh_args.clone(), vec![("dt", 0.5, Dom::Pos)]]);
    let fr7 = move |a: &[f64]| (v3(a, 7), v3(a, 10), v3(a, 13));
    v.push(api(
        "ascent::try_predict",
        &pred_args,
        move |a| ascent::try_predict(&ascent_state(a), &fr7(a), &p4(a, 16), a[20], &veh(a, 21), a[23]).map(flat_s).map_err(e),
        move |a| flat_s(ascent::predict(&ascent_state(a), &fr7(a), &p4(a, 16), a[20], &veh(a, 21), a[23])),
    ));
    let n_args = vec![("n.x", 0.0, Dom::Any), ("n.y", -0.479, Dom::Any), ("n.z", 0.878, Dom::Any)];
    v.push(api(
        "ascent::try_frame",
        &cat(&[ascent_state_args(), n_args.clone()]),
        |a| ascent::try_frame(&ascent_state(a), &v3(a, 7)).map(|f| f.0.iter().chain(f.1.iter()).chain(f.2.iter()).copied().collect()).map_err(e),
        |a| {
            let f = ascent::frame(&ascent_state(a), &v3(a, 7));
            f.0.iter().chain(f.1.iter()).chain(f.2.iter()).copied().collect()
        },
    ));
    let veh_pos = vec![("thrust", 3.0e6, Dom::Pos), ("mdot", 900.0, Dom::Pos)];
    // state 0..7, n 7..10, target 10..14, vehicle 14..16
    v.push(api(
        "ascent::try_initial_guess",
        &cat(&[ascent_state_args(), n_args.clone(), target_args(), veh_pos.clone()]),
        move |a| ascent::try_initial_guess(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14)).map(|p| p.iter().copied().collect()).map_err(e),
        move |a| ascent::initial_guess(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14)).iter().copied().collect(),
    ));
    let cut_args = vec![("cut.r", R_EARTH_EQ + 200e3, Dom::Pos), ("cut.v", 7780.0, Dom::NonNeg), ("cut.gamma", 0.0, Dom::Any)];
    let cut = |a: &[f64], i: usize| ascent::Cutoff { r: a[i], v: a[i + 1], gamma: a[i + 2] };
    v.push(api(
        "ascent::try_initial_guess_cutoff",
        &cat(&[ascent_state_args(), n_args.clone(), cut_args.clone(), veh_pos.clone()]),
        move |a| ascent::try_initial_guess_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13)).map(|p| p.iter().copied().collect()).map_err(e),
        move |a| ascent::initial_guess_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13)).iter().copied().collect(),
    ));
    // solve: state 0..7, n 7..10, target 10..14, vehicle 14..16, guess 16..20, dt 20
    let guess_args = vec![("guess.a", 0.05, Dom::Any), ("guess.b", 0.0, Dom::Any), ("guess.c", 0.0, Dom::Any), ("guess.t_go", 40.0, Dom::Pos)];
    let opt = |p: Option<Vector4<f64>>| p.map(|p| p.iter().copied().collect()).unwrap_or_default();
    v.push(api(
        "ascent::try_solve",
        &cat(&[ascent_state_args(), n_args.clone(), target_args(), veh_pos.clone(), guess_args.clone(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| ascent::try_solve(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14), p4(a, 16), a[20]).map(opt).map_err(e),
        move |a| opt(ascent::solve(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14), p4(a, 16), a[20])),
    ));
    v.push(api(
        "ascent::try_solve_cutoff",
        &cat(&[ascent_state_args(), n_args.clone(), cut_args.clone(), veh_pos.clone(), guess_args.clone(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| ascent::try_solve_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13), p4(a, 15), a[19]).map(opt).map_err(e),
        move |a| opt(ascent::solve_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13), p4(a, 15), a[19])),
    ));
    v.push(api(
        "ascent::try_orbit",
        &ascent_state_args(),
        |a| ascent::try_orbit(&ascent_state(a)).map(|o| vec![o.0, o.1, o.2]).map_err(e),
        |a| {
            let o = ascent::orbit(&ascent_state(a));
            vec![o.0, o.1, o.2]
        },
    ));
    // ---- gnc::ekf ----------------------------------------------------------
    let x_args = ekf_args()[..6].to_vec();
    let xs = |a: &[f64]| ekf::State::new(a[0], a[1], a[2], a[3], a[4], a[5]);
    let acc_args = vec![("a.x", 0.01, Dom::Any), ("a.y", -0.02, Dom::Any), ("a.z", 0.0, Dom::Any)];
    v.push(api(
        "ekf::try_propagate",
        &cat(&[x_args.clone(), acc_args.clone(), vec![("dt", 0.1, Dom::Pos)]]),
        move |a| ekf::try_propagate(&xs(a), &v3(a, 6), a[9]).map(|x| x.iter().copied().collect()).map_err(e),
        move |a| ekf::propagate(&xs(a), &v3(a, 6), a[9]).iter().copied().collect(),
    ));
    v.push(api(
        "ekf::try_psd_from_sample_sigma",
        &[("sigma", 0.01, Dom::NonNeg), ("dt", 0.1, Dom::Pos)],
        |a| ekf::try_psd_from_sample_sigma(a[0], a[1]).map(|q| vec![q]).map_err(e),
        |a| vec![ekf::psd_from_sample_sigma(a[0], a[1])],
    ));
    let flat_ekf = |f: &ekf::Ekf| -> Vec<f64> { f.x.iter().chain(f.p.iter()).copied().collect() };
    v.push(api(
        "ekf::Ekf::try_predict",
        &cat(&[ekf_args(), acc_args.clone(), vec![("dt", 0.1, Dom::Pos)]]),
        move |a| {
            let mut f = ekf_filter(a);
            f.try_predict(&v3(a, 8), a[11]).map(|_| flat_ekf(&f)).map_err(e)
        },
        move |a| {
            let mut f = ekf_filter(a);
            f.predict(&v3(a, 8), a[11]);
            flat_ekf(&f)
        },
    ));
    v.push(api(
        "ekf::Ekf::try_update_position",
        &cat(&[ekf_args(), vec![("z.x", R0 + 5.0, Dom::Any), ("z.y", -3.0, Dom::Any), ("z.z", 2.0, Dom::Any)]]),
        move |a| {
            let mut f = ekf_filter(a);
            f.try_update_position(&v3(a, 8)).map(|_| flat_ekf(&f)).map_err(e)
        },
        move |a| {
            let mut f = ekf_filter(a);
            assert!(f.update_position(&v3(a, 8)));
            flat_ekf(&f)
        },
    ));
    // ---- gnc::entry --------------------------------------------------------
    let flat_e = |s: entry::EntryState| vec![s.h, s.range, s.v, s.gamma];
    v.push(api("entry::try_density", &[("h", 80e3, Dom::Any)], |a| entry::try_density(a[0]).map(|r| vec![r]).map_err(e), |a| vec![entry::density(a[0])]));
    // state 0..4, sigma 4, model 5..14, dt 14
    let em = |a: &[f64], i: usize| entry_model(&a[i..i + 9]);
    v.push(api(
        "entry::try_step",
        &cat(&[entry_state_args(), vec![("sigma", 0.3, Dom::Any)], entry_model_args(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| entry::try_step(&entry_state(a), a[4], &em(a, 5), a[14]).map(flat_e).map_err(e),
        move |a| flat_e(entry::step(&entry_state(a), a[4], &em(a, 5), a[14])),
    ));
    v.push(api(
        "entry::try_loads",
        &cat(&[entry_state_args(), entry_model_args()]),
        move |a| entry::try_loads(&entry_state(a), &em(a, 4)).map(|l| vec![l.0, l.1]).map_err(e),
        move |a| {
            let l = entry::loads(&entry_state(a), &em(a, 4));
            vec![l.0, l.1]
        },
    ));
    // state 0..4, sigma 4, model 5..14, h_flip 14, dt 15
    v.push(api(
        "entry::try_predict",
        &cat(&[entry_state_args(), vec![("sigma", 0.3, Dom::Any)], entry_model_args(), vec![("h_flip", 70e3, Dom::Any), ("dt", 1.0, Dom::Pos)]]),
        move |a| entry::try_predict(&entry_state(a), a[4], &em(a, 5), a[14], a[15]).map(flat_e).map_err(e),
        move |a| flat_e(entry::predict(&entry_state(a), a[4], &em(a, 5), a[14], a[15])),
    ));
    // state 0..4, model 4..13, target 13, h_flip 14
    v.push(api(
        "entry::try_guidance",
        &cat(&[entry_state_args(), entry_model_args(), vec![("target", 300e3, Dom::Any), ("h_flip", 70e3, Dom::Any)]]),
        move |a| entry::try_guidance(&entry_state(a), &em(a, 4), a[13], a[14]).map(|b| vec![b]).map_err(e),
        move |a| vec![entry::guidance(&entry_state(a), &em(a, 4), a[13], a[14])],
    ));
    // ---- gnc::entry3d ------------------------------------------------------
    let flat3 = |s: entry3d::State3| -> Vec<f64> { s.r.iter().chain(s.v.iter()).copied().collect() };
    v.push(api("entry3d::try_omega", &[("spin", 1.0, Dom::Any)], |a| entry3d::try_omega(a[0]).map(|w| w.iter().copied().collect()).map_err(e), |a| entry3d::omega(a[0]).iter().copied().collect()));
    // state 0..6, aero 6..10, rho 10, sigma 11
    v.push(api(
        "entry3d::try_aero_accel",
        &cat(&[s3_args(), aero3_args(), vec![("rho", 1.0e-4, Dom::NonNeg), ("sigma", 0.3, Dom::Any)]]),
        |a| entry3d::try_aero_accel(&s3(a), &aero3(&a[6..10]), a[10], a[11]).map(|x| x.iter().copied().collect()).map_err(e),
        |a| entry3d::aero_accel(&s3(a), &aero3(&a[6..10]), a[10], a[11]).iter().copied().collect(),
    ));
    // state 0..6, aero 6..10, sigma 10, spin 11, j2 12, rho0 13, dt 14
    let rho_fn = |rho0: f64| move |r: &Vector3<f64>| rho0 * (-(r.norm() - R_EARTH_EQ) / 7000.0).exp();
    v.push(api(
        "entry3d::try_step",
        &cat(&[s3_args(), aero3_args(), vec![("sigma", 0.3, Dom::Any), ("spin", 1.0, Dom::Any), ("j2", 1.0, Dom::Any), ("rho0 (callback)", 1.2, Dom::NonNeg), ("dt", 0.5, Dom::Pos)]]),
        move |a| entry3d::try_step(&s3(a), &aero3(&a[6..10]), a[10], entry3d::Env3 { spin: a[11], j2: a[12] }, &rho_fn(a[13]), a[14]).map(flat3).map_err(e),
        move |a| flat3(entry3d::step(&s3(a), &aero3(&a[6..10]), a[10], entry3d::Env3 { spin: a[11], j2: a[12] }, &rho_fn(a[13]), a[14])),
    ));
    v.push(api(
        "entry3d::try_jacobi_point_mass",
        &cat(&[s3_args(), vec![("spin", 1.0, Dom::Any)]]),
        |a| entry3d::try_jacobi_point_mass(&s3(a), a[6]).map(|x| vec![x]).map_err(e),
        |a| vec![entry3d::jacobi_point_mass(&s3(a), a[6])],
    ));
    v.push(api(
        "entry3d::try_from_spherical",
        &[("lat", 0.4, Dom::Any), ("lon", -1.7, Dom::Any), ("r", R_EARTH_EQ + 120e3, Dom::Pos), ("v", 7400.0, Dom::NonNeg), ("gamma", -0.02, Dom::Any), ("psi", 1.6, Dom::Any)],
        move |a| entry3d::try_from_spherical(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat3).map_err(e),
        move |a| flat3(entry3d::from_spherical(a[0], a[1], a[2], a[3], a[4], a[5])),
    ));
    // ---- physics::rigid_body -----------------------------------------------
    v.push(api(
        "rigid_body::BodyState::try_new",
        &cat(&[ascent_state_args()]),
        |a| BodyState::try_new(v3(a, 0), v3(a, 3), a[6]).map(|s| flat_body(&s)).map_err(e),
        |a| flat_body(&BodyState::new(v3(a, 0), v3(a, 3), a[6])),
    ));
    v.push(api(
        "rigid_body::BodyState::try_attitude",
        &body_args()[6..10],
        |a| BodyState { q: Quaternion::new(a[0], a[1], a[2], a[3]), ..BodyState::new(Vector3::x(), Vector3::zeros(), 1.0) }.try_attitude().map(|u| u.coords.iter().copied().collect()).map_err(e),
        |a| BodyState { q: Quaternion::new(a[0], a[1], a[2], a[3]), ..BodyState::new(Vector3::x(), Vector3::zeros(), 1.0) }.attitude().coords.iter().copied().collect(),
    ));
    let deriv_args = vec![
        ("dr.x", 1.0, Dom::Any),
        ("dr.y", 2.0, Dom::Any),
        ("dr.z", 3.0, Dom::Any),
        ("dv.x", -9.0, Dom::Any),
        ("dv.y", 0.1, Dom::Any),
        ("dv.z", 0.2, Dom::Any),
        ("dq.w", 0.0, Dom::Any),
        ("dq.i", 0.01, Dom::Any),
        ("dq.j", -0.01, Dom::Any),
        ("dq.k", 0.02, Dom::Any),
        ("dw.x", 0.001, Dom::Any),
        ("dw.y", 0.0, Dom::Any),
        ("dw.z", -0.001, Dom::Any),
        ("dm", -500.0, Dom::Any),
    ];
    let bd = |a: &[f64], i: usize| BodyDeriv { dr: v3(a, i), dv: v3(a, i + 3), dq: Quaternion::new(a[i + 6], a[i + 7], a[i + 8], a[i + 9]), dw: v3(a, i + 10), dm: a[i + 13] };
    v.push(api(
        "rigid_body::BodyState::try_add_scaled",
        &cat(&[body_args(), deriv_args, vec![("h", 0.05, Dom::Any)]]),
        move |a| body(a).try_add_scaled(&bd(a, 14), a[28]).map(|s| flat_body(&s)).map_err(e),
        move |a| flat_body(&body(a).add_scaled(&bd(a, 14), a[28])),
    ));
    v.push(api(
        "rigid_body::BodyState::try_normalize",
        &body_args(),
        |a| {
            let mut s = body(a);
            s.try_normalize().map(|_| flat_body(&s)).map_err(e)
        },
        |a| {
            let mut s = body(a);
            s.normalize();
            flat_body(&s)
        },
    ));
    let i_args = vec![("I.xx", 1.0e6, Dom::Any), ("I.yy", 2.0e7, Dom::Any), ("I.zz", 2.1e7, Dom::Any)];
    let im = |a: &[f64], i: usize| Matrix3::from_diagonal(&v3(a, i));
    v.push(api(
        "rigid_body::BodyState::try_rotational_energy",
        &cat(&[body_args(), i_args.clone()]),
        move |a| body(a).try_rotational_energy(&im(a, 14)).map(|x| vec![x]).map_err(e),
        move |a| vec![body(a).rotational_energy(&im(a, 14))],
    ));
    v.push(api(
        "rigid_body::BodyState::try_angular_momentum_eci",
        &cat(&[body_args(), i_args.clone()]),
        move |a| body(a).try_angular_momentum_eci(&im(a, 14)).map(|x| x.iter().copied().collect()).map_err(e),
        move |a| body(a).angular_momentum_eci(&im(a, 14)).iter().copied().collect(),
    ));
    let load_args = vec![
        ("force.x", 1.0e6, Dom::Any),
        ("force.y", 0.0, Dom::Any),
        ("force.z", -2.0e5, Dom::Any),
        ("accel.x", -9.0, Dom::Any),
        ("accel.y", 0.0, Dom::Any),
        ("accel.z", 0.0, Dom::Any),
        ("torque.x", 0.0, Dom::Any),
        ("torque.y", 5.0e4, Dom::Any),
        ("torque.z", -1.0e4, Dom::Any),
        ("mdot", -650.0, Dom::Any),
    ];
    let loads = |a: &[f64], i: usize| Loads { force_eci: v3(a, i), accel_eci: v3(a, i + 3), torque_body: v3(a, i + 6), mdot: a[i + 9] };
    v.push(api(
        "rigid_body::try_derivative",
        &cat(&[body_args(), load_args]),
        move |a| try_derivative(&body(a), &inertia(), &inertia().try_inverse().unwrap(), &loads(a, 14)).map(|d| flat_deriv(&d)).map_err(e),
        move |a| flat_deriv(&derivative(&body(a), &inertia(), &inertia().try_inverse().unwrap(), &loads(a, 14))),
    ));
    // ---- fluid::pipe -------------------------------------------------------
    v.push(api("pipe::try_friction_factor", &[("re", 1.0e6, Dom::Pos), ("rr", 1.0e-5, Dom::NonNeg)], |a| try_friction_factor(a[0], a[1]).map(|f| vec![f]).map_err(e), |a| vec![friction_factor(a[0], a[1])]));
    v.push(api(
        "pipe::try_pressure_drop",
        &[("rho", 1141.0, Dom::Pos), ("mu", 1.9e-4, Dom::Pos), ("velocity", 10.0, Dom::Any), ("diameter", 0.3, Dom::Pos), ("length", 5.0, Dom::NonNeg), ("roughness", 1.5e-6, Dom::NonNeg)],
        |a| try_pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5]).map(|x| vec![x]).map_err(e),
        |a| vec![pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5])],
    ));
    // ---- fluid::settling ---------------------------------------------------
    v.push(api(
        "settling::try_bond_number",
        &[("drho", 1100.0, Dom::NonNeg), ("a", 0.01, Dom::Any), ("l", 4.5, Dom::Pos), ("sigma", 0.013, Dom::Pos)],
        |a| try_bond_number(a[0], a[1], a[2], a[3]).map(|x| vec![x]).map_err(e),
        |a| vec![bond_number(a[0], a[1], a[2], a[3])],
    ));
    let st = |x: Settling| vec![if x == Settling::Settled { 1.0 } else { 0.0 }];
    v.push(api(
        "settling::SettlingMonitor::try_new",
        &[("threshold", 10.0, Dom::Pos), ("band", 0.1, Dom::NonNeg)],
        move |a| SettlingMonitor::try_new(a[0], a[1], Settling::Unsettled).map(|m| vec![m.threshold, m.band]).map_err(e),
        move |a| {
            let m = SettlingMonitor::new(a[0], a[1], Settling::Unsettled);
            vec![m.threshold, m.band]
        },
    ));
    v.push(api(
        "settling::SettlingMonitor::try_update",
        &[("bo", 12.0, Dom::NonNeg)],
        move |a| SettlingMonitor::new(10.0, 0.1, Settling::Unsettled).try_update(a[0]).map(st).map_err(e),
        move |a| st(SettlingMonitor::new(10.0, 0.1, Settling::Unsettled).update(a[0])),
    ));
    v.push(api(
        "settling::reorientation::try_ullage_velocity",
        &[("a", 0.01, Dom::NonNeg), ("r", 4.5, Dom::Pos), ("bo", 20.0, Dom::NonNeg)],
        |a| try_ullage_velocity(a[0], a[1], a[2]).map(|x| vec![x]).map_err(e),
        |a| vec![ullage_velocity(a[0], a[1], a[2])],
    ));
    v.push(api(
        "settling::reorientation::try_leading_edge_accel",
        &[("v0", 0.05, Dom::NonNeg), ("r", 4.5, Dom::Pos)],
        |a| try_leading_edge_accel(a[0], a[1]).map(|x| vec![x]).map_err(e),
        |a| vec![leading_edge_accel(a[0], a[1])],
    ));
    v.push(api(
        "settling::reorientation::try_weber",
        &[("a_l", 0.002, Dom::NonNeg), ("x_l", 1.0, Dom::NonNeg), ("r", 4.5, Dom::Pos), ("beta", 1.1e-5, Dom::Pos)],
        |a| try_weber(a[0], a[1], a[2], a[3]).map(|x| vec![x]).map_err(e),
        |a| vec![weber(a[0], a[1], a[2], a[3])],
    ));
    // Small-tank values (TN D-3789 scale) so that the legal case reorients without a geyser.
    let burn_args = [("a", 0.01, Dom::NonNeg), ("r", 0.05, Dom::Pos), ("bo", 20.0, Dom::NonNeg), ("x_l", 0.02, Dom::NonNeg), ("h", 0.02, Dom::NonNeg), ("beta", 1.0e-4, Dom::Pos)];
    v.push(api(
        "settling::reorientation::try_settle_time",
        &burn_args,
        |a| try_settle_time(a[0], a[1], a[2], a[3], a[4], a[5]).map(|t| t.into_iter().collect()).map_err(e),
        |a| settle_time(a[0], a[1], a[2], a[3], a[4], a[5]).into_iter().collect(),
    ));
    v.push(api(
        "settling::reorientation::try_burn_settling",
        &burn_args,
        |a| try_burn_settling(a[0], a[1], a[2], a[3], a[4], a[5]).map(|b| burn(&b)).map_err(e),
        |a| burn(&burn_settling(a[0], a[1], a[2], a[3], a[4], a[5])),
    ));
    // ---- fluid::slosh ------------------------------------------------------
    let tank = [("g", 9.8, Dom::Pos), ("radius", 4.5, Dom::Pos), ("depth", 20.0, Dom::Pos)];
    v.push(api("slosh::try_first_mode_omega", &tank, |a| try_first_mode_omega(a[0], a[1], a[2]).map(|w| vec![w]).map_err(e), |a| vec![first_mode_omega(a[0], a[1], a[2])]));
    v.push(api(
        "slosh::SloshPendulum::try_for_cylinder",
        &cat(&[tank.to_vec(), vec![("zeta", 0.02, Dom::NonNeg)]]),
        |a| SloshPendulum::try_for_cylinder(a[0], a[1], a[2], a[3]).map(|p| vec![p.length, p.zeta]).map_err(e),
        |a| {
            let p = SloshPendulum::for_cylinder(a[0], a[1], a[2], a[3]);
            vec![p.length, p.zeta]
        },
    ));
    let pend = |a: &[f64]| SloshPendulum { length: a[0], zeta: a[1], theta: a[2], theta_dot: a[3] };
    v.push(api(
        "slosh::SloshPendulum::try_step",
        &[("length", 3.0, Dom::Pos), ("zeta", 0.02, Dom::NonNeg), ("theta", 0.1, Dom::Any), ("theta_dot", 0.0, Dom::Any), ("dt", 0.01, Dom::Pos), ("g_axial", 9.8, Dom::Any), ("a_lateral", 0.5, Dom::Any)],
        move |a| {
            let mut p = pend(a);
            p.try_step(a[4], a[5], a[6]).map(|_| vec![p.theta, p.theta_dot]).map_err(e)
        },
        move |a| {
            let mut p = pend(a);
            p.step(a[4], a[5], a[6]);
            vec![p.theta, p.theta_dot]
        },
    ));
    v.push(api(
        "slosh::SloshPendulum::set_depth (already checked, review 16 R16-3)",
        &tank,
        |a| {
            let mut p = SloshPendulum::for_cylinder(9.8, 4.5, 20.0, 0.0);
            p.set_depth(a[0], a[1], a[2]).map(|_| vec![p.length]).map_err(e)
        },
        |a| {
            let mut p = SloshPendulum::for_cylinder(9.8, 4.5, 20.0, 0.0);
            p.set_depth(a[0], a[1], a[2]).unwrap();
            vec![p.length]
        },
    ));
    v
}

fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn c113_every_api_refuses_each_class_of_illegal_input() {
    let mut failures = Vec::new();
    let (mut calls, mut errs) = (0usize, 0usize);
    let all = apis();
    for a in &all {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        for (i, (arg, _, dom)) in a.args.iter().enumerate() {
            for (class, bad, must_err) in classes(*dom) {
                let mut x = legal.clone();
                x[i] = bad;
                calls += 1;
                let r = catch_unwind(AssertUnwindSafe(|| (a.checked)(&x)));
                match r {
                    Err(_) => failures.push(format!("{}: {arg} = {class} panicked", a.name)),
                    Ok(Err(_)) => errs += 1,
                    Ok(Ok(out)) if must_err => failures.push(format!("{}: {arg} = {class} was accepted ({out:?})", a.name)),
                    Ok(Ok(out)) if !out.iter().all(|v| v.is_finite()) => failures.push(format!("{}: {arg} = {class} returned a non-finite value {out:?}", a.name)),
                    Ok(Ok(_)) => {}
                }
            }
        }
    }
    println!("C113: {} APIs, {calls} illegal calls, {errs} errors returned, {} failures", all.len(), failures.len());
    assert!(failures.is_empty(), "C113 failures:\n{}", failures.join("\n"));
}

#[test]
fn c113_legal_inputs_give_the_unchecked_results_bit_for_bit() {
    for a in apis() {
        let legal: Vec<f64> = a.args.iter().map(|x| x.1).collect();
        let c = (a.checked)(&legal).unwrap_or_else(|err| panic!("{}: legal input refused: {err}", a.name));
        let u = (a.unchecked)(&legal);
        assert!(!u.is_empty() && u.iter().all(|v| v.is_finite()), "{}: the legal test input must give a finite result ({u:?})", a.name);
        assert_eq!(bits(&c), bits(&u), "{}: checked result differs from the unchecked one", a.name);
    }
}

#[test]
fn c113_cases_a_single_number_cannot_express() {
    let s = ascent::State { r: Vector3::new(R0, 0.0, 0.0), v: Vector3::new(0.0, circ(), 0.0), m: 1.0e5 };
    // Zero position, zero and parallel velocity (no plane of motion).
    assert!(ascent::try_target_plane_normal(&Vector3::zeros(), &s.v, 0.5).is_err());
    assert!(ascent::try_target_plane_normal(&s.r, &Vector3::zeros(), 0.5).is_err());
    assert!(ascent::try_target_plane_normal(&s.r, &(s.r * 3.0), 0.5).is_err());
    assert!(ascent::try_orbit(&ascent::State { v: s.r * 0.001, ..s }).is_err());
    assert!(ascent::try_frame(&s, &Vector3::zeros()).is_err());
    assert!(ascent::try_frame(&s, &s.r).is_err(), "n parallel to r has no in-plane horizontal");
    // Apogee below perigee; cutoff beyond the ellipse (v² < 0).
    let t = ascent::Target { r_apogee: R0, r_perigee: R0 + 1e5, inclination: 0.5, r_cutoff: R0 };
    assert!(t.try_cutoff_conditions().is_err());
    let t = ascent::Target { r_apogee: R0, r_perigee: R0, inclination: 0.5, r_cutoff: 3.0 * R0 };
    assert!(t.try_cutoff_conditions().is_err());
    // A burn that uses up the mass, and one that needs too many steps.
    let fr = ascent::frame(&s, &Vector3::new(0.0, 0.0, 1.0));
    let veh = ascent::Vehicle { thrust: 3.0e6, mdot: 900.0 };
    let p = Vector4::new(0.0, 0.0, 0.0, 1.0);
    assert!(ascent::try_predict(&s, &fr, &p, 200.0, &veh, 0.5).is_err(), "200 s at 900 kg/s exceeds 1e5 kg");
    assert!(ascent::try_predict(&s, &fr, &p, 10.0, &veh, 1.0e-6).is_err(), "1e7 steps exceeds MAX_PREDICT_STEPS");
    assert!(ascent::try_predict(&s, &fr, &p, 10.0, &veh, 10.0 / ascent::MAX_PREDICT_STEPS as f64).is_ok());
    // Entry: below the centre of the Earth.
    let m = entry_model(&entry_model_args().iter().map(|x| x.1).collect::<Vec<_>>());
    assert!(entry::try_step(&entry::EntryState { h: -2.0 * R_EARTH_EQ, range: 0.0, v: 6000.0, gamma: 0.0 }, 0.0, &m, 1.0).is_err());
    // Entry 3-DOF: a density callback that returns NaN or a negative value.
    let s3 = s3(&s3_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let a3 = aero3(&aero3_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let env = entry3d::Env3 { spin: 1.0, j2: 1.0 };
    assert!(entry3d::try_step(&s3, &a3, 0.0, env, &|_: &Vector3<f64>| f64::NAN, 1.0).is_err());
    assert!(entry3d::try_step(&s3, &a3, 0.0, env, &|_: &Vector3<f64>| -1.0e-3, 1.0).is_err());
    assert!(entry3d::try_aero_accel(&entry3d::State3 { r: Vector3::zeros(), ..s3 }, &a3, 1.0e-3, 0.0).is_err());
    // Rigid body: zero quaternion; a step that drives the mass to ≤ 0.
    let mut b = body(&body_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let zero_q = BodyState { q: Quaternion::new(0.0, 0.0, 0.0, 0.0), ..b };
    assert!(zero_q.try_attitude().is_err());
    assert!(zero_q.check().is_err());
    let mut zq = zero_q;
    assert!(zq.try_normalize().is_err());
    let d = BodyDeriv { dr: Vector3::zeros(), dv: Vector3::zeros(), dq: Quaternion::new(0.0, 0.0, 0.0, 0.0), dw: Vector3::zeros(), dm: -1.0e6 };
    assert!(b.try_add_scaled(&d, 1.0).is_err());
    assert!(b.try_normalize().is_ok() && (b.q.norm() - 1.0).abs() <= f64::EPSILON * 4.0);
    // Settling monitor: band 1 is not a hysteresis band; state kept on error.
    assert!(SettlingMonitor::try_new(10.0, 1.0, Settling::Unsettled).is_err());
    let mut mon = SettlingMonitor::new(10.0, 0.1, Settling::Settled);
    assert!(mon.try_update(f64::NAN).is_err());
    assert_eq!(mon.state, Settling::Settled);
    // Slosh pendulum and EKF: unchanged on error.
    let mut pend = SloshPendulum { length: 3.0, zeta: 0.0, theta: 0.2, theta_dot: 0.1 };
    let before = (pend.theta.to_bits(), pend.theta_dot.to_bits());
    assert!(pend.try_step(0.01, f64::NAN, 0.0).is_err());
    assert_eq!(before, (pend.theta.to_bits(), pend.theta_dot.to_bits()));
    let mut f = ekf_filter(&ekf_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let (x0, p0) = (f.x, f.p);
    assert!(f.try_update_position(&Vector3::new(f64::NAN, 0.0, 0.0)).is_err());
    assert!(f.try_predict(&Vector3::zeros(), -0.1).is_err());
    assert_eq!((f.x, f.p), (x0, p0));
    // Pipe: zero velocity is legal (no flow, no drop).
    assert_eq!(try_pressure_drop(1141.0, 1.9e-4, 0.0, 0.3, 5.0, 1.5e-6), Ok(0.0));
}

/// The checks guard against real failures of the unchecked functions.
#[test]
fn c113_unchecked_functions_misbehave_on_the_same_inputs() {
    // NaN returned as a value.
    assert!(ekf::propagate(&ekf::State::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0), &Vector3::zeros(), 0.1).iter().any(|x| x.is_nan()));
    assert!(entry::step(&entry::EntryState { h: 80e3, range: 0.0, v: 0.0, gamma: 0.0 }, 0.0, &entry_model(&entry_model_args().iter().map(|x| x.1).collect::<Vec<_>>()), 1.0).v.is_nan());
    assert!(BodyState { q: Quaternion::new(0.0, 0.0, 0.0, 0.0), ..BodyState::new(Vector3::x(), Vector3::zeros(), 1.0) }.attitude().coords.iter().any(|x| x.is_nan()));
    assert!(first_mode_omega(-9.8, 4.5, 20.0).is_nan());
    assert!(bond_number(1100.0, 0.01, 4.5, 0.0).is_infinite());
    // Panic.
    assert!(catch_unwind(|| friction_factor(f64::NAN, 0.0)).is_err());
    assert!(catch_unwind(|| SettlingMonitor::new(10.0, 1.0, Settling::Unsettled)).is_err());
    // Silently accepted: a negative mass gives a finite, wrong answer; a NaN Bond number keeps the state.
    let d = derivative(&BodyState::new(Vector3::x(), Vector3::zeros(), -1.0), &inertia(), &inertia().try_inverse().unwrap(), &Loads { force_eci: Vector3::new(1.0, 0.0, 0.0), ..Loads::default() });
    assert!(d.dv.x < 0.0, "a push along +x accelerates along −x with negative mass");
    let mut mon = SettlingMonitor::new(10.0, 0.1, Settling::Settled);
    assert_eq!(mon.update(f64::NAN), Settling::Settled);
    // Ekf::update_position used to accept a NaN fix and write NaN into the
    // state (S does not depend on z); it now refuses it.
    let mut f = ekf_filter(&ekf_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let x0 = f.x;
    assert!(!f.update_position(&Vector3::new(f64::NAN, 0.0, 0.0)));
    assert_eq!(f.x, x0);
}
