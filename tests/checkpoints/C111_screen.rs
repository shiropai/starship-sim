//! C111 part 7: choice of the gusts (docs/findings/
//! C111_ascent_control_method.md, section 5.2; ruling 103). Made-up stack only.
//!
//! Pass (fixed before the first run):
//!  1. `choose` takes the three largest deflections and the one closest to the
//!     edge that is not among them, passes on to the next when they coincide,
//!     and names the first one left out;
//!  2. a point of the path between two steps has the height asked for within
//!     1 m, and the static picture on the path without wind has an angle of
//!     attack below 0.01 deg;
//!  3. with a wind and one gust the static angle of attack is the one worked out
//!     from the speeds, atan(wind across ÷ speed), within 2 %;
//!  4. the made-up flight that is worst in the time domain over the 22 heights
//!     (one thickness) is among the four chosen.
//! NOT covered: Starship; the check of the choice itself, which runs with the
//! formal cases (3,000 left out per wind and 500 near misses).

#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/made_up_stack.rs"]
mod made_up_stack;

use ascent_screen::{at_height, choose, try_path, try_severity, Severity};
use ascent_wind::{gust, gust_bases, still_environment, THICKNESSES};
use booster_stage::{azimuth, ground_height, pad2, LIFTOFF_JD};
use made_up_stack::{setup, FULL, RAD, SLOPE, TURN};
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{AttitudeFlight, Setup};

const LIMIT: f64 = 10.5 * RAD;

fn still() -> Setup {
    let s = setup(SLOPE, TURN);
    Setup { ascent: Ascent::new(still_environment(7), s.ascent.stage.clone(), LIFTOFF_JD), ..s }
}

#[test]
fn choice_follows_the_rule() {
    let s = |trim: f64, edge: f64| Severity { trim, edge };
    let all = [s(0.1, 0.2), s(0.5, 0.9), s(0.4, 0.3), s(0.3, 0.8), s(0.2, 0.1), s(0.25, 0.7)];
    // the edge is closest for 1 and 3, both taken by deflection: 5 follows
    assert_eq!(choose(&all), (vec![1, 2, 3, 5], Some(4)));
    let outside = [s(0.1, 0.2), s(0.5, 0.9), s(0.4, 0.3), s(0.3, 0.8), s(0.0, f64::INFINITY), s(0.25, 0.7)];
    assert_eq!(choose(&outside), (vec![1, 2, 3, 4], Some(5)));
    assert_eq!(choose(&all[..2]), (vec![1, 0], None));
}

#[test]
fn static_picture_is_the_one_worked_out() {
    let s = still();
    let path = try_path(&s, FULL, 0.1).unwrap();
    let mut flight = AttitudeFlight::try_new(s, FULL).unwrap();
    // across the launch plane, so that the slant of the path does not matter
    let side = azimuth(&pad2()) + core::f64::consts::FRAC_PI_2;
    for h in [2_000.0, 8_000.0, 15_000.0] {
        let p = at_height(&path, h);
        let calm = flight.try_static(p.t, &p.state, &p.axis, Vec::new()).unwrap().unwrap();
        assert!((calm.height - h).abs() < 1.0 && calm.alpha.norm() < 0.01, "{h}: {calm:?}");
        let g = gust(h - 100.0, THICKNESSES[1], ground_height(), side);
        let blown = flight.try_static(p.t, &p.state, &p.axis, vec![g.clone()]).unwrap().unwrap();
        let across = g.try_at(calm.height).unwrap().norm();
        let speed = calm.mach * flight.try_speed_of_sound(p.t, &p.state).unwrap();
        let wanted = (across / speed).atan().to_degrees();
        assert!(across > 8.0 && (blown.alpha.norm() / wanted - 1.0).abs() < 0.02, "{h}: {} {wanted}", blown.alpha.norm());
    }
}

#[test]
fn worst_flight_is_among_the_chosen() {
    let s = still();
    let path = try_path(&s, FULL, 0.1).unwrap();
    let mut flight = AttitudeFlight::try_new(s.clone(), FULL).unwrap();
    let gusts: Vec<_> = gust_bases().iter().map(|b| gust(*b, THICKNESSES[1], ground_height(), 0.4)).collect();
    let severity: Vec<Severity> = gusts.iter().map(|g| try_severity(&mut flight, &path, LIMIT, |m| s.truth.aero.widest(m), g).unwrap()).collect();
    let flown: Vec<f64> = gusts
        .iter()
        .map(|g| {
            let mut f = AttitudeFlight::try_new(Setup { gusts: vec![g.clone()], ..s.clone() }, FULL).unwrap();
            let mut most = 0.0f64;
            while let Some(c) = f.try_cycle_step().unwrap() {
                most = most.max(c.trim.norm() / LIMIT);
            }
            most
        })
        .collect();
    let worst = (0..flown.len()).max_by(|a, b| flown[*a].total_cmp(&flown[*b])).unwrap();
    let chosen = choose(&severity).0;
    println!("static {severity:?}\nflown {flown:?}\nchosen {chosen:?}, worst {worst}");
    assert!(chosen.contains(&worst));
}
