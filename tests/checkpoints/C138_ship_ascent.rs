//! C138, first part: the Ship from hot staging to engine cutoff, report only
//! (core/src/mission/ship.rs, supervisor ruling 29).
//!
//! Pass conditions, fixed before the runs they judge:
//!  1. From the C112 flight's hot staging the osculating orbit at cutoff is
//!     within the C49 tolerances (data/ascent.yaml: 1 km, 1 km, 0.05°) for dry
//!     masses over the range, with both booster throttle laws and every drag
//!     case, although the guidance knows neither zonals nor air. Solved only
//!     once, it misses by more (counterexample).
//!  2. Cross-check: without zonals and drag, one solution flown to cutoff
//!     agrees with C49's own `try_predict`. Tolerance, from the step errors:
//!     twice the prediction's change on halving its step (Richardson: the
//!     error of the finer one is 1/15 of it), twice the flight's change on
//!     halving its own, plus rounding, steps × ε × |x| — in r and in v.
//!  3. Mass: propellant used = flow × burn time to 1e-9 of it, the shortened
//!     last step included; the engines stop inside a step.
//!  4. Halving the step changes apogee and perigee by at most a tenth of the
//!     tolerance.
//!  5. Counterexamples: too heavy a Ship runs out of propellant at exactly its
//!     dry mass; without the zonals the result changes; no dry mass, no
//!     flight; a target out of reach of the guidance ends the flight as
//!     NoSolution; no Ship before hot staging; illegal inputs are errors.
//!  6. Every burning step evaluates air, aerodynamics, gravity and engine four
//!     times, once per Runge–Kutta stage.
//! Nothing here validates the Ship: target, engines and start are analog,
//! unofficial or simulated (mission::v3::INPUT_FLAGS, ship::THRUST_FLAG).

use starship_core::gnc::ascent::{try_frame, try_initial_guess, try_orbit, try_predict, try_solve, try_target_plane_normal, State};
use starship_core::mission::ascent::Ascent;
use starship_core::mission::booster::{BoosterFlight, Phase};
use starship_core::mission::ship::{Drag, ShipFlight, ShipPhase, ShipPlan};
use starship_core::mission::v3::{try_booster_flight, SHIP_DRY_MASS_RANGE};

const DT: f64 = 0.01;
/// Guidance cycle [s], inside the range C49 shows converged (0.5 to 2 s).
const CYCLE: f64 = 1.0;
/// Longer than any burn: the guidance is solved once only.
const ONCE: f64 = 1.0e4;
/// Stagnation pressure coefficient of modified Newtonian flow, γ = 1.4, high
/// Mach number (ruling 29 section 4): the whole section at stagnation pressure.
const NEWTONIAN: f64 = 1.84;
const DRY: f64 = 160_000.0;

fn tolerance(name: &str) -> f64 {
    let text = std::fs::read_to_string(format!("{}/../data/ascent.yaml", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    doc["tolerances"][name]["value"].as_f64().unwrap()
}

fn staged(dry: f64, hold: bool) -> BoosterFlight {
    let mut b = try_booster_flight(Some(dry), hold, DT).unwrap();
    while !b.finished() {
        b.try_step().unwrap();
    }
    assert_eq!(b.phase, Phase::HotStaging);
    b
}

/// The Ship at hot staging with a plan changed by `change`, to be flown.
fn ship(b: &BoosterFlight, dt: f64, change: impl FnOnce(&mut ShipPlan)) -> ShipFlight {
    let s = b.try_ship_flight(CYCLE, Drag::None, DT).unwrap();
    let mut plan = *s.plan();
    change(&mut plan);
    ShipFlight::try_new(b.ascent(), s.state, s.state.m - s.propellant(), plan, s.time(), dt).unwrap()
}

fn fly(mut s: ShipFlight) -> ShipFlight {
    while !s.finished() {
        s.try_step().unwrap();
    }
    s
}

/// Errors of the osculating apogee [m], perigee [m] and inclination [deg] at
/// the instant the engines stop.
fn errors(s: &ShipFlight) -> [f64; 3] {
    let (ra, rp, i) = try_orbit(&s.engine_stop.unwrap().1).unwrap();
    let t = s.plan().target;
    [ra - t.r_apogee, rp - t.r_perigee, (i - t.inclination).to_degrees()]
}
fn within(e: &[f64; 3], share: f64) -> bool {
    e[0].abs() <= share * tolerance("apogee") && e[1].abs() <= share * tolerance("perigee") && e[2].abs() <= share * tolerance("inclination")
}

#[test]
fn c138_ship_reaches_the_target_orbit() {
    for dry in [SHIP_DRY_MASS_RANGE[0], DRY, 240_000.0] {
        for hold in [true, false] {
            let b = staged(dry, hold);
            for drag in [Drag::None, Drag::StageCurve, Drag::Fixed(NEWTONIAN)] {
                let s = fly(ship(&b, DT, |p| p.drag = drag));
                let e = errors(&s);
                println!("dry {:.1} t, hold {hold}, {drag:?}: {:?} at T+{:.2} s, left {:.2} t, errors {:.1} m, {:.1} m, {:.1e} deg", dry / 1e3, s.phase, s.engine_stop.unwrap().0, s.propellant() / 1e3, e[0], e[1], e[2]);
                assert_eq!(s.phase, ShipPhase::Cutoff);
                assert!(within(&e, 1.0), "{e:?}");
            }
            let once = fly(ship(&b, DT, |p| p.cycle = ONCE));
            assert!(once.calls().ship_guidance == 1 && !within(&errors(&once), 1.0), "a guidance solved once must miss: {:?}", errors(&once));
        }
    }
}

#[test]
fn c138_agrees_with_the_guidance_prediction() {
    let b = staged(DRY, true);
    let alone = |dt: f64| {
        fly(ship(&b, dt, |p| {
            p.cycle = ONCE;
            p.zonals = false;
        }))
    };
    let (coarse, fine) = (alone(DT), alone(0.5 * DT));
    let s0 = b.try_ship_flight(CYCLE, Drag::None, DT).unwrap();
    let ShipPlan { target, engines, prediction_step, .. } = *s0.plan();
    let n = try_target_plane_normal(&s0.state.r, &s0.state.v, target.inclination).unwrap();
    let guess = try_initial_guess(&s0.state, &n, &target, &engines).unwrap();
    let law = try_solve(&s0.state, &n, &target, &engines, guess, prediction_step).unwrap().unwrap();
    let frame = try_frame(&s0.state, &n).unwrap();
    let [p1, p2] = [prediction_step, 0.5 * prediction_step].map(|dt| try_predict(&s0.state, &frame, &law, law[3], &engines, dt).unwrap());
    let (stop, end) = coarse.engine_stop.unwrap();
    let steps = law[3] / DT;
    let check = |what: &str, difference: f64, predicted: f64, flown: f64, size: f64| {
        let allowed = 2.0 * predicted + 2.0 * flown + steps * f64::EPSILON * size;
        println!("{what}: flight against prediction {difference:.3e}, allowed {allowed:.3e}");
        assert!(difference <= allowed, "{what}: {difference:.3e} > {allowed:.3e}");
    };
    let fine_end = fine.engine_stop.unwrap().1;
    check("r [m]", (end.r - p1.r).norm(), (p1.r - p2.r).norm(), (end.r - fine_end.r).norm(), end.r.norm());
    check("v [m/s]", (end.v - p1.v).norm(), (p1.v - p2.v).norm(), (end.v - fine_end.v).norm(), end.v.norm());
    assert!((stop - s0.time() - law[3]).abs() < 1e-9 * law[3]);
    // Counterexample: the zonals move the end by far more than that.
    let with = fly(ship(&b, DT, |p| p.cycle = ONCE)).engine_stop.unwrap().1;
    assert!((with.r - end.r).norm() > 100.0, "{}", (with.r - end.r).norm());
}

#[test]
fn c138_halving_the_step_changes_little() {
    let b = staged(DRY, true);
    let [a, c] = [DT, 0.5 * DT].map(|dt| errors(&fly(ship(&b, dt, |_| ()))));
    let d = [a[0] - c[0], a[1] - c[1], a[2] - c[2]];
    println!("step {DT} s against half: {d:?}");
    assert!(within(&d, 0.1), "{d:?}");

    // The step of the dry-mass search (C112_booster_flight).
    let [fine, search] = [DT, 0.1].map(|dt| fly(ship(&b, dt, |p| p.drag = Drag::Fixed(NEWTONIAN))).propellant());
    println!("propellant at cutoff, step {DT} s against 0.1 s: {:.3e} kg", fine - search);
    assert!((fine - search).abs() <= 1.0);
}

#[test]
fn c138_mass_and_propellant() {
    let b = staged(DRY, true);
    let first = ship(&b, DT, |_| ());
    let (m0, t0, flow) = (first.state.m, first.time(), first.plan().engines.mdot);
    let end = fly(first.clone());
    let stop = end.engine_stop.unwrap().0;
    let used = m0 - end.state.m;
    assert!((used / (flow * (stop - t0)) - 1.0).abs() <= 1e-9, "{used}");
    let part = (stop - t0) / DT;
    assert!((part - part.round()).abs() > 1e-6 && stop < end.time(), "cutoff lies inside a step");

    // Too heavy: less than half the propellant is there.
    let dry = 960_000.0;
    let heavy = fly(ShipFlight::try_new(b.ascent(), first.state, dry, *first.plan(), t0, DT).unwrap());
    assert_eq!(heavy.phase, ShipPhase::OutOfPropellant);
    assert!((heavy.state.m - dry).abs() <= 1e-9 * m0 && !within(&errors(&heavy), 1.0));
}

#[test]
fn c138_every_module_in_every_stage() {
    let mut s = ship(&staged(DRY, true), DT, |_| ());
    assert_eq!((s.calls().environment, s.calls().ship_guidance), (0, 1));
    for _ in 0..250 {
        s.try_step().unwrap();
    }
    let c = s.calls();
    assert_eq!([c.environment, c.aerodynamics, c.gravity, c.engine], [1000; 4]);
    assert_eq!(c.ship_guidance, 3, "solved at 0, 1 and 2 s");
}

#[test]
fn c138_refuses_what_it_cannot_fly() {
    assert!(try_booster_flight(None, true, DT).is_err(), "no dry mass, no flight");
    assert!(try_booster_flight(Some(DRY), true, DT).unwrap().try_ship_flight(CYCLE, Drag::None, DT).is_err(), "no hot staging yet");
    let b = staged(DRY, true);
    let a: &Ascent = b.ascent();
    let ok = ship(&b, DT, |_| ());
    let (s, p, t) = (ok.state, *ok.plan(), ok.time());
    let bad = |s: State, dry: f64, p: ShipPlan, t: f64, dt: f64| ShipFlight::try_new(a, s, dry, p, t, dt).is_err();
    assert!(!bad(s, DRY, p, t, DT));
    assert!(bad(s, f64::NAN, p, t, DT) && bad(s, 0.0, p, t, DT) && bad(s, s.m, p, t, DT));
    assert!(bad(s, DRY, p, f64::INFINITY, DT) && bad(s, DRY, p, t, 0.0) && bad(s, DRY, ShipPlan { cycle: 0.0, ..p }, t, DT));
    assert!(bad(s, DRY, ShipPlan { drag: Drag::Fixed(-1.0), ..p }, t, DT) && bad(State { r: s.r * f64::NAN, ..s }, DRY, p, t, DT));

    // Engines a hundred times weaker: the guidance finds nothing, and the
    // flight says so instead of flying on.
    let mut weak = p;
    weak.engines.thrust /= 100.0;
    weak.engines.mdot /= 100.0;
    let mut lost = ShipFlight::try_new(a, s, DRY, weak, t, DT).unwrap();
    assert_eq!(lost.phase, ShipPhase::NoSolution);
    lost.try_step().unwrap();
    assert!(lost.time() == t && lost.engine_stop.is_none() && lost.try_thrust_direction().unwrap().is_none());
}

/// How large 2 ṁ ω × r_noz is, which this flight leaves out: the propellant flows
/// through a turning vehicle to the nozzles (review D-117, section 3). The arm is at
/// most half the length of the vehicle, its propellant and the heavier stage lie low.
#[test]
#[ignore = "numbers for docs/findings/C138_flow_in_a_turning_vehicle.md"]
fn c138_size_of_the_flow_in_a_turning_vehicle() {
    const EARTH: f64 = 6.378e6;
    // [largest force over thrust, largest acceleration, velocity, distance at the end]
    let add = |x: &mut [f64; 4], dt: f64, turned: f64, burnt: f64, m: f64, arm: f64, thrust: f64| {
        let force = 2.0 * (burnt / dt) * (turned / dt) * arm;
        *x = [x[0].max(force / thrust), x[1].max(force / m), x[2] + force / m * dt, x[3] + x[2] * dt];
    };
    for hold in [true, false] {
        for dry in SHIP_DRY_MASS_RANGE {
            let mut b = try_booster_flight(Some(dry), hold, 0.02).unwrap();
            let (mut stack, mut total, mut old) = ([0.0; 4], 0.0, b.try_sample().unwrap());
            while !b.finished() {
                b.try_step().unwrap();
                let s = b.try_sample().unwrap();
                let (dt, burnt) = (s.t - old.t, old.mass - s.mass);
                // the separation of the Ship is no flow through a nozzle
                if s.height > 100.0 && burnt > 0.0 && burnt < 1e5 * dt && s.thrust > 0.0 {
                    let turned = (s.pitch - old.pitch).abs() + s.ground_speed / EARTH * dt;
                    total += turned;
                    add(&mut stack, dt, turned, burnt, s.mass, 62.0, s.thrust);
                }
                old = s;
            }
            println!("FLOW stack hold {hold} dry {dry}: turned {:.0} deg, force/thrust {:.1e}, {:.4} m/s2, {:.2} m/s, {:.0} m at {:.0} s", total.to_degrees(), stack[0], stack[1], stack[2], stack[3], old.t);
            let mut s = ship(&b, 0.1, |_| ());
            let (mut x, mut total) = ([0.0; 4], 0.0);
            let (mut before, mut way) = (s.try_sample().unwrap(), s.try_thrust_direction().unwrap().unwrap());
            while !s.finished() {
                s.try_step().unwrap();
                let (now, Some(d)) = (s.try_sample().unwrap(), s.try_thrust_direction().unwrap()) else { break };
                let (dt, turned) = (now.t - before.t, way.angle(&d));
                total += turned;
                if now.thrust > 0.0 {
                    add(&mut x, dt, turned, before.mass - now.mass, now.mass, 26.0, now.thrust);
                }
                (before, way) = (now, d);
            }
            println!("FLOW ship hold {hold} dry {dry}: turned {:.0} deg, force/thrust {:.1e}, {:.4} m/s2, {:.2} m/s, {:.0} m at {:.0} s", total.to_degrees(), x[0], x[1], x[2], x[3], before.t);
        }
    }
}
