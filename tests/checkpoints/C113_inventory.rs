//! C113 part 5b — an inventory of every public function (ruling 124 §2 and
//! docs/reviews/test-review-2026-12-28-b-pr183-c136-tool.md §2).
//!
//! Pass (fixed before running):
//!  1. Every `pub fn` in core/src that takes a number is called in a test file
//!     that feeds NaN, or stands in `EXCEPTIONS` with a reason.
//!  2. A public function with a checked version `try_*` in the same file is
//!     unchecked, whatever calls it: it must stand in `EXCEPTIONS`.
//!  3. When several files or types have a function of the same name, a call by
//!     name proves nothing: each stands in `SAME_NAME` with the test file and
//!     the text of a call that can only be this function.
//!  4. An entry of either table that is no longer needed fails too.
//!  5. Exceptions are only "bad in, visibly bad out": NaN, None or a panic.
//!  6. Counter-examples: made-up sources with an unchecked `step` are caught.
//!
//! The inventory proves that a function is reached from such a file, not that
//! each argument is. All numbers below are test inputs, not physical claims.

use nalgebra::Vector3;
use starship_core::aero::table::CoeffTable;
use starship_core::bench::PoweredStep;
use starship_core::env::dispersion::{CvRow, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::{sounding, us1976};
use starship_core::faults::sensor::{Fault, FaultKind, SensorFaults};
use starship_core::gnc::entry_room::{Pile, Short};
use starship_core::fluid::npsh::RequiredNpsh;
use starship_core::gnc::ekf::{InsCov, InsEkf, InsNoise};
use starship_core::gnc::entry3d::{deriv, ellipsoid_height, track_length, Aero3, Env3, State3};
use starship_core::math;
use starship_core::nozzle_flow::separation;
use starship_core::physics::structure::BendingMode;
use starship_core::sensors::{BiasedSensor, Sensor, SensorSpec};
use starship_core::thermo::attachment_line::{AirRow, EquilibriumAir};
use starship_core::thermo::saturation::{Ancillary, DensityForm, Term};
use starship_core::thermo::stagnation::swept_edge_enthalpy;
use starship_core::vehicle::staging::hot_staging_running;
use starship_core::Sim;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};

#[path = "../support/entry_atm.rs"]
mod entry_atm;

const NAN: f64 = f64::NAN;
const NOT_FINITE: [f64; 3] = [NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Public functions that are not checked: (file, name, why). The name `*`
/// covers every function with a checked version in the file.
const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("aero/table.rs", "CoeffTable::eval", "a coordinate that is not a number gives NaN or None, a wrong count panics"),
    ("bench.rs", "CoastStep::run", "the page's name of try_run: takes a count only, throws what try_run refuses"),
    ("bench.rs", "PoweredStep::run", "the page's name of try_run: takes a count only, throws what try_run refuses"),
    ("determinism.rs", "determinism_hash", "takes a seed and a count only, panics on what the checked version refuses"),
    ("env/us1976.rs", "at_geometric", "a height that is not a number gives None or NaN"),
    ("fluid/settling.rs", "SettlingLog::record", "takes a verdict of try_burn_settling, no number of the caller's"),
    ("gnc/closed/reserve.rs", "Reserve::passed", "says where a point of a flight lies, whose numbers the prediction has checked; gives yes or no"),
    ("lib.rs", "Sim::load_ascent", "the page's name of try_load_ascent, throws what that refuses"),
    ("lib.rs", "Sim::snapshot_into", "the page's name of try_snapshot_into; fills a buffer, reads no number"),
    ("lib.rs", "Sim::step", "the page's name of try_step: takes a count only, throws what try_step refuses"),
    ("math.rs", "*", "elementary functions: NaN in, NaN out"),
    ("raptor/l1.rs", "with_opb_tables", "swaps whole gas tables for one report (C45); the solve inside it is checked"),
    ("raptor/l1.rs", "with_fpb_tables", "swaps whole gas tables for one test (C75); the solve inside it is checked"),
    ("vehicle/staging.rs", "hot_staging_running", "more engines than there are panics"),
];

/// Functions that share their name with another: (file, name, test file that
/// feeds it bad input, text of a call there).
const SAME_NAME: &[(&str, &str, &str, &str)] = &[
    ("aero/stack.rs", "StackAero::try_eval", "C111_stack_aero.rs", "stack.try_eval(f64::INFINITY"),
    ("gnc/attitude.rs", "Actuator::try_step", "C111_attitude_law.rs", "FAST.try_step(&s, f64::NAN"),
    ("gnc/command_limit.rs", "CommandLimits::try_next", "C111_command_limit.rs", "LIMITS.try_next(&still, &bad, DT)"),
    ("gnc/rate_limit.rs", "Compensation::try_next", "C111_rate_limit.rs", "SAAB.try_next(&Limited::default(), bad, DT)"),
    ("mission/attitude_flight.rs", "AttitudeFlight::try_new", "C113_flight_checks.rs", "AttitudeFlight::try_new(c.setup.clone(), c.propellant)"),
    ("mission/attitude_flight.rs", "GustShape::try_at", "C113_flight_checks.rs", "gust.try_at(bad)"),
    ("mission/booster.rs", "ShipStart::try_guidance", "C112_booster_flight.rs", "ship.try_guidance(r, v, bad)"),
    ("aero/body_table.rs", "BodyTable::try_new", "C107_body_table.rs", "BodyTable::try_new(&[0.0, 1.0], &[s.rows[0], bad]"),
    ("aero/body_table.rs", "BodyTable::try_at", "C107_body_table.rs", "t.try_at(f64::NAN)"),
    ("aero/body_table.rs", "BodyTable::try_loads", "C107_body_table.rs", "t.try_loads(&V3::new(f64::INFINITY"),
    ("aero/flapped_body.rs", "Revolution::try_new", "C107_panel_checks.rs", "Revolution::try_new("),
    ("aero/flapped_body.rs", "try_loads", "C113_visible_failures.rs", "flapped_body::try_loads(&panel, &[], &v3(a, 0)"),
    ("aero/newtonian.rs", "try_force_over_q", "C113_engine_checks.rs", "newtonian::try_force_over_q("),
    ("aero/rarefied.rs", "try_force_over_q", "C113_engine_checks.rs", "rarefied::try_force_over_q("),
    ("aero/table.rs", "CoeffTable::try_eval", "C113_visible_failures.rs", "coefficients.try_eval(&[a[0], a[1]])"),
    ("aero/table.rs", "CoeffTable::new", "C113_inventory.rs", "CoeffTable::new(vec![vec![0.0, NAN]]"),
    ("bench.rs", "PoweredStep::new", "C113_inventory.rs", "PoweredStep::new(&a)"),
    ("env/dispersion.rs", "NominalAtmosphere::try_at", "C113_inventory.rs", "nominal.try_at(bad)"),
    ("env/dispersion.rs", "TrueAtmosphere::try_at", "C113_inventory.rs", "truth(1.0).try_at(bad)"),
    ("env/flight.rs", "FlightEnvironment::try_new", "C105_flight_environment.rs", "FlightEnvironment::try_new("),
    ("env/flight.rs", "FlightEnvironment::try_at", "C105_flight_environment.rs", "env.try_at(f64::INFINITY)"),
    ("env/gravity.rs", "try_accel", "C113_engine_checks.rs", "gravity::try_accel("),
    ("env/wind.rs", "DrydenGenerator::try_step", "C105_wind_turbulence.rs", "g.try_step(&p, f64::NAN, 0.1)"),
    ("faults/sensor.rs", "SensorFaults::try_new", "C113_inventory.rs", "SensorFaults::try_new(vec![Fault { kind: FaultKind::Drift { rate: bad }"),
    ("fluid/npsh.rs", "RequiredNpsh::try_new", "C113_inventory.rs", "RequiredNpsh::try_new(bad, points(3.0))"),
    ("fluid/npsh.rs", "RequiredNpsh::try_at", "C113_inventory.rs", "npsh.try_at(bad, 90.0)"),
    ("fluid/settling.rs", "SettlingMonitor::try_new", "C113_input_checks.rs", "SettlingMonitor::try_new(a[0], a[1]"),
    ("fluid/settling.rs", "SettlingMonitor::try_update", "C113_input_checks.rs", "Settling::Unsettled).unwrap().try_update(a[0])"),
    ("fluid/slosh.rs", "SloshPendulum::try_step", "C113_input_checks.rs", "p.try_step(a[4], a[5], a[6])"),
    ("fluid/waterhammer.rs", "try_run", "C134_waterhammer.rs", "try_run(&line, &Transient { p_reservoir: f64::NAN"),
    ("aero/belly_range.rs", "BellyRange::try_at", "C113_flight_checks.rs", "belly.try_at(bad, 1.0, 1e6)"),
    ("aero/belly_range.rs", "BellyRange::try_new", "C113_flight_checks.rs", "BellyRange::try_new(vec![mach, 5.0]"),
    ("aero/belly_range.rs", "BellySlice::try_at", "C113_flight_checks.rs", "slice.try_at(bad, 1e6)"),
    ("gnc/closed/flight.rs", "T::try_next", "C136_closed_loop.rs", "m.try_next(&mut flight, &mut (), &mut Draws::new(m.seed, false), &m.sensors).is_err()"),
    ("gnc/closed/nav.rs", "Navigator::try_new", "C136_closed_loop.rs", "Navigator::try_new(n, &knot, 1).is_err()"),
    ("gnc/closed/reserve.rs", "try_bank", "C136_closed_loop.rs", "reserve::try_bank(bad, reserve::GRID"),
    ("gnc/closed/trim.rs", "Log::with", "C136_closed_loop.rs", "trim::Log::default().with(bad)"),
    ("gnc/entry_estimate.rs", "Learned::with", "C136_closed_loop.rs", "Learned::NONE.with(true, wrong)"),
    ("gnc/entry_range.rs", "Course::try_bank", "C113_input_checks.rs", "c.try_bank(s, LEG, a[13], a[14])"),
    ("gnc/entry_any_angle.rs", "AnyAngle::try_coefficients", "C136_closed_loop.rs", "body.try_coefficients(false, alpha, height, v"),
    ("gnc/entry_any_angle.rs", "AnyAngle::try_read", "C136_closed_loop.rs", "body.try_read(reading, above, bad"),
    ("gnc/entry_body.rs", "RangedBody::try_coefficients", "C113_flight_checks.rs", "b.body.try_coefficients(b.leg"),
    ("gnc/entry_estimate.rs", "Reader::try_read", "C136_closed_loop.rs", "reader.try_read([bad, 0.0]"),
    ("gnc/entry_range.rs", "Corridor::try_new", "C113_input_checks.rs", "Corridor::try_new(&v3(a, 0)"),
    ("gnc/entry_range.rs", "Course::try_predict", "C113_input_checks.rs", "c.try_predict(s, LEG"),
    ("gnc/entry_range.rs", "Course::try_step", "C113_input_checks.rs", "c.try_step(s, LEG"),
    ("gnc/entry_range.rs", "Reversals::try_new", "C113_input_checks.rs", "Reversals::try_new(a[0]"),
    ("gnc/entry_turn.rs", "Turn::at", "C136_closed_loop.rs", "turn.at(f64::NAN)"),
    ("gnc/entry_turn.rs", "Turn::try_new", "C136_closed_loop.rs", "Turn::try_new(rest(f64::NAN)"),
    ("physics/contact_geometry.rs", "Divert::at", "C113_visible_failures.rs", "divert.at(a[0])"),
    ("gnc/ascent.rs", "try_predict", "C113_input_checks.rs", "ascent::try_predict(&ascent_state(a)"),
    ("gnc/ekf.rs", "Ekf::try_predict", "C113_input_checks.rs", "f.try_predict(&v3(a, 8), a[11])"),
    ("gnc/ekf.rs", "InsEkf::try_predict", "C113_inventory.rs", "filter(r).try_predict("),
    ("gnc/entry.rs", "try_step", "C113_input_checks.rs", "entry::try_step(&entry_state(a)"),
    ("gnc/entry.rs", "try_loads", "C113_input_checks.rs", "entry::try_loads(&entry_state(a)"),
    ("gnc/entry.rs", "try_predict", "C113_input_checks.rs", "entry::try_predict(&entry_state(a)"),
    ("gnc/entry.rs", "try_guidance", "C113_input_checks.rs", "entry::try_guidance(&entry_state(a)"),
    ("gnc/entry3d.rs", "try_step", "C113_input_checks.rs", "entry3d::try_step(&s3(a)"),
    ("gnc/entry3d.rs", "try_predict", "C113_input_checks.rs", "entry3d::try_predict(&s3(a)"),
    ("gnc/entry3d.rs", "try_guidance", "C113_input_checks.rs", "entry3d::try_guidance(&s3(a)"),
    ("gnc/entry_room.rs", "Short::try_push", "C113_inventory.rs", "short.try_push(f64::NAN)"),
    ("gnc/entry_room.rs", "Pile::try_push", "C113_inventory.rs", "pile.try_push(f64::NAN)"),
    ("gnc/margins.rs", "LoopTf::try_new", "C113_visible_failures.rs", "LoopTf::try_new(a[0], raw(a).zeros"),
    ("gnc/margins.rs", "LoopTf::eval", "C113_visible_failures.rs", "loop_tf.eval(bad)"),
    ("mission/ascent.rs", "Ascent::new", "C112_ascent_step.rs", "Ascent::new(a.air.clone(), a.stage.clone(), f64::NAN)"),
    ("mission/ascent.rs", "Ascent::try_step", "C112_ascent_step.rs", "a.try_step(f64::NAN"),
    ("mission/booster.rs", "BoosterFlight::try_new", "C112_booster_flight.rs", "BoosterFlight::try_new("),
    ("mission/ship.rs", "ShipFlight::try_new", "C138_ship_ascent.rs", "ShipFlight::try_new(a, s, dry, p, t, dt)"),
    ("nozzle_flow/separation.rs", "try_area_ratio", "C113_inventory.rs", "separation::try_area_ratio(bad, 1.2)"),
    ("physics/contact_geometry.rs", "StickState::try_new", "C113_visible_failures.rs", "StickState::try_new(body(a)"),
    ("physics/rigid_body.rs", "BodyState::try_new", "C113_input_checks.rs", "BodyState::try_new(v3(a, 0), v3(a, 3), a[6])"),
    ("physics/rigid_body.rs", "VaryingInertia::try_new", "C113_input_checks.rs", "VaryingInertia::try_new(diagonal(a, 0), diagonal(a, 3))"),
    ("physics/structure.rs", "BendingMode::try_new", "C106_structure.rs", "BendingMode::try_new(6.0, 0.01, f64::NAN)"),
    ("physics/structure.rs", "BendingMode::try_accel", "C113_inventory.rs", "mode.try_accel(bad, 0.1, 1.0)"),
    ("raptor/l0.rs", "L0Table::eval", "C113_engine_checks.rs", "l0().eval(NAN, 0.0)"),
    ("raptor/nozzle.rs", "try_area_ratio", "C113_engine_checks.rs", "nozzle::try_area_ratio(a[0], a[1])"),
    ("sensors.rs", "Sensor::try_new", "c113_thermo_sensor_vehicle_tests.rs", "Sensor::try_new(spec(a), SEED)"),
    ("sensors.rs", "Sensor::try_measure", "c113_thermo_sensor_vehicle_tests.rs", "sensor_with(a).try_measure(a[6])"),
    ("sensors.rs", "Sensor::try_update", "c113_thermo_sensor_vehicle_tests.rs", "sensor_with(a).try_update(a[6], a[7])"),
    ("sensors.rs", "BiasedSensor::try_new", "C113_inventory.rs", "BiasedSensor::try_new(inner(), bias0, bias_rw, 1)"),
    ("sensors.rs", "BiasedSensor::try_measure", "C113_inventory.rs", "biased(0.1, 0.01).unwrap().try_measure(bad, 0.01)"),
    ("thermo/attachment_line.rs", "EquilibriumAir::try_new", "C113_inventory.rs", "EquilibriumAir::try_new(&air)"),
    ("thermo/conduction.rs", "Wall::try_step", "c113_thermo_sensor_vehicle_tests.rs", "w.try_step(a[5], a[6])"),
    ("thermo/conduction.rs", "Wall::try_energy", "c113_thermo_sensor_vehicle_tests.rs", "wall(a).try_energy(a[5])"),
    ("thermo/saturation.rs", "Ancillary::try_new", "C113_inventory.rs", "Ancillary::try_new(a[0], a[1], a[2], a[3]"),
    ("thermo/saturation.rs", "Ancillary::try_pressure", "C113_inventory.rs", "fluid(numbers).unwrap().try_pressure(bad)"),
    ("thermo/tank.rs", "TankState::try_energy", "c113_thermo_sensor_vehicle_tests.rs", "state(a).try_energy(&props("),
    ("thermo/tank.rs", "TankState::try_pressure", "c113_thermo_sensor_vehicle_tests.rs", "state(a).try_pressure(&props("),
    ("thermo/tank.rs", "try_step", "c113_thermo_sensor_vehicle_tests.rs", "tank::try_step(&state(a)"),
    ("thermo/tps.rs", "Table1::new", "C113_visible_failures.rs", "Table1::new(vec![a[0], a[1]]"),
    ("thermo/tps.rs", "Table1::try_eval", "C113_visible_failures.rs", "table(a).try_eval(a[4])"),
    ("thermo/tps.rs", "ConductivityTable::try_eval", "C113_visible_failures.rs", "conductivity(a).try_eval(a[8], a[9])"),
    ("thermo/tps.rs", "Stack::new", "C113_visible_failures.rs", "Stack::new(vec![material(a)]"),
    ("thermo/tps.rs", "Stack::try_step", "C132_tps.rs", "s.try_step(f64::NAN, ATM"),
    ("tower/supervisor.rs", "try_run", "c113_env_tower_tests.rs", "try_run(&settings(a), none)"),
];

#[test]
fn c113_exceptions_show_bad_input() {
    let v = Vector3::new(6.5e6, 0.0, 0.0);
    let n = Vector3::new(NAN, 0.0, 0.0);
    let shown = [
        ellipsoid_height(&n),
        track_length(&n, &v),
        track_length(&v, &n),
        sounding::virtual_temperature(NAN, 0.0),
        sounding::virtual_temperature(300.0, NAN),
        sounding::mixing_ratio_from_specific_humidity(NAN),
        sounding::moist_density(NAN, 300.0, 0.0),
        sounding::moist_density(1e5, NAN, 0.0),
        sounding::moist_density(1e5, 300.0, NAN),
        swept_edge_enthalpy(NAN, 0.1, 0.0),
        swept_edge_enthalpy(7e3, NAN, 0.0),
        swept_edge_enthalpy(7e3, 0.1, NAN),
        math::pow(NAN, 2.0),
        math::pow(2.0, NAN),
        math::atan2(NAN, 1.0),
        math::atan2(1.0, NAN),
    ];
    assert!(shown.iter().all(|x| x.is_nan()), "{shown:?}");
    let one_argument = [math::exp, math::ln, math::sin, math::cos, math::tan, math::asin, math::acos, math::log10, math::tanh, math::sinh, math::cosh, math::erf];
    assert!(one_argument.iter().all(|f| f(NAN).is_nan()));
    // The rate of an entry state: each number of the state, the vehicle, the
    // bank and the surroundings, and the density.
    for i in 0..14 {
        let mut a = [6.5e6, 1e5, 2e6, 100.0, 7e3, 50.0, 1.2e5, 63.6, 0.3, 1.2, 0.2, 1.0, 1.0, 1e-4];
        a[i] = NAN;
        let state = State3 { r: Vector3::new(a[0], a[1], a[2]), v: Vector3::new(a[3], a[4], a[5]) };
        let rate = deriv(&state, &Aero3 { mass: a[6], sref: a[7], cl: a[8], cd: a[9] }, a[10], Env3 { spin: a[11], j2: a[12] }, &|_: &Vector3<f64>| a[13]);
        assert!(rate.r.iter().chain(rate.v.iter()).any(|x| x.is_nan()), "argument {i}: {rate:?}");
    }
    let table = || CoeffTable::new(vec![vec![0.0, 1.0], vec![0.0, 1.0]], vec![1.0, 2.0, 3.0, 4.0]);
    for bad in NOT_FINITE {
        for x in [[bad, 0.5], [0.5, bad]] {
            assert!(table().eval(&x).is_none_or(|y| y.is_nan()), "{x:?}");
        }
        assert!(us1976::at_geometric(bad).is_none_or(|a| a.density.is_nan() && a.pressure.is_nan() && a.temperature.is_nan()), "{bad}");
    }
    assert!(catch_unwind(|| table().eval(&[0.5])).is_err(), "a coordinate is missing");
    assert!(catch_unwind(|| hot_staging_running(13, 14)).is_err());
    // Off the page a thrown error is a panic.
    assert!(catch_unwind(|| Sim::new().load_ascent(Some(NAN), true).is_err()).unwrap_or(true));
}

/// The functions of `SAME_NAME` that no other test feeds bad numbers.
#[test]
fn c113_functions_that_share_a_name_refuse_bad_input() {
    // the lists of the guidance keep what they get, in sight, and refuse what does not fit
    let (mut short, mut pile) = (Short::<f64, 1>::default(), Pile::<f64, 1>::default());
    assert!(short.try_push(f64::NAN).is_ok() && short[0].is_nan() && short.try_push(1.0).is_err());
    assert!(pile.try_push(f64::NAN).is_ok() && pile.iter().all(|x| x.is_nan()) && pile.try_push(1.0).is_err());
    let nominal: NominalAtmosphere = entry_atm::entry_atm();
    let row = |altitude_km: f64, cv_percent: f64| CvRow { altitude_km, cv_percent };
    let truth = |density_sigmas: f64| TrueAtmosphere { cfg: nominal.cfg, density_sigmas, rows: vec![row(0.0, 1.0), row(90.0, 5.0)] };
    let points = |x: f64| vec![(1.0, 2.0), (2.0, x)];
    let npsh = RequiredNpsh::try_new(90.0, points(3.0)).unwrap();
    let mode = BendingMode::try_new(6.0, 0.01, 1e5).unwrap();
    let spec = SensorSpec { sample_rate: 100.0, noise_sigma: 0.1, latency: 0.0, quantum: 0.0, range_min: -10.0, range_max: 10.0 };
    let inner = || Sensor::try_new(spec, 1).unwrap();
    let biased = |bias0: f64, bias_rw: f64| BiasedSensor::try_new(inner(), bias0, bias_rw, 1);
    let term = |n: f64, e: f64| vec![Term { n, e }];
    let fluid = |a: [f64; 6]| Ancillary::try_new(a[0], a[1], a[2], a[3], term(a[4], a[5]), (DensityForm::Log, term(1.0, 1.0)), (DensityForm::Log, term(1.0, 1.0)));
    let numbers = [100.0, 1e6, 100.0, 50.0, -1.0, 1.0];
    let filter = |r: f64| InsEkf {
        r: Vector3::new(r, 0.0, 0.0),
        v: Vector3::new(0.0, 7e3, 0.0),
        q: nalgebra::UnitQuaternion::identity(),
        bg: Vector3::zeros(),
        ba: Vector3::zeros(),
        p: InsCov::identity(),
        noise: InsNoise { gyro_psd: 1e-10, accel_psd: 1e-6, gyro_bias_psd: 0.0, accel_bias_psd: 0.0, sigma_gnss: 5.0 },
    };
    let predict = |r: f64, w: f64, f: f64, dt: f64| filter(r).try_predict(&Vector3::new(w, 0.0, 0.0), &Vector3::new(f, 0.0, 0.0), dt);
    // The legal calls first, so that a refusal below is the bad number's.
    assert!(nominal.try_at(1e4).is_ok() && truth(1.0).try_at(1e4).is_ok() && npsh.try_at(1.5, 90.0).is_ok());
    assert!(mode.try_accel(0.1, 0.1, 1.0).is_ok() && separation::try_area_ratio(3.0, 1.2).is_ok());
    assert!(biased(0.1, 0.01).unwrap().try_measure(1.0, 0.01).is_ok() && fluid(numbers).unwrap().try_pressure(80.0).is_ok());
    assert!(air_table(4, 0.0).is_ok() && predict(7e6, 0.01, 1.0, 0.01).is_ok());
    for bad in NOT_FINITE {
        assert!(nominal.try_at(bad).is_err());
        assert!(truth(1.0).try_at(bad).is_err() && truth(bad).try_at(1e4).is_err());
        assert!(RequiredNpsh::try_new(bad, points(3.0)).is_err() && RequiredNpsh::try_new(90.0, points(bad)).is_err());
        assert!(npsh.try_at(bad, 90.0).is_err() && npsh.try_at(1.5, bad).is_err());
        assert!(mode.try_accel(bad, 0.1, 1.0).is_err() && mode.try_accel(0.1, bad, 1.0).is_err() && mode.try_accel(0.1, 0.1, bad).is_err());
        assert!(separation::try_area_ratio(bad, 1.2).is_err() && separation::try_area_ratio(3.0, bad).is_err());
        assert!(biased(bad, 0.01).is_err() && biased(0.1, bad).is_err());
        assert!(biased(0.1, 0.01).unwrap().try_measure(bad, 0.01).is_err() && biased(0.1, 0.01).unwrap().try_measure(1.0, bad).is_err());
        for i in 0..numbers.len() {
            let mut a = numbers;
            a[i] = bad;
            assert!(fluid(a).is_err(), "number {i} = {bad}");
        }
        assert!(fluid(numbers).unwrap().try_pressure(bad).is_err());
        assert!((0..5).all(|column| air_table(column, bad).is_err()), "{bad}");
        assert!(predict(bad, 0.01, 1.0, 0.01).is_err() && predict(7e6, bad, 1.0, 0.01).is_err() && predict(7e6, 0.01, bad, 0.01).is_err() && predict(7e6, 0.01, 1.0, bad).is_err());
        assert!(SensorFaults::try_new(vec![Fault { kind: FaultKind::Drift { rate: bad }, start: 0.0, end: 1.0 }], 1).is_err());
        assert!(catch_unwind(|| CoeffTable::new(vec![vec![0.0, NAN]], vec![1.0, 2.0])).is_err());
        for i in 0..ENGINE.len() {
            let mut a = ENGINE;
            a[i] = bad;
            assert!(catch_unwind(|| PoweredStep::new(&a)).is_err(), "number {i} = {bad}");
        }
    }
    assert!(catch_unwind(|| PoweredStep::new(&ENGINE)).is_ok());
}

/// A legal engine, in the order of `PoweredStep::new`.
const ENGINE: [f64; 18] = [0.0385646, 34.34, 35703600.0, 3.6, 0.986, 0.9644, 0.012, 40.0, 0.45, 0.718, 0.75, 0.746, 0.811, 0.078, 0.15, 0.977, 64702.0, 45512.0];

/// Two temperatures by two pressures; `add` goes on one number of the last row.
fn air_table(column: usize, add: f64) -> Result<EquilibriumAir, starship_core::check::InputError> {
    let mut rows = [[300.0, 3.0, 3e5, -5.0, -4.7], [300.0, 4.0, 3e5, -5.0, -4.7], [400.0, 3.0, 4e5, -5.1, -4.6], [400.0, 4.0, 4e5, -5.1, -4.6]];
    rows[3][column] += add;
    let air = rows.map(|r| AirRow { temperature: r[0], log10_pressure: r[1], enthalpy: r[2], log10_density_over_pressure: r[3], log10_viscosity: r[4] });
    EquilibriumAir::try_new(&air)
}

// ---- Inventory --------------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for item in std::fs::read_dir(dir).unwrap() {
        let path = item.unwrap().path();
        if path.is_dir() {
            found.extend(rust_files(&path));
        } else if path.extension().is_some_and(|x| x == "rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn takes_numbers(arguments: &str) -> bool {
    let own_type = arguments.split(':').skip(1).any(|t| t.trim_start_matches([' ', '&', '[']).trim_start_matches("mut ").starts_with(|c: char| c.is_ascii_uppercase()));
    arguments.contains("f64") || own_type
}

fn identifier(text: &str) -> &str {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("")
}

struct Function {
    /// With its type in front when it is a method.
    name: String,
    numbers: bool,
    /// The same file has a public `try_` version.
    has_checked: bool,
}

impl Function {
    fn bare(&self) -> &str {
        self.name.rsplit("::").next().unwrap()
    }
}

/// The source of a file without its tests, and the tests. An item under
/// `#[cfg(test)]` ends with a `;` on its line, or with the closing brace as far
/// in as it began; what follows it is source again.
fn split_tests(code: &str) -> (String, String) {
    let (mut source, mut tests) = (String::new(), String::new());
    let mut lines = code.split_inclusive('\n');
    while let Some(line) = lines.next() {
        let Some(rest) = line.trim_start().strip_prefix("#[cfg(test)]") else {
            source.push_str(line);
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let blank = |x: &str| x.trim().is_empty() || x.trim_start().starts_with("#[") || x.trim_start().starts_with("//");
        let mut item = rest;
        while blank(item) {
            tests.push_str(item);
            let Some(next) = lines.next() else { return (source, tests) };
            item = next;
        }
        tests.push_str(item);
        if item.trim_end().ends_with([';', '}']) {
            continue;
        }
        for inner in lines.by_ref() {
            tests.push_str(inner);
            if inner.trim_start().starts_with('}') && inner.len() - inner.trim_start().len() == indent {
                break;
            }
        }
    }
    (source, tests)
}

/// Every public function in the source of one file (its tests left out).
fn public_functions(code: &str) -> Vec<Function> {
    let code = split_tests(code).0;
    // The type of the `impl` block a line is in, and the indentation of that block.
    let (mut owner, mut depth) = (String::new(), 0);
    let mut found: Vec<(String, String, bool)> = Vec::new();
    let mut at = 0;
    for line in code.split_inclusive('\n') {
        let text = line.trim_start();
        let indent = line.len() - text.len();
        if let Some(rest) = text.strip_prefix("impl").filter(|x| x.starts_with([' ', '<'])) {
            let after = if rest.starts_with('<') { rest.split_once("> ").map_or("", |x| x.1) } else { rest.trim_start() };
            (owner, depth) = (format!("{}::", identifier(after)), indent);
        } else if text.starts_with('}') && indent == depth {
            owner.clear();
        }
        let start = text.strip_prefix("pub ").map(|x| x.trim_start_matches("const ").trim_start_matches("unsafe "));
        if let Some(rest) = start.and_then(|x| x.strip_prefix("fn ")) {
            let bare = identifier(rest).to_string();
            let from = at + line.len() - rest.len() + bare.len();
            let head = code[from..].split('{').next().unwrap();
            found.push((format!("{owner}{bare}"), bare, takes_numbers(head.split("->").next().unwrap())));
        }
        at += line.len();
    }
    let all: BTreeSet<String> = found.iter().map(|f| f.1.clone()).collect();
    found.into_iter().map(|(name, bare, numbers)| Function { name, numbers, has_checked: all.contains(&format!("try_{bare}")) }).collect()
}

fn calls(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back().unwrap_or(' ');
        let after = &text[at + name.len()..];
        !(before.is_alphanumeric() || before == '_') && !text[..at].ends_with("fn ") && (after.starts_with('(') || after.starts_with("::<"))
    })
}

type Files = Vec<(String, String)>;
type Exceptions<'a> = &'a [(&'a str, &'a str, &'a str)];
type SameName<'a> = &'a [(&'a str, &'a str, &'a str, &'a str)];

/// What is wrong with the tables for this source and these tests.
fn problems(source: &Files, tests: &Files, exceptions: Exceptions, same_name: SameName) -> Vec<String> {
    let mut bad = Vec::new();
    let mut open: BTreeSet<(String, String)> = BTreeSet::new();
    let mut checked: Vec<(String, Function)> = Vec::new();
    for (file, code) in source {
        for f in public_functions(code) {
            if f.has_checked {
                open.insert((file.clone(), f.name));
            } else if f.numbers {
                checked.push((file.clone(), f));
            }
        }
    }
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    checked.iter().for_each(|(_, f)| *count.entry(f.bare().into()).or_default() += 1);
    let mut listed: BTreeSet<(String, String)> = BTreeSet::new();
    for (file, f) in checked {
        let key = (file, f.name.clone());
        if count[f.bare()] == 1 {
            if !tests.iter().any(|(_, text)| calls(text, f.bare())) {
                open.insert(key);
            }
            continue;
        }
        let entry = same_name.iter().find(|e| (e.0, e.1) == (key.0.as_str(), key.1.as_str()));
        let reached = entry.is_some_and(|e| e.3.contains(&format!("{}(", f.bare())) && tests.iter().any(|(name, text)| name == e.2 && text.contains(e.3)));
        if !reached {
            bad.push(format!("shares its name, no test named: {} {}", key.0, key.1));
        }
        if !listed.insert(key.clone()) {
            bad.push(format!("twice in one file: {} {}", key.0, key.1));
        }
    }
    for e in same_name.iter().filter(|e| !listed.contains(&(e.0.to_string(), e.1.to_string()))) {
        bad.push(format!("SAME_NAME entry not needed: {} {}", e.0, e.1));
    }
    let covers = |e: &(&str, &str, &str), f: &(String, String)| e.0 == f.0 && (e.1 == f.1 || e.1 == "*");
    for f in open.iter().filter(|f| !exceptions.iter().any(|e| covers(e, f))) {
        bad.push(format!("unchecked and not excused: {} {}", f.0, f.1));
    }
    for e in exceptions.iter().filter(|e| e.2.len() <= 10 || !open.iter().any(|f| covers(e, f))) {
        bad.push(format!("exception without a reason or not needed: {} {}", e.0, e.1));
    }
    bad
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// The source of the crate, by path below core/src.
fn source() -> Files {
    let src = root().join("core/src");
    rust_files(&src).iter().map(|p| (p.strip_prefix(&src).unwrap().to_string_lossy().into_owned(), read(p))).collect()
}

/// Every test that feeds NaN: checkpoint files by name, test modules in the crate by path.
fn tests_with_nan(source: &Files) -> Files {
    let checkpoints = rust_files(&root().join("tests/checkpoints")).into_iter().map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), read(&p)));
    let modules = source.iter().map(|(name, text)| {
        let whole = name.rsplit('/').next().unwrap().contains("c113");
        (name.clone(), if whole { text.clone() } else { split_tests(text).1 })
    });
    checkpoints.chain(modules).filter(|t| t.1.contains("NAN")).collect()
}

#[test]
fn c113_every_public_function_that_takes_numbers_is_scanned_or_excused() {
    let source = source();
    let seen = source.iter().flat_map(|f| public_functions(&f.1)).filter(|f| f.numbers).count();
    assert!(seen > 300, "only {seen} functions found: the search is broken");
    // A name listed in SAME_NAME is no call of the function.
    let tests: Files = tests_with_nan(&source).into_iter().map(|(name, text)| {
        let own = name == "C113_inventory.rs";
        (name, if own { text.lines().filter(|l| !l.starts_with("    (\"")).collect::<Vec<_>>().join("\n") } else { text })
    }).collect();
    let bad = problems(&source, &tests, EXCEPTIONS, SAME_NAME);
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn c113_the_inventory_reads_on_after_a_test_module() {
    let names = |code: &str| public_functions(code).iter().map(|f| f.name.clone()).collect::<Vec<_>>();
    // Before review 12-29-a the search stopped at the first of these.
    for tests in ["#[cfg(test)] mod t;\n", "#[cfg(test)]\nmod t;\n", "#[cfg(test)]\nmod t {\n    pub fn inner(x: f64) {\n    }\n}\n", "#[cfg(test)]\n#[allow(dead_code)]\nmod t {\n    pub fn inner(x: f64) {\n    }\n}\n"] {
        let code = format!("pub fn before(x: f64) {{\n}}\n{tests}pub fn after(x: f64) {{\n}}\n");
        assert_eq!(names(&code), ["before", "after"], "{tests}");
        let file = |name: &str, text: &str| vec![(name.to_string(), text.to_string())];
        assert_eq!(problems(&file("a.rs", &code), &file("t.rs", "before(NAN)"), &[], &[]), ["unchecked and not excused: a.rs after"]);
    }
    let method = "impl W {\n    #[cfg(test)]\n    pub fn probe(&self, x: f64) {\n    }\n    pub fn step(&self, x: f64) {\n    }\n}\n";
    assert_eq!(names(method), ["W::step"]);
    assert!(split_tests(method).1.contains("probe"));
}

#[test]
fn c113_the_inventory_catches_unchecked_functions() {
    let file = |name: &str, text: &str| (name.to_string(), text.to_string());
    let test = |text: &str| vec![file("t.rs", text)];
    let wall = "pub struct Wall;\nimpl Wall {\n    pub fn step(&mut self, dt: f64) {\n    }\n    pub fn try_step(&mut self, dt: f64) -> Result<(), E> {\n    }\n}\n";
    let feeds = "w.try_step(NAN); w.step(NAN);";
    // An unchecked `step` next to its checked version, called with NaN: the
    // inventory before review 12-28-b let this pass.
    let one = vec![file("wall.rs", wall)];
    assert_eq!(problems(&one, &test(feeds), &[], &[]), ["unchecked and not excused: wall.rs Wall::step"]);
    assert!(problems(&one, &test(feeds), &[("wall.rs", "Wall::step", "a reason long enough")], &[]).is_empty());
    let hidden = vec![file("wall.rs", &wall.replace("pub fn step", "pub(crate) fn step"))];
    assert!(problems(&hidden, &test(feeds), &[], &[]).is_empty());
    assert_eq!(problems(&hidden, &test(feeds), &[("wall.rs", "Wall::step", "a reason long enough")], &[]).len(), 1, "a stale exception");
    // Called by no test, and unchecked without a checked version.
    assert_eq!(problems(&hidden, &test("NAN"), &[], &[]), ["unchecked and not excused: wall.rs Wall::try_step"]);
    // Another file has a `try_step` that no test reaches.
    let two = [hidden, vec![file("tank.rs", "pub fn try_step(m: f64) -> f64 {\n}\n")]].concat();
    let listed = ("wall.rs", "Wall::try_step", "t.rs", "w.try_step(NAN)");
    assert_eq!(problems(&two, &test(feeds), &[], &[listed]), ["shares its name, no test named: tank.rs try_step"]);
    let wrong = ("tank.rs", "try_step", "t.rs", "tank::try_step(NAN)");
    assert_eq!(problems(&two, &test(feeds), &[], &[listed, wrong]).len(), 1, "the named call is not there");
    assert!(problems(&two, &test("w.try_step(NAN); tank::try_step(NAN);"), &[], &[listed, wrong]).is_empty());
}
