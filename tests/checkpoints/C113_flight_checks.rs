//! C113 — illegal inputs to the Ship's body of the entry (`gnc::entry_body`,
//! `aero::belly_range`) and to the search for a bank angle (`gnc::entry_range`).
//!
//! Pass (fixed before the first run), as in C113_input_checks.rs: every number
//! of the list is replaced in turn by NaN, ±∞, 0, −1, −10³⁰⁰ and 10³⁰⁰ and
//! the body is built and used:
//!   - NaN and ±∞ must return Err; 0 where the number must be > 0; −1 and
//!     −10³⁰⁰ where it must be ≥ 0;
//!   - everything else returns Err or gives finite numbers only; never a panic.
//! NOT covered: the values inside the tables of coefficients, which are checked
//! where the files are read.
//! All numbers are test inputs; the body is made up.

#[path = "../support/bad_inputs.rs"]
mod bad_inputs;

use bad_inputs::{scan, Dom::{Any, NonNeg, Pos}, Number};
use starship_core::aero::belly_range::{BellyRange, Row};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::entry_body::{Attitude, RangedBody};
use starship_core::gnc::entry_range::{try_search_bank, AirState, EntryAir, EntryBody, Leg};

/// A table that is the same everywhere.
fn constant(x: f64) -> CoeffTable {
    CoeffTable::new(vec![vec![0.0, 1.0e3]], vec![x, x])
}

/// The body in one state of the air.
#[derive(Clone)]
struct Belly {
    body: RangedBody,
    h: f64,
    speed: f64,
    at: AirState,
    leg: Leg,
}

struct TestAir;

impl EntryAir for TestAir {
    fn try_air(&self, _: f64) -> Result<AirState, InputError> {
        Err(InputError::OutOfDomain("not used"))
    }
    fn try_cp_max(&self, _: f64, _: f64) -> Result<f64, InputError> {
        Ok(1.8)
    }
}

fn belly(above: bool) -> Belly {
    let rows = || -> Vec<Row> { (0..4).map(|k| Row::from(std::array::from_fn(|i| 0.5 + 0.1 * (i + k) as f64))).collect() };
    let table = BellyRange::try_new(vec![0.1, 5.0], vec![60.0, 90.0], [rows(), rows(), rows()]).unwrap();
    let attitude = |alpha: f64| Attitude { alpha, fast: [1.0, 0.3], slow: Some(table.try_slice(alpha).unwrap()) };
    let body = RangedBody {
        mass: 1.5e5, diameter: 9.0, areas: [468.0, 63.6], attitudes: [attitude(62.5), attitude(85.0)], belly_below: 1.2, upper: [false, true], axial_at_zero: constant(0.2), base_pressure: 0.1,
    };
    let speed = if above { 3000.0 } else { 400.0 };
    Belly { body, h: 40e3, speed, at: AirState { density: 0.01, speed_of_sound: 300.0, viscosity: 1.6e-5 }, leg: Leg { above, belly: false } }
}

fn coefficients(b: &Belly) -> Result<Vec<f64>, InputError> {
    let a = b.body.try_aero(b.leg, b.h, b.speed, &b.at, &TestAir)?;
    Ok([a.mass, a.sref, a.cl, a.cd].into_iter().chain(b.body.try_coefficients(b.leg, b.h, b.speed, &b.at, &TestAir)?).collect())
}

#[test]
fn body_of_the_entry_refuses_illegal_numbers() {
    let both: &[Number<Belly>] = &[
        ("mass", Pos, |b| &mut b.body.mass),
        ("diameter", Pos, |b| &mut b.body.diameter),
        ("alpha", Any, |b| &mut b.body.attitudes[0].alpha),
        ("base_pressure", Any, |b| &mut b.body.base_pressure),
        ("h", Any, |b| &mut b.h),
        ("speed", Pos, |b| &mut b.speed),
        ("density", NonNeg, |b| &mut b.at.density),
        ("speed_of_sound", Pos, |b| &mut b.at.speed_of_sound),
        ("viscosity", Pos, |b| &mut b.at.viscosity),
    ];
    let fast: &[Number<Belly>] = &[("fast C_N", Any, |b| &mut b.body.attitudes[0].fast[0]), ("fast C_A", Any, |b| &mut b.body.attitudes[0].fast[1]), ("area above", Pos, |b| &mut b.body.areas[0])];
    let slow: &[Number<Belly>] = &[("area below", Pos, |b| &mut b.body.areas[1])];
    let row: &[Number<Belly>] = &[("speed", Pos, |b| &mut b.speed), ("density", NonNeg, |b| &mut b.at.density), ("viscosity", Pos, |b| &mut b.at.viscosity), ("speed_of_sound", Pos, |b| &mut b.at.speed_of_sound)];
    let failures = [
        scan(&belly(true), &[both, fast].concat(), coefficients),
        scan(&belly(false), &[both, slow].concat(), coefficients),
        scan(&belly(false), row, |b| b.body.try_belly_row(b.leg, b.speed, &b.at).map(|r| r.to_vec())),
    ]
    .concat();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // no table at this angle
    let mut b = belly(false);
    b.body.attitudes[0].slow = None;
    assert!(coefficients(&b).is_err());
}

#[test]
fn tables_and_searches_refuse_illegal_numbers() {
    // 1000 m · cos(bank)
    let search = |side: f64, target: f64| try_search_bank(side, target, &|b| Ok(1000.0 * b.cos()));
    assert!((search(-1.0, 500.0).unwrap().sigma + 60.0f64.to_radians()).abs() < 1e-9);
    let rows = |x: f64| vec![Row::from(std::array::from_fn(|_| x)); 4];
    let table = |x: f64, mach: f64, alpha: f64| BellyRange::try_new(vec![mach, 5.0], vec![alpha, 90.0], [rows(x), rows(0.5), rows(0.5)]);
    let belly = table(0.5, 0.1, 60.0).unwrap();
    let slice = belly.try_slice(70.0).unwrap();
    assert!(belly.try_at(70.0, 1.0, 1e6).is_ok() && slice.try_at(1.0, 1e6).is_ok());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(search(1.0, bad).is_err() && search(bad, 500.0).is_err(), "try_search_bank {bad}");
        assert!(try_search_bank(1.0, 500.0, &|b| Ok(if b == 0.0 { bad } else { 0.0 })).is_err(), "a predicted range of {bad}");
        assert!(table(bad, 0.1, 60.0).is_err() && table(0.5, bad, 60.0).is_err() && table(0.5, 0.1, bad).is_err());
        assert!(belly.try_at(bad, 1.0, 1e6).is_err() && belly.try_at(70.0, bad, 1e6).is_err() && belly.try_at(70.0, 1.0, bad).is_err());
        assert!(slice.try_at(bad, 1e6).is_err() && slice.try_at(1.0, bad).is_err());
    }
}
