//! C112: the V3 booster stage from T−60 s to hot staging.
//!
//! Three-degree-of-freedom translation with a prescribed attitude: the
//! attitude is given, not computed (`programme`), and is worked out again in
//! every Runge–Kutta stage from that stage's speed. Report only: throttle and
//! pitch come from Flight 7 (V2), so a result near Flight 7 validates nothing.
//!
//! Phases: held on the pad; released at T+0 or later, once the thrust lifts
//! the vehicle; vertical until the tower is cleared; pitch programme; main
//! engine cutoff at a set Earth-relative speed; a set time with the remaining
//! engines; hot staging. Engine start and shutdown transients are not
//! modelled (C109): the engines have full thrust at T+0.

use crate::check::{finite, non_negative, positive, InputError};
use crate::env::earth::{ecef_to_eci, enu_to_ecef, Geodetic, WGS84_OMEGA};
use crate::env::flight::AirRelative;
use crate::gnc::ascent::{try_initial_guess, try_solve_at_height, try_target_plane_normal, State, Target, Vehicle};
use crate::mission::ascent::{Ascent, Calls, Command};
use crate::mission::programme::{Programme, ThrottleLaw};
use crate::mission::sample::{try_sample, Moment, Push};
pub use crate::mission::sample::Sample;
use crate::mission::ship::{Drag, ShipFlight, ShipPlan};
use crate::physics::BodyState;
use nalgebra::{Vector3, Vector4};

/// Text for README, page and reports.
pub const ATTITUDE_FLAG: &str = "姿態為指定值，不是算出來的（三自由度平移加指定姿態）";

impl Phase {
    /// Code in the simulator snapshot; 0 is kept for "no flight loaded".
    pub fn code(&self) -> u8 {
        match self {
            Phase::Held => 1,
            Phase::Rising => 2,
            Phase::Pitching => 3,
            Phase::AfterCutoff { .. } => 4,
            Phase::HotStaging => 5,
            Phase::OutOfPropellant => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Held,
    Rising,
    /// Tower cleared; the pitch programme runs.
    Pitching,
    /// Main engine cutoff at mission time `since` [s].
    AfterCutoff { since: f64 },
    /// End of this part: Ship engines ignite.
    HotStaging,
    /// The booster's propellant ran out before hot staging: the run failed.
    OutOfPropellant,
}

/// Masses [kg]. There is no default for the Ship's dry mass: it is not public,
/// so the caller must choose one and say so.
#[derive(Clone, Copy, Debug)]
pub struct Masses {
    pub booster_dry: f64,
    pub booster_propellant: f64,
    pub ship_propellant: f64,
    pub ship_dry: Option<f64>,
}

impl Masses {
    /// Mass of the Ship; an error when no dry mass was given.
    pub fn try_ship(&self) -> Result<f64, InputError> {
        let dry = self.ship_dry.ok_or(InputError::OutOfDomain("ship_dry: not given"))?;
        positive("ship_dry", dry)?;
        non_negative("ship_propellant", self.ship_propellant)?;
        Ok(dry + self.ship_propellant)
    }

    /// Stack without booster propellant.
    pub fn try_empty_stack(&self) -> Result<f64, InputError> {
        positive("booster_dry", self.booster_dry)?;
        Ok(self.booster_dry + self.try_ship()?)
    }
}

/// What the Ship's vacuum guidance needs at hot staging.
#[derive(Clone, Copy, Debug)]
pub struct ShipStart {
    /// Target orbit; its cutoff radius is only the starting value.
    pub target: Target,
    /// Cutoff height above the WGS84 ellipsoid [m].
    pub cutoff_height: f64,
    pub engines: Vehicle,
    pub engine_count: u32,
    /// Integration step of the guidance prediction [s].
    pub prediction_step: f64,
}

impl ShipStart {
    /// Vacuum guidance of a Ship of `mass` [kg] from position `r` and velocity
    /// `v`: steering parameters and time to go of `gnc::ascent`. None when the
    /// target is not found.
    pub fn try_guidance(&self, r: Vector3<f64>, v: Vector3<f64>, mass: f64) -> Result<Option<Vector4<f64>>, InputError> {
        let Self { target, cutoff_height, engines, prediction_step, .. } = self;
        let s = State { r, v, m: mass };
        let normal = try_target_plane_normal(&s.r, &s.v, target.inclination)?;
        let guess = try_initial_guess(&s, &normal, target, engines)?;
        Ok(try_solve_at_height(&s, &normal, target, *cutoff_height, engines, guess, *prediction_step)?.map(|(law, _)| law))
    }

    /// Mass [kg] left at the target when a Ship of `mass` flies that guidance at
    /// full thrust; below its dry mass the propellant does not suffice.
    pub fn cutoff_mass(&self, mass: f64, guidance: &Vector4<f64>) -> f64 {
        mass - self.engines.mdot * guidance[3]
    }
}

#[derive(Clone, Debug)]
pub struct BoosterFlight {
    ascent: Ascent,
    programme: Programme,
    engine_count: u32,
    pad: Geodetic,
    empty_stack: f64,
    ship_mass: f64,
    ship_dry: f64,
    ship_start: ShipStart,
    /// Steering and time to go from hot staging, None before it or when the
    /// guidance found no way to the target.
    ship_guidance: Option<Vector4<f64>>,
    pub state: BodyState,
    pub phase: Phase,
    /// Earth-relative speed at tower clearance [m/s], None before it.
    clear_speed: Option<f64>,
    start: f64,
    dt: f64,
    steps: u64,
}

/// Local directions and Earth-relative velocity at one evaluation.
struct Local {
    up: Vector3<f64>,
    along: Vector3<f64>,
    ground_velocity: Vector3<f64>,
}

impl BoosterFlight {
    /// On the pad at mission time `start` ≤ 0 [s], stepping `dt` [s].
    pub fn try_new(ascent: Ascent, programme: Programme, engine_count: u32, pad: Geodetic, masses: &Masses, ship_start: ShipStart, start: f64, dt: f64) -> Result<Self, InputError> {
        finite("start", start)?;
        positive("dt", dt)?;
        positive("booster_propellant", masses.booster_propellant)?;
        if start > 0.0 {
            return Err(InputError::OutOfDomain("start"));
        }
        let empty_stack = masses.try_empty_stack()?;
        let state = ascent.try_held(&pad, empty_stack + masses.booster_propellant, start)?;
        Ok(Self { ascent, programme, engine_count, pad, empty_stack, ship_mass: masses.try_ship()?, ship_dry: masses.try_ship()? - masses.ship_propellant, ship_start, ship_guidance: None, state, phase: Phase::Held, clear_speed: None, start, dt, steps: 0 })
    }

    /// Mission time [s], from the step count.
    pub fn time(&self) -> f64 {
        self.start + self.steps as f64 * self.dt
    }

    /// Air, stage and clock of this flight.
    pub fn ascent(&self) -> &Ascent {
        &self.ascent
    }

    /// Module evaluations so far, those on the pad included.
    pub fn calls(&self) -> Calls {
        self.ascent.calls.get()
    }

    pub fn finished(&self) -> bool {
        matches!(self.phase, Phase::HotStaging | Phase::OutOfPropellant)
    }

    /// Propellant left in the booster [kg].
    pub fn propellant(&self) -> f64 {
        self.state.m - self.empty_stack
    }

    /// Advance one step; does nothing once finished.
    pub fn try_step(&mut self) -> Result<(), InputError> {
        if self.finished() {
            return Ok(());
        }
        let t = self.time();
        if self.phase == Phase::Held && t >= 0.0 && self.try_lifts(t)? {
            self.phase = Phase::Rising;
        }
        self.state = if self.phase == Phase::Held {
            self.ascent.try_held(&self.pad, self.state.m, t + self.dt)?
        } else {
            self.ascent.try_step(t, &self.state, self.dt, |t, s, air| self.try_command(t, s, air).map(|c| c.0))?
        };
        self.steps += 1;
        self.try_update_phase()?;
        Ok(())
    }

    /// Whether full thrust, less the axial force, exceeds the weight on the pad.
    fn try_lifts(&self, t: f64) -> Result<bool, InputError> {
        let air = self.try_air(t, &self.state)?;
        let up = self.try_local(t, &self.state, &air)?.up;
        let rate = self.ascent.try_rate(t, &self.state, &air, &Command { axis: up, throttle: self.full_throttle(), engines: self.engine_count })?;
        // Held: the pad's own acceleration is ω × (ω × r).
        let spin = Vector3::new(0.0, 0.0, WGS84_OMEGA);
        Ok((rate.dv - spin.cross(&spin.cross(&self.state.r))).dot(&up) > 0.0)
    }

    fn try_update_phase(&mut self) -> Result<(), InputError> {
        let t = self.time();
        if self.phase == Phase::Held {
            return Ok(());
        }
        if self.propellant() <= 0.0 {
            self.phase = Phase::OutOfPropellant;
            return Ok(());
        }
        let air = self.try_air(t, &self.state)?;
        let speed = self.try_local(t, &self.state, &air)?.ground_velocity.norm();
        self.phase = match self.phase {
            Phase::Rising if air.position.h - self.pad.h >= self.programme.tower_clear_height => {
                self.clear_speed = Some(speed);
                Phase::Pitching
            }
            Phase::Pitching if speed >= self.programme.meco_speed => Phase::AfterCutoff { since: t },
            Phase::AfterCutoff { since } if t - since >= self.programme.meco_to_staging => {
                self.ship_guidance = self.try_start_ship_guidance()?;
                Phase::HotStaging
            }
            other => other,
        };
        Ok(())
    }

    fn try_air(&self, t: f64, s: &BodyState) -> Result<AirRelative, InputError> {
        self.ascent.air.try_relative(&s.r, &s.v, self.ascent.try_era(t)?, &Vector3::zeros())
    }

    fn try_local(&self, t: f64, s: &BodyState, air: &AirRelative) -> Result<Local, InputError> {
        let era = self.ascent.try_era(t)?;
        let axes = enu_to_ecef(&air.position);
        let (sin_az, cos_az) = (crate::math::sin(self.programme.azimuth), crate::math::cos(self.programme.azimuth));
        Ok(Local {
            up: ecef_to_eci(&(axes * Vector3::z()), era)?,
            along: ecef_to_eci(&(axes * Vector3::new(sin_az, cos_az, 0.0)), era)?,
            ground_velocity: s.v - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&s.r),
        })
    }

    fn full_throttle(&self) -> f64 {
        let throttle = &self.ascent.stage.engine.throttle;
        throttle[throttle.len() - 1]
    }

    /// The command at one evaluation and its angle above the horizontal [rad].
    fn try_command(&self, t: f64, s: &BodyState, air: &AirRelative) -> Result<(Command, f64), InputError> {
        let local = self.try_local(t, s, air)?;
        let engines = if matches!(self.phase, Phase::AfterCutoff { .. }) { self.programme.engines_after_meco } else { self.engine_count };
        let pitch = self.programme.try_pitch(local.ground_velocity.norm(), self.clear_speed)?;
        let throttle = match self.programme.throttle {
            ThrottleLaw::Full => self.full_throttle(),
            ThrottleLaw::HoldAcceleration(a) => {
                let thrust = a * s.m + self.ascent.stage.try_axial_force(air)?;
                self.ascent.stage.engine.try_throttle_for(thrust / f64::from(engines), air.at.pressure)?
            }
        };
        let axis = crate::math::cos(pitch) * local.along + crate::math::sin(pitch) * local.up;
        Ok((Command { axis, throttle, engines }, pitch))
    }

    /// The flight at the current step. On the pad and after the end the
    /// engines count as off.
    pub fn try_sample(&self) -> Result<Sample, InputError> {
        let (t, s) = (self.time(), &self.state);
        let air = self.try_air(t, s)?;
        let (command, pitch) = self.try_command(t, s, &air)?;
        let engines = if self.phase == Phase::Held || self.finished() { 0 } else { command.engines };
        let (per_engine, _) = self.ascent.stage.engine.eval(command.throttle, air.at.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
        let push = Push { axis: command.axis, pitch, throttle: command.throttle, engines, thrust: f64::from(engines) * per_engine, axial: self.ascent.stage.try_axial_force(&air)? };
        try_sample(&self.ascent, &Moment { t, r: &s.r, v: &s.v, m: s.m }, &push)
    }

    /// Vacuum guidance of the Ship, started once at hot staging from the state there.
    fn try_start_ship_guidance(&self) -> Result<Option<Vector4<f64>>, InputError> {
        self.ascent.count(|c| c.ship_guidance += 1);
        self.ship_start.try_guidance(self.state.r, self.state.v, self.ship_mass)
    }

    /// The Ship from this flight's hot staging on, solving its guidance every
    /// `cycle` seconds and stepping `dt` seconds; an error before hot staging.
    pub fn try_ship_flight(&self, cycle: f64, drag: Drag, dt: f64) -> Result<ShipFlight, InputError> {
        if self.phase != Phase::HotStaging {
            return Err(InputError::OutOfDomain("phase: no hot staging yet"));
        }
        let ShipStart { target, cutoff_height, engines, engine_count, prediction_step } = self.ship_start;
        let state = State { r: self.state.r, v: self.state.v, m: self.ship_mass };
        let plan = ShipPlan { target, cutoff_height, engines, engine_count, cycle, prediction_step, drag, zonals: true };
        ShipFlight::try_new(&self.ascent, state, self.ship_dry, plan, self.time(), dt)
    }

    /// Result of that start.
    pub fn ship_guidance(&self) -> Option<Vector4<f64>> {
        self.ship_guidance
    }

    /// Mass [kg] with which the Ship would reach the target by that guidance
    /// at full thrust; below its dry mass the propellant does not suffice.
    pub fn ship_cutoff_mass(&self) -> Option<f64> {
        self.ship_guidance.map(|g| self.ship_start.cutoff_mass(self.ship_mass, &g))
    }

    /// Geodetic position of the vehicle.
    pub fn try_position(&self) -> Result<Geodetic, InputError> {
        self.try_air(self.time(), &self.state).map(|a| a.position)
    }
}
