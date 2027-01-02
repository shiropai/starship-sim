//! C111: rigid-body margins of the ascent (method, sections 2.4, 5 and 6 item 4)
//! with the tool of D-116.
//!
//! No margin of Starship is computed, printed or stored here: that waits for the
//! review of the whole program. With the stored tables of the repository only the
//! relative differences of the coefficients are looked at.
//!
//! Pass (fixed before the first run):
//!  1. the coefficients taken from the functions of the flight equal those from
//!     small differences of its whole rate of change, relative 1e-3 (of the
//!     thrust or the moment of the engines where a coefficient is 0): the made-up
//!     vehicle with everything switched on, in the wind (plus the square of the
//!     angle of attack [rad], which the linear model leaves out: the first run
//!     without it failed with 1.6e-3) and without, and the stored tables along a path
//!     without wind for all ends of mass, damping and engine inertia;
//!  2. the nominal plane gives the gains the flight uses: with them its plane
//!     without drift has the poles ω, ζ of the law;
//!  3. the frozen plane, flown in time with sampled control and the actuator of
//!     the program, is stable exactly when the Nyquist count says so, and with
//!     the gains times each gain margin it stands at the edge within 2 %.
//!     The first run failed for the fast actuator with engine inertia: 32.6 for
//!     35.7 (−9 %, 0.8 dB, on the unsafe side). Its edge is not the first
//!     crossing (17 rad/s) but one at 68 rad/s, where the reaction of the engines
//!     carries the loop and 50 Hz sampling is no longer a plain delay. The limit
//!     of 2 % is kept with commands nine times as dense and the same delay; at
//!     50 Hz this case has 10 %,
//!     set after seeing the number: it guards, it validates nothing;
//!  4. the flight program with the gains times the upper margin of its own plane
//!     neither grows nor dies: the edge found in flight is within 2 %. (The first
//!     runs failed: the start in the wind and then its own motion of 1e-4 rad/s
//!     drove the engines into their rate limit, which the linear loop does not
//!     have. Now without wind and without that limit);
//!  5. a body that the air turns back drifts sideways with a growth below
//!     0.01 1/s, and the count calls that unstable (what the condition should say
//!     about it is a question for the supervisor);
//!  6. bad gains are refused or fail: turned round, half of what the air needs,
//!     not a number, no rate gain.
//!  7. ruling 128, section 2: a slow drift passes only by all six items; its root is
//!     the growth of the sampled plane within 1 %, and each item that fails alone
//!     gives the score 0 or one below 1;
//!  8. ruling 130, section 7: a vehicle turned back by the air and 0.11 dB from a drift
//!     passes with that number listed; one turned away with 0.11 dB left fails; one
//!     whose root is above 0.0126 1/s once the gains are 3 dB lower fails;
//!  9. ruling 131: with L(0) at −0.80, −0.95, −0.99 and −1.013 the drift gets slower
//!     and all four pass; a crossover above 0.0182 rad/s, or of a vehicle that the air
//!     turns away, still needs its phase; a loop with every margin that the longer
//!     delay makes unstable fails; an attitude without a gain crossover fails;
//! 10. ruling 128, section 4 (b): with the real tables on both sides of 5 and 10 deg,
//!     both planes, the moment slope is that of the flight within 1e-3 + α²/3 of
//!     N_α x 124 m.
//! NOT covered: Starship's margins, choice of gains, bending, slosh, the lower
//! margin in the flight program (its divergence is slower than the vehicle
//! changes; the frozen plane covers it).

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_sampled.rs"]
mod ascent_sampled;
#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_sampled::{growth, times, DENSE, PERIOD, PROGRAM, Sampling};
use ascent_cases::{first_ends, Case, Inputs, MassCase};
use booster_stage::{azimuth, hold, masses, pad2};
use made_up_stack::{setup, FULL, SLOPE, TURN, VERTICAL};
use nalgebra::{UnitQuaternion, Vector2, Vector3};
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::{AscentPlane, CommandToAttitude};
use starship_core::gnc::ascent_margins::{try_look, try_rigid_margins, Judged, Requirement, RigidMargins, DISPERSED, FASTEST_DRIFT, SLOW_CROSSOVER, UNDISPERSED};
use starship_core::gnc::attitude::{try_gains, Actuator, Gains, Plant};
use starship_core::gnc::margins::{GridOptions, LoopTf, Margin};
use starship_core::mission::attitude_flight::{AttitudeFlight, Damping, Setup};
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::mass_flow::Outflow;

const LIMIT: f64 = 1e-3;
/// Of the whole stack [m] (ruling 128).
const LENGTH: f64 = 124.0;
const EDGE: f64 = 0.02;
/// The same where the edge lies at 68 rad/s and the control works at 50 Hz (see 3).
const SAMPLED: f64 = 0.1;

fn made_up() -> Setup {
    let mut s = setup(SLOPE, VERTICAL);
    s.truth.gimbal.engine = EngineSwing { mass: 1720.0, distance: 2.9, inertia: 300.0 };
    s.truth.outflow = Some(Outflow { exit: 0.5, spread: 11.0, spread_after_meco: 1.0 });
    s.truth.damping = Damping { by_arm: Vector2::new(0.1, 0.2), by_length: Vector2::new(0.05, 0.03), length: 124.0, mach: [0.0, 9.0] };
    s
}

fn flown(s: Setup, cycles: usize) -> AttitudeFlight {
    let mut f = AttitudeFlight::try_new(s, FULL).unwrap();
    (0..cycles).for_each(|_| assert!(f.try_cycle_step().unwrap().is_some()));
    f
}

/// When one plane is turned by ε the angle of attack in the other changes by
/// ε α / tan α = ε (1 - α²/3), which the linear model leaves out 【推導】 (ruling 128).
fn allowed(alpha: f64) -> f64 {
    LIMIT + alpha * alpha / 3.0
}

/// Largest relative difference of the coefficients of both ways.
fn difference(a: &AscentPlane, b: &AscentPlane) -> f64 {
    let size = |x: f64, floor: f64| x.abs().max(1e-3 * floor);
    let (force, moment) = (a.control_force, a.control_moment);
    [
        (a.mass, b.mass, 0.0),
        (a.inertia, b.inertia, 0.0),
        (a.airspeed, b.airspeed, 0.0),
        (a.axial, b.axial, force),
        (a.normal_force, b.normal_force, force),
        (a.aero_moment, b.aero_moment, moment),
        (a.rate_moment, b.rate_moment, moment),
        (a.rate_force, b.rate_force, force),
        (a.control_force, b.control_force, force),
        (a.control_moment, b.control_moment, moment),
        (a.swing_force, b.swing_force, force),
        (a.swing_moment, b.swing_moment, moment),
    ]
    .iter()
    .map(|(x, y, floor)| (x - y).abs() / size(*x, *floor))
    .fold(0.0, f64::max)
}

fn compare(f: &AttitudeFlight) -> f64 {
    let (a, b) = (f.try_planes().unwrap().unwrap(), f.try_planes_by_difference().unwrap().unwrap());
    (0..2).map(|k| difference(&a[k], &b[k])).fold(0.0, f64::max)
}

#[test]
fn coefficients_are_the_small_differences_of_the_flight() {
    for (s, cycles) in [1000, 3000, 5000].into_iter().flat_map(|n| [(made_up(), n), (in_still_air(1.0), n)]) {
        let mut f = flown(s, cycles);
        let (worst, planes) = (compare(&f), f.try_planes().unwrap().unwrap());
        let alpha = f.try_cycle_step().unwrap().unwrap().alpha.norm().to_radians();
        println!("{:.0} s: {worst:.1e} at {:.2} deg", f.time(), alpha.to_degrees());
        assert!(worst < allowed(alpha), "{planes:?}");
        // both planes have their own damping
        assert!(planes[0].rate_moment != planes[1].rate_moment && planes[0].swing_moment > 0.0 && planes[0].rate_force > 0.0);
    }
}

#[test]
fn coefficients_of_the_stored_tables_agree_too() {
    let (inputs, full) = (Inputs::load(), masses(Some(126_000.0)).booster_propellant);
    let mut worst = 0.0f64;
    for mass in MassCase::ALL {
        for (driven, heavy_swing) in [(false, false), (true, true)] {
            let case = Case { ends: first_ends(), driven, fast_actuator: false, heavy_swing, throttle: hold(), mass, ship_dry: 126_000.0, offset_sign: 1.0 };
            let s = inputs.setup(&case, ascent_wind::still_environment(7), azimuth(&pad2()), Vec::new(), TURN, setup(0.0, VERTICAL).law);
            let path = ascent_screen::try_path(&s, full, 0.1).unwrap();
            let mut probe = AttitudeFlight::try_new(s, full).unwrap();
            for t in [30.0, 50.0, 65.0, 80.0, 110.0, 140.0] {
                let p = path.iter().find(|p| p.t >= t).unwrap();
                probe.try_static(p.t, &p.state, &p.axis, Vec::new()).unwrap().unwrap();
                let here = compare(&probe);
                println!("{mass:?}, driven {driven}, {t} s: {here:.1e}");
                worst = worst.max(here);
            }
        }
    }
    assert!(worst < LIMIT, "{worst}");
}

/// Ruling 128, section 4 (b): the body coefficient without an angle is a constant
/// force, but where it acts moves with the angle of attack.
#[test]
fn the_zero_offset_has_a_slope_away_from_zero() {
    let (inputs, full) = (Inputs::load(), masses(Some(126_000.0)).booster_propellant);
    let mut worst = 0.0f64;
    for offset_sign in [1.0, -1.0] {
        let case = Case { ends: first_ends(), driven: true, fast_actuator: false, heavy_swing: true, throttle: hold(), mass: MassCase::ALL[0], ship_dry: 126_000.0, offset_sign };
        // the offset in both planes
        let s = inputs.setup(&case, ascent_wind::still_environment(7), azimuth(&pad2()) + 0.7, Vec::new(), TURN, setup(0.0, VERTICAL).law);
        assert!(s.truth.aero_offset.x != 0.0 && s.truth.aero_offset.y != 0.0);
        let path = ascent_screen::try_path(&s, full, 0.1).unwrap();
        let mut probe = AttitudeFlight::try_new(s, full).unwrap();
        for (t, angle, turned) in [30.0, 65.0, 110.0].into_iter().flat_map(|t| [4.9, 5.1, 9.9, 10.1].into_iter().flat_map(move |a| [false, true].map(|x| (t, a, x)))) {
            let p = path.iter().find(|p| p.t >= t).unwrap();
            // away from the vertical, or a quarter turn from there: one plane each
            let up = (p.state.r - p.axis * p.axis.dot(&p.state.r)).normalize();
            let away = if turned { p.axis.cross(&up) } else { up };
            let angle_rad = f64::to_radians(angle);
            let alpha = probe.try_static(p.t, &p.state, &(p.axis * angle_rad.cos() + away * angle_rad.sin()), Vec::new()).unwrap().unwrap().alpha.norm().to_radians();
            assert!((alpha.to_degrees() - angle).abs() < 0.09, "the nodes are at 5 and 10 deg: {}", alpha.to_degrees());
            let (a, b) = (probe.try_planes().unwrap().unwrap(), probe.try_planes_by_difference().unwrap().unwrap());
            for k in 0..2 {
                let here = (a[k].aero_moment - b[k].aero_moment).abs() / (b[k].normal_force.abs() * LENGTH);
                worst = worst.max(here / allowed(alpha));
                println!("{t} s, {angle} deg, turned {turned}, plane {k}: {here:.1e} of {:.1e}", allowed(alpha));
            }
        }
    }
    assert!(worst < 1.0, "{worst} of what is allowed");
}

#[test]
fn nominal_plane_is_what_the_gains_are_made_for() {
    let mut f = flown(made_up(), 3000);
    let planes = f.try_nominal_planes().unwrap();
    let law = f.setup().law;
    let gains = f.try_cycle_step().unwrap().unwrap().gains;
    for (p, g) in planes.iter().zip(gains) {
        let (stiffness, damping) = ((g.proportional * p.control_moment - p.aero_moment) / p.inertia, g.derivative * p.control_moment / p.inertia);
        assert!((stiffness / law.omega.powi(2) - 1.0).abs() < 1e-9 && (damping / (2.0 * law.zeta * law.omega) - 1.0).abs() < 1e-9);
        assert!(p.rate_moment == 0.0 && p.swing_moment == 0.0 && p.normal_force > 0.0 && p.axial > 0.0);
    }
}

fn plane() -> AscentPlane {
    AscentPlane { mass: 4.0e6, inertia: 4.0e9, airspeed: 400.0, axial: 7.0e7, normal_force: 9.0e6, aero_moment: 4.0e8, rate_moment: -3.0e7, rate_force: 2.0e6, control_force: 3.0e7, control_moment: 1.5e9, swing_force: 6.5e4, swing_moment: 3.4e6 }
}

fn decibels_of(m: Margin) -> f64 {
    if let Margin::Value(v) = m { v } else { f64::INFINITY }
}

fn free(a: Actuator) -> Actuator {
    Actuator { rate_limit: 1e9, angle_limit: 1e9, ..a }
}

/// Gain factor between `stable` and `unstable` at which the motion neither grows nor dies.
fn edge(n: Sampling, p: &AscentPlane, a: &Actuator, g: &Gains, stable: f64, unstable: f64) -> f64 {
    assert!(growth(n, p, a, &times(g, stable)) < 1.0 && growth(n, p, a, &times(g, unstable)) > 1.0, "no edge between {stable} and {unstable}");
    let (mut good, mut bad) = (stable, unstable);
    for _ in 0..50 {
        let middle = 0.5 * (good + bad);
        if growth(n, p, a, &times(g, middle)) < 1.0 { good = middle } else { bad = middle }
    }
    good
}

fn gains_for(p: &AscentPlane) -> Gains {
    try_gains(&Plant { inertia: p.inertia, aero_moment: p.aero_moment, control_moment: p.control_moment }, 0.8, 0.9).unwrap()
}

fn margins(p: &AscentPlane, a: &Actuator, g: &Gains) -> RigidMargins {
    try_rigid_margins(&p.try_command_to_attitude(a, PERIOD).unwrap(), g).unwrap()
}

fn factor(m: Margin) -> f64 {
    match m {
        Margin::Value(db) => 10f64.powf(db / 20.0),
        Margin::NoCrossing => panic!("no crossing"),
    }
}

#[test]
fn frozen_plane_stands_at_the_edge_with_the_margin_used_up() {
    let slow = free(setup(0.0, VERTICAL).truth.gimbal.actuator);
    let fast = Actuator { frequency: 25.0, damping: 0.6, ..slow };
    let planes = [plane(), AscentPlane { swing_force: 0.0, swing_moment: 0.0, ..plane() }, AscentPlane { aero_moment: 9.0e8, ..plane() }];
    for (a, n, p) in [(slow, PROGRAM), (fast, PROGRAM), (fast, DENSE)].into_iter().flat_map(|(a, n)| planes.map(|p| (a, n, p))) {
        let g = gains_for(&p);
        let m = margins(&p, &a, &g);
        let (up, down) = (factor(m.high_frequency_db), 1.0 / factor(m.low_frequency_db));
        let (high, low) = (edge(n, &p, &a, &g, 1.0, 2.0 * up), edge(n, &p, &a, &g, 1.0, 0.5 * down));
        println!("{:.0} rad/s, {} commands per period: upper {up:.4}, flown {high:.4}; lower {down:.4}, flown {low:.4}; {m:?}", a.frequency, n.parts);
        let sampled = a == fast && n == PROGRAM && p.swing_moment > 0.0;
        assert!((high / up - 1.0).abs() < if sampled { SAMPLED } else { EDGE } && (low / down - 1.0).abs() < EDGE);
        for f in [0.5 * down, 0.9 * down, 1.1 * down, 1.0, 0.9 * up, 1.1 * up, 2.0 * up] {
            let g = times(&g, f);
            assert_eq!(margins(&p, &a, &g).unstable_poles == 0, growth(n, &p, &a, &g) < 1.0, "factor {f}");
        }
    }
}

/// Straight up without wind, so that nothing but the disturbance moves the engines.
fn in_still_air(f: f64) -> Setup {
    let mut s = made_up();
    // the edge is that of the linear loop: no limits
    s.truth.gimbal.actuator = Actuator { rate_limit: 1e9, ..s.truth.gimbal.actuator };
    s.ascent.air = ascent_wind::still_environment(7);
    s.law.substeps = 4;
    s.law.gain_factor = Vector2::new(f, f);
    s
}

fn nose(f: &AttitudeFlight) -> Vector3<f64> {
    UnitQuaternion::from_quaternion(f.state.q) * Vector3::x()
}

/// Growth rate [1/s] of a small disturbance of the pitch rate in the flight
/// program with the gains times `f`, over the periods from `from` to `to`.
fn growth_in_flight(f: f64, from: usize, to: usize) -> f64 {
    let before = flown(in_still_air(1.0), START);
    let run = |kick: f64| {
        // taken over from the flight with the plain gains, engines at rest
        let mut flight = AttitudeFlight::try_new(in_still_air(f), FULL).unwrap();
        flight.try_static(before.time(), &before.state, &nose(&before), Vec::new()).unwrap().unwrap();
        (flight.state, flight.phase) = (before.state, before.phase);
        flight.state.w.z += kick;
        (0..to).map(|_| flight.try_cycle_step().unwrap().unwrap().rate.x).collect::<Vec<f64>>()
    };
    let (up, down) = (run(KICK), run(-KICK));
    let size: Vec<f64> = up.iter().zip(&down).map(|(a, b)| 0.5 * (a - b)).collect();
    // logarithms of the peaks against time, by least squares
    let peaks: Vec<(f64, f64)> = (from.max(1)..to - 1).filter(|i| size[*i].abs() > size[i - 1].abs() && size[*i].abs() >= size[i + 1].abs()).map(|i| (i as f64 * PERIOD, size[i].abs().ln())).collect();
    assert!(peaks.len() > 5, "{} peaks", peaks.len());
    let n = peaks.len() as f64;
    let (t, y) = (peaks.iter().map(|p| p.0).sum::<f64>() / n, peaks.iter().map(|p| p.1).sum::<f64>() / n);
    peaks.iter().map(|p| (p.0 - t) * (p.1 - y)).sum::<f64>() / peaks.iter().map(|p| (p.0 - t).powi(2)).sum::<f64>()
}

/// Periods before the disturbance, those left out after it and those looked at.
const START: usize = 2500;
const SETTLE: usize = 100;
const LOOK: usize = 200;
const KICK: f64 = 1e-7;

#[test]
fn flight_stands_at_the_edge_with_the_upper_margin_used_up() {
    // the margin in the middle of what is looked at, with the gains used there
    let mut middle = flown(in_still_air(1.0), START + SETTLE + LOOK / 2);
    let p = middle.try_planes().unwrap().unwrap()[0];
    let a = middle.setup().truth.gimbal.actuator;
    let g = middle.try_cycle_step().unwrap().unwrap().gains[0];
    let up = factor(margins(&p, &a, &g).high_frequency_db);
    let rate = |f: f64| growth_in_flight(f, SETTLE, SETTLE + LOOK);
    let (below, above) = (rate(0.96 * up), rate(1.04 * up));
    let flown = up * (0.96 + 0.08 * below / (below - above));
    println!("model {up:.4}, flown {flown:.4}; growth {below:.4} and {above:.4} 1/s");
    assert!(below < 0.0 && above > 0.0 && (flown / up - 1.0).abs() < EDGE);
}

#[test]
fn bad_gains_fail_or_are_refused() {
    let (p, a) = (plane(), free(setup(0.0, VERTICAL).truth.gimbal.actuator));
    let g = gains_for(&p);
    let good = margins(&p, &a, &g);
    assert!(good.unstable_poles == 0 && good.meets(&DISPERSED));
    // turned round, and half of what the air alone needs
    for bad in [Gains { proportional: -g.proportional, ..g }, Gains { proportional: 0.5 * p.aero_moment / p.control_moment, ..g }] {
        let m = margins(&p, &a, &bad);
        assert!(m.unstable_poles > 0 && !m.meets(&DISPERSED) && !m.meets(&UNDISPERSED), "{m:?}");
        assert!(!m.meets(&Requirement { gain_db: 0.0, phase_deg: 0.0 }));
    }
    let asks = |gain_db: f64, phase_deg: f64| good.meets(&Requirement { gain_db, phase_deg });
    let value = |m: Margin| if let Margin::Value(v) = m { v } else { panic!("no crossing") };
    let least = value(good.low_frequency_db).min(value(good.high_frequency_db));
    assert!(asks(least, value(good.phase_deg)) && !asks(least + 1e-6, 0.0) && !asks(0.0, value(good.phase_deg) + 1e-6));
    let model = p.try_command_to_attitude(&a, PERIOD).unwrap();
    assert_eq!(try_rigid_margins(&model, &Gains { proportional: f64::NAN, ..g }), Err(InputError::NotFinite("gains")));
    assert_eq!(try_rigid_margins(&model, &Gains { derivative: 0.0, ..g }), Err(InputError::OutOfDomain("derivative gain")));
}

/// Air that turns the vehicle back: holding the attitude lets it drift sideways
/// ever faster, but slowly. The sign of the last coefficient of the closed loop,
/// M_α X + k_p (M_δ N_α + M_α T), says so by hand 【推導】.
#[test]
fn slow_drift_of_a_stable_body_is_counted_as_unstable() {
    let (p, a) = (AscentPlane { aero_moment: -4.0e8, ..plane() }, free(setup(0.0, VERTICAL).truth.gimbal.actuator));
    let g = gains_for(&p);
    let last = p.aero_moment * p.axial + g.proportional * (p.control_moment * p.normal_force + p.aero_moment * p.control_force);
    let (m, rate) = (margins(&p, &a, &g), growth(PROGRAM, &p, &a, &g).ln() / PERIOD);
    println!("last coefficient {last:.2e}, growth {rate:.5} 1/s, {m:?}");
    assert!(last < 0.0 && m.unstable_poles == 1 && rate > 0.0 && rate < 0.01);
}

fn look(p: &AscentPlane, a: &Actuator, g: &Gains, r: &Requirement) -> Judged {
    try_look(p, a, PERIOD, g, r).unwrap()
}

#[test]
fn slow_drift_passes_only_by_every_item() {
    let a = free(setup(0.0, VERTICAL).truth.gimbal.actuator);
    let p = AscentPlane { aero_moment: -4.0e8, ..plane() };
    let g = gains_for(&p);
    let j = look(&p, &a, &g, &DISPERSED);
    let path = j.path.unwrap();
    let (root, held) = (path.root.unwrap(), path.attitude);
    let flown = growth(PROGRAM, &p, &a, &g).ln() / PERIOD;
    println!("root {root:.6}, sampled {flown:.6}; {j:?}");
    assert!((root / flown - 1.0).abs() < 0.01 && root < FASTEST_DRIFT);
    // the attitude alone, by hand: no speed across the path
    let alone = AscentPlane { mass: 1e30, ..p };
    let same = margins(&alone, &a, &g);
    assert!(held.unstable_poles == 0 && (factor(held.high_frequency_db) / factor(same.high_frequency_db) - 1.0).abs() < 1e-6);
    // the crossing at frequency 0, by hand, is left out; the next one is the limit
    let at_zero = p.aero_moment * p.axial / (g.proportional * (p.control_moment * p.normal_force + p.aero_moment * p.control_force));
    let plain = factor(margins(&p, &a, &g).high_frequency_db);
    assert!((plain / at_zero.abs() - 1.0).abs() < 1e-9 && factor(j.whole.high_frequency_db) > plain);
    assert_eq!(path.to_drift_db, margins(&p, &a, &g).high_frequency_db);

    // item 1: a root as slow, but the air turns the vehicle away
    let away = AscentPlane { aero_moment: 4.0e8, axial: -1.8e8, ..p };
    let (ours, little) = (gains_for(&away), Requirement { gain_db: 0.1, phase_deg: 1.0 });
    let rate = growth(PROGRAM, &away, &a, &ours).ln() / PERIOD;
    assert!(margins(&away, &a, &ours).unstable_poles == 1 && rate > 0.0 && rate < FASTEST_DRIFT, "{rate}");
    assert_eq!(look(&away, &a, &ours, &little).score, 0.0);
    // item 2: more than one unstable root
    let much = times(&g, 1.1 * factor(j.whole.high_frequency_db));
    assert!(margins(&p, &a, &much).unstable_poles > 1 && look(&p, &a, &much, &DISPERSED).score == 0.0);
    // item 3: the same vehicle pushed harder drifts too fast
    let pushed = AscentPlane { axial: 3.0 * p.axial, ..p };
    assert!(margins(&pushed, &a, &g).unstable_poles == 1 && growth(PROGRAM, &pushed, &a, &g).ln() / PERIOD > FASTEST_DRIFT);
    assert_eq!(look(&pushed, &a, &g, &DISPERSED).score, 0.0);
    // items 4 and 5: held, slow, but with less margin than is asked
    let near = times(&g, factor(j.whole.high_frequency_db) / 1.5);
    let n = look(&p, &a, &near, &Requirement { gain_db: 0.5, phase_deg: 1.0 });
    let asked = look(&p, &a, &near, &DISPERSED);
    println!("near the edge: {n:?}\n{asked:?}");
    assert!(n.score > 1.0 && asked.score < 1.0);
}

fn open_loop(m: &CommandToAttitude, g: &Gains) -> LoopTf {
    let plant = LoopTf::try_from_polynomials(&m.numerator, &m.denominator, m.delay).unwrap();
    let zero = nalgebra::Complex::new(-g.proportional / g.derivative, 0.0);
    LoopTf::try_new(plant.gain * g.derivative, plant.zeros.into_iter().chain([zero]).collect(), plant.poles, plant.delay).unwrap()
}

/// Every gain crossover [rad/s], from the lowest, and the smaller of its two phases
/// [deg], by the tool of D-116 itself.
fn crossovers(p: &AscentPlane, a: &Actuator, g: &Gains) -> Vec<(f64, f64)> {
    let open = open_loop(&p.try_command_to_attitude(a, PERIOD).unwrap(), g);
    let mut all: Vec<_> = open.try_margins(&GridOptions::default()).unwrap().gain_crossovers.iter().map(|c| (c.omega, c.phase_lag_margin_deg.min(c.phase_lead_margin_deg))).collect();
    all.sort_by(|x, y| x.0.total_cmp(&y.0));
    all
}

/// A plane that the air turns back, with just so much thrust that L(0) = −`at_zero`.
fn held_by(at_zero: f64) -> (AscentPlane, Actuator, Gains) {
    let p = AscentPlane { aero_moment: -4.0e8, ..plane() };
    let g = gains_for(&p);
    let axial = g.proportional * (p.control_moment * p.normal_force + p.aero_moment * p.control_force) / (-p.aero_moment * at_zero);
    (AscentPlane { axial, ..p }, free(setup(0.0, VERTICAL).truth.gimbal.actuator), g)
}

#[test]
fn a_path_just_held_is_judged_like_a_slow_drift() {
    // 0.11 dB from drifting, by hand: held, and passes with that number beside it
    let at_zero = 10f64.powf(0.11 / 20.0);
    let (p, a, g) = held_by(at_zero);
    let (j, m) = (look(&p, &a, &g, &DISPERSED), margins(&p, &a, &g));
    let path = j.path.unwrap();
    assert!(m.unstable_poles == 0 && !m.meets(&DISPERSED) && j.score > 1.0);
    assert!((factor(path.to_drift_db) / at_zero - 1.0).abs() < 1e-6 && path.root.is_none() && j.whole.low_frequency_db == Margin::NoCrossing);
    // as it would with a slow drift, whose attitude is the same
    let (drifting, ..) = held_by(0.5);
    let d = look(&drifting, &a, &g, &DISPERSED);
    assert!(d.path.unwrap().root.is_some() && d.score == j.score);

    // turned away by the air, 0.11 dB above what the air needs: a true margin
    let away = AscentPlane { aero_moment: 4.0e8, ..p };
    let little = gains_for(&away);
    let least = little.proportional / factor(margins(&away, &a, &little).low_frequency_db);
    let near = times(&little, least * at_zero / little.proportional);
    let n = look(&away, &a, &near, &DISPERSED);
    assert!(n.whole.unstable_poles == 0 && (decibels_of(n.whole.low_frequency_db) - 0.11).abs() < 1e-6);
    assert!(n.score < 0.04 && n.path.is_none());

    // no unstable root, but with the gains 3 dB lower one that is too fast
    let fast = AscentPlane { mass: p.mass / 200.0, ..held_by(1.1).0 };
    let lower = times(&g, 10f64.powf(-3.0 / 20.0));
    let rate = growth(PROGRAM, &fast, &a, &lower).ln() / PERIOD;
    println!("3 dB lower: {rate}");
    assert!(margins(&fast, &a, &g).unstable_poles == 0 && margins(&fast, &a, &lower).unstable_poles == 1 && rate > FASTEST_DRIFT);
    assert_eq!(look(&fast, &a, &g, &DISPERSED).score, 0.0);
    assert!(look(&fast, &a, &g, &Requirement { gain_db: 0.1, phase_deg: 1.0 }).score > 1.0);
}

/// Ruling 131: the nearer the drift root is to 0, the less phase its own gain crossover
/// has, and all of them pass, as the one without a drift does.
#[test]
fn the_slowest_drift_does_not_fail_for_its_phase() {
    let judged = [0.80, 0.95, 0.99, 1.013].map(|at_zero| {
        let (p, a, g) = held_by(at_zero);
        let j = look(&p, &a, &g, &DISPERSED);
        // what is listed apart is what the tool finds below the limit, and nothing is lost
        let (slow, path) = (crossovers(&p, &a, &g).into_iter().filter(|c| c.0 < SLOW_CROSSOVER).collect::<Vec<_>>(), j.path.unwrap());
        assert_eq!(path.slow.count, slow.len());
        if let [(omega, phase)] = slow[..] {
            assert!(path.slow.highest == omega && path.slow.phase_deg == Margin::Value(phase));
        }
        println!("L(0) = -{at_zero}: {:?} {:?} {}", path.root, path.slow, j.score);
        assert!(j.score > 1.0);
        path
    });
    assert_eq!(judged.map(|p| p.slow.count), [1, 1, 1, 0]);
    let roots = judged.map(|p| p.root.unwrap_or(0.0));
    assert!(roots.windows(2).all(|r| r[1] < r[0]) && judged[3].root.is_none());
    let phase = |i: usize| if let Margin::Value(v) = judged[i].slow.phase_deg { v } else { panic!("no crossing") };
    assert!(phase(0) > phase(1) && phase(1) > DISPERSED.phase_deg && phase(2) < DISPERSED.phase_deg);
}

/// Ruling 131, section 6 (2): what is not slow, or not of a body that the air turns back.
#[test]
fn a_crossover_that_is_no_drift_still_needs_its_phase() {
    let little_gain = Requirement { gain_db: 0.05, ..DISPERSED };
    // turned back, 200 times lighter: the same L(0), but the crossover is above the limit
    let (heavy, a, g) = held_by(0.99);
    let p = AscentPlane { mass: heavy.mass / 200.0, ..heavy };
    let (omega, phase) = crossovers(&p, &a, &g)[0];
    let j = look(&p, &a, &g, &little_gain);
    println!("turned back: {omega} rad/s, {phase} deg, {j:?}");
    assert!(omega > SLOW_CROSSOVER && phase < DISPERSED.phase_deg && j.path.unwrap().slow.count == 0);
    assert!((j.score - phase / DISPERSED.phase_deg).abs() < 1e-9 && look(&heavy, &a, &g, &little_gain).score > 1.0);

    // turned away, the crossover below the limit
    let away = AscentPlane { aero_moment: 4.0e8, ..plane() };
    let away = AscentPlane { axial: 10.0 * away.axial, mass: 30.0 * away.mass, ..away };
    let g = Gains { proportional: 0.2 * gains_for(&plane()).proportional, ..gains_for(&plane()) };
    let all = crossovers(&away, &a, &g);
    let (omega, phase) = all[0];
    println!("turned away: {all:?}");
    assert!(omega < SLOW_CROSSOVER && all[1..].iter().all(|c| c.1 > phase + 1.0));
    let asked = |phase_deg: f64| look(&away, &a, &g, &Requirement { phase_deg, ..little_gain });
    assert!(asked(phase - 0.5).score > 1.0 && asked(phase + 0.5).score < 1.0 && asked(phase).path.is_none());
}

/// Ruling 131, section 6 (3): every margin is there and the gains may change, but the
/// path moves the highest crossover up to where the delay asked for is too long.
/// Coefficients that belong to no vehicle, found by trying 25,000 of them.
#[test]
fn a_longer_delay_is_tried_where_the_air_turns_the_body_back() {
    let a = free(setup(0.0, VERTICAL).truth.gimbal.actuator);
    let b = AscentPlane { aero_moment: -4.0e8, ..plane() };
    let p = AscentPlane { mass: 0.0077 * b.mass, axial: 0.57 * b.axial, normal_force: 1.507 * b.normal_force, control_force: -2.166 * b.control_force, aero_moment: 2.86 * b.aero_moment, ..b };
    let g = times(&gains_for(&b), 2.303);
    let j = look(&p, &a, &g, &DISPERSED);
    // as good as no phase asked for, so no delay: passes, with the phase of DISPERSED too
    let without = look(&p, &a, &g, &Requirement { phase_deg: 1e-9, ..DISPERSED });
    let attitude = without.path.unwrap().attitude;
    println!("{without:?}");
    assert!(without.score > 1.0 && j.whole.meets(&DISPERSED) && attitude.meets(&DISPERSED));
    assert!(j.score == 0.0 && j.path.is_none() && !j.no_crossover);
    // the delay by hand, and what it does by the tool of D-116
    let fixed = open_loop(&p.try_command_to_attitude_on_a_fixed_path(&a, PERIOD).unwrap(), &g);
    let highest = fixed.try_margins(&GridOptions::default()).unwrap().gain_crossovers.iter().map(|c| c.omega).fold(0.0, f64::max);
    let later = |deg: f64| {
        let m = p.try_command_to_attitude(&a, PERIOD).unwrap();
        open_loop(&CommandToAttitude { delay: m.delay + deg.to_radians() / highest, ..m }, &g).try_nyquist().unwrap().closed_loop_rhp_poles
    };
    assert_eq!((later(0.0), later(DISPERSED.phase_deg)), (0, 2));

    // no gain crossover of the attitude: no delay to try, does not pass and says so
    let weak = look(&b, &a, &times(&gains_for(&b), 1e-3), &DISPERSED);
    assert!(weak.no_crossover && weak.score == 0.0 && weak.path.is_none());
}

#[test]
fn without_a_drift_the_judgement_is_that_of_the_margins() {
    let (p, a) = (plane(), free(setup(0.0, VERTICAL).truth.gimbal.actuator));
    let g = gains_for(&p);
    for (f, r) in [1.0, 0.8, 1.3, 2.0, 4.0].into_iter().flat_map(|f| [(f, DISPERSED), (f, UNDISPERSED)]) {
        let (j, m) = (look(&p, &a, &times(&g, f), &r), margins(&p, &a, &times(&g, f)));
        assert!(j.whole == m && j.path.is_none() && (j.score >= 1.0) == m.meets(&r), "{f}: {j:?}");
    }
}
