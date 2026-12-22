//! C112, first part: the booster-stage step (core/src/mission/ascent.rs).
//!
//! Pass conditions, fixed before the first run:
//!  1. The held vehicle stays at the Pad 2 coordinates (data/vehicle.yaml
//!     launch_site.pad2_site_*, V3 flights) from T−60 s to T+0 within 1e-6 m
//!     and its velocity is the time derivative of its position within 1e-5
//!     m/s (C105 test: the rounded WGS84 ω against the ERA rate).
//!     Counterexample: the Pad 1 coordinates are more than 50 m away.
//!  2. The rate is thrust at the back pressure of the point, minus the axial
//!     force at the airspeed, plus gravity, within 1e-9 m/s²; the mass flow is
//!     that of all engines. Counterexample: on the pad the inertial speed
//!     instead of the airspeed gives an axial force above 1 MN.
//!  3. With no engines and no area only gravity is left: point mass + J2 of
//!     env::gravity within 2e-4 m/s² (degrees 3 and 4 and the two GM values:
//!     J3, J4 terms are a few 1e-6 of g each, times n + 1).
//!  4. Each step asks for the command four times, at t, t + dt/2 twice and
//!     t + dt, each time with a new state and new air.
//!  5. Fourth order: halving the step divides the error by 2^3.5 or more.
//!     Counterexample: with the air held at the start of the step the error
//!     falls by less than 2^2.5 and is over 100 times larger.
//!  6. Bad input is an error.
//! The masses and commands below are test inputs, not vehicle data. Nothing
//! here is compared with a flight.

#[path = "../support/flight_env.rs"]
mod flight_env;
use flight_env::{environment, parts, read, starbase, undulation};
use nalgebra::Vector3;
use serde_yaml::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::env::earth::{eci_to_ecef, geodetic_to_ecef, Geodetic};
use starship_core::env::flight::{AirRelative, FlightEnvironment};
use starship_core::env::us1976::{self, P0};
use starship_core::env::gravity;
use starship_core::mission::ascent::{Ascent, Command, Stage};
use starship_core::physics::{try_rk4_step, BodyState};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, L1Params};

/// 2026-07-24 22:51 UTC, Flight 13 (data/reference/era5); UT1 − UTC is below
/// 1 s and does not matter here.
const LIFTOFF_JD: f64 = 2_461_246.452_083_333;
/// Test input, of the order of the full V3 stack.
const MASS: f64 = 5.6e6;

fn vehicle() -> Value {
    serde_yaml::from_str(&read("data/vehicle.yaml")).unwrap()
}

fn node<'a>(doc: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(doc, |v, k| &v[k])
}

fn val(doc: &Value, path: &str) -> f64 {
    node(doc, path)["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

/// Raptor 3 table, built as in C27.
fn raptor3(doc: &Value) -> L0Table {
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l1("throat_radius");
    let p = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l1("nozzle_area_ratio"),
        chamber_pressure: l1("chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: l1("cstar_efficiency"),
        cf_efficiency: l1("cf_efficiency"),
        film_fraction: val(doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l1("opb_mixture_ratio"),
        fpb_mixture_ratio: l1("fpb_mixture_ratio"),
        eta_pump_ox: l1("eta_pump_ox"),
        eta_pump_fuel: l1("eta_pump_fuel"),
        eta_turbine_ox: l1("eta_turbine_ox"),
        eta_turbine_fuel: l1("eta_turbine_fuel"),
        k_main_injector: l1("k_main_injector"),
        k_preburner_injector: l1("k_preburner_injector"),
        k_cooling_jacket: l1("k_cooling_jacket"),
        pump_inlet_ox: l1("pump_inlet_ox"),
        pump_inlet_fuel: l1("pump_inlet_fuel"),
    };
    let d = design_turbines(&p, P0, l1("turbine_inlet_temperature_opb"), l1("turbine_inlet_temperature_fpb")).unwrap();
    L0Table::from_l1_design(&p, &d, val(doc, "raptor.raptor3.l0.throttle_min"), val(doc, "raptor.raptor3.l0.table_nodes") as usize).unwrap()
}

/// Saturn V forebody axial force coefficient (analog, supervisor ruling 17).
fn axial_coefficient() -> CoeffTable {
    let d: Value = serde_yaml::from_str(&read("data/reference/aero/saturn_v_forebody_caf.yaml")).unwrap();
    let col = |k: &str| d["rows"].as_sequence().unwrap().iter().map(|r| r[k].as_f64().unwrap()).collect::<Vec<_>>();
    CoeffTable::new(vec![col("mach")], col("caf"))
}

struct Setup {
    air: FlightEnvironment,
    engine: L0Table,
    axial: CoeffTable,
    count: u32,
    area: f64,
    pad2: Geodetic,
}

impl Setup {
    fn new() -> Self {
        let doc = vehicle();
        for k in ["pad2_site_latitude", "pad2_site_longitude"] {
            assert_eq!(node(&doc, &format!("launch_site.{k}"))["status"].as_str(), Some("unofficial"), "{k}: the flag must reach the reports");
        }
        let radius = 0.5 * val(&doc, "super_heavy.diameter");
        Setup {
            air: environment(13),
            engine: raptor3(&doc),
            axial: axial_coefficient(),
            count: node(&doc, "super_heavy.engine_count")["value"].as_u64().unwrap() as u32,
            area: core::f64::consts::PI * radius * radius,
            pad2: Geodetic { lat: val(&doc, "launch_site.pad2_site_latitude").to_radians(), lon: val(&doc, "launch_site.pad2_site_longitude").to_radians(), h: 20.0 + undulation() },
        }
    }
    fn ascent(&self) -> Ascent<'_> {
        Ascent { air: &self.air, stage: Stage { engine: &self.engine, engine_count: self.count, reference_area: self.area, axial_coefficient: &self.axial }, liftoff_jd_ut1: LIFTOFF_JD }
    }
}

fn relative(a: &Ascent, s: &BodyState, t: f64) -> AirRelative {
    a.air.try_relative(&s.r, &s.v, a.try_era(t).unwrap(), &Vector3::zeros()).unwrap()
}

#[test]
fn c112_held_vehicle_turns_with_the_earth_at_pad_2() {
    let set = Setup::new();
    let a = set.ascent();
    let site = geodetic_to_ecef(&set.pad2).unwrap();
    for t in [-60.0, -30.0, 0.0] {
        let s = a.try_held(&set.pad2, MASS, t).unwrap();
        let ecef = eci_to_ecef(&s.r, a.try_era(t).unwrap()).unwrap();
        assert!((ecef - site).norm() < 1e-6, "T{t}");
        let at = |t: f64| a.try_held(&set.pad2, MASS, t).unwrap().r;
        let slope = (at(t + 1.0) - at(t - 1.0)) / 2.0;
        assert!((s.v - slope).norm() < 1e-5, "T{t}: {} m/s", (s.v - slope).norm());
    }
    let pad1 = geodetic_to_ecef(&starbase(set.pad2.h)).unwrap();
    assert!((pad1 - site).norm() > 50.0, "{} m", (pad1 - site).norm());
}

#[test]
fn c112_rate_is_thrust_axial_force_and_gravity() {
    let set = Setup::new();
    let a = set.ascent();
    let s = a.try_held(&set.pad2, MASS, 0.0).unwrap();
    let up = s.r.normalize();
    let mut moving = s;
    moving.r += 12_000.0 * up;
    moving.v += 450.0 * up;
    let none = Stage { engine_count: 0, reference_area: 0.0, ..a.stage };
    for state in [s, moving] {
        let air = relative(&a, &state, 0.0);
        let c = Command { axis: 2.0 * up, throttle: 1.0 };
        let rate = a.try_rate(0.0, &state, &air, &c).unwrap();
        let free = Ascent { stage: none, ..a }.try_rate(0.0, &state, &air, &c).unwrap();
        assert!((free.dv - gravity::accel(&state.r)).norm() < 2e-4, "{}", (free.dv - gravity::accel(&state.r)).norm());
        assert!(free.dm == 0.0 && rate.dr == state.v);
        let (f, md) = set.engine.eval(1.0, air.at.pressure).unwrap();
        let v = air.velocity_eci.norm();
        let axial = |v: f64| 0.5 * air.at.air.density * v * v * set.area * set.axial.eval(&[v / air.at.speed_of_sound]).unwrap();
        let expected = (33.0 * f - axial(v)) / MASS * up;
        assert!((rate.dv - free.dv - expected).norm() < 1e-9);
        assert!((rate.dm + 33.0 * md).abs() < 1e-6);
        println!("C112 step: airspeed {v:.1} m/s, thrust {:.2} MN, axial force {:.3} MN", 33.0 * f / 1e6, axial(v) / 1e6);
        if state == s {
            assert!(axial(state.v.norm()) > 1e6, "inertial speed: {} N", axial(state.v.norm()));
            assert!(axial(v) < 1e4);
        }
    }
}

/// A state at Mach 1.5 inside one layer of the profile and one cell of the
/// drag table, so every function of the step is smooth over the arc.
fn smooth_start(a: &Ascent) -> BodyState {
    let levels = parts(13).profile.profile.levels;
    let l = levels.iter().position(|l| l.zh_m > 13_000.0).unwrap();
    assert!(levels[l].zh_m - levels[l - 1].zh_m > 700.0);
    let h = 0.5 * (levels[l - 1].zh_m + levels[l].zh_m);
    let mut g = starbase(0.0);
    g.h = us1976::R0 * h / (us1976::R0 - h) + undulation();
    let mut s = a.try_held(&g, MASS, 100.0).unwrap();
    let sound = a.air.try_at(g.h - undulation()).unwrap().speed_of_sound;
    s.v += 1.5 * sound * s.v.normalize();
    s
}

/// Test command: the axis turns at 0.3 rad/s from east towards up.
fn turning(s0: &BodyState) -> impl Fn(f64) -> Command {
    let (up, east) = (s0.r.normalize(), Vector3::z().cross(&s0.r).normalize());
    move |t| {
        let angle = 0.3 * (t - 100.0);
        Command { axis: angle.cos() * east + angle.sin() * up, throttle: 1.0 }
    }
}

const ARC: f64 = 2.0;

fn fly(a: &Ascent, steps: u32, hold_air: bool) -> BodyState {
    let mut s = smooth_start(a);
    let command = turning(&s);
    let dt = ARC / f64::from(steps);
    for i in 0..steps {
        let t = 100.0 + dt * f64::from(i);
        s = if hold_air {
            let air = relative(a, &s, t);
            try_rk4_step(t, &s, dt, |t, s| a.try_rate(t, s, &air, &command(t))).unwrap()
        } else {
            a.try_step(t, &s, dt, |t, _, _| Ok(command(t))).unwrap()
        };
    }
    s
}

#[test]
fn c112_forces_are_evaluated_in_every_stage() {
    let set = Setup::new();
    let a = set.ascent();
    let s = smooth_start(&a);
    let command = turning(&s);
    let mut seen: Vec<(f64, Vector3<f64>, f64)> = Vec::new();
    a.try_step(100.0, &s, 0.5, |t, s, air| {
        seen.push((t, s.v, air.at.air.density));
        Ok(command(t))
    })
    .unwrap();
    assert_eq!(seen.iter().map(|x| x.0).collect::<Vec<_>>(), [100.0, 100.25, 100.25, 100.5]);
    for i in 0..4 {
        for j in 0..i {
            assert!(seen[i].1 != seen[j].1, "stages {j} and {i} see the same speed");
        }
    }
    assert!(seen[0].2 != seen[1].2 && seen[1].2 != seen[3].2);

    let exact = fly(&a, 64, false);
    let error = |steps, hold| (fly(&a, steps, hold).v - exact.v).norm();
    let (e2, e4) = (error(2, false), error(4, false));
    let (h2, h4) = (error(2, true), error(4, true));
    println!("C112 step: speed error {e2:.2e} -> {e4:.2e} m/s (order {:.2}); air held over the step {h2:.2e} -> {h4:.2e} (order {:.2})", (e2 / e4).log2(), (h2 / h4).log2());
    assert!((e2 / e4).log2() > 3.5);
    assert!((h2 / h4).log2() < 2.5 && h4 > 100.0 * e4);
}

#[test]
fn c112_step_rejects_bad_input() {
    let set = Setup::new();
    let a = set.ascent();
    let s = smooth_start(&a);
    let up = s.r.normalize();
    let ok = |_: f64, _: &BodyState, _: &AirRelative| Ok(Command { axis: up, throttle: 1.0 });
    assert!(a.try_step(0.0, &s, 0.001, ok).is_ok());
    for dt in [0.0, -0.001, f64::NAN] {
        assert!(a.try_step(0.0, &s, dt, ok).is_err());
    }
    assert!(a.try_step(f64::NAN, &s, 0.001, ok).is_err());
    for m in [0.0, -1.0, f64::NAN] {
        assert!(a.try_step(0.0, &BodyState { m, ..s }, 0.001, ok).is_err());
        assert!(a.try_held(&set.pad2, m, 0.0).is_err());
    }
    for (axis, throttle) in [(Vector3::zeros(), 1.0), (Vector3::new(f64::NAN, 0.0, 0.0), 1.0), (up, 0.1), (up, 1.1), (up, f64::NAN)] {
        assert!(a.try_step(0.0, &s, 0.001, |_, _, _| Ok(Command { axis, throttle })).is_err(), "{axis:?} {throttle}");
    }
    let fast = BodyState { v: s.v + 5_000.0 * up, ..s };
    assert!(a.try_step(0.0, &fast, 0.001, ok).is_err(), "outside the drag table");
}
