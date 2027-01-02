// A made-up stack for the program checks of C111: only engines, axial force,
// air and pad are those of the repository. NOTHING here describes Starship.
#![allow(dead_code)]

use super::booster_stage::{ascent, engine_count, environment, pad2, programme, LIFTOFF_JD};
use nalgebra::Vector2;
use starship_core::aero::stack::{FlapPair, StackAero, StackSegment};
use starship_core::aero::table::CoeffTable;
use starship_core::gnc::attitude::Actuator;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{Damping, Gimbal, Law, MassProperties, Nominal, Reference, Setup, Truth};
use starship_core::mission::engine_swing::EngineSwing;
use starship_core::mission::programme::{LowSpeed, ThrottleLaw};

pub const FULL: f64 = 3.65e6;
pub const EMPTY: f64 = 2.0e6;
pub const LENGTH: f64 = 124.0;
pub const STATION: f64 = 95.0;
pub const SLOPE: f64 = 4.0;
pub const RAD: f64 = std::f64::consts::PI / 180.0;

pub fn constant(v: f64) -> CoeffTable {
    CoeffTable::new(vec![vec![0.0, 1.0]], vec![v, v])
}

/// Force of `slope` per radian at STATION, up to `widest` deg.
pub fn aero(slope: f64, widest: f64) -> StackAero {
    let axes = || vec![vec![0.0, 6.0], vec![0.0, widest]];
    let line = |s: f64| CoeffTable::new(axes(), vec![0.0, s * widest * RAD, 0.0, s * widest * RAD]);
    let segment = StackSegment { body: line(slope), body_station: CoeffTable::new(axes(), vec![STATION; 4]), flaps: Vec::<FlapPair>::new() };
    StackAero { main: segment.clone(), wide: segment.clone(), slow: segment, slow_below: 0.3 }
}

pub fn mass(offset: f64) -> MassProperties {
    let line = |empty: f64, full: f64| CoeffTable::new(vec![vec![0.0, FULL]], vec![empty, full]);
    MassProperties { centre: line(80.0, 48.0), across: line(1.2e9, 6.0e9), along: line(1.0e7, 5.0e7), offset: constant(offset) }
}

/// A flight that rises straight up unless `reference` says otherwise.
pub fn setup(slope: f64, reference: Reference) -> Setup {
    let stage = ascent().stage.clone();
    let actuator = Actuator { frequency: 18.0, damping: 0.5, rate_limit: 5.0 * RAD, angle_limit: 10.5 * RAD };
    let slopes = |v: f64| [constant(v), constant(v)];
    Setup {
        ascent: Ascent::new(environment(7), stage, LIFTOFF_JD),
        programme: programme(ThrottleLaw::HoldAcceleration(18.0), LowSpeed::Vertical),
        reference,
        command_limits: None,
        compensation: None,
        engine_count: engine_count(),
        pad: pad2(),
        empty_stack: EMPTY,
        truth: Truth {
            aero: aero(slope, 180.0),
            aero_offset: Vector2::zeros(),
            offset_side: None,
            mass: mass(0.0),
            offset_direction: Vector2::zeros(),
            misalignment: Vector2::zeros(),
            damping: Damping { by_arm: Vector2::zeros(), by_length: Vector2::zeros(), length: LENGTH, mach: [0.3, 1.3] },
            gimbal: Gimbal { engines: 13, engines_after_meco: 3, roll_arm: 2.0, roll_arm_after_meco: 0.86, pivot: 1.5, actuator, engine: EngineSwing { mass: 0.0, distance: 0.0, inertia: 0.0 } },
            outflow: None,
        },
        nominal: Nominal { slope: slopes(slope), slope_moment: slopes(slope * STATION), mass: mass(0.0), pivot: 1.5 },
        law: Law { omega: 0.8, zeta: 0.9, load_relief: 0.0, gain_factor: Vector2::new(1.0, 1.0), period: 0.02, substeps: 1 },
        gusts: Vec::new(),
    }
}

pub const VERTICAL: Reference = Reference::GravityTurn { time: 1e9, angle: 0.0 };
pub const TURN: Reference = Reference::GravityTurn { time: 12.0, angle: 0.03 };
