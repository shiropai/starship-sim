//! C113 part 5c — public functions that turned a bad number into a normal
//! looking result, and the public functions that came with C111, C128 and C132
//! (docs/reviews/test-review-2026-12-29-a-pr183.md section 3).
//!
//! Pass (fixed before running): each number of each function below is replaced
//! by NaN, +inf and -inf; the function refuses it, or the result shows it (not
//! finite). The legal call comes first and is accepted. The one legal infinity
//! is an onset of transition that is never reached.
//!
//! All numbers below are test inputs, not physical claims.

use nalgebra::{Complex, Matrix3, Vector3};
use starship_core::aero::flapped_body::{self, Blocker, Flap};
use starship_core::aero::newtonian::Panel;
use starship_core::aero::table::CoeffTable;
use starship_core::gnc::ekf::GnssBlackout;
use starship_core::gnc::margins::{GridOptions, LoopTf};
use starship_core::physics::contact_geometry::{kinetic_energy, Divert, MovingPlane, StickState};
use starship_core::physics::{try_contact_signature, BodyState, ContactParams, Plane};
use starship_core::thermo::attachment_line::{Edge, EquilibriumWall, Reference, WindwardLine};
use starship_core::thermo::catalytic::{try_crossover_temperatures, ArrheniusFit};
use starship_core::thermo::tps::{ConductivityTable, Layer, Material, Stack, Table1};

type V3 = Vector3<f64>;
const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Calls `f` with the legal numbers, then with each of them replaced: `f` says
/// whether the call was accepted with a normal looking result.
fn refuses(name: &str, legal: &[f64], f: impl Fn(&[f64]) -> bool) {
    assert!(f(legal), "{name}: the legal call");
    for i in 0..legal.len() {
        for bad in NOT_FINITE {
            let mut a = legal.to_vec();
            a[i] = bad;
            assert!(!f(&a), "{name}: number {i} = {bad} looks normal");
        }
    }
}

fn v3(a: &[f64], i: usize) -> V3 {
    V3::new(a[i], a[i + 1], a[i + 2])
}

fn body(a: &[f64]) -> BodyState {
    let mut s = BodyState::try_new(V3::zeros(), V3::zeros(), 10.0).unwrap();
    (s.r, s.v, s.w, s.m) = (v3(a, 0), v3(a, 3), v3(a, 6), a[9]);
    s
}
const BODY: [f64; 10] = [0.0, 0.0, -0.1, 0.5, 0.0, -1.0, 0.1, 0.2, 0.3, 10.0];

#[test]
fn c113_flap_loads_refuse_bad_numbers() {
    let up = V3::new(0.0, 0.0, -1.0);
    let legal = [0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 2.0, 0.1, 0.2, 0.3, 5.0, 0.0, -3.0, 5.0, 1.0, -3.0, 6.0, 0.0, -3.0, 6.0, 1.0, -3.0];
    let call = |a: &[f64]| {
        let changed = Panel { centroid: v3(a, 3), normal: v3(a, 0), area: a[6] };
        let panels = [Panel { centroid: V3::zeros(), normal: -up, area: 1.0 }, Panel { normal: -up, ..changed }, changed];
        let plate = Flap { hinge: [v3(a, 10), v3(a, 13)], tip: [v3(a, 16), v3(a, 19)] };
        flapped_body::try_loads(&panels, &[Blocker::Plate(&plate)], &up, &v3(a, 7)).is_ok()
    };
    refuses("try_loads", &legal, call);
    let panel = [Panel { centroid: V3::zeros(), normal: -up, area: 1.0 }];
    refuses("try_loads, flow", &[0.0, 0.0, -1.0], |a| flapped_body::try_loads(&panel, &[], &v3(a, 0), &V3::zeros()).is_ok());
    refuses("try_loads_turning", &[0.0, 1e-3, 0.0, 0.1, 0.2, 0.3], |a| flapped_body::try_loads_turning(&panel, &[], &up, &v3(a, 0), &v3(a, 3)).is_ok());
}

#[test]
fn c113_blackout_and_contact_refuse_bad_numbers() {
    refuses("try_available", &[50.0, 33.0, 187.0], |a| GnssBlackout { start: a[1], resume: a[2] }.try_available(a[0]).is_ok());
    let inside = GnssBlackout { start: 33.0, resume: 187.0 };
    assert_eq!([32.0, 33.0, 186.0, 187.0].map(|t| inside.try_available(t)), [Ok(true), Ok(false), Ok(false), Ok(true)]);

    let legal = [&BODY[..], &[0.1, 0.2, 0.0, 0.0, 0.0, 1.0, 0.0, 1e5, 1e3, 0.5, 0.01]].concat();
    refuses("try_contact_signature", &legal, |a| {
        let plane = Plane { n: v3(a, 13), d0: a[16] };
        try_contact_signature(&body(a), &[v3(a, 10)], &plane, &ContactParams { k: a[17], c: a[18], mu: a[19], v_slip: a[20] }).is_ok()
    });
}

#[test]
fn c113_windward_flux_and_crossover_refuse_bad_numbers() {
    let line = |a: &[f64]| WindwardLine {
        edge: Edge { pressure: 1.0, spanwise: 1.0, enthalpy: 1.0, total_enthalpy: 1.0, total_viscosity: 1.0, recovery_enthalpy: 1.0, temperature: 1.0, gradient: 1.0 },
        laminar: EquilibriumWall { temperature: 1000.0, flux: a[1] },
        turbulent_wall: EquilibriumWall { temperature: 1100.0, flux: a[2] },
        turbulent_edge: EquilibriumWall { temperature: 1100.0, flux: a[2] },
        r_star: a[0],
        bounded: false,
    };
    for reference in [Reference::Wall, Reference::Edge] {
        refuses("try_flux", &[300.0, 1e5, 2e5], |a| line(a).try_flux(245.0, reference).is_ok());
        let l = line(&[300.0, 1e5, 2e5]);
        assert_eq!([0.0, 300.0, 301.0, f64::INFINITY].map(|onset| l.try_flux(onset, reference)), [Ok(2e5), Ok(2e5), Ok(1e5), Ok(1e5)]);
        assert!([f64::NAN, f64::NEG_INFINITY, -1.0].iter().all(|onset| l.try_flux(*onset, reference).is_err()));
    }
    let fits = |a: &[f64]| ([ArrheniusFit { a: a[0], b: a[1], t_min: 300.0, t_max: 2000.0 }], [ArrheniusFit { a: a[2], b: a[3], t_min: 300.0, t_max: 2000.0 }]);
    let cross = |a: &[f64]| try_crossover_temperatures(&fits(a).0, &fits(a).1);
    let legal = [1.0, -1000.0, 2.0, -1700.0];
    refuses("try_crossover_temperatures", &legal, |a| cross(a).is_ok());
    assert_eq!(cross(&legal).unwrap().len(), 1);
    assert!(cross(&[0.0, -1000.0, 2.0, -1700.0]).is_err() && cross(&[1.0, -1000.0, -2.0, -1700.0]).is_err());
    let (first, second) = fits(&legal);
    for range in [(f64::NAN, 2000.0), (300.0, f64::NAN), (2000.0, 300.0)] {
        let bad = [ArrheniusFit { t_min: range.0, t_max: range.1, ..first[0] }];
        assert!(try_crossover_temperatures(&bad, &second).is_err() && try_crossover_temperatures(&second, &bad).is_err(), "{range:?}");
    }
    // The source may give one bound only.
    let open = [ArrheniusFit { t_max: f64::INFINITY, ..first[0] }];
    assert_eq!(try_crossover_temperatures(&open, &second), try_crossover_temperatures(&first, &second));
}

#[test]
fn c113_margins_show_or_refuse_bad_numbers() {
    let pole = |a: &[f64]| vec![Complex::new(a[1], a[2]), Complex::new(a[1], -a[2])];
    // The fields are public: a loop need not come from `try_new`.
    let raw = |a: &[f64]| LoopTf { gain: a[0], zeros: vec![Complex::new(a[4], 0.0)], poles: pole(a), delay: a[3] };
    let legal = [4.0, -0.5, 1.5, 0.01, -3.0];
    refuses("LoopTf::try_new", &legal, |a| LoopTf::try_new(a[0], raw(a).zeros, pole(a), a[3]).is_ok());
    refuses("try_margins", &legal, |a| raw(a).try_margins(&GridOptions::default()).is_ok());
    refuses("try_nyquist", &legal, |a| raw(a).try_nyquist().is_ok());
    let loop_tf = raw(&legal);
    for bad in NOT_FINITE {
        let l = loop_tf.eval(bad);
        assert!(!(l.re.is_finite() && l.im.is_finite()), "{bad}: {l}");
    }
}

#[test]
fn c113_moving_contact_shows_or_refuses_bad_numbers() {
    let plane = |a: &[f64]| MovingPlane { origin: v3(a, 0), n: v3(a, 3), v: v3(a, 6), w: v3(a, 9), rect: None, max_depth: a[12] };
    let flat = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.1, 0.2, 0.3, 0.01, 0.02, 0.03, 0.5];
    refuses("StickState::try_new", &BODY, |a| StickState::try_new(body(a), &[V3::zeros()], &plane(&flat)).is_ok());
    refuses("StickState::try_new, plane", &flat, |a| StickState::try_new(body(&BODY), &[V3::zeros()], &plane(a)).is_ok());
    refuses("StickState::try_new, point", &[0.1, 0.2, 0.3], |a| StickState::try_new(body(&BODY), &[v3(a, 0)], &plane(&flat)).is_ok());
    refuses("surface_velocity", &[1.0, 2.0, 3.0], |a| plane(&flat).surface_velocity(&v3(a, 0)).iter().all(|x| x.is_finite()));
    refuses("kinetic_energy", &BODY[3..], |a| {
        let s = body(&[&BODY[..3], a].concat());
        kinetic_energy(&s, &Matrix3::from_diagonal(&V3::new(1.0, 2.0, 3.0))).is_finite()
    });
    refuses("kinetic_energy, inertia", &[1.0, 2.0, 3.0], |a| kinetic_energy(&body(&BODY), &Matrix3::from_diagonal(&v3(a, 0))).is_finite());
    let divert = Divert { offset0: [1.0, 2.0], accel: [0.5, 0.6], descent_speed: 5.0, descent_decel: 1.0, height0: 3.0 };
    refuses("Divert::at", &[1.0], |a| {
        let (x, y, dz) = divert.at(a[0]);
        x.is_finite() && y.is_finite() && dz.is_finite()
    });
}

#[test]
fn c113_tps_tables_and_stack_show_or_refuse_bad_numbers() {
    let table = |a: &[f64]| Table1::new(vec![a[0], a[1]], vec![a[2], a[3]]);
    let conductivity = |a: &[f64]| ConductivityTable { t: vec![a[0], a[1]], p: vec![a[2], a[3]], k: vec![vec![a[4], a[5]], vec![a[6], a[7]]] };
    refuses("Table1::try_eval", &[100.0, 2000.0, 600.0, 1200.0, 500.0], |a| table(a).try_eval(a[4]).is_ok());
    refuses("ConductivityTable::try_eval", &[100.0, 2000.0, 10.0, 1e5, 0.02, 0.05, 0.1, 0.3, 500.0, 1e3], |a| conductivity(a).try_eval(a[8], a[9]).is_ok());
    let curve = Table1::new(vec![100.0, 2000.0], vec![600.0, 1200.0]);
    assert_eq!([50.0, 100.0, 1050.0, 3000.0].map(|t| curve.try_eval(t)), [Ok(600.0), Ok(600.0), Ok(900.0), Ok(1200.0)]);
    let coefficients = CoeffTable::new(vec![vec![0.0, 1.0], vec![0.0, 2.0]], vec![1.0, 2.0, 3.0, 4.0]);
    refuses("CoeffTable::try_eval", &[0.5, 1.0], |a| coefficients.try_eval(&[a[0], a[1]]).is_ok());
    let material = |a: &[f64]| Material { rho: a[0], cp: table(&[100.0, 2000.0, a[1], a[2]]), k: conductivity(&[100.0, 2000.0, 10.0, 1e5, 0.02, 0.05, 0.1, 0.3]) };
    let legal = [144.0, 600.0, 1200.0, 0.02, 300.0];
    // `Stack::new` keeps what it is given; every step checks the whole stack first.
    refuses("Stack::new", &legal, |a| Stack::new(vec![material(a)], &[Layer::uniform(0, a[3], 5)], a[4]).check().is_ok());
    refuses("Layer::graded", &[0.02, 1.1], |a| Layer::graded(0, a[0], 5, a[1]).dx.iter().all(|d| d.is_finite() && *d > 0.0));
    let steel = material(&legal);
    refuses("integral_from_start", &[500.0], |a| curve.integral_from_start(a[0]).is_finite());
    refuses("Material::enthalpy", &[500.0], |a| steel.enthalpy(a[0]).is_finite());
    refuses("Material::covers", &[500.0], |a| steel.covers(a[0]));
}
