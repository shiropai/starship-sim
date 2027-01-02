// One case of the C111 ascent from the stored ranges (docs/findings/
// C111_ascent_control_method.md, sections 2, 3 and 5.2). Building a case says
// nothing about its result.
#![allow(dead_code)]

use super::booster_stage::{ascent, azimuth, engine_count, masses, node, pad2, programme, read, val, vehicle, LIFTOFF_JD};
use super::stack_aero::{End, Ends, Tables};
use nalgebra::Vector2;
use serde_json::Value as Json;
use serde_yaml::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::env::flight::FlightEnvironment;
use starship_core::gnc::attitude::Actuator;
use starship_core::gnc::command_limit::CommandLimits;
use starship_core::gnc::rate_limit::Compensation;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{Damping, Gimbal, GustShape, Law, MassProperties, Nominal, Reference, Setup, Truth};
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::mass_flow::Outflow;
use starship_core::mission::programme::{LowSpeed, ThrottleLaw};

/// The three mass cases of ruling 103, each with its own end of the pivot
/// 【推導】: the lowest centre of mass is worst for the arms of the air and of the
/// engines, the highest with the least inertia answers the engines most strongly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MassCase {
    LowLeast,
    LowMost,
    HighLeast,
}

impl MassCase {
    pub const ALL: [MassCase; 3] = [MassCase::LowLeast, MassCase::LowMost, MassCase::HighLeast];
}

/// Everything that tells one case from another, wind apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub ends: Ends,
    pub driven: bool,
    pub fast_actuator: bool,
    /// Engines swing with all their mass at their lower end; otherwise without
    /// any reaction (ruling 109).
    pub heavy_swing: bool,
    pub throttle: ThrottleLaw,
    pub mass: MassCase,
    pub ship_dry: f64,
    /// Sign of the moments of the three offsets (centre of mass, thrust
    /// direction, C_N at 0 deg) in the plane of the wind: +1 turns the nose the
    /// way an unstable body turns in it.
    pub offset_sign: f64,
}

pub struct Inputs {
    tables: Tables,
    aero: Json,
    mass: Json,
    control: Value,
    vehicle: Value,
    limited: bool,
    /// Gain and time constant [s] of the limiters of the engines; None: none.
    compensation: Option<[f64; 2]>,
    /// The rate limit of the real actuators over the one the flight computer believes.
    real_rate: f64,
    /// The flight computer takes the middle of both ends of the roll inertia.
    middle_roll: bool,
}

fn json(path: &str) -> Json {
    serde_json::from_str(&read(path)).unwrap()
}

impl Inputs {
    pub fn load() -> Self {
        let inputs = Self {
            tables: Tables::load(),
            aero: json("data/reference/c107/ascent/starship_table.json"),
            mass: json("data/reference/c111/stack_mass.json"),
            control: serde_yaml::from_str(&read("data/reference/c111/control_inputs.yaml")).unwrap(),
            vehicle: vehicle(),
            limited: true,
            compensation: None,
            real_rate: 1.0,
            middle_roll: false,
        };
        let compensation = Some(["compensation_gain", "compensation_time"].map(|k| inputs.number(k)));
        Self { compensation, ..inputs }
    }

    /// The same with the mass table of another file.
    pub fn with_mass(self, path: &str) -> Self {
        Self { mass: serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap(), ..self }
    }

    /// The same with a command that may jump, as it was before ruling 148.
    pub fn without_command_limits(self) -> Self {
        Self { limited: false, compensation: None, ..self }
    }

    /// The same with the roll steered by the middle of both ends of its inertia, as it was
    /// before ruling 156.
    pub fn with_the_middle_roll_inertia(self) -> Self {
        Self { middle_roll: true, ..self }
    }

    /// The same with other limiters of the engines, gain and time constant [s], or none
    /// (ruling 154, section 5).
    pub fn with_compensation(self, compensation: Option<[f64; 2]>) -> Self {
        Self { compensation, ..self }
    }

    /// The same with real actuators of `share` of the rate the flight computer believes.
    pub fn with_real_rate(self, share: f64) -> Self {
        Self { real_rate: share, ..self }
    }

    fn control(&self, key: &str) -> &Value {
        &node(&self.control, &format!("inputs.{key}"))["value"]
    }

    pub fn number(&self, key: &str) -> f64 {
        self.control(key).as_f64().unwrap_or_else(|| panic!("{key}"))
    }

    fn pair(&self, key: &str) -> [f64; 2] {
        [0, 1].map(|i| self.control(key)[i].as_f64().unwrap_or_else(|| panic!("{key}")))
    }

    pub fn actuator(&self, fast: bool) -> Actuator {
        let a = node(&self.control, if fast { "inputs.actuators.fast" } else { "inputs.actuators.slow" });
        let f = |k: &str| a[k].as_f64().unwrap();
        Actuator {
            frequency: 2.0 * core::f64::consts::PI * f("frequency"),
            damping: f("damping"),
            rate_limit: f("rate").to_radians(),
            angle_limit: val(&self.vehicle, "tvc.gimbal_limit").to_radians(),
        }
    }

    /// Limits on the turning of the command (ruling 148, section 3).
    fn command_limits(&self) -> Option<CommandLimits> {
        self.limited.then(|| CommandLimits { rate: self.number("command_rate_limit").to_radians(), acceleration: self.number("command_acceleration_limit").to_radians() })
    }

    /// (propellant [kg], value) over the stored levels, propellant ascending.
    fn against_propellant(&self, rows: impl Fn(usize) -> (f64, f64)) -> CoeffTable {
        let full = val(&self.vehicle, "super_heavy.propellant_mass_block3");
        let count = self.mass["spread"].as_array().unwrap().len();
        let (left, values): (Vec<f64>, Vec<f64>) = (0..count).rev().map(|i| rows(i)).unzip();
        CoeffTable::new(vec![left.iter().map(|f| f * full).collect()], values)
    }

    /// Column of the spread over all 24 stored cases.
    fn spread(&self, column: usize) -> CoeffTable {
        let rows = self.mass["spread"].as_array().unwrap();
        self.against_propellant(|i| (rows[i][0].as_f64().unwrap(), rows[i][column].as_f64().unwrap()))
    }

    /// The outermost value of some columns over the stored cases.
    fn outermost(&self, columns: [usize; 2], pick: fn(f64, f64) -> f64, of: fn(f64) -> f64) -> CoeffTable {
        let cases = self.mass["cases"].as_array().unwrap();
        self.against_propellant(|i| {
            let rows: Vec<&Json> = cases.iter().map(|c| &c["rows"][i]).collect();
            let values = rows.iter().flat_map(|r| columns.map(|c| of(r[c].as_f64().unwrap())));
            (rows[0][0].as_f64().unwrap(), values.reduce(pick).unwrap())
        })
    }

    pub fn mass(&self, case: MassCase) -> MassProperties {
        let (across, along): (usize, fn(f64, f64) -> f64) = if case == MassCase::LowMost { (5, f64::max) } else { (4, f64::min) };
        MassProperties { centre: self.spread(if case == MassCase::HighLeast { 2 } else { 1 }), across: self.spread(across), along: self.outermost([5, 6], along, |x| x), offset: self.outermost([7, 8], f64::max, f64::abs) }
    }

    /// One of the four corners of centre of mass and inertia (linear margins).
    pub fn mass_corner(&self, high_centre: bool, most_inertia: bool) -> MassProperties {
        MassProperties { centre: self.spread(if high_centre { 2 } else { 1 }), across: self.spread(if most_inertia { 5 } else { 4 }), ..self.mass(MassCase::LowLeast) }
    }

    /// Height of the gimbal pivot [m], lower or higher end.
    pub fn pivot(&self, high: bool) -> f64 {
        self.pair("pivot_height")[usize::from(high)]
    }

    /// The middle of both ends, on the axis: only for the gains. About the long axis the
    /// smaller end, where the liquid does not turn with the tank (ruling 156, section 4):
    /// at the frequency of the law only a layer of sqrt(2 ν/ω), 0.5 mm of oxygen, is taken
    /// along by a smooth wall 【推導】. With the middle, 5.2 times the smaller end at
    /// lift-off, the roll loop swung at the rate limit of the slow actuators.
    pub fn nominal_mass(&self) -> MassProperties {
        let middle = |a: CoeffTable, b: CoeffTable| CoeffTable::new(a.axes.clone(), a.values.iter().zip(&b.values).map(|(x, y)| 0.5 * (x + y)).collect());
        let zero = |t: CoeffTable| CoeffTable::new(t.axes.clone(), vec![0.0; t.values.len()]);
        let least = self.outermost([5, 6], f64::min, |x| x);
        MassProperties {
            centre: middle(self.spread(1), self.spread(2)),
            across: middle(self.spread(4), self.spread(5)),
            along: if self.middle_roll { middle(least, self.outermost([5, 6], f64::max, |x| x)) } else { least },
            offset: zero(self.spread(1)),
        }
    }

    /// Slope of the formula at 0 deg [1/rad] and its moment about the base
    /// [m/rad]: body, plus both pairs of flaps at the middle of the formula's
    /// values (roots, ends) and of "aft flaps in the downwash or not".
    pub fn nominal_slopes(&self, flap_angle: u32) -> [[CoeffTable; 2]; 2] {
        let body = self.aero["body"].as_object().unwrap();
        let mut machs: Vec<(f64, &String)> = body.keys().map(|k| (k.parse().unwrap(), k)).collect();
        machs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mean = |xs: Vec<f64>| xs.iter().sum::<f64>() / xs.len() as f64;
        let angle = flap_angle.to_string();
        let flap = |which: &str, plane: &str, m: &str| {
            let roots = self.aero["flaps"][which][angle.as_str()][plane][m]["0"].as_object().unwrap();
            mean(roots.values().flat_map(|r| [0, 1].map(|i| r["C_N"][i].as_f64().unwrap())).collect())
        };
        let station = |which: &str| self.aero["flap stations"][which]["foremost"].as_f64().unwrap();
        let row = |plane: &str, m: &str| {
            let ends: Vec<&Json> = body[m]["0"].as_object().unwrap().values().flat_map(|n| n.as_object().unwrap().values()).collect();
            let (cn, x) = (mean(ends.iter().map(|e| e["C_N"].as_f64().unwrap()).collect()), mean(ends.iter().map(|e| e["station"].as_f64().unwrap()).collect()));
            let (forward, alone) = (flap("forward", plane, m), flap("aft", plane, m));
            let aft = 0.5 * (alone + (forward.max(alone) - forward));
            (cn + forward + aft, cn * x + forward * station("forward") + aft * station("aft"))
        };
        let axis: Vec<f64> = machs.iter().map(|m| m.0).collect();
        let table = |plane: &str, moment: bool| {
            let values = machs.iter().map(|m| if moment { row(plane, m.1).1 } else { row(plane, m.1).0 }).collect();
            CoeffTable::new(vec![axis.clone()], values)
        };
        [["pitch", "yaw"].map(|p| table(p, false)), ["pitch", "yaw"].map(|p| table(p, true))]
    }

    /// The setup of `case` in this air, the wind blowing towards `towards` [rad
    /// from north, east positive]; without wind the offsets lie in the pitch
    /// plane when `towards` is the launch azimuth.
    pub fn setup(&self, case: &Case, env: FlightEnvironment, towards: f64, gusts: Vec<GustShape>, reference: Reference, law: Law) -> Setup {
        let least = |k: &str, high: bool| self.pair(k)[usize::from(high)];
        let pivot = |high: bool| least("pivot_height", high);
        let turn = towards - azimuth(&pad2());
        // the nose turns towards where the wind blows to: ŷ down range, ẑ = up × along
        let into = Vector2::new(turn.cos(), -turn.sin()) * case.offset_sign;
        let (slope, slope_moment) = self.nominal_slopes(case.ends.flap_angle).into();
        let pair = |k: &str| if case.driven { Vector2::from(self.pair(k)) } else { Vector2::zeros() };
        let believed = self.actuator(case.fast_actuator);
        Setup {
            ascent: Ascent::new(env, ascent().stage.clone(), LIFTOFF_JD),
            programme: programme(case.throttle, LowSpeed::Vertical),
            reference,
            command_limits: self.command_limits(),
            compensation: self.compensation.map(|[gain, time]| Compensation { gain, time, rate: believed.rate_limit }),
            engine_count: engine_count(),
            pad: pad2(),
            empty_stack: masses(Some(case.ship_dry)).try_empty_stack().unwrap(),
            truth: Truth {
                aero: self.tables.stack(&case.ends),
                aero_offset: into * self.number("zero_offset"),
                offset_side: None,
                mass: self.mass(case.mass),
                offset_direction: into,
                misalignment: into * self.number("thrust_direction_error").to_radians(),
                damping: Damping {
                    by_arm: pair("driving_moment_by_arm"),
                    by_length: pair("driving_moment_by_length"),
                    length: ["super_heavy", "ship"].iter().map(|v| val(&self.vehicle, &format!("{v}.height_block3"))).sum(),
                    mach: self.pair("driving_moment_mach"),
                },
                gimbal: Gimbal {
                    engines: val(&self.vehicle, "super_heavy.gimballed_engine_count") as u32,
                    engines_after_meco: 3,
                    roll_arm: self.number("gimballed_engine_arm"),
                    roll_arm_after_meco: self.number("inner_engine_arm"),
                    pivot: pivot(case.mass != MassCase::HighLeast),
                    actuator: Actuator { rate_limit: believed.rate_limit * self.real_rate, ..believed },
                    engine: EngineSwing { mass: self.number("swinging_engine_mass"), distance: self.pair("swinging_engine_distance")[usize::from(case.heavy_swing)], inertia: 0.0 },
                },
                outflow: Some(Outflow { exit: 0.0, spread: self.number("exhaust_spread"), spread_after_meco: self.number("inner_exhaust_spread") }),
            },
            nominal: Nominal { slope, slope_moment, mass: self.nominal_mass(), pivot: 0.5 * (pivot(false) + pivot(true)) },
            law,
            gusts,
        }
    }
}

/// End of the crossflow and all the others that a case needs at least once.
pub fn first_ends() -> Ends {
    Ends { force: End::High, station: End::High, crossflow: End::High, flaps: End::High, flap_angle: 90, downwash: false, tail: false }
}
