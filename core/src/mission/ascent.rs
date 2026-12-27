//! C112, first part: the booster stage from the pad, translation only.
//!
//! The vehicle stands on the turning Earth until release, then moves in ECI
//! under gravity (EGM2008 GM and zonals to degree 4, `env::earth`), the
//! engines of the L0 table at the back pressure of the point, the axial
//! aerodynamic force at the airspeed of the point (`env::flight`) and the
//! base pressure force with the engines firing:
//!
//!   F = (N F_L0(τ, p) − A) x̂,  A = q S C_A(M) + S b(h),  q = ½ ρ |v_rel|²,
//!   ṁ = −N ṁ_L0(τ).
//!
//! b(h) is the base force per area against height, positive backwards.
//!
//! x̂ is the vehicle's long axis. Axis and throttle come from the caller for
//! every evaluation, so the attitude is prescribed, not computed: there is no
//! inertia, aerodynamic moment or attitude control yet (C106, C107, C111).
//! Every force is evaluated again in each of the four Runge–Kutta stages.
//!
//! Left out: normal force (`mission::booster` reports its size); Sun and Moon.

use crate::aero::table::CoeffTable;
use crate::check::{finite, finite_all, finite_result, non_negative, nonzero, positive, InputError};
use crate::env::earth::{ecef_to_eci, era, geodetic_to_ecef, point_mass, zonal_perturbation, Geodetic, WGS84_OMEGA};
use crate::env::flight::{AirRelative, FlightEnvironment};
use crate::physics::{try_rk4_step, BodyDeriv, BodyState};
use crate::raptor::l0::L0Table;
use core::cell::Cell;
use nalgebra::{Quaternion, Vector3};

const SECONDS_PER_DAY: f64 = 86_400.0;
/// Highest zonal degree of the gravity field (`earth::zonal_perturbation`).
const ZONAL_DEGREE: usize = 4;

/// The stage: engines, the axial force coefficient against Mach number and the
/// base force per area [N/m²] against height above the geoid [m].
#[derive(Clone, Debug)]
pub struct Stage {
    pub engine: L0Table,
    pub reference_area: f64,
    pub axial_coefficient: CoeffTable,
    pub base_force: CoeffTable,
}

/// What the caller prescribes: long axis in ECI (any length but 0), throttle
/// and number of running engines.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub axis: Vector3<f64>,
    pub throttle: f64,
    pub engines: u32,
}

/// How often each module was evaluated (C112: every module in every stage).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Calls {
    pub environment: u64,
    pub engine: u64,
    pub aerodynamics: u64,
    pub gravity: u64,
    /// Attitude and throttle programme.
    pub programme: u64,
    /// Vacuum guidance of the Ship, started once at hot staging.
    pub ship_guidance: u64,
}

/// One flight: its air, its stage and the UT1 Julian date of liftoff (t = 0).
#[derive(Clone, Debug)]
pub struct Ascent {
    pub air: FlightEnvironment,
    pub stage: Stage,
    pub liftoff_jd_ut1: f64,
    pub calls: Cell<Calls>,
}

impl Stage {
    /// Axial force A [N] of the air on the stage, positive backwards. The base
    /// force is held at the ends of its height table.
    pub(crate) fn try_axial_force(&self, air: &AirRelative) -> Result<f64, InputError> {
        non_negative("reference_area", self.reference_area)?;
        let speed = air.velocity_eci.norm();
        let c_a = self.axial_coefficient.try_eval(&[speed / air.at.speed_of_sound])?.ok_or(InputError::OutOfDomain("mach"))?;
        let heights = &self.base_force.axes[0];
        let height = air.at.height.clamp(heights[0], heights[heights.len() - 1]);
        let base = self.base_force.try_eval(&[height])?.ok_or(InputError::OutOfDomain("base_force"))?;
        Ok(self.reference_area * (air.dynamic_pressure() * c_a + base))
    }
}

impl Ascent {
    /// The flight with its counters at zero.
    pub fn new(air: FlightEnvironment, stage: Stage, liftoff_jd_ut1: f64) -> Self {
        Self { air, stage, liftoff_jd_ut1, calls: Cell::default() }
    }

    pub(crate) fn count(&self, add: impl FnOnce(&mut Calls)) {
        let mut calls = self.calls.get();
        add(&mut calls);
        self.calls.set(calls);
    }

    /// Earth Rotation Angle at mission time `t` [s].
    pub fn try_era(&self, t: f64) -> Result<f64, InputError> {
        finite("t", t)?;
        era(self.liftoff_jd_ut1, t / SECONDS_PER_DAY)
    }

    /// State of a vehicle of mass `m` held on the pad at mission time `t`: it
    /// turns with the Earth. `pad.h` is the height above the ellipsoid.
    pub fn try_held(&self, pad: &Geodetic, m: f64, t: f64) -> Result<BodyState, InputError> {
        positive("m", m)?;
        let r = ecef_to_eci(&geodetic_to_ecef(pad)?, self.try_era(t)?)?;
        Ok(BodyState::new(r, Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&r), m))
    }

    /// Rate of change of the state at `t` under `command`.
    pub fn try_rate(&self, t: f64, s: &BodyState, air: &AirRelative, command: &Command) -> Result<BodyDeriv, InputError> {
        finite("t", t)?;
        positive("m", s.m)?;
        finite_all("axis", command.axis.iter())?;
        nonzero("axis", &command.axis)?;
        let axial = self.stage.try_axial_force(air)?;
        let (thrust, flow) = self.stage.engine.eval(command.throttle, air.at.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
        self.count(|c| {
            c.aerodynamics += 1;
            c.engine += 1;
            c.gravity += 1;
        });
        let n = f64::from(command.engines);
        let force = (n * thrust - axial) * command.axis.normalize();
        let gravity = point_mass(&s.r)? + zonal_perturbation(&s.r, ZONAL_DEGREE)?;
        let dv = force / s.m + gravity;
        finite_result("dv", dv.iter())?;
        Ok(BodyDeriv { dr: s.v, dv, dq: Quaternion::from_parts(0.0, Vector3::zeros()), dw: Vector3::zeros(), dm: -n * flow })
    }

    /// One step of `dt` seconds after release. `command` is asked in every
    /// Runge–Kutta stage for the axis and throttle at that time and state.
    pub fn try_step<C>(&self, t: f64, s: &BodyState, dt: f64, mut command: C) -> Result<BodyState, InputError>
    where
        C: FnMut(f64, &BodyState, &AirRelative) -> Result<Command, InputError>,
    {
        positive("dt", dt)?;
        try_rk4_step(t, s, dt, |t, s| {
            let air = self.air.try_relative(&s.r, &s.v, self.try_era(t)?, &Vector3::zeros())?;
            let c = command(t, s, &air)?;
            self.count(|n| {
                n.environment += 1;
                n.programme += 1;
            });
            self.try_rate(t, s, &air, &c)
        })
    }
}
