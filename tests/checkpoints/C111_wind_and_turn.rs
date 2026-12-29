//! C111 part 4: winds and the gravity turn (docs/findings/
//! C111_ascent_control_method.md, sections 4 and 5.1).
//!
//! The stack is made up (tests/support/made_up_stack.rs): no tip angle, path or
//! angle of attack below says anything about Starship.
//!
//! Pass (fixed before the first run):
//!  1. the envelope takes the largest monthly value: 33.0, 55.3, 61.2 and
//!     55.5 m/s at 500, 300, 200 and 150 hPa (95 %) and 41.2, 66.0, 71.7 and
//!     64.5 m/s (99 %) within 0.05, in the months of the method; 5 hPa has 9
//!     months of data and every level below it 12;
//!  2. the air built from it blows with that speed in the wanted direction at the
//!     levels and keeps the top speed above; still air has no wind;
//!  3. the gust the flight reads is `classical_gust` within 1 % of its
//!     amplitude at every metre, for every base and thickness;
//!  4. the solved tip angle gives the wanted flight-path angle at the cutoff
//!     speed within 1e-6 rad; without wind the angle of attack is below 1e-6
//!     rad while the axis follows the velocity; half the step changes the tip
//!     angle by less than 0.1 % (failed at 0.16 % in the first run: the last
//!     stage of the step that ends at the tip time already saw the tipped axis;
//!     corrected in the solver, the limit is unchanged);
//!  5. the turbulence of 400 seeds has, between 2 and 10 km, a standard deviation
//!     within 10 % of the table for each component and a mean below 10 % of it;
//!     (40 seeds at first: about 160 independent samples, too few for that
//!     limit, which is unchanged); the same seed gives the same field, another
//!     seed another one;
//!  6. a wanted angle that no tip gives is None, impossible arguments are refused.
//! NOT covered: whether soundings and ERA5 are right (C98, C105), the choice of
//! the worst gust heights, trim, margins.

#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use ascent_wind::{classical, envelope, envelope_environment, gust, gust_bases, severe, still_environment, turbulence, THICKNESSES};
use booster_stage::LIFTOFF_JD;
use made_up_stack::{setup, FULL, RAD, TURN};
use starship_core::check::InputError;
use starship_core::env::wind::{classical_amplitude, try_classical_gust, try_turbulence_at};
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{Reference, Setup};
use starship_core::mission::gravity_turn::{try_solve_tip, try_to_cutoff};

const FLIGHT: u32 = 7;

#[test]
fn envelope_is_the_windiest_month_at_every_level() {
    for (percentile, wanted) in [("p95", [33.0, 55.3, 61.2, 55.5]), ("p99", [41.2, 66.0, 71.7, 64.5])] {
        let levels = envelope(percentile);
        let at = |name: &str| levels.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name}")).clone();
        for (name, speed) in ["500 hPa", "300 hPa", "200 hPa", "150 hPa"].iter().zip(wanted) {
            assert!((at(name).speed - speed).abs() <= 0.05 + 1e-9, "{percentile} {name}: {:?}", at(name));
        }
        if percentile == "p95" {
            assert_eq!(["500 hPa", "300 hPa", "200 hPa", "150 hPa"].map(|n| at(n).month), [2, 2, 1, 1]);
        }
        assert_eq!(at("5 hPa").months, 9);
        assert!(levels.iter().filter(|l| l.zh_m < at("5 hPa").zh_m).all(|l| l.months == 12));
        assert!(levels.windows(2).all(|w| w[1].zh_m > w[0].zh_m));
    }
}

#[test]
fn air_blows_as_the_envelope_says() {
    let towards = 0.7;
    let env = envelope_environment(FLIGHT, "p95", towards);
    let levels = envelope("p95");
    for l in &levels {
        // geopotential and geometric height differ by less than 1 % here
        let wind = env.try_at(l.zh_m * (1.0 + l.zh_m / 6.36e6)).unwrap().wind;
        assert!((wind.u.hypot(wind.v) - l.speed).abs() < 0.3, "{l:?}: {wind:?}");
        assert!((wind.u.atan2(wind.v) - towards).abs() < 1e-9);
    }
    let top = env.try_at(60_000.0).unwrap().wind;
    assert!((top.u.hypot(top.v) - levels.last().unwrap().speed).abs() < 1e-9);
    let still = still_environment(FLIGHT);
    for z in [0.0, 5_000.0, 60_000.0] {
        assert_eq!((still.try_at(z).unwrap().wind.u, still.try_at(z).unwrap().wind.v), (0.0, 0.0));
    }
}

#[test]
fn gust_is_the_one_of_the_report() {
    let g = classical();
    assert_eq!(gust_bases().len(), 22);
    for base in gust_bases() {
        let amplitude = classical_amplitude(&g, base);
        for thickness in THICKNESSES {
            let shape = gust(base, thickness, 2.0, 0.5);
            for h in 0..=(thickness as i32 + 20) {
                let h = base - 10.0 + f64::from(h);
                let got = shape.try_at(h + 2.0).unwrap();
                let wanted = try_classical_gust(&g, amplitude, base, thickness, h).unwrap();
                assert!((got.norm() - wanted).abs() < 0.01 * amplitude, "base {base}, {thickness} m, {h}: {} {wanted}", got.norm());
                assert!(wanted == 0.0 || (got.x.atan2(got.y) - 0.5).abs() < 1e-9);
            }
        }
    }
}

fn still() -> Setup {
    let s = setup(0.0, TURN);
    Setup { ascent: Ascent::new(still_environment(FLIGHT), s.ascent.stage.clone(), LIFTOFF_JD), ..s }
}

const TIME: f64 = 10.0;
const WANTED: f64 = 35.0 * RAD;
const MOST: f64 = 20.0 * RAD;

#[test]
fn solved_tip_gives_the_wanted_path_and_no_angle_of_attack() {
    let s = still();
    let solve = |dt: f64| try_solve_tip(&s, FULL, TIME, WANTED, MOST, dt).unwrap().expect("a tip exists");
    let tip = solve(0.1);
    let end = try_to_cutoff(&Setup { reference: Reference::GravityTurn { time: TIME, angle: tip }, ..s.clone() }, FULL, 0.1).unwrap().unwrap();
    assert!((end.flight_path - WANTED).abs() < 1e-6, "{end:?}");
    assert!(end.largest_alpha < 1e-6, "{end:?}");
    let fine = solve(0.05);
    println!("tip {tip} {fine}");
    assert!((tip / fine - 1.0).abs() < 1e-3, "{tip} {fine}");
}

#[test]
fn no_tip_and_bad_arguments() {
    let s = still();
    assert_eq!(try_solve_tip(&s, FULL, TIME, 91.0 * RAD, MOST, 0.2).unwrap(), None);
    assert_eq!(try_solve_tip(&s, FULL, TIME, 10.0 * RAD, 1e-6, 0.2).unwrap(), None);
    assert_eq!(try_solve_tip(&s, FULL, 0.0, WANTED, MOST, 0.2).err(), Some(InputError::OutOfDomain("tip time")));
    assert_eq!(try_solve_tip(&s, FULL, TIME, f64::NAN, MOST, 0.2).err(), Some(InputError::NotFinite("wanted")));
    assert_eq!(try_to_cutoff(&s, FULL, 0.0).err(), Some(InputError::OutOfDomain("dt")));
    assert_eq!(try_to_cutoff(&s, -1.0, 0.1).err(), Some(InputError::OutOfDomain("booster_propellant")));
}

#[test]
fn turbulence_has_the_strength_of_the_table() {
    let rows = severe();
    let (mut sums, mut squares, mut count) = ([0.0; 3], [0.0; 3], 0.0);
    for seed in 0..400 {
        let field = turbulence(seed, 0.0);
        for i in 0..80 {
            let h = 2_000.0 + 100.0 * f64::from(i);
            let sigma = try_turbulence_at(&rows, h).unwrap().sigma;
            for k in 0..3 {
                let x = field[k].try_at(h).unwrap()[k] / sigma[k];
                sums[k] += x;
                squares[k] += x * x;
            }
            count += 1.0;
        }
    }
    for k in 0..3 {
        let (mean, deviation) = (sums[k] / count, (squares[k] / count).sqrt());
        println!("component {k}: mean {mean}, deviation {deviation}");
        assert!(mean.abs() < 0.1 && (deviation - 1.0).abs() < 0.1, "component {k}: {mean} {deviation}");
    }
    let at = |seed: u64| turbulence(seed, 0.0)[0].try_at(5_000.0).unwrap();
    assert!(at(1) == at(1) && at(1) != at(2));
}
