//! C112, first part: the booster-stage step (core/src/mission/ascent.rs).
//!
//! Pass conditions, fixed before the first run:
//!  1. The held vehicle stays at the Pad 2 coordinates (data/vehicle.yaml
//!     launch_site.pad2_site_*, V3 flights) from T−60 s to T+0 within 1e-6 m
//!     and its velocity is the time derivative of its position within 1e-5
//!     m/s (C105 test: the rounded WGS84 ω against the ERA rate).
//!     Counterexample: the Pad 1 coordinates are more than 50 m away.
//!  2. The rate is thrust at the back pressure of the point, minus the axial
//!     force at the airspeed and the base force, plus gravity, within 1e-9 m/s²; the mass flow is
//!     that of all engines. Counterexample: on the pad the inertial speed
//!     instead of the airspeed gives an axial force above 1 MN.
//!  3. With no engines and no area only gravity is left: point mass + J2 of
//!     env::gravity within 2e-4 m/s² (degrees 3 and 4 and the two GM values:
//!     J3, J4 terms are a few 1e-6 of g each, times n + 1).
//!  4. Each step asks for the command four times, at t, t + dt/2 twice and
//!     t + dt, each time with a new state and new air.
//!  5. Fourth order: from 1 to 8 steps each halving divides the error by
//!     2^3.5 or more (three pairs; ruling 14 wants at least two).
//!     Counterexample: with the air held at the start of the step the error
//!     falls by less than 2^2.5 and is over 100 times larger.
//!  6. Bad input is an error.
//! The masses and commands below are test inputs, not vehicle data. Nothing
//! here is compared with a flight.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::geometric_height;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
use booster_stage::{ascent, engine_count, pad2, parts, starbase, undulation};
use nalgebra::Vector3;
use starship_core::aero::table::CoeffTable;
use starship_core::env::earth::{eci_to_ecef, geodetic_to_ecef};
use starship_core::env::flight::AirRelative;
use starship_core::mission::ascent::{Ascent, Command, Stage};
use starship_core::physics::{try_rk4_step, BodyState};

/// Test input, of the order of the full V3 stack.
const MASS: f64 = 5.6e6;

fn relative(a: &Ascent, s: &BodyState, t: f64) -> AirRelative {
    a.air.try_relative(&s.r, &s.v, a.try_era(t).unwrap(), &Vector3::zeros()).unwrap()
}

#[test]
fn c112_held_vehicle_turns_with_the_earth_at_pad_2() {
    let a = ascent();
    let site = geodetic_to_ecef(&pad2()).unwrap();
    for t in [-60.0, -30.0, 0.0] {
        let s = a.try_held(&pad2(), MASS, t).unwrap();
        let ecef = eci_to_ecef(&s.r, a.try_era(t).unwrap()).unwrap();
        assert!((ecef - site).norm() < 1e-6, "T{t}");
        let at = |t: f64| a.try_held(&pad2(), MASS, t).unwrap().r;
        let slope = (at(t + 1.0) - at(t - 1.0)) / 2.0;
        assert!((s.v - slope).norm() < 1e-5, "T{t}: {} m/s", (s.v - slope).norm());
    }
    let pad1 = geodetic_to_ecef(&starbase(pad2().h)).unwrap();
    assert!((pad1 - site).norm() > 50.0, "{} m", (pad1 - site).norm());
}

#[test]
fn c112_rate_is_thrust_axial_force_and_gravity() {
    let a = ascent();
    let s = a.try_held(&pad2(), MASS, 0.0).unwrap();
    let up = s.r.normalize();
    let mut moving = s;
    moving.r += 12_000.0 * up;
    moving.v += 450.0 * up;
    let none = Ascent { stage: Stage { reference_area: 0.0, ..a.stage.clone() }, ..a.clone() };
    let n = f64::from(engine_count());
    for state in [s, moving] {
        let air = relative(&a, &state, 0.0);
        let c = Command { axis: 2.0 * up, throttle: 1.0, engines: engine_count() };
        let rate = a.try_rate(0.0, &state, &air, &c).unwrap();
        let free = none.try_rate(0.0, &state, &air, &Command { engines: 0, ..c }).unwrap();
        assert!((free.dv - unwrapped::accel(&state.r)).norm() < 2e-4, "{}", (free.dv - unwrapped::accel(&state.r)).norm());
        assert!(free.dm == 0.0 && rate.dr == state.v);
        let (f, md) = a.stage.engine.eval(1.0, air.at.pressure).unwrap();
        let v = air.velocity_eci.norm();
        let at = |table: &CoeffTable, x: f64| table.eval(&[x]).unwrap();
        let base = at(&a.stage.base_force, air.at.height);
        let axial = |v: f64| a.stage.reference_area * (0.5 * air.at.air.density * v * v * at(&a.stage.axial_coefficient, v / air.at.speed_of_sound) + base);
        let expected = (n * f - axial(v)) / MASS * up;
        assert!((rate.dv - free.dv - expected).norm() < 1e-9);
        assert!((rate.dm + n * md).abs() < 1e-6);
        println!("C112 step: airspeed {v:.1} m/s, thrust {:.2} MN, axial force {:.3} MN", n * f / 1e6, axial(v) / 1e6);
        if state == s {
            assert!(axial(state.v.norm()) > 1e6, "inertial speed: {} N", axial(state.v.norm()));
            // Only the base force is left, about 0.05 MN on the pad.
            assert!((axial(v) - a.stage.reference_area * base).abs() < 1e4);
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
    g.h = geometric_height(h, g.lat) + undulation();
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
        Command { axis: angle.cos() * east + angle.sin() * up, throttle: 1.0, engines: engine_count() }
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
    let a = ascent();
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
    let order = |e: &[f64]| e.windows(2).map(|w| (w[0] / w[1]).log2()).collect::<Vec<_>>();
    let sci = |e: &[f64]| e.iter().map(|x| format!("{x:.1e}")).collect::<Vec<_>>();
    let steps = [1, 2, 4, 8];
    let (each, held) = (steps.map(|n| error(n, false)), steps.map(|n| error(n, true)));
    println!("C112 step: speed error {:?} m/s, orders {:.2?}; air held over the step {:?}, orders {:.2?}", sci(&each), order(&each), sci(&held), order(&held));
    assert!(order(&each).iter().all(|o| *o > 3.5));
    assert!(order(&held).iter().all(|o| *o < 2.5) && held[2] > 100.0 * each[2]);
}

#[test]
fn c112_step_rejects_bad_input() {
    let a = ascent();
    let s = smooth_start(&a);
    let up = s.r.normalize();
    let ok = |_: f64, _: &BodyState, _: &AirRelative| Ok(Command { axis: up, throttle: 1.0, engines: engine_count() });
    assert!(a.try_step(0.0, &s, 0.001, ok).is_ok());
    for dt in [0.0, -0.001, f64::NAN] {
        assert!(a.try_step(0.0, &s, dt, ok).is_err());
    }
    assert!(a.try_step(f64::NAN, &s, 0.001, ok).is_err());
    assert!(Ascent::new(a.air.clone(), a.stage.clone(), f64::NAN).try_step(0.0, &s, 0.001, ok).is_err(), "liftoff date");
    for m in [0.0, -1.0, f64::NAN] {
        assert!(a.try_step(0.0, &BodyState { m, ..s }, 0.001, ok).is_err());
        assert!(a.try_held(&pad2(), m, 0.0).is_err());
    }
    for (axis, throttle) in [(Vector3::zeros(), 1.0), (Vector3::new(f64::NAN, 0.0, 0.0), 1.0), (up, 0.1), (up, 1.1), (up, f64::NAN)] {
        assert!(a.try_step(0.0, &s, 0.001, |_, _, _| Ok(Command { axis, throttle, engines: engine_count() })).is_err(), "{axis:?} {throttle}");
    }
    let fast = BodyState { v: s.v + 5_000.0 * up, ..s };
    assert!(a.try_step(0.0, &fast, 0.001, ok).is_err(), "outside the drag table");
}
