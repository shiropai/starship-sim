//! C111 part 5: one case of the ascent put together from the stored ranges
//! (docs/findings/C111_ascent_control_method.md, sections 2, 3 and 5.2).
//!
//! No result of a flight is checked, printed or stored here: the formal run waits
//! for D-27, D-116 and the review of the whole program.
//!
//! Pass (fixed before the first run):
//!  1. the masses are those of stack_mass.json at full, half full (between
//!     levels: linear) and empty; nominal lies between both ends;
//!  2. with the wind up and down the launch azimuth and to both sides the offsets point the way
//!     that adds to the moment of the wind at release: along the trim of the
//!     wind alone, `trim` is larger with sign +1 and smaller with sign −1. (The
//!     first version compared sizes. That was wrong: the offsets outweigh the
//!     wind at release, so sign −1 passes through zero to the other side; and winds along the
//!     compass lie across both planes, whose flaps differ);
//!  3. the nominal slopes lie between the least and the most of the stored
//!     ranges at every Mach number and flap angle;
//!  4. every one of the 96 combinations of the air, both actuators, both ends of
//!     the inertia of the engines (ruling 109), the three
//!     mass cases, both throttle laws and both signs of the offsets makes a
//!     flight that starts;
//!  5. against the nominal vehicle the engines turn the third mass case 1.55,
//!     1.50 and 2.06 times as fast at full, half full and empty, the second 0.65,
//!     0.66 and 0.59 times, within 0.01. That is the table of ruling 103, whose
//!     nominal arm starts at the base (pivot 0 m). The first version used the
//!     nominal pivot of the controller, 1.55 m, and failed with 1.61 for 1.55.
//! `time_of_a_hundred_cases` (ignored) prints seconds only.
//! NOT covered: trim, margins, trajectories, choice of the gains.

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_cases::{first_ends, Case, Inputs, MassCase};
use ascent_wind::{envelope_environment, gust, gust_bases, still_environment, THICKNESSES};
use booster_stage::{azimuth, ground_height, hold, masses, pad2};
use stack_aero::{End, Ends};
use starship_core::mission::attitude_flight::{AttitudeFlight, Law, MassProperties, Reference, Setup};
use starship_core::mission::programme::ThrottleLaw;

/// Flight whose air is used; never a held-out one.
const AIR: u32 = 7;
/// Ship dry mass of the checks [kg]: the reported case of ruling 99.
const DRY: f64 = 126_000.0;
const VERTICAL: Reference = Reference::GravityTurn { time: 1e9, angle: 0.0 };
/// Gains only to make the program run: the formal ones come from D-116.
const LAW: Law = Law { omega: 0.8, zeta: 0.9, load_relief: 0.0, gain_factor: nalgebra::Vector2::new(1.0, 1.0), period: 0.02, substeps: 1 };

fn case() -> Case {
    Case { ends: first_ends(), driven: false, fast_actuator: false, heavy_swing: false, throttle: hold(), mass: MassCase::LowLeast, ship_dry: DRY, offset_sign: 1.0 }
}

fn propellant() -> f64 {
    masses(Some(DRY)).booster_propellant
}

#[test]
fn masses_are_the_stored_ones() {
    let inputs = Inputs::load();
    let [least, most, high] = MassCase::ALL.map(|c| inputs.mass(c));
    let nominal = inputs.nominal_mass();
    let full = propellant();
    assert!((least.centre.eval(&[full]).unwrap() - 43.7826).abs() < 1e-9 && (most.across.eval(&[full]).unwrap() - 7.93546e9).abs() < 1.0);
    assert!((least.across.eval(&[full]).unwrap() - 4.29181e9).abs() < 1.0);
    let (a, b) = (least.centre.eval(&[0.5 * full]).unwrap(), least.centre.eval(&[0.55 * full]).unwrap());
    assert!((least.centre.eval(&[0.525 * full]).unwrap() - 0.5 * (a + b)).abs() < 1e-9 && (a - 47.3398).abs() < 1e-9);
    for share in [0.0, 0.33, 1.0] {
        let at = |t: &starship_core::aero::table::CoeffTable| t.eval(&[share * full]).unwrap();
        assert!(at(&least.centre) < at(&nominal.centre) && at(&nominal.centre) < at(&high.centre));
        assert!(at(&most.centre) == at(&least.centre) && at(&high.across) == at(&least.across));
        assert!(at(&least.across) < at(&nominal.across) && at(&nominal.across) < at(&most.across));
        // the smaller end about the long axis (ruling 156)
        assert!(at(&least.along) == at(&nominal.along) && at(&nominal.along) < at(&most.along));
        assert!(at(&nominal.offset) == 0.0 && at(&least.offset) > 0.0);
    }
}

#[test]
fn engines_turn_the_ends_as_ruling_103_says() {
    let inputs = Inputs::load();
    let still = || still_environment(AIR);
    let nominal = inputs.setup(&case(), still(), 0.0, Vec::new(), VERTICAL, LAW).nominal;
    let strength = |m: &MassProperties, pivot: f64, share: f64| (m.centre.eval(&[share * propellant()]).unwrap() - pivot) / m.across.eval(&[share * propellant()]).unwrap();
    for (mass, wanted) in [(MassCase::HighLeast, [1.55, 1.50, 2.06]), (MassCase::LowMost, [0.65, 0.66, 0.59])] {
        let truth = inputs.setup(&Case { mass, ..case() }, still(), 0.0, Vec::new(), VERTICAL, LAW).truth;
        for (share, wanted) in [1.0, 0.5, 0.0].into_iter().zip(wanted) {
            let got = strength(&truth.mass, truth.gimbal.pivot, share) / strength(&nominal.mass, 0.0, share);
            assert!((got - wanted).abs() < 0.01, "{mass:?}, {share}: {got}");
        }
    }
}

#[test]
fn offsets_add_to_the_moment_of_the_wind() {
    let inputs = Inputs::load();
    for quarter in 0..4 {
        let towards = azimuth(&pad2()) + f64::from(quarter) * core::f64::consts::FRAC_PI_2;
        let [with, none, against] = [1.0, 0.0, -1.0].map(|offset_sign| {
            let setup = inputs.setup(&Case { offset_sign, ..case() }, envelope_environment(AIR, "p95", towards), towards, Vec::new(), VERTICAL, LAW);
            AttitudeFlight::try_new(setup, propellant()).unwrap().try_cycle_step().unwrap().expect("inside the tables").trim
        });
        let along = none.normalize();
        assert!(with.dot(&along) > none.norm() && none.norm() > against.dot(&along), "wind towards {towards} rad");
        // all of the offset lies in the plane of the wind
        let across = (with - none) - along * (with - none).dot(&along);
        assert!(across.norm() < 0.01 * (with - none).norm(), "wind towards {towards} rad");
    }
}

#[test]
fn nominal_slopes_lie_inside_the_ranges() {
    let inputs = Inputs::load();
    let stored: serde_json::Value = serde_json::from_str(&booster_stage::read("data/reference/c107/ascent/starship_table.json")).unwrap();
    let limits = |entries: &serde_json::Value| -> (f64, f64) {
        let all: Vec<f64> = entries.as_object().unwrap().values().flat_map(|e| e["C_N limits"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap())).collect();
        (all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(0.0, f64::max))
    };
    for angle in [90u32, 45, 0] {
        let (slope, moment) = inputs.nominal_slopes(angle).into();
        for (k, plane) in ["pitch", "yaw"].into_iter().enumerate() {
            for m in &slope[k].axes[0] {
                let key = format!("{m}");
                let body = limits(&stored["body"][key.as_str()]["0"]["one"]);
                let flaps = ["forward", "aft"].map(|w| limits(&stored["flaps"][w][angle.to_string().as_str()][plane][key.as_str()]["0"]));
                let got = slope[k].eval(&[*m]).unwrap();
                assert!(got >= body.0 && got <= body.1 + flaps[0].1 + flaps[1].1, "{plane} {angle} Mach {m}: {got}");
                let station = moment[k].eval(&[*m]).unwrap() / got;
                assert!(station > 0.0 && station < 124.0, "{plane} {angle} Mach {m}: {station}");
            }
        }
    }
}

#[test]
fn every_combination_starts() {
    let inputs = Inputs::load();
    let env = still_environment(AIR);
    let start = |c: &Case| {
        let setup = inputs.setup(c, env.clone(), 0.0, Vec::new(), VERTICAL, LAW);
        let mut flight = AttitudeFlight::try_new(setup, propellant()).unwrap();
        for _ in 0..3 {
            flight.try_cycle_step().unwrap().expect("inside the tables");
        }
    };
    for ends in Ends::all() {
        start(&Case { ends, ..case() });
    }
    for i in 0..96u32 {
        let bit = |k: u32| (i >> k) & 1 == 1;
        start(&Case {
            driven: bit(0),
            fast_actuator: bit(1),
            throttle: if bit(2) { ThrottleLaw::Full } else { hold() },
            offset_sign: if bit(3) { -1.0 } else { 1.0 },
            mass: MassCase::ALL[((i >> 4) % 3) as usize],
            heavy_swing: i >= 48,
            ..case()
        });
    }
    assert_eq!(Ends::all().iter().filter(|e| e.force == End::Low).count(), 48);
}

/// Seconds for a hundred flights, one thread; how they end is not shown.
#[test]
#[ignore]
fn time_of_a_hundred_cases() {
    let inputs = Inputs::load();
    let (all, bases) = (Ends::all(), gust_bases());
    let env = envelope_environment(AIR, "p95", 0.0);
    let (mut cycles, begun) = (0u64, std::time::Instant::now());
    for i in 0..100usize {
        let c = Case { ends: all[i % all.len()], driven: i % 2 == 1, fast_actuator: i % 4 > 1, ..case() };
        let g = gust(bases[i % bases.len()], THICKNESSES[i % 2], ground_height(), 0.0);
        let setup: Setup = inputs.setup(&c, env.clone(), 0.0, vec![g], Reference::GravityTurn { time: 10.0, angle: 0.03 }, LAW);
        let mut flight = AttitudeFlight::try_new(setup, propellant()).unwrap();
        while flight.time() < 400.0 && flight.try_cycle_step().unwrap().is_some() {
            cycles += 1;
        }
    }
    let seconds = begun.elapsed().as_secs_f64();
    println!("100 cases: {seconds:.1} s, {:.2} us per cycle", 1e6 * seconds / cycles as f64);
}
