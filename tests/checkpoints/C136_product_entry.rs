//! C136, the entry of the simulator (reviews 2027-01-02-g, section 4, and -h, section 3).
//! C136 is not ticked by this: batch 5 missed 24 of 501.
//! Pass, fixed before running:
//!  1. With a guidance that finds no command (number 192 without a fix from 81.4 to 21.3 km)
//!     `Stop` ends with the error; `KeepLast` flies on to the end with at least one cycle
//!     counted. Where it lands is not looked at.
//!  2. Counterexample to 1: an error in the first cycle ends the flight in both ways.
//!  3. The simulator's entry is number 1,680 of batch 5 from the data files, bit for bit, at
//!     the height of the flip, and no cycle kept the command of the one before; the batch
//!     flies with `Stop`, the simulator with `KeepLast`.
//!  4. Looking at it changes nothing: looked at every 16 ms, or never, it ends the same, bit
//!     for bit. Looked at where a point of the flight is, that point is shown.
//!  5. Between two points what is shown is the flight: within 1 m, 0.1 m/s and 0.05 deg (half
//!     of the last digit on the page) of one with ten times the steps.
//!  6. The hash of all its points is that of data/reference/entry_hash.txt, which the same
//!     flight has to reproduce in three browsers (C136_product_entry.e2e.ts);
//!     UPDATE_C136_ENTRY_HASH=1 writes it anew.
//!  7. The fix is missing from 33 to 187 s and there after that; the snapshot says so.

#[path = "../support/entry_aero.rs"]
#[allow(dead_code)]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
#[allow(dead_code)]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
#[allow(dead_code)]
mod entry_c50;
#[path = "../support/entry_closed_batch.rs"]
#[allow(dead_code)]
mod entry_closed_batch;
#[path = "../support/entry_closed_cases.rs"]
#[allow(dead_code)]
mod entry_closed_cases;
#[path = "../support/entry_closed_judge.rs"]
#[allow(dead_code)]
mod entry_closed_judge;
#[path = "../support/entry_closed_moment.rs"]
#[allow(dead_code)]
mod entry_closed_moment;
#[path = "../support/entry_closed_nav.rs"]
#[allow(dead_code)]
mod entry_closed_nav;
#[path = "../support/entry_closed_past.rs"]
#[allow(dead_code)]
mod entry_closed_past;
#[path = "../support/entry_closed_room.rs"]
#[allow(dead_code)]
mod entry_closed_room;
#[path = "../support/entry_given.rs"]
#[allow(dead_code)]
mod entry_given;
#[path = "../support/entry_given_cases.rs"]
#[allow(dead_code)]
mod entry_given_cases;
#[path = "../support/entry_given_flight.rs"]
#[allow(dead_code)]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
#[allow(dead_code)]
mod entry_given_moment;
#[path = "../support/rust_tables.rs"]
mod rust_tables;

use entry_closed_cases::{Case, ClosedWorld, Density, FILTER, FILTERED, MIDDLE, PLANNING};
use rust_tables::{grid, list, one};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::closed::flight::{Arrival, OnGuidanceError, Seen, Watch};
use starship_core::env::dispersion::Faired;
use starship_core::gnc::closed::air::{try_cp_max_of, TabledAir};
use starship_core::gnc::closed::nav::Outage;
use starship_core::gnc::closed::rules::{Draws, LAST};
use starship_core::gnc::entry_any_angle::Shape;
use starship_core::gnc::entry_body::BACK_ABOVE;
use starship_core::gnc::entry3d::{ellipsoid_height, State3};
use starship_core::gnc::closed::{GUIDANCE_PERIOD, STEPS};
use starship_core::mission::entry::{EntryFlight, NUMBER};
use starship_core::{Sim, CONFIG_BLOCK2, ENTRY_ENDED, ENTRY_FLYING, SNAPSHOT_LEN};
use std::sync::OnceLock;

fn world() -> &'static ClosedWorld {
    static WORLD: OnceLock<ClosedWorld> = OnceLock::new();
    WORLD.get_or_init(ClosedWorld::load)
}

/// More guidance periods than any entry takes.
const LONGEST: u32 = 5_000;

/// The arrival, and how many cycles flew the command of the one before.
fn try_flown(c: &Case, on_guidance_error: OnGuidanceError) -> Result<(Arrival, u32), InputError> {
    world().with_mission(&Case { on_guidance_error, ..c.clone() }, |m| {
        let mut draws = Draws::new(m.seed, false);
        let mut flight = m.try_load_flight()?;
        for _ in 0..LONGEST {
            if let (_, Some(end)) = m.try_next(&mut flight, &mut (), &mut draws, &m.sensors)? {
                return Ok((end, flight.kept()));
            }
        }
        Err(InputError::OutOfDomain("the entry does not end"))
    })?
}

fn without_a_command() -> Case {
    let [_, sixth] = entry_closed_batch::after_ruling_127(world());
    sixth.into_iter().find(|(set, c)| set == "new: no fix from 81.4 to 21.3 km" && c.number == 192).unwrap().1
}

#[test]
fn a_guidance_without_a_command_keeps_the_last_one_in_the_simulator_only() {
    let c = without_a_command();
    let stopped = try_flown(&c, OnGuidanceError::Stop).map(|x| x.1);
    let (end, kept) = try_flown(&c, OnGuidanceError::KeepLast).unwrap();
    println!("number 192: {stopped:?}; with the last command kept it ends after {:.1} s, kept in {kept} cycles", end.t);
    assert!(stopped.is_err() && kept > 0);
}

/// Number 1,680 of batch 5: the real coefficients in the middle of their ranges, 227 t
/// (126 t dry, 70 t left in the main tanks), 64 and then 62.5 deg, the product's programme
/// nearest to one angle all the way. Picked among the flights of the batch with such
/// coefficients because its target is within reach, which says nothing about the others.
const PRODUCT: usize = 1_680;

fn product() -> Case {
    let [fifth, _] = entry_closed_batch::after_ruling_127(world());
    fifth.into_iter().find(|(set, c)| set == "new: more of the product" && c.number == PRODUCT).unwrap().1
}

fn generated() -> String {
    let (w, c) = (world(), product());
    assert!(c.truth == MIDDLE && c.onboard == MIDDLE && c.errors == FILTERED && c.rules == LAST && c.planning == PLANNING && c.steps == STEPS);
    assert!(!c.base_pressure && c.fixed_drift.is_none() && c.shape == Shape::Fixed && c.density == Density::Nominal && c.back_above == BACK_ABOVE);
    let (e, t) = (&w.entries, &w.tables);
    let (machs, angles, belly) = t.belly.parts();
    let sky = entry_atm::atmospheres("flight10").0.cfg;
    let sw = sky.space_weather;
    assert!(sw.ap == [sw.ap[0]; 7]);
    let axis = |table: &CoeffTable| table.axes[0].clone();
    let bands: Vec<[f64; 6]> = t.bands.iter().map(|b| [b.from, b.to, b.ratio[0][0], b.ratio[0][1], b.ratio[1][0], b.ratio[1][1]]).collect();
    let air: Vec<[f64; 5]> = entry_given::equilibrium_air_rows().iter().map(|r| [r.temperature, r.log10_pressure, r.enthalpy, r.log10_density_over_pressure, r.log10_viscosity]).collect();
    let (g, a) = (w.unit.gyro, w.unit.accelerometer);
    let inertial = |x: starship_core::gnc::closed::nav::Axis| [x.rate, x.noise, x.quantum, x.full_scale, x.bias, x.bias_walk];
    [
        "// @generated by tests/checkpoints/C136_product_entry.rs (UPDATE_C136_ENTRY=1); do not edit by hand.\n//! Inputs of the entry in the simulator (C136), copied from data/. Not validated: `entry::LABEL`.\n\n".to_string(),
        format!("/// Number of the flight in batch 5 of C136.\npub const NUMBER: u32 = {PRODUCT};\n/// Its seed.\npub const SEED: u64 = {};\n", ClosedWorld::seed(&c)),
        one("MASS", "At the entry [kg]: data/reference/c136/cg_range.json, 126 t dry and 70 t in the main tanks; not published.", c.mass),
        list("PROGRAMME", "Angle of attack before and after the change [deg], and the Mach number of the change.", &[c.angles.first, c.angles.belly, c.angles.belly_below]),
        one("SIDE", "Side of the first bank.", c.side),
        one("ANGULAR_ACCELERATION", "Limit of the turns [deg/s²].", c.limit),
        one("FLIP_HEIGHT", "Where the entry ends, above the ellipsoid [m] (data/entry.yaml).", e.h_flip),
        grid("START", "Position [m] and Earth-relative velocity [m/s] at the entry interface, Earth-fixed (data/entry.yaml, Flight 10).", &[<[f64; 3]>::from(e.start.r), e.start.v.into()]),
        list("LANDING", "Direction of the landing point, Earth-fixed (data/entry.yaml).", e.landing.as_slice()),
        list("FILTER", "Time constant [s] and least load [m/s²] of the learning (NTRS 20250010732, table 3).", &[FILTER.time_constant, FILTER.threshold]),
        list("ACCELEROMETER_READING", "Quantum and full scale [m/s²] (data/sensors.yaml, analog).", &[w.sensors.reader.quantum, w.sensors.reader.full_scale]),
        list("GYRO", "Rate [Hz], noise, quantum, full scale, bias [rad/s] and walk of the bias (data/sensors.yaml, analog).", &inertial(g)),
        list("ACCELEROMETER", "The same of an accelerometer [m/s²].", &inertial(a)),
        list("FIX_AND_START", "1σ of a fix [m], of the position [m] and the speed [m/s] at the entry.", &[w.unit.fix, w.unit.position, w.unit.speed]),
        format!("/// Day of the year (YYDDD) and universal time [s] of Flight 10's entry.\npub const ENTRY_DAY: (i32, f64) = ({}, {:?});\n", sw.iyd, sw.sec),
        format!("/// F10.7 81-day mean, F10.7 and Ap (data/entry.yaml).\npub const SPACE_WEATHER: (f64, f64, f64) = ({:?}, {:?}, {:?});\n", sw.f107a, sw.f107, sw.ap[0]),
        list("SITE_DEG", "Site of the atmosphere model: latitude, longitude [deg].", &[sky.glat_deg, sky.glong_deg]),
        one("DIAMETER", "ship.diameter [m].", t.diameter),
        list("AREAS", "Reference areas above and below Mach 5 [m²].", &t.areas),
        list("FAST_ANGLE", "Above Mach 5 (data/models/ship_body_newtonian.json, simulated): angle of attack [deg].", &axis(&t.fast[0])),
        list("FAST_NORMAL", "C_N for C_p,max = 1.", &t.fast[0].values),
        list("FAST_AXIAL", "C_A for C_p,max = 1.", &t.fast[1].values),
        grid("BANDS", "From, to [deg], calculated ÷ measured of C_N (least, most) and of C_A.", &bands),
        list("AXIAL_MACH", "Saturn V forebody axial force (analog, data/reference/aero/saturn_v_forebody_caf.yaml): Mach number.", &axis(&t.axial_at_zero)),
        list("AXIAL_COEFFICIENT", "Axial force coefficient.", &t.axial_at_zero.values),
        list("BELLY_MACH", "Below Mach 5 (data/reference/c107/belly/body/starship_range.json, analog): Mach number.", machs),
        list("BELLY_ANGLE", "Angle of attack [deg].", angles),
        grid("BELLY_SLOW", "C_N, centre of pressure, C_A, least and most each; crossflow Reynolds number below 2e5; rows by Mach number, then angle.", &belly[0]),
        grid("BELLY_BETWEEN", "The same from 2e5 to 2e6.", &belly[1]),
        grid("BELLY_FAST", "The same above 2e6.", &belly[2]),
        grid("EQUILIBRIUM_AIR", "data/reference/c76/equilibrium_air.csv: temperature [K], log10 of the pressure [Pa], enthalpy [J/kg], log10(density/pressure), log10 of the viscosity.", &air),
    ]
    .concat()
}

#[test]
fn the_inputs_of_the_simulator_are_what_the_data_give_today() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/mission/entry_tables.rs");
    let text = generated();
    if std::env::var("UPDATE_C136_ENTRY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert!(std::fs::read_to_string(path).unwrap_or_default() == text, "entry_tables.rs is out of date (UPDATE_C136_ENTRY=1)");
}

type Bits = ([u64; 6], u64);

fn bits(s: &State3, t: f64) -> Bits {
    (std::array::from_fn(|i| if i < 3 { s.r[i] } else { s.v[i - 3] }.to_bits()), t.to_bits())
}

/// How far what is shown lies from the flight with small steps: height [m], speed [m/s],
/// bank and angle of attack [rad].
#[derive(Default)]
struct Apart([f64; 4]);

/// Small steps in a guidance period for each of the flight's.
const FINER: u32 = 10;

struct Fine<'a> {
    entry: &'a mut EntryFlight,
    apart: Apart,
}

impl Watch for Fine<'_> {
    fn seen(&mut self, s: &Seen) {
        self.entry.try_fly_to(s.t).unwrap();
        let shown = self.entry.try_shown(s.t).unwrap();
        let real = [ellipsoid_height(&s.state.r), s.state.v.norm(), s.angles.bank.angle + s.error.bank, (s.angles.alpha.angle + s.error.alpha).to_radians()];
        let now = [shown.height, shown.speed, shown.bank, shown.alpha];
        for i in 0..4 {
            self.apart.0[i] = self.apart.0[i].max((now[i] - real[i]).abs());
        }
    }
}

/// Number 1,680 as the batch flies it, next to the simulator's entry looked at all the time.
fn from_the_data() -> (Bits, Bits, u32, Apart) {
    let mut entry = EntryFlight::try_new().unwrap();
    world().with_mission(&product(), |m| {
        let mut draws = Draws::new(m.seed, false);
        let mut flight = m.try_load_flight().unwrap();
        let mut fine = Fine { entry: &mut entry, apart: Apart::default() };
        for k in 0..LONGEST {
            let mut before = flight.ship.clone();
            before.reversals.reserve(1); // a copy has no room of its own
            let (given, end) = m.try_next(&mut flight, &mut (), &mut draws, &m.sensors).unwrap();
            m.try_cycle(&mut before, f64::from(k) * GUIDANCE_PERIOD, &given, FINER * STEPS, None, &mut fine).unwrap();
            if let Some(a) = end {
                fine.entry.try_fly_to(a.t + 1.0).unwrap();
                let (s, t) = fine.entry.end().unwrap();
                return (bits(&a.state, a.t), bits(&s, t), fine.entry.kept(), fine.apart);
            }
            let t = f64::from(k + 1) * GUIDANCE_PERIOD;
            let shown = fine.entry.try_shown(t).unwrap();
            assert!(shown.t == t && shown.height == ellipsoid_height(&flight.ship.s.r) && shown.speed == flight.ship.s.v.norm(), "{t} s: a point of the flight is not shown as it is");
        }
        panic!("the entry does not end");
    })
    .unwrap()
}

fn never_looked_at() -> Bits {
    let mut entry = EntryFlight::try_new().unwrap();
    entry.try_fly_to(1e6).unwrap();
    let (s, t) = entry.end().unwrap();
    bits(&s, t)
}

/// Steps of 1 ms between two snapshots, as the page takes them.
const LOOK_EVERY: u32 = 16;
/// Fields of the snapshot (layout v5).
const PHASE: usize = 4;
const TIME: usize = 5;
const HEIGHT: usize = 14;
const FIX: usize = 26;
const KEPT: usize = 27;

fn golden(hash: u64) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/entry_hash.txt");
    let line = format!("{PRODUCT} {hash:016x}\n");
    if std::env::var("UPDATE_C136_ENTRY_HASH").is_ok() {
        std::fs::write(path, &line).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), line, "the entry is another one than before");
}

fn through_the_simulator() -> Bits {
    let mut sim = Sim::new();
    sim.try_load_entry().unwrap();
    let mut out = [0.0; SNAPSHOT_LEN];
    loop {
        sim.try_step(LOOK_EVERY).unwrap();
        sim.try_snapshot_into(&mut out).unwrap();
        let blind = (33.0..187.0).contains(&out[TIME]);
        assert_eq!(out[FIX], f64::from(u8::from(!blind)), "{} s", out[TIME]);
        assert_eq!(out[KEPT], 0.0);
        if out[PHASE] == f64::from(ENTRY_ENDED) {
            break;
        }
        assert_eq!(out[PHASE], f64::from(ENTRY_FLYING));
    }
    let (s, t) = sim.entry().unwrap().end().unwrap();
    golden(sim.entry_hash());
    assert!(out[HEIGHT] == ellipsoid_height(&s.r) && out[TIME] == t);
    sim.try_step(1_000).unwrap();
    let mut later = [0.0; SNAPSHOT_LEN];
    sim.try_snapshot_into(&mut later).unwrap();
    assert!(later[PHASE..].iter().zip(&out[PHASE..]).all(|(a, b)| a.to_bits() == b.to_bits()), "after its end the entry stays where it is");
    bits(&s, t)
}

#[test]
fn the_simulator_flies_number_1680_of_batch_5_and_looking_changes_nothing() {
    assert_eq!(NUMBER as usize, PRODUCT);
    let ((batch, own, kept, apart), alone, sim) = std::thread::scope(|scope| {
        let [alone, sim] = [never_looked_at as fn() -> Bits, through_the_simulator].map(|f| scope.spawn(f));
        (from_the_data(), alone.join().unwrap(), sim.join().unwrap())
    });
    let [height, speed, bank, alpha] = apart.0;
    println!("ends after {:.1} s; shown against {FINER} times the steps: {height:.1e} m, {speed:.1e} m/s, bank {:.1e} deg, angle of attack {:.1e} deg", f64::from_bits(batch.1), bank.to_degrees(), alpha.to_degrees());
    assert_eq!(own, batch, "not the flight of the batch");
    assert_eq!((alone, sim), (batch, batch), "looking at it changes the flight");
    assert_eq!(kept, 0);
    assert!(height < 1.0 && speed < 0.1 && bank.max(alpha).to_degrees() < 0.05, "{height} m, {speed} m/s, {bank} rad, {alpha} rad");
}

#[test]
fn the_entry_is_refused_for_block_2_and_leaves_with_another_configuration() {
    let mut sim = Sim::new();
    assert!(sim.set_config(CONFIG_BLOCK2) && sim.try_load_entry().is_err() && sim.entry().is_none());
}

#[test]
fn an_error_in_the_first_cycle_ends_the_flight_in_both_ways() {
    for on_guidance_error in [OnGuidanceError::Stop, OnGuidanceError::KeepLast] {
        let c = Case { on_guidance_error, ..product() };
        world().with_mission(&c, |m| {
            let broken = starship_core::gnc::entry_estimate::Filter { time_constant: f64::NAN, ..m.filter };
            let m = &starship_core::gnc::closed::flight::Mission { filter: broken, reserve: None, ..*m };
            let mut flight = m.try_load_flight().unwrap();
            let first = m.try_next(&mut flight, &mut (), &mut Draws::new(m.seed, false), &m.sensors);
            assert!(first.is_err() && flight.kept() == 0, "{on_guidance_error:?}");
        }).unwrap();
    }
}

/// C113 for what became public with the simulator's entry.
#[test]
fn numbers_that_are_none_are_refused() {
    let gas = starship_core::thermo::attachment_line::EquilibriumAir::try_new(&entry_given::equilibrium_air_rows()).unwrap();
    let thin = Faired { temperature: 220.0, density: 1e-4, weight: 1.0 };
    assert!(try_cp_max_of(&gas, &thin, 5_000.0).is_ok());
    for outage in [Outage::Eft1, Outage::Never, Outage::RamC] {
        assert!(outage.try_available(100.0, 5e4).is_ok());
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for air in [Faired { density: bad, ..thin }, Faired { temperature: bad, ..thin }] {
            assert!(try_cp_max_of(&gas, &air, 5_000.0).is_err(), "{air:?}");
        }
        assert!(try_cp_max_of(&gas, &thin, bad).is_err());
        assert!(TabledAir::try_new(&gas, &|_| Ok(Faired { density: bad, ..thin })).is_err());
        assert!(TabledAir::try_new(&gas, &|_| Ok(Faired { temperature: bad, ..thin })).is_err());
        for outage in [Outage::Eft1, Outage::Never, Outage::RamC] {
            assert!(outage.try_available(bad, 5e4).is_err() && outage.try_available(100.0, bad).is_err(), "{outage:?} {bad}");
        }
    }
}
