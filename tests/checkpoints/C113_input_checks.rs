//! C113 part 1 — illegal inputs to guidance, rigid-body and fluid APIs (spec
//! §16.9 C113, Duet D-06).
//!
//! Pass (fixed before running):
//!  1. Table-driven: for every public function in `gnc::{ascent, attitude,
//!     ekf, entry, entry3d, entry_range, ascent_linear}`, `physics::rigid_body`,
//!     `mission::{engine_swing, mass_flow}` and `fluid::{pipe, settling, slosh}`
//!     the checked `try_*` entry point is called with each numeric argument
//!     replaced in turn by NaN, +∞, −∞, 0, −1, −10³⁰⁰ and +10³⁰⁰:
//!       - NaN and ±∞ must return Err;
//!       - 0 must return Err where the argument must be > 0 (mass, dt,
//!         radius, σ, ...); −1 and −10³⁰⁰ must return Err where it must be ≥ 0
//!         (this is where negative mass and negative time steps are checked);
//!       - +10³⁰⁰ (and −10³⁰⁰ where any sign is legal) must return Err or a
//!         result whose every number is finite: never a NaN or ∞ returned as
//!         a value, never a panic.
//!  2. Cases a single number cannot express: zero vectors and parallel
//!     vectors, a zero quaternion, apogee below perigee, a band of 1, a burn
//!     that uses up the mass or needs more than MAX_PREDICT_STEPS steps, a
//!     density callback returning NaN, and state left unchanged on error
//!     (EKF, slosh pendulum, settling monitor).
//!
//! D-10: the unchecked functions are now `pub(crate)`, so this file can only
//! reach the `try_*` entry points. The two D-06 checks that compare against
//! the unchecked functions (legal inputs give their bits exactly; they really
//! misbehave on the same inputs) moved unchanged into the crate:
//! `core/src/gnc/c113_unchecked.rs`.
//!
//! All numbers below are test inputs, not physical claims.

#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_atm::entry_atm;
use nalgebra::{Matrix3, Matrix6, Quaternion, Vector2, Vector3, Vector4};
use starship_core::env::earth::{EGM2008_GM, WGS84_A};
use starship_core::fluid::pipe::{try_friction_factor, try_pressure_drop};
use starship_core::fluid::settling::reorientation::{try_burn_settling, try_leading_edge_accel, try_settle_time, try_ullage_velocity, try_weber, BurnSettling};
use starship_core::fluid::settling::{try_bond_number, Settling, SettlingMonitor};
use starship_core::fluid::slosh::{try_first_mode_omega, SloshPendulum};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::{AscentPlane, CommandToAttitude};
use starship_core::gnc::entry_range::{AirState, Corridor, Course, EntryAir, Leg, Reversals};
use starship_core::gnc::{ascent, attitude, ekf, entry, entry3d};
use starship_core::mission::attitude_flight::MassProperties;
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::mass_flow::Outflow;
use starship_core::physics::rigid_body::{try_derivative, try_derivative_variable, BodyDeriv, BodyState, JetExit, Loads, VaryingInertia};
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

struct Api {
    name: &'static str,
    args: Vec<(&'static str, f64, Dom)>,
    checked: Checked,
}

fn api(name: &'static str, args: &[(&'static str, f64, Dom)], checked: impl Fn(&[f64]) -> Result<Vec<f64>, String> + 'static) -> Api {
    Api { name, args: args.to_vec(), checked: Box::new(checked) }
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

const R0: f64 = WGS84_A + 200e3;

fn circ() -> f64 {
    (EGM2008_GM / R0).sqrt()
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
    vec![("r_apogee", WGS84_A + 250e3, Dom::Pos), ("r_perigee", WGS84_A + 200e3, Dom::Pos), ("inclination", 0.5, Dom::Any), ("r_cutoff", WGS84_A + 200e3, Dom::Pos)]
}

fn entry_state(a: &[f64]) -> entry::EntryState {
    entry::EntryState { h: a[0], range: a[1], v: a[2], gamma: a[3] }
}

fn entry_state_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("h", 80e3, Dom::Any), ("range", 0.0, Dom::Any), ("v", 6000.0, Dom::Pos), ("gamma", -0.02, Dom::Any)]
}

fn entry_model(a: &[f64]) -> entry::EntryModel {
    entry::EntryModel { mass: a[0], sref: a[1], cl: a[2], cd: a[3], nose_radius: a[4], wall_enthalpy: a[5], density_scale: a[6], aero_scale_l: a[7], aero_scale_d: a[8], omega_normal: a[9] }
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
        ("omega_normal", 6.0e-5, Dom::Any),
    ]
}

fn s3(a: &[f64]) -> entry3d::State3 {
    entry3d::State3 { r: v3(a, 0), v: v3(a, 3) }
}

fn s3_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("r.x", WGS84_A + 100e3, Dom::Any), ("r.y", 1.0e5, Dom::Any), ("r.z", 2.0e5, Dom::Any), ("v.x", -100.0, Dom::Any), ("v.y", 7000.0, Dom::Any), ("v.z", 300.0, Dom::Any)]
}

fn aero3(a: &[f64]) -> entry3d::Aero3 {
    entry3d::Aero3 { mass: a[0], sref: a[1], cl: a[2], cd: a[3] }
}

fn aero3_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("mass", 1.0e5, Dom::Pos), ("sref", 400.0, Dom::NonNeg), ("cl", 0.4, Dom::Any), ("cd", 1.2, Dom::NonNeg)]
}

/// Made-up air: an exponential density, the rest constant.
struct TestAir;

impl EntryAir for TestAir {
    fn try_air(&self, h: f64) -> Result<AirState, InputError> {
        let density = 1.2 * (-h / 7000.0).exp();
        if density.is_finite() { Ok(AirState { density, speed_of_sound: 300.0, viscosity: 1.8e-5 }) } else { Err(InputError::OutOfDomain("h")) }
    }
    fn try_cp_max(&self, _: f64, _: f64) -> Result<f64, InputError> {
        Ok(1.8)
    }
}

const LEG: Leg = Leg { above: true, belly: false };

/// spin, j2, h_flip of a course.
fn course_args() -> Vec<(&'static str, f64, Dom)> {
    vec![("spin", 1.0, Dom::Any), ("j2", 1.0, Dom::Any), ("h_flip", 70e3, Dom::Any)]
}

/// Calls `f` on the course of the arguments 0..6 (state), 6..10 (aero), 10..13.
fn on_course<T>(a: &[f64], f: impl Fn(&Course, &entry3d::State3) -> Result<T, InputError>) -> Result<T, String> {
    let vehicle = aero3(&a[6..10]);
    f(&Course { body: &vehicle, air: &TestAir, env: entry3d::Env3 { spin: a[10], j2: a[11] }, h_flip: a[12] }, &s3(a)).map_err(e)
}

/// Made-up masses against the propellant left.
fn masses() -> MassProperties {
    let t = |empty: f64, full: f64| CoeffTable::new(vec![vec![0.0, 1.0e6]], vec![empty, full]);
    MassProperties { centre: t(40.0, 30.0), along: t(1.0e7, 2.0e7), across: t(4.0e8, 9.0e8), offset: t(0.05, 0.02) }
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
    ));
    v.push(api(
        "ascent::Target::try_cutoff",
        &target_args(),
        |a| target(a).try_cutoff().map(|c| vec![c.r, c.v, c.gamma]).map_err(e),
    ));
    let tpn_args = cat(&[ascent_state_args()[..6].to_vec(), vec![("inc", 0.5, Dom::Any)]]);
    v.push(api(
        "ascent::try_target_plane_normal",
        &tpn_args,
        |a| ascent::try_target_plane_normal(&v3(a, 0), &v3(a, 3), a[6]).map(|n| n.iter().copied().collect()).map_err(e),
    ));
    let frame_args = vec![("h.x", 0.0, Dom::Any), ("h.y", 1.0, Dom::Any), ("h.z", 0.0, Dom::Any), ("r.x", 1.0, Dom::Any), ("r.y", 0.0, Dom::Any), ("r.z", 0.0, Dom::Any), ("n.x", 0.0, Dom::Any), ("n.y", 0.0, Dom::Any), ("n.z", 1.0, Dom::Any)];
    let fr = |a: &[f64]| (v3(a, 0), v3(a, 3), v3(a, 6));
    let p_args = vec![("p0", 0.1, Dom::Any), ("p1", -0.001, Dom::Any), ("p2", 0.01, Dom::Any), ("p3", 100.0, Dom::Any)];
    let p4 = |a: &[f64], i: usize| Vector4::new(a[i], a[i + 1], a[i + 2], a[i + 3]);
    v.push(api(
        "ascent::try_steer",
        &cat(&[frame_args.clone(), p_args.clone(), vec![("tau", 10.0, Dom::Any)]]),
        move |a| ascent::try_steer(&fr(a), &p4(a, 9), a[13]).map(|u| u.iter().copied().collect()).map_err(e),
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
    ));
    let n_args = vec![("n.x", 0.0, Dom::Any), ("n.y", -0.479, Dom::Any), ("n.z", 0.878, Dom::Any)];
    v.push(api(
        "ascent::try_frame",
        &cat(&[ascent_state_args(), n_args.clone()]),
        |a| ascent::try_frame(&ascent_state(a), &v3(a, 7)).map(|f| f.0.iter().chain(f.1.iter()).chain(f.2.iter()).copied().collect()).map_err(e),
    ));
    let veh_pos = vec![("thrust", 3.0e6, Dom::Pos), ("mdot", 900.0, Dom::Pos)];
    // state 0..7, n 7..10, target 10..14, vehicle 14..16
    v.push(api(
        "ascent::try_initial_guess",
        &cat(&[ascent_state_args(), n_args.clone(), target_args(), veh_pos.clone()]),
        move |a| ascent::try_initial_guess(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14)).map(|p| p.iter().copied().collect()).map_err(e),
    ));
    let cut_args = vec![("cut.r", WGS84_A + 200e3, Dom::Pos), ("cut.v", 7780.0, Dom::NonNeg), ("cut.gamma", 0.0, Dom::Any)];
    let cut = |a: &[f64], i: usize| ascent::Cutoff { r: a[i], v: a[i + 1], gamma: a[i + 2] };
    v.push(api(
        "ascent::try_initial_guess_cutoff",
        &cat(&[ascent_state_args(), n_args.clone(), cut_args.clone(), veh_pos.clone()]),
        move |a| ascent::try_initial_guess_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13)).map(|p| p.iter().copied().collect()).map_err(e),
    ));
    // solve: state 0..7, n 7..10, target 10..14, vehicle 14..16, guess 16..20, dt 20
    let guess_args = vec![("guess.a", 0.05, Dom::Any), ("guess.b", 0.0, Dom::Any), ("guess.c", 0.0, Dom::Any), ("guess.t_go", 40.0, Dom::Pos)];
    let opt = |p: Option<Vector4<f64>>| p.map(|p| p.iter().copied().collect()).unwrap_or_default();
    v.push(api(
        "ascent::try_solve",
        &cat(&[ascent_state_args(), n_args.clone(), target_args(), veh_pos.clone(), guess_args.clone(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| ascent::try_solve(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), &veh(a, 14), p4(a, 16), a[20]).map(opt).map_err(e),
    ));
    let height_args = vec![("height", 200e3, Dom::Any)];
    v.push(api(
        "ascent::try_solve_at_height",
        &cat(&[ascent_state_args(), n_args.clone(), target_args(), height_args, veh_pos.clone(), guess_args.clone(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| {
            let found = ascent::try_solve_at_height(&ascent_state(a), &v3(a, 7), &target(&a[10..14]), a[14], &veh(a, 15), p4(a, 17), a[21]).map_err(e)?;
            Ok(found.map(|(p, t)| p.iter().copied().chain([t.r_cutoff]).collect()).unwrap_or_default())
        },
    ));
    v.push(api(
        "ascent::try_solve_cutoff",
        &cat(&[ascent_state_args(), n_args.clone(), cut_args.clone(), veh_pos.clone(), guess_args.clone(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| ascent::try_solve_cutoff(&ascent_state(a), &v3(a, 7), &cut(a, 10), &veh(a, 13), p4(a, 15), a[19]).map(opt).map_err(e),
    ));
    v.push(api(
        "ascent::try_orbit",
        &ascent_state_args(),
        |a| ascent::try_orbit(&ascent_state(a)).map(|o| vec![o.0, o.1, o.2]).map_err(e),
    ));
    // ---- gnc::attitude -----------------------------------------------------
    v.push(api(
        "attitude::try_gains",
        &[("inertia", 2.0e9, Dom::Pos), ("aero_moment", 3.0e8, Dom::Any), ("control_moment", 2.5e9, Dom::Pos), ("omega", 0.6, Dom::Pos), ("zeta", 0.7, Dom::Pos)],
        |a| attitude::try_gains(&attitude::Plant { inertia: a[0], aero_moment: a[1], control_moment: a[2] }, a[3], a[4]).map(|g| vec![g.proportional, g.derivative]).map_err(e),
    ));
    v.push(api(
        "attitude::Actuator::try_step",
        &[("frequency", 25.0, Dom::Pos), ("damping", 0.6, Dom::Pos), ("rate_limit", 0.14, Dom::Pos), ("angle_limit", 0.18, Dom::Pos), ("angle", 0.01, Dom::Any), ("rate", 0.02, Dom::Any), ("command", 0.05, Dom::Any), ("dt", 0.02, Dom::Pos)],
        |a| {
            attitude::Actuator { frequency: a[0], damping: a[1], rate_limit: a[2], angle_limit: a[3] }
                .try_step(&attitude::ActuatorState { angle: a[4], rate: a[5] }, a[6], a[7])
                .map(|s| vec![s.angle, s.rate])
                .map_err(e)
        },
    ));
    v.push(api(
        "attitude::try_allocate",
        &[("pitch", 0.02, Dom::Any), ("yaw", -0.05, Dom::Any), ("roll", 0.01, Dom::Any), ("limit", 0.18, Dom::Pos)],
        |a| attitude::try_allocate(a[0], a[1], a[2], a[3]).map(|d| vec![d.pitch, d.yaw, d.roll]).map_err(e),
    ));
    // ---- gnc::ekf ----------------------------------------------------------
    let x_args = ekf_args()[..6].to_vec();
    let xs = |a: &[f64]| ekf::State::new(a[0], a[1], a[2], a[3], a[4], a[5]);
    let acc_args = vec![("a.x", 0.01, Dom::Any), ("a.y", -0.02, Dom::Any), ("a.z", 0.0, Dom::Any)];
    v.push(api(
        "ekf::try_propagate",
        &cat(&[x_args.clone(), acc_args.clone(), vec![("dt", 0.1, Dom::Pos)]]),
        move |a| ekf::try_propagate(&xs(a), &v3(a, 6), a[9]).map(|x| x.iter().copied().collect()).map_err(e),
    ));
    v.push(api(
        "ekf::try_psd_from_sample_sigma",
        &[("sigma", 0.01, Dom::NonNeg), ("dt", 0.1, Dom::Pos)],
        |a| ekf::try_psd_from_sample_sigma(a[0], a[1]).map(|q| vec![q]).map_err(e),
    ));
    let flat_ekf = |f: &ekf::Ekf| -> Vec<f64> { f.x.iter().chain(f.p.iter()).copied().collect() };
    v.push(api(
        "ekf::Ekf::try_predict",
        &cat(&[ekf_args(), acc_args.clone(), vec![("dt", 0.1, Dom::Pos)]]),
        move |a| {
            let mut f = ekf_filter(a);
            f.try_predict(&v3(a, 8), a[11]).map(|_| flat_ekf(&f)).map_err(e)
        },
    ));
    v.push(api(
        "ekf::Ekf::try_update_position",
        &cat(&[ekf_args(), vec![("z.x", R0 + 5.0, Dom::Any), ("z.y", -3.0, Dom::Any), ("z.z", 2.0, Dom::Any)]]),
        move |a| {
            let mut f = ekf_filter(a);
            f.try_update_position(&v3(a, 8)).map(|_| flat_ekf(&f)).map_err(e)
        },
    ));
    // ---- gnc::entry --------------------------------------------------------
    let flat_e = |s: entry::EntryState| vec![s.h, s.range, s.v, s.gamma];
    let atm = entry_atm();
    v.push(api("entry::try_density", &[("h", 80e3, Dom::Any)], move |a| entry::try_density(a[0], &atm).map(|r| vec![r]).map_err(e),
    ));
    // state 0..4, sigma 4, model 5..15, dt 15
    let em = |a: &[f64], i: usize| entry_model(&a[i..i + 10]);
    v.push(api(
        "entry::try_step",
        &cat(&[entry_state_args(), vec![("sigma", 0.3, Dom::Any)], entry_model_args(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| entry::try_step(&entry_state(a), a[4], &em(a, 5), a[15], &atm).map(flat_e).map_err(e),
    ));
    v.push(api(
        "entry::try_loads",
        &cat(&[entry_state_args(), entry_model_args()]),
        move |a| entry::try_loads(&entry_state(a), &em(a, 4), &atm).map(|l| vec![l.0, l.1]).map_err(e),
    ));
    // state 0..4, sigma 4, model 5..15, h_flip 15, dt 16
    v.push(api(
        "entry::try_predict",
        &cat(&[entry_state_args(), vec![("sigma", 0.3, Dom::Any)], entry_model_args(), vec![("h_flip", 70e3, Dom::Any), ("dt", 1.0, Dom::Pos)]]),
        move |a| entry::try_predict(&entry_state(a), a[4], &em(a, 5), a[15], a[16], &atm).map(flat_e).map_err(e),
    ));
    // state 0..4, model 4..14, target 14, h_flip 15
    v.push(api(
        "entry::try_guidance",
        &cat(&[entry_state_args(), entry_model_args(), vec![("target", 300e3, Dom::Any), ("h_flip", 70e3, Dom::Any)]]),
        move |a| entry::try_guidance(&entry_state(a), &em(a, 4), a[14], a[15], &atm).map(|b| vec![b]).map_err(e),
    ));
    // ---- gnc::entry3d ------------------------------------------------------
    let flat3 = |s: entry3d::State3| -> Vec<f64> { s.r.iter().chain(s.v.iter()).copied().collect() };
    v.push(api("entry3d::try_omega", &[("spin", 1.0, Dom::Any)], |a| entry3d::try_omega(a[0]).map(|w| w.iter().copied().collect()).map_err(e),
    ));
    // state 0..6, aero 6..10, rho 10, sigma 11
    v.push(api(
        "entry3d::try_aero_accel",
        &cat(&[s3_args(), aero3_args(), vec![("rho", 1.0e-4, Dom::NonNeg), ("sigma", 0.3, Dom::Any)]]),
        |a| entry3d::try_aero_accel(&s3(a), &aero3(&a[6..10]), a[10], a[11]).map(|x| x.iter().copied().collect()).map_err(e),
    ));
    // state 0..6, aero 6..10, sigma 10, spin 11, j2 12, rho0 13, dt 14
    let rho_fn = |rho0: f64| move |r: &Vector3<f64>| rho0 * (-(r.norm() - WGS84_A) / 7000.0).exp();
    v.push(api(
        "entry3d::try_step",
        &cat(&[s3_args(), aero3_args(), vec![("sigma", 0.3, Dom::Any), ("spin", 1.0, Dom::Any), ("j2", 1.0, Dom::Any), ("rho0 (callback)", 1.2, Dom::NonNeg), ("dt", 0.5, Dom::Pos)]]),
        move |a| entry3d::try_step(&s3(a), &aero3(&a[6..10]), a[10], entry3d::Env3 { spin: a[11], j2: a[12] }, &rho_fn(a[13]), a[14]).map(flat3).map_err(e),
    ));
    v.push(api(
        "entry3d::try_jacobi_point_mass",
        &cat(&[s3_args(), vec![("spin", 1.0, Dom::Any)]]),
        |a| entry3d::try_jacobi_point_mass(&s3(a), a[6]).map(|x| vec![x]).map_err(e),
    ));
    v.push(api(
        "entry3d::try_from_spherical",
        &[("lat", 0.4, Dom::Any), ("lon", -1.7, Dom::Any), ("r", WGS84_A + 120e3, Dom::Pos), ("v", 7400.0, Dom::NonNeg), ("gamma", -0.02, Dom::Any), ("psi", 1.6, Dom::Any)],
        move |a| entry3d::try_from_spherical(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat3).map_err(e),
    ));
    // state 0..6, aero 6..10, sigma 10, spin 11, j2 12, h_flip 13, dt 14
    let flat_flip = move |p: entry3d::FlipPoint| -> Vec<f64> { flat3(p.state).into_iter().chain([p.range, p.time]).collect() };
    v.push(api(
        "entry3d::try_predict",
        &cat(&[s3_args(), aero3_args(), vec![("sigma", 0.3, Dom::Any)], course_args(), vec![("dt", 1.0, Dom::Pos)]]),
        move |a| entry3d::try_predict(&s3(a), &aero3(&a[6..10]), a[10], entry3d::Env3 { spin: a[11], j2: a[12] }, a[13], a[14], &atm).map(flat_flip).map_err(e),
    ));
    // state 0..6, aero 6..10, course 10..13, side 13, target 14
    // side is 1 or -1, so -1 is legal; other values in the second test
    let aim = vec![("side", 1.0, Dom::Any), ("target", 300e3, Dom::Any)];
    v.push(api(
        "entry3d::try_guidance",
        &cat(&[s3_args(), aero3_args(), course_args(), aim.clone()]),
        move |a| entry3d::try_guidance(&s3(a), &aero3(&a[6..10]), a[13], entry3d::Env3 { spin: a[10], j2: a[11] }, a[14], a[12], &atm).map(|b| vec![b]).map_err(e),
    ));
    // ---- gnc::entry_range --------------------------------------------------
    let course = |more: Vec<(&'static str, f64, Dom)>| cat(&[s3_args(), aero3_args(), course_args(), more]);
    let flown = vec![("sigma", 0.3, Dom::Any), ("dt", 1.0, Dom::Pos)];
    v.push(api("entry_range::Course::try_mach", &s3_args(), |a| {
        let whole: Vec<f64> = a.iter().copied().chain(aero3_args().iter().chain(&course_args()).map(|x| x.1)).collect();
        on_course(&whole, |c, s| c.try_mach(s)).map(|m| vec![m])
    }));
    v.push(api("entry_range::Course::try_to_change", &course(flown.clone()), move |a| on_course(a, |c, s| c.try_to_change(s, LEG, a[13], a[14])).map(|x| flat3(x.0).into_iter().chain([x.2]).collect())));
    v.push(api("entry_range::Course::try_step", &course(flown.clone()), move |a| on_course(a, |c, s| c.try_step(s, LEG, a[13], a[14])).map(|x| flat3(x.0))));
    v.push(api("entry_range::Course::try_after", &course(vec![("sigma", 0.3, Dom::Any), ("time", 3.5, Dom::NonNeg)]), move |a| on_course(a, |c, s| c.try_after(s, LEG, a[13], a[14])).map(|x| flat3(x.0))));
    v.push(api("entry_range::Course::try_predict", &course(flown), move |a| on_course(a, |c, s| c.try_predict(s, LEG, a[13], a[14])).map(flat_flip)));
    v.push(api("entry_range::Course::try_bank", &course(aim), |a| on_course(a, |c, s| c.try_bank(s, LEG, a[13], a[14])).map(|b| vec![b.sigma, b.reach[0], b.reach[1]])));
    v.push(api(
        "entry_range::Corridor::try_new",
        &[("from.x", R0, Dom::Any), ("from.y", 0.0, Dom::Any), ("from.z", 1.0e5, Dom::Any), ("to.x", R0, Dom::Any), ("to.y", 5.0e5, Dom::Any), ("to.z", 2.0e5, Dom::Any)],
        |a| Corridor::try_new(&v3(a, 0), &v3(a, 3)).map(|c| vec![c.crossrange(&Vector3::new(R0, 1.0e5, 1.0e5))]).map_err(e),
    ));
    let plan_args = vec![("crossrange", 5.0e4, Dom::Any), ("allowed", 300.0, Dom::Pos), ("most", 5.0, Dom::Pos)];
    let left = |r: Reversals| vec![r.allowed, f64::from(r.left)];
    v.push(api("entry_range::Reversals::try_new", &plan_args, move |a| Reversals::try_new(a[0], a[1], a[2]).map(left).map_err(e)));
    v.push(api("entry_range::Reversals::try_plan_for", &plan_args, move |a| Reversals { allowed: a[1], left: 0 }.try_plan_for(a[0], a[2]).map(|r| r.map(left).unwrap_or_default()).map_err(e)));
    // the crossrange after reversing is offset + slope · τ
    v.push(api(
        "entry_range::Reversals::try_moment",
        &[("kept", 5.0e4, Dom::Any), ("allowed", 300.0, Dom::Pos), ("period", 2.0, Dom::Pos), ("offset (callback)", -100.0, Dom::Any), ("slope (callback)", 80.0, Dom::Any)],
        |a| Reversals { allowed: a[1], left: 1 }.try_moment(a[0], a[2], &|t| Ok(a[3] + a[4] * t)).map(|m| m.into_iter().collect()).map_err(e),
    ));
    // ---- gnc::ascent_linear, mission::{engine_swing, mass_flow} ------------
    let plane_args = [
        ("mass", 3.0e6, Dom::Pos), ("inertia", 3.0e9, Dom::Pos), ("airspeed", 400.0, Dom::Pos), ("axial", 5.0e7, Dom::Any), ("normal_force", 2.0e7, Dom::Any), ("aero_moment", 3.0e8, Dom::Any),
        ("rate_moment", -1.0e8, Dom::Any), ("rate_force", 1.0e5, Dom::Any), ("control_force", 3.0e7, Dom::Any), ("control_moment", 1.0e9, Dom::Pos), ("swing_force", 6.0e4, Dom::NonNeg), ("swing_moment", 2.0e6, Dom::NonNeg),
        ("frequency", 25.0, Dom::Pos), ("damping", 0.6, Dom::Pos), ("period", 0.02, Dom::Pos),
    ];
    type Answer = fn(&AscentPlane, &attitude::Actuator, f64) -> Result<CommandToAttitude, InputError>;
    let answered = |a: &[f64], answer: Answer| {
        let plane = AscentPlane {
            mass: a[0], inertia: a[1], airspeed: a[2], axial: a[3], normal_force: a[4], aero_moment: a[5], rate_moment: a[6], rate_force: a[7], control_force: a[8], control_moment: a[9], swing_force: a[10], swing_moment: a[11],
        };
        let actuator = attitude::Actuator { frequency: a[12], damping: a[13], rate_limit: 0.14, angle_limit: 0.18 };
        answer(&plane, &actuator, a[14]).map(|x| x.numerator.into_iter().chain(x.denominator).chain([x.delay]).collect()).map_err(e)
    };
    v.push(api("ascent_linear::AscentPlane::try_command_to_attitude", &plane_args, move |a| answered(a, |p, x, t| p.try_command_to_attitude(x, t))));
    v.push(api("ascent_linear::AscentPlane::try_command_to_attitude_on_a_fixed_path", &plane_args, move |a| answered(a, |p, x, t| p.try_command_to_attitude_on_a_fixed_path(x, t))));
    v.push(api(
        "engine_swing::EngineSwing::check",
        &[("mass", 1720.0, Dom::NonNeg), ("distance", 2.9, Dom::NonNeg), ("inertia", 100.0, Dom::NonNeg)],
        |a| EngineSwing { mass: a[0], distance: a[1], inertia: a[2] }.check().map(|_| Vec::new()).map_err(e),
    ));
    v.push(api(
        "mass_flow::Outflow::try_leaving",
        &cat(&[body_args(), vec![
            ("exit", -1.0, Dom::Any), ("spread", 9.0, Dom::NonNeg), ("spread after cutoff", 1.0, Dom::NonNeg), ("direction.y", 0.6, Dom::Any), ("direction.z", 0.8, Dom::Any), ("propellant", 5.0e5, Dom::NonNeg), ("outflow", 2.0e4, Dom::NonNeg),
            ("torque.x", 0.0, Dom::Any), ("torque.y", 5.0e4, Dom::Any), ("torque.z", -1.0e4, Dom::Any),
        ]]),
        |a| {
            let out = Outflow { exit: a[14], spread: a[15], spread_after_meco: a[16] };
            let one = |after: bool| out.try_leaving(&body(a), &masses(), &Vector2::new(a[17], a[18]), a[19], -a[20], after, &v3(a, 21)).map(|x| x.force.iter().chain(x.dw.iter()).copied().collect::<Vec<f64>>()).map_err(e);
            Ok([one(false)?, one(true)?].concat())
        },
    ));
    // body 0..14, torque 14..17, outflow 17, I 18..21, dI/dt 21..24, exit 24..31
    let varying_args = vec![("I.xx", 1.0e6, Dom::Pos), ("I.yy", 2.0e7, Dom::Pos), ("I.zz", 2.1e7, Dom::Pos), ("dI.xx", -1.0e3, Dom::Any), ("dI.yy", -2.0e4, Dom::Any), ("dI.zz", -2.0e4, Dom::Any)];
    let exit_args = vec![("centre.x", -30.0, Dom::Any), ("centre.y", 0.1, Dom::Any), ("centre.z", 0.0, Dom::Any), ("normal.x", -1.0, Dom::Any), ("normal.y", 0.1, Dom::Any), ("normal.z", 0.0, Dom::Any), ("radius", 1.3, Dom::NonNeg)];
    let diagonal = |a: &[f64], i: usize| Matrix3::from_diagonal(&v3(a, i));
    let exit = |a: &[f64], i: usize| JetExit { centre: v3(a, i), normal: v3(a, i + 3), radius: a[i + 6] };
    v.push(api("rigid_body::VaryingInertia::try_new", &varying_args, move |a| VaryingInertia::try_new(diagonal(a, 0), diagonal(a, 3)).map(|x| x.inertia_inv.iter().copied().collect()).map_err(e)));
    v.push(api(
        "rigid_body::JetExit::try_damping_matrix",
        &cat(&[exit_args.clone(), vec![("outflow", 650.0, Dom::NonNeg)]]),
        move |a| exit(a, 0).try_damping_matrix(a[7]).map(|d| d.iter().copied().collect()).map_err(e),
    ));
    v.push(api(
        "rigid_body::try_derivative_variable",
        &cat(&[body_args(), vec![("torque.x", 0.0, Dom::Any), ("torque.y", 5.0e4, Dom::Any), ("torque.z", -1.0e4, Dom::Any), ("outflow", 650.0, Dom::NonNeg)], varying_args, exit_args]),
        move |a| {
            let varying = VaryingInertia::try_new(diagonal(a, 18), diagonal(a, 21)).map_err(e)?;
            let loads = Loads { torque_body: v3(a, 14), mdot: -a[17], ..Loads::default() };
            try_derivative_variable(&body(a), &varying, &loads, Some(&exit(a, 24))).map(|d| flat_deriv(&d)).map_err(e)
        },
    ));
    // ---- physics::rigid_body -----------------------------------------------
    v.push(api(
        "rigid_body::BodyState::try_new",
        &cat(&[ascent_state_args()]),
        |a| BodyState::try_new(v3(a, 0), v3(a, 3), a[6]).map(|s| flat_body(&s)).map_err(e),
    ));
    v.push(api(
        "rigid_body::BodyState::try_attitude",
        &body_args()[6..10],
        |a| BodyState { q: Quaternion::new(a[0], a[1], a[2], a[3]), ..BodyState::try_new(Vector3::x(), Vector3::zeros(), 1.0).unwrap() }.try_attitude().map(|u| u.coords.iter().copied().collect()).map_err(e),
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
    ));
    v.push(api(
        "rigid_body::BodyState::try_normalize",
        &body_args(),
        |a| {
            let mut s = body(a);
            s.try_normalize().map(|_| flat_body(&s)).map_err(e)
        },
    ));
    let i_args = vec![("I.xx", 1.0e6, Dom::Any), ("I.yy", 2.0e7, Dom::Any), ("I.zz", 2.1e7, Dom::Any)];
    let im = |a: &[f64], i: usize| Matrix3::from_diagonal(&v3(a, i));
    v.push(api(
        "rigid_body::BodyState::try_rotational_energy",
        &cat(&[body_args(), i_args.clone()]),
        move |a| body(a).try_rotational_energy(&im(a, 14)).map(|x| vec![x]).map_err(e),
    ));
    v.push(api(
        "rigid_body::BodyState::try_angular_momentum_eci",
        &cat(&[body_args(), i_args.clone()]),
        move |a| body(a).try_angular_momentum_eci(&im(a, 14)).map(|x| x.iter().copied().collect()).map_err(e),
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
    ));
    // body 0..14, torque 14..17, outflow 17, I 18..21, dI/dt 21..24, exit 24..31
    let varying_args = vec![("I.xx", 1.0e6, Dom::Pos), ("I.yy", 2.0e7, Dom::Pos), ("I.zz", 2.1e7, Dom::Pos), ("dI.xx", -1.0e3, Dom::Any), ("dI.yy", -2.0e4, Dom::Any), ("dI.zz", -2.0e4, Dom::Any)];
    let exit_args = vec![("centre.x", -30.0, Dom::Any), ("centre.y", 0.1, Dom::Any), ("centre.z", 0.0, Dom::Any), ("normal.x", -1.0, Dom::Any), ("normal.y", 0.1, Dom::Any), ("normal.z", 0.0, Dom::Any), ("radius", 1.3, Dom::NonNeg)];
    let diagonal = |a: &[f64], i: usize| Matrix3::from_diagonal(&v3(a, i));
    let exit = |a: &[f64], i: usize| JetExit { centre: v3(a, i), normal: v3(a, i + 3), radius: a[i + 6] };
    v.push(api("rigid_body::VaryingInertia::try_new", &varying_args, move |a| VaryingInertia::try_new(diagonal(a, 0), diagonal(a, 3)).map(|x| x.inertia_inv.iter().copied().collect()).map_err(e)));
    v.push(api(
        "rigid_body::JetExit::try_damping_matrix",
        &cat(&[exit_args.clone(), vec![("outflow", 650.0, Dom::NonNeg)]]),
        move |a| exit(a, 0).try_damping_matrix(a[7]).map(|d| d.iter().copied().collect()).map_err(e),
    ));
    v.push(api(
        "rigid_body::try_derivative_variable",
        &cat(&[body_args(), vec![("torque.x", 0.0, Dom::Any), ("torque.y", 5.0e4, Dom::Any), ("torque.z", -1.0e4, Dom::Any), ("outflow", 650.0, Dom::NonNeg)], varying_args, exit_args]),
        move |a| {
            let varying = VaryingInertia::try_new(diagonal(a, 18), diagonal(a, 21)).map_err(e)?;
            let loads = Loads { torque_body: v3(a, 14), mdot: -a[17], ..Loads::default() };
            try_derivative_variable(&body(a), &varying, &loads, Some(&exit(a, 24))).map(|d| flat_deriv(&d)).map_err(e)
        },
    ));
    // ---- fluid::pipe -------------------------------------------------------
    v.push(api("pipe::try_friction_factor", &[("re", 1.0e6, Dom::Pos), ("rr", 1.0e-5, Dom::NonNeg)], |a| try_friction_factor(a[0], a[1]).map(|f| vec![f]).map_err(e),
    ));
    v.push(api(
        "pipe::try_pressure_drop",
        &[("rho", 1141.0, Dom::Pos), ("mu", 1.9e-4, Dom::Pos), ("velocity", 10.0, Dom::Any), ("diameter", 0.3, Dom::Pos), ("length", 5.0, Dom::NonNeg), ("roughness", 1.5e-6, Dom::NonNeg)],
        |a| try_pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5]).map(|x| vec![x]).map_err(e),
    ));
    // ---- fluid::settling ---------------------------------------------------
    v.push(api(
        "settling::try_bond_number",
        &[("drho", 1100.0, Dom::NonNeg), ("a", 0.01, Dom::Any), ("l", 4.5, Dom::Pos), ("sigma", 0.013, Dom::Pos)],
        |a| try_bond_number(a[0], a[1], a[2], a[3]).map(|x| vec![x]).map_err(e),
    ));
    let st = |x: Settling| vec![if x == Settling::Settled { 1.0 } else { 0.0 }];
    v.push(api(
        "settling::SettlingMonitor::try_new",
        &[("threshold", 10.0, Dom::Pos), ("band", 0.1, Dom::NonNeg)],
        move |a| SettlingMonitor::try_new(a[0], a[1], Settling::Unsettled).map(|m| vec![m.threshold, m.band]).map_err(e),
    ));
    v.push(api(
        "settling::SettlingMonitor::try_update",
        &[("bo", 12.0, Dom::NonNeg)],
        move |a| SettlingMonitor::try_new(10.0, 0.1, Settling::Unsettled).unwrap().try_update(a[0]).map(st).map_err(e),
    ));
    v.push(api(
        "settling::reorientation::try_ullage_velocity",
        &[("a", 0.01, Dom::NonNeg), ("r", 4.5, Dom::Pos), ("bo", 20.0, Dom::NonNeg)],
        |a| try_ullage_velocity(a[0], a[1], a[2]).map(|x| vec![x]).map_err(e),
    ));
    v.push(api(
        "settling::reorientation::try_leading_edge_accel",
        &[("v0", 0.05, Dom::NonNeg), ("r", 4.5, Dom::Pos)],
        |a| try_leading_edge_accel(a[0], a[1]).map(|x| vec![x]).map_err(e),
    ));
    v.push(api(
        "settling::reorientation::try_weber",
        &[("a_l", 0.002, Dom::NonNeg), ("x_l", 1.0, Dom::NonNeg), ("r", 4.5, Dom::Pos), ("beta", 1.1e-5, Dom::Pos)],
        |a| try_weber(a[0], a[1], a[2], a[3]).map(|x| vec![x]).map_err(e),
    ));
    // Small-tank values (TN D-3789 scale) so that the legal case reorients without a geyser.
    let burn_args = [("a", 0.01, Dom::NonNeg), ("r", 0.05, Dom::Pos), ("bo", 20.0, Dom::NonNeg), ("x_l", 0.02, Dom::NonNeg), ("h", 0.02, Dom::NonNeg), ("beta", 1.0e-4, Dom::Pos)];
    v.push(api(
        "settling::reorientation::try_settle_time",
        &burn_args,
        |a| try_settle_time(a[0], a[1], a[2], a[3], a[4], a[5]).map(|t| t.into_iter().collect()).map_err(e),
    ));
    v.push(api(
        "settling::reorientation::try_burn_settling",
        &burn_args,
        |a| try_burn_settling(a[0], a[1], a[2], a[3], a[4], a[5]).map(|b| burn(&b)).map_err(e),
    ));
    // ---- fluid::slosh ------------------------------------------------------
    let tank = [("g", 9.8, Dom::Pos), ("radius", 4.5, Dom::Pos), ("depth", 20.0, Dom::Pos)];
    v.push(api("slosh::try_first_mode_omega", &tank, |a| try_first_mode_omega(a[0], a[1], a[2]).map(|w| vec![w]).map_err(e),
    ));
    v.push(api(
        "slosh::SloshPendulum::try_for_cylinder",
        &cat(&[tank.to_vec(), vec![("zeta", 0.02, Dom::NonNeg)]]),
        |a| SloshPendulum::try_for_cylinder(a[0], a[1], a[2], a[3]).map(|p| vec![p.length, p.zeta]).map_err(e),
    ));
    let pend = |a: &[f64]| SloshPendulum { length: a[0], zeta: a[1], theta: a[2], theta_dot: a[3] };
    v.push(api(
        "slosh::SloshPendulum::try_step",
        &[("length", 3.0, Dom::Pos), ("zeta", 0.02, Dom::NonNeg), ("theta", 0.1, Dom::Any), ("theta_dot", 0.0, Dom::Any), ("dt", 0.01, Dom::Pos), ("g_axial", 9.8, Dom::Any), ("a_lateral", 0.5, Dom::Any)],
        move |a| {
            let mut p = pend(a);
            p.try_step(a[4], a[5], a[6]).map(|_| vec![p.theta, p.theta_dot]).map_err(e)
        },
    ));
    v.push(api(
        "slosh::SloshPendulum::set_depth (already checked, review 16 R16-3)",
        &tank,
        |a| {
            let mut p = SloshPendulum::try_for_cylinder(9.8, 4.5, 20.0, 0.0).unwrap();
            p.set_depth(a[0], a[1], a[2]).map(|_| vec![p.length]).map_err(e)
        },
    ));
    v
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
    let fr = ascent::try_frame(&s, &Vector3::new(0.0, 0.0, 1.0)).unwrap();
    let veh = ascent::Vehicle { thrust: 3.0e6, mdot: 900.0 };
    let p = Vector4::new(0.0, 0.0, 0.0, 1.0);
    assert!(ascent::try_predict(&s, &fr, &p, 200.0, &veh, 0.5).is_err(), "200 s at 900 kg/s exceeds 1e5 kg");
    assert!(ascent::try_predict(&s, &fr, &p, 10.0, &veh, 1.0e-6).is_err(), "1e7 steps exceeds MAX_PREDICT_STEPS");
    assert!(ascent::try_predict(&s, &fr, &p, 10.0, &veh, 10.0 / ascent::MAX_PREDICT_STEPS as f64).is_ok());
    // Entry: below the centre of the Earth.
    let m = entry_model(&entry_model_args().iter().map(|x| x.1).collect::<Vec<_>>());
    assert!(entry::try_step(&entry::EntryState { h: -2.0 * WGS84_A, range: 0.0, v: 6000.0, gamma: 0.0 }, 0.0, &m, 1.0, &entry_atm()).is_err());
    // Entry 3-DOF: a density callback that returns NaN or a negative value.
    let s3 = s3(&s3_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let a3 = aero3(&aero3_args().iter().map(|x| x.1).collect::<Vec<_>>());
    let env = entry3d::Env3 { spin: 1.0, j2: 1.0 };
    assert!(entry3d::try_step(&s3, &a3, 0.0, env, &|_: &Vector3<f64>| f64::NAN, 1.0).is_err());
    assert!(entry3d::try_step(&s3, &a3, 0.0, env, &|_: &Vector3<f64>| -1.0e-3, 1.0).is_err());
    assert!(entry3d::try_aero_accel(&entry3d::State3 { r: Vector3::zeros(), ..s3 }, &a3, 1.0e-3, 0.0).is_err());
    // Entry range: a side that is not ±1, a ratio of 1, points on one line, an air
    // and a crossrange that return NaN.
    struct BadAir;
    impl EntryAir for BadAir {
        fn try_air(&self, _: f64) -> Result<AirState, InputError> {
            Ok(AirState { density: f64::NAN, speed_of_sound: 300.0, viscosity: 1.8e-5 })
        }
        fn try_cp_max(&self, _: f64, _: f64) -> Result<f64, InputError> {
            Ok(f64::NAN)
        }
    }
    let course = Course { body: &a3, air: &TestAir, env, h_flip: 70e3 };
    assert!(course.try_bank(&s3, LEG, 0.5, 3e5).is_err() && entry3d::try_guidance(&s3, &a3, 0.5, env, 3e5, 70e3, &entry_atm()).is_err());
    assert!(Course { air: &BadAir, ..course }.try_step(&s3, LEG, 0.0, 1.0).is_err());
    assert!(Reversals::try_new(5e4, 300.0, 1.0).is_err());
    assert!(Corridor::try_new(&s3.r, &(s3.r * 2.0)).is_err());
    assert!(Reversals { allowed: 300.0, left: 2 }.try_moment(5e4, 2.0, &|t| Ok(if t > 0.0 { f64::NAN } else { 1.0 })).is_err());
    // A nozzle normal too long to be normalised would silently drop its part.
    assert!(JetExit { centre: Vector3::x(), normal: Vector3::x() * HUGE, radius: 1.0 }.try_damping_matrix(1.0).is_err());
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
    let mut mon = SettlingMonitor::try_new(10.0, 0.1, Settling::Settled).unwrap();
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

