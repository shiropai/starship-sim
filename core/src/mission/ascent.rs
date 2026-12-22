//! C112, first part: the booster stage from the pad, translation only.
//!
//! The vehicle stands on the turning Earth until release, then moves in ECI
//! under gravity (EGM2008 GM and zonals to degree 4, `env::earth`), the
//! engines of the L0 table at the back pressure of the point, and the axial
//! aerodynamic force at the airspeed of the point (`env::flight`):
//!
//!   F = (N F_L0(τ, p) − q A C_A(M)) x̂,   q = ½ ρ |v_rel|²,   ṁ = −N ṁ_L0(τ).
//!
//! x̂ is the vehicle's long axis. Axis and throttle come from the caller for
//! every evaluation, so the attitude is prescribed, not computed: there is no
//! inertia, aerodynamic moment or attitude control yet (C106, C107, C111).
//! Every force is evaluated again in each of the four Runge–Kutta stages.
//!
//! Left out: normal force and base pressure force; Sun and Moon.

use crate::aero::table::CoeffTable;
use crate::check::{finite, finite_all, finite_result, non_negative, nonzero, positive, InputError};
use crate::env::earth::{ecef_to_eci, era, geodetic_to_ecef, point_mass, zonal_perturbation, Geodetic, WGS84_OMEGA};
use crate::env::flight::{AirRelative, FlightEnvironment};
use crate::physics::{try_rk4_step, BodyDeriv, BodyState};
use crate::raptor::l0::L0Table;
use nalgebra::{Quaternion, Vector3};

const SECONDS_PER_DAY: f64 = 86_400.0;
/// Highest zonal degree of the gravity field (`earth::zonal_perturbation`).
const ZONAL_DEGREE: usize = 4;

/// The stage: engines, and the axial force coefficient against Mach number.
#[derive(Clone, Copy, Debug)]
pub struct Stage<'a> {
    pub engine: &'a L0Table,
    pub engine_count: u32,
    pub reference_area: f64,
    pub axial_coefficient: &'a CoeffTable,
}

/// What the caller prescribes: long axis in ECI (any length but 0) and throttle.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub axis: Vector3<f64>,
    pub throttle: f64,
}

/// One flight: its air, its stage and the UT1 Julian date of liftoff (t = 0).
#[derive(Clone, Copy, Debug)]
pub struct Ascent<'a> {
    pub air: &'a FlightEnvironment,
    pub stage: Stage<'a>,
    pub liftoff_jd_ut1: f64,
}

impl Ascent<'_> {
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
        non_negative("reference_area", self.stage.reference_area)?;
        let point = &air.at;
        let speed = air.velocity_eci.norm();
        let mach = speed / point.speed_of_sound;
        let c_a = self.stage.axial_coefficient.try_eval(&[mach])?.ok_or(InputError::OutOfDomain("mach"))?;
        let (thrust, flow) = self.stage.engine.eval(command.throttle, point.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
        let n = f64::from(self.stage.engine_count);
        let axial = 0.5 * point.air.density * speed * speed * self.stage.reference_area * c_a;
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
            self.try_rate(t, s, &air, &c)
        })
    }
}
