//! C136 part 1, program checks: entry with a given angle of attack
//! (docs/findings/C136_entry_given_angle_method.md, section 6; ruling 101).
//!
//! Pass (fixed in the method before the program was written; numbers of its
//! section 6):
//!  1. with fixed coefficients the prediction is the one of `entry3d`, bit for
//!     bit;
//!  5. straight fall in constant air at 90 deg comes to √(2mg ÷ ρS·C_D) within
//!     0.1 %;
//!  6. 28 deg at Mach 4 is an error; the flags at Mach 1.2 and 60 deg and at
//!     every stored point are those of the Python tool, the values within 1e-9;
//!  7. moments: in C136_entry_moments.rs;
//!  8. with lift up the bank is that of `try_guidance` bit for bit, with lift
//!     down the flight still ends at the target, range and crossrange within
//!     the speed × 2 s;
//!  9. the change of angle falls at the same place for the 1 s prediction and
//!     the 0.1 s flight (at the Mach number of the change within 1e-6; the first
//!     version compared the speed a second later, which measures the step of
//!     1 s and failed by 0.12 % in dense air), and a Mach number that
//!     rises again does not undo it;
//! 10. force ÷ (dynamic pressure × coefficient) is 63.6 m² on both sides of
//!     Mach 5 and 468 m² in the path of C50, each from its own file;
//! 11. C_p,max from the grid is within 0.2 % of the direct value;
//!     method 11.4: each rule of the second lateral logic on lines by hand;
//! 12. reversals: the number planned, K, and the two cases without a quotient
//!     as worked out by hand;
//! 13. (review 2027-01-01-j, section 3) a flight under Mach 5 reads the table above
//!     it again only from `BACK_ABOVE` on, and a step that does not end is an error.
//! 14. (review 2027-01-01-j, section 2) every grid point of C_p,max below 108 km at
//!     which ρV² is under 5 MPa has a value: ten times what a flight meets, half of
//!     where the table of hot air ends. Five flights of batch 5 on GitHub met one without, and none of them on a Mac.
//! Checks 2, 3 and 4 need the cases themselves and run with them. NOT covered:
//! flaps, turning, heat, whether the Ship can do any of it.

#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
mod entry_c50;
#[path = "../support/entry_given.rs"]
mod entry_given;
#[path = "../support/entry_given_flight.rs"]
mod entry_given_flight;

use entry_aero::start_state;
use entry_atm::atmospheres;
use entry_c50::{start, val, yaml, World, ENV};
use entry_given::{json, programmes, Air, Angles, Stores};
use entry_given_flight::{course, try_fly, Mission, Version};
use starship_core::gnc::closed::orders::{pieces, Lateral, Order, Turn};
use starship_core::gnc::closed::STEPS;
use nalgebra::Vector3;
use starship_core::aero::belly_range::flags;
use starship_core::check::InputError;
use starship_core::gnc::entry3d::{ellipsoid_height, try_guidance, try_predict, Aero3, Env3, State3};
use starship_core::gnc::entry::DensityModel;
use starship_core::gnc::entry_body::BACK_ABOVE;
use starship_core::gnc::entry_range::{AirState, Corridor, Course, EntryAir, EntryBody, Leg, Reversals};
use std::sync::OnceLock;

/// The nominal air of Flight 10's day.
fn air() -> &'static Air {
    static AIR: OnceLock<Air> = OnceLock::new();
    AIR.get_or_init(|| {
        let nominal = atmospheres("flight10").0;
        Air::new(move |h| nominal.try_at(h).unwrap())
    })
}
fn stores() -> &'static Stores {
    static STORES: OnceLock<Stores> = OnceLock::new();
    STORES.get_or_init(Stores::load)
}

const FIRST: Leg = Leg { above: true, belly: false };
const FLIP: f64 = 700.0;

/// The same air for `entry3d`.
struct Plain;
impl DensityModel for Plain {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        air().try_air(h).map(|a| a.density)
    }
}

fn fixed(cl: f64) -> Aero3 {
    Aero3 { mass: 150e3, sref: 468.0, cl, cd: 1.1 }
}
fn entry() -> State3 {
    start_state(&start(&yaml("entry.yaml"), "position"))
}

#[test]
fn fixed_coefficients_give_the_old_path_bit_for_bit() {
    let body = fixed(0.3);
    let c = course(&body, air(), FLIP);
    for sigma in [0.0, 0.7, -1.4] {
        let (new, old) = (c.try_predict(&entry(), FIRST, sigma, 1.0).unwrap(), try_predict(&entry(), &body, sigma, ENV, FLIP, 1.0, &Plain).unwrap());
        assert!(new.range == old.range && new.time == old.time && new.state.r == old.state.r && new.state.v == old.state.v, "{sigma}");
    }
}

#[test]
fn bank_is_the_old_one_with_lift_up_and_arrives_with_lift_down() {
    let up = fixed(0.3);
    let c = course(&up, air(), FLIP);
    let far = c.try_predict(&entry(), FIRST, 0.0, 1.0).unwrap().range;
    let near = c.try_predict(&entry(), FIRST, core::f64::consts::FRAC_PI_2, 1.0).unwrap().range;
    for target in [0.9 * near, near + 0.3 * (far - near), near + 0.8 * (far - near), 1.1 * far] {
        for side in [1.0, -1.0] {
            let old = try_guidance(&entry(), &up, side, ENV, target, FLIP, &Plain).unwrap();
            assert_eq!(c.try_bank(&entry(), FIRST, side, target).unwrap().sigma, old, "{target} {side}");
        }
    }
    for (lift, body) in [("up", fixed(0.3)), ("down", fixed(-0.3))] {
        let c = course(&body, air(), FLIP);
        let ends = c.try_bank(&entry(), FIRST, 1.0, 0.0).unwrap().reach;
        let target = 0.5 * (ends[0] + ends[1]);
        let corridor = Corridor::try_new(&entry().r, &c.try_predict(&entry(), FIRST, 0.0, 1.0).unwrap().state.r).unwrap();
        for (version, side) in [(Version::First, 1.0), (Version::Second, 1.0), (Version::Second, -1.0)] {
            let m = Mission { onboard: c, truth: c, start: entry(), leg: FIRST, target, corridor, side, lateral: Lateral::Smith, version, steps: STEPS };
            let arrival = try_fly(&m, &mut |_| {}).unwrap();
            println!("lift {lift}, {version:?} {side}: range {:.1} m, crossrange {:.1} m, allowed {:.1} m", arrival.range_error, arrival.crossrange, arrival.allowed);
            // the first version is only held to the case it was checked with (lift down)
            if version == Version::Second || lift == "down" {
                assert!(arrival.range_error.abs() < arrival.allowed && arrival.crossrange.abs() < arrival.allowed, "{arrival:?}");
            }
        }
    }
}

/// Constant air, for the fall with a closed form.
struct Still;
impl EntryAir for Still {
    fn try_air(&self, _: f64) -> Result<AirState, InputError> {
        Ok(AirState { density: 1.0, speed_of_sound: 340.0, viscosity: 1.8e-5 })
    }
    fn try_cp_max(&self, _: f64, _: f64) -> Result<f64, InputError> {
        Err(InputError::OutOfDomain("speed"))
    }
}

#[test]
fn straight_fall_reaches_the_terminal_speed() {
    let a = Angles { first: 64.0, belly: 90.0, belly_below: 5.0 };
    let body = stores().body(150e3, &a, [false, false], 0.0);
    let r = Vector3::new(starship_core::env::earth::WGS84_A + 20_000.0, 0.0, 0.0);
    let c = Course { body: &body, air: &Still, env: Env3 { spin: 0.0, j2: 0.0 }, h_flip: 1_000.0 };
    let s = State3 { r, v: Vector3::new(-150.0, 0.0, 0.0) };
    let leg = body.leg_at_start(150.0 / 340.0);
    assert_eq!(leg, Leg { above: false, belly: true });
    let end = c.try_predict(&s, leg, 0.0, 0.1).unwrap();
    let speed = end.state.v.norm();
    let drag = body.try_aero(leg, 1_000.0, speed, &Still.try_air(0.0).unwrap(), &Still).unwrap();
    let g = starship_core::env::earth::EGM2008_GM / end.state.r.norm_squared();
    let wanted = (2.0 * body.mass * g / (drag.sref * drag.cd)).sqrt();
    assert!((speed / wanted - 1.0).abs() < 1e-3, "{speed} {wanted}");
}

#[test]
fn belly_table_is_read_as_the_python_tool_reads_it() {
    let s = stores();
    assert!(s.belly.try_slice(28.0).is_err());
    let a = Angles { first: 28.0, belly: 90.0, belly_below: 5.0 };
    let sea = air().try_air(20_000.0).unwrap();
    let low = Leg { above: false, belly: false };
    let mach4 = 4.0 * sea.speed_of_sound;
    assert_eq!(s.body(1e5, &a, [true, true], 0.0).try_aero(low, 20_000.0, mach4, &sea, air()).err(), Some(InputError::OutOfDomain("angle of attack")));
    assert!(s.belly.try_slice(90.0).unwrap().try_at(0.19, 1e7).is_err() && s.belly.try_slice(90.0).unwrap().try_at(5.01, 1e7).is_err());
    let points = json("reference/c136/lookup_points.json");
    let rows = points["rows"].as_array().unwrap();
    assert!(rows.len() >= 2_000);
    for r in rows {
        let n = |i: usize| r[i].as_f64().unwrap();
        let across = [1.5e5, 2e5, 2e6][r[2].as_u64().unwrap() as usize];
        let got = s.belly.try_slice(n(1)).unwrap().try_at(n(0), across).unwrap();
        for (i, x) in got.iter().enumerate() {
            assert!((x - n(i + 3)).abs() < 1e-9, "{r}: {got:?}");
        }
        let f = flags(n(0), n(1));
        assert_eq!((f.report_only, f.no_measurement), (r[9].as_bool().unwrap(), r[10].as_bool().unwrap()), "{r}");
    }
}

#[test]
fn angle_changes_at_the_same_place_and_only_once() {
    let body = stores().body(157e3, &Angles { first: 38.0, belly: 90.0, belly_below: 1.2 }, [true, false], 0.0);
    let c = course(&body, air(), FLIP);
    let change = |dt: f64| {
        let (mut s, mut leg) = (entry(), body.leg_at_start(25.0));
        let mut seen = Vec::new();
        for _ in 0..(4_000.0 / dt) as usize {
            let (n, then) = c.try_step(&s, leg, 1.0, dt).unwrap();
            if then != leg {
                seen.push((then, c.try_mach(&n).unwrap()));
            }
            (s, leg) = (n, then);
            if ellipsoid_height(&s.r) < FLIP {
                break;
            }
        }
        seen
    };
    let (coarse, fine) = (change(1.0), change(0.1));
    assert_eq!(coarse.iter().map(|x| x.0).collect::<Vec<_>>(), fine.iter().map(|x| x.0).collect::<Vec<_>>());
    assert_eq!(coarse.last().unwrap().0, Leg { above: false, belly: true });
    // the step that crosses is cut at the crossing itself, long or short
    let leg = Leg { above: false, belly: false };
    let still = State3 { r: entry().r.normalize() * (starship_core::env::earth::WGS84_A + 25_000.0), v: entry().v };
    let at = State3 { v: still.v * (1.2005 / c.try_mach(&still).unwrap()), ..still };
    for dt in [1.0, 0.1] {
        let (mut s, mut flown) = (at, 0.0);
        let mach = loop {
            let (n, then, part) = c.try_to_change(&s, leg, 1.0, dt).unwrap();
            flown += part;
            if then != leg {
                assert_eq!(then, Leg { above: false, belly: true });
                break c.try_mach(&n).unwrap();
            }
            assert!(flown < 5.0, "no change");
            s = n;
        };
        assert!((mach / 1.2 - 1.0).abs() < 1e-6, "{dt}: {mach}");
    }
    assert_eq!(body.leg_after(Leg { above: false, belly: true }, 1.5), Leg { above: false, belly: true });
    assert_eq!(body.leg_after(Leg { above: false, belly: true }, 6.0), Leg { above: true, belly: true });
    // back to the table above only from `BACK_ABOVE` on: one border for both ways
    // could be crossed back and forth for ever (review 2027-01-01-j, section 3)
    let side = |above: bool, mach: f64| body.leg_after(Leg { above, belly: true }, mach).above;
    assert!(side(true, 5.0) && !side(true, 4.999_999) && !side(false, 5.049_999) && side(false, BACK_ABOVE));
    assert_eq!(programmes().len(), 10);
}

/// A body whose leg changes whatever happens.
struct NeverSettled;

impl EntryBody for NeverSettled {
    fn try_aero(&self, _: Leg, _: f64, _: f64, _: &AirState, _: &dyn EntryAir) -> Result<Aero3, InputError> {
        Ok(fixed(0.0))
    }
    fn leg_after(&self, leg: Leg, _: f64) -> Leg {
        Leg { above: !leg.above, ..leg }
    }
}

#[test]
fn a_step_that_does_not_end_is_an_error() {
    let c = course(&NeverSettled, air(), FLIP);
    let leg = Leg { above: true, belly: true };
    let end = c.try_step(&entry(), leg, 0.0, 1.0);
    assert_eq!(end.unwrap_err(), InputError::NonFiniteResult("entry range: a step does not end"));
    assert!(c.try_predict(&entry(), leg, 0.0, 1.0).is_err() && c.try_after(&entry(), leg, 0.0, 5.0).is_err());
}

#[test]
fn every_table_brings_its_own_area() {
    let body = stores().body(157e3, &Angles { first: 64.0, belly: 90.0, belly_below: 5.0 }, [true, true], 0.0);
    let at = air().try_air(30_000.0).unwrap();
    for (leg, mach) in [(Leg { above: true, belly: false }, 6.0), (Leg { above: false, belly: true }, 4.0)] {
        let speed = mach * at.speed_of_sound;
        let a = body.try_aero(leg, 30_000.0, speed, &at, air()).unwrap();
        let [cn, ca] = body.try_coefficients(leg, 30_000.0, speed, &at, air()).unwrap();
        let area = a.sref * a.cl.hypot(a.cd) / cn.hypot(ca);
        assert!((area - 63.6).abs() < 0.05, "{mach}: {area}");
    }
    assert_eq!(World::load().combos[0].ship.aero.sref, val(&yaml("entry.yaml"), "vehicle", "reference_area"));
    assert_eq!(val(&yaml("entry.yaml"), "vehicle", "reference_area"), 468.0);
}

#[test]
fn cp_max_from_the_grid_is_the_direct_one() {
    let mut worst = 0.0f64;
    for i in 0..400u32 {
        let f = f64::from(i) / 400.0;
        let (h, v) = (30_000.0 + 90_000.0 * f, 1_700.0 + 5_800.0 * (f * 7.0).fract().max(f));
        let (grid, direct) = (air().try_cp_max(h, v).unwrap(), air().cp_directly(h, v).unwrap());
        worst = worst.max((grid / direct - 1.0).abs());
    }
    println!("largest difference {worst}");
    assert!(worst < 2e-3, "{worst}");
}

#[test]
fn cp_max_has_a_value_wherever_a_flight_goes() {
    let (mut seen, mut without) = (0, Vec::new());
    for h in (0..108).map(|k| f64::from(k) * 1_000.0) {
        for v in (0..135).map(|k| 1_300.0 + 50.0 * f64::from(k)) {
            let density = air().try_air(h).unwrap().density;
            if density * v * v < 5e6 {
                seen += 1;
                if air().try_cp_max(h, v).is_err() {
                    without.push(format!("{h} m, {v} m/s: {:?}", air().cp_directly(h, v)));
                }
            }
        }
    }
    println!("{seen} grid points, {} without a value", without.len());
    assert!(seen > 10_000 && without.is_empty(), "{} of {seen}:\n{}", without.len(), without.join("\n"));
}

/// Thin air has a value where the formula has none, dense air outside the data stays an
/// error. Measured: rho V^2 is under 0.2 Pa wherever a value is filled in. On the
/// 50 m x 9 m of the lightest Ship (93 t) that is 1/10,000 of its weight, so a wrong
/// value there could not matter. The last states are those at which flights of batch 5
/// ended on one machine (place method, section 14).
#[test]
fn cp_max_goes_on_into_thin_air_only() {
    let (mut filled, mut most) = (0, 0.0f64);
    for h in (0..150).map(|k| f64::from(k) * 1_000.0) {
        for v in (0..135).map(|k| 1_300.0 + 50.0 * f64::from(k)) {
            let pressure = air().try_air(h).unwrap().density * v * v;
            match (air().cp_directly(h, v), air().try_cp_max(h, v)) {
                (Err(_), Ok(cp)) => {
                    assert!((1.7..2.0).contains(&cp), "{h} {v}: {cp}");
                    (filled, most) = (filled + 1, most.max(pressure));
                }
                // also where only a neighbour is outside
                (_, Err(_)) => assert!(pressure > 1e6, "{h} {v}: thin air without a value"),
                (Ok(own), Ok(grid)) => assert!((grid / own - 1.0).abs() < 1e-12, "{h} {v}"),
            }
        }
    }
    println!("{filled} grid points filled in, rho V^2 at most {most} Pa");
    assert!(filled > 0 && most < 0.2, "{filled} {most}");
    for (h, v) in [(122_022.0, 3_908.0), (130_008.0, 5_492.0), (125_110.0, 4_584.0), (149_500.0, 7_400.0)] {
        let (a, cp) = (air().try_air(h).unwrap(), air().try_cp_max(h, v).unwrap());
        println!("{h} m, {v} m/s: Mach {:.2}, rho V^2 {:.3} Pa, cp_max {cp:.4}", v / a.speed_of_sound, a.density * v * v);
    }
}

#[test]
fn reversals_follow_the_paper() {
    // 90 km for 1 km allowed: 4 to the 3.25th power, so four, K = 90^(1/4)
    let r = Reversals::try_new(-90e3, 1e3, 4.0).unwrap();
    assert_eq!(r.left, 4);
    assert!((r.ratio(-90e3).unwrap() - 90f64.powf(0.25)).abs() < 1e-12);
    assert_eq!(Reversals::try_new(999.0, 1e3, 4.0).unwrap().left, 0);
    // K = 16^(1/2) = 4: 16 km against 3.9 km reverses, against 4.1 km not
    let two = Reversals { allowed: 1e3, left: 2 };
    assert_eq!(two.decide(16e3, -3.9e3), (true, Reversals { left: 1, ..two }));
    assert_eq!(two.decide(16e3, 4.1e3), (false, two));
    assert_eq!(two.decide(16e3, 0.0).0, true);
    assert_eq!(two.decide(0.0, 0.0).0, false);
    assert_eq!(Reversals { left: 0, ..two }.decide(16e3, 0.0), (false, Reversals { left: 0, ..two }));
    assert!(Reversals::try_new(f64::NAN, 1e3, 4.0).is_err() && Reversals::try_new(1.0, 0.0, 4.0).is_err() && Reversals::try_new(1.0, 1.0, 1.0).is_err());
}

/// Method, sections 11.2 and 11.4: every rule of the second version on lines
/// drawn by hand. Allowed 100 m, period 2 s.
#[test]
fn second_version_follows_its_rules() {
    let plan = |left: u32| Reversals { allowed: 100.0, left };
    // step 2: within the allowed crossrange one reversal stays; step 3: eq. 4 again
    assert_eq!(plan(3).try_plan_for(-99.0, 4.0).unwrap(), Some(plan(1)));
    assert_eq!(plan(0).try_plan_for(-99.0, 4.0).unwrap(), None);
    assert_eq!(plan(3).try_plan_for(-101.0, 4.0).unwrap(), Some(plan(3)));
    assert_eq!(plan(0).try_plan_for(1_700.0, 4.0).unwrap(), Some(plan(3)));
    assert_eq!(plan(0).try_plan_for(100.0, 4.0).unwrap(), Some(plan(1)));
    // the mirrored crossrange goes in a straight line from `a` to `b` in 2 s
    let moment = |left: u32, kept: f64, a: f64, b: f64| plan(left).try_moment(kept, 2.0, &|t| Ok(a + (b - a) * t / 2.0)).unwrap();
    let near = |got: Option<f64>, wanted: f64| assert!(got.is_some_and(|t| (t - wanted).abs() < 2e-3), "{got:?}, not {wanted}");
    // step 4 (a): past, and going away; not while it still comes nearer to 0
    assert_eq!(moment(3, -2_000.0, -1_000.0, -1_100.0), Some(0.0));
    assert_eq!(moment(1, -2_000.0, -1_000.0, -600.0), None);
    assert_eq!(moment(3, -2_000.0, -1_000.0, -900.0), None);
    // farther out than staying: no use
    assert_eq!(moment(3, -2_000.0, -2_100.0, -2_200.0), None);
    // step 4 (b): last one, already inside, going out on the other side
    assert_eq!(moment(1, -2_000.0, 90.0, 95.0), Some(0.0));
    assert_eq!(moment(1, -2_000.0, 110.0, 115.0), None);
    // ruling 107: within the allowed crossrange a reversal that is left brings it to 0,
    near(plan(3).try_plan_for(-98.0, 4.0).unwrap().unwrap().try_moment(-98.0, 2.0, &|t| Ok(300.0 - 200.0 * t)).unwrap(), 1.5);
    // and a small one is not changed for a larger one
    assert_eq!(moment(1, 3.0, 90.0, 95.0), None);
    // step 5, two left: K = 16^(1/2) = 4, so 1,600 against 400
    near(moment(2, -1_600.0, 1_000.0, 200.0), 1.5);
    assert_eq!(moment(2, -1_600.0, 399.0, 300.0), Some(0.0));
    assert_eq!(moment(2, -1_600.0, 1_000.0, 500.0), None);
    // what the first version jumped over: true at neither end, only in between
    assert_eq!(plan(2).decide(-1_600.0, 985.0).0 || plan(2).decide(-1_600.0, -1_184.0).0, false);
    near(moment(2, -1_600.0, 985.0, -1_184.0), 2.0 * (985.0 - 400.0) / (985.0 + 1_184.0));
    // the last one waits for 0
    near(moment(1, -1_600.0, 300.0, -100.0), 1.5);
    assert_eq!(moment(1, -1_600.0, 300.0, 150.0), None);
    assert_eq!(moment(1, -1_600.0, 0.0, -100.0), Some(0.0));
    assert_eq!(moment(0, -1_600.0, 300.0, -100.0), None);
}

/// Every reversal is listed once, also one exactly at the end of the 2 s
/// (ruling 107), and the banks before and after it fill the 2 s.
#[test]
fn every_reversal_is_in_the_list() {
    let dt = 2.0 / f64::from(STEPS);
    for turn in [0.0, 0.05, 3.0 * dt, 0.7313, 2.0 - 1e-3, 2.0] {
        let all: Vec<_> = pieces(STEPS, 10.0, Order { before: 0.4, turn: Some(turn) }).collect();
        assert_eq!(all.iter().filter(|p| p.turn != Turn::No).count(), 1, "{turn}");
        let before: f64 = all.iter().filter(|p| p.sigma > 0.0).map(|p| p.length).sum();
        assert!((before - turn).abs() < 1e-12 && (all.iter().map(|p| p.length).sum::<f64>() - 2.0).abs() < 1e-12, "{turn}: {before}");
        assert_eq!(all.last().unwrap().turn == Turn::AtEnd, turn == 2.0);
    }
    assert!(pieces(STEPS, 10.0, Order { before: 0.4, turn: None }).all(|p| p.turn == Turn::No && p.sigma == 0.4));
}
