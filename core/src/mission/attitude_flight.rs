//! C111: the ascent of the full stack with its attitude computed, from release
//! to hot staging (docs/findings/C111_ascent_control_method.md; rulings 99
//! and 101). Translation, thrust, axial force, throttle law, cutoff and staging are
//! those of C112 (`mission::ascent`, `mission::programme`); added are the normal
//! force of the stack, the turn of the engines and the rotation.
//!
//! Body axes: x̂ along the vehicle to the nose, ŷ in the pitch plane (down
//! range), ẑ in the yaw plane. "Pitch, yaw" below are the components along ŷ
//! and ẑ. A positive attitude error is the nose displaced from the reference
//! towards ŷ (ẑ); a positive engine deflection turns the nose that way.
//!
//! The change of the mass properties while propellant leaves is in
//! `mission::mass_flow` (C106, D-27), used when `Truth::outflow` is given; the
//! inertia of the swinging engines in `mission::engine_swing`.
//! Left out: bending (C106), slosh (C110), rolling moment of the air (no data), engine failure (C133, C139),
//! start and shutdown (C109), force of the grid fins, actuators stalled by the load.

mod linear;

use crate::aero::stack::{NormalForce, Region, StackAero};
use crate::aero::table::CoeffTable;
use crate::check::{finite, finite_all, non_negative, positive, InputError};
use crate::env::earth::{ecef_to_eci, eci_to_ecef, enu_to_ecef, geodetic_to_ecef, Geodetic, WGS84_OMEGA};
use crate::env::flight::AirRelative;
use crate::gnc::attitude::{try_allocate, try_gains, Actuator, ActuatorState, Gains, Plant};
use crate::gnc::command_limit::{CommandLimits, Told};
use crate::gnc::rate_limit::{Compensation, Limited};
use crate::mission::ascent::{Ascent, Command};
use crate::mission::engine_swing::EngineSwing;
use crate::mission::mass_flow::Outflow;
use crate::mission::booster::{Phase, ShipStart};
use crate::mission::programme::{Programme, ThrottleLaw};
use crate::physics::{try_rk4_step, BodyDeriv, BodyState};
use nalgebra::{Matrix3, Quaternion, Rotation3, UnitQuaternion, Vector2, Vector3};

/// Mass properties against the propellant left in the booster [kg].
#[derive(Clone, Debug)]
pub struct MassProperties {
    /// Height of the centre of mass above the base [m].
    pub centre: CoeffTable,
    /// Moments of inertia about it, across and along the vehicle [kg m²].
    pub across: CoeffTable,
    pub along: CoeffTable,
    /// Distance of the centre of mass from the axis [m].
    pub offset: CoeffTable,
}

/// The engines that swing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gimbal {
    /// Engines that swing, before and after main engine cutoff.
    pub engines: u32,
    pub engines_after_meco: u32,
    /// Mean distance of these engines from the axis, before and after [m].
    pub roll_arm: f64,
    pub roll_arm_after_meco: f64,
    /// Height of the pivots above the base [m].
    pub pivot: f64,
    pub actuator: Actuator,
    /// One of them, for the reaction of its own inertia.
    pub engine: EngineSwing,
}

/// Damping moment of the air: +ρ V S max(κ_ℓ ℓ², κ_L L²) ω per plane, only
/// between two Mach numbers. Positive κ drives the motion (the case of
/// C107 part 2e); all zero is the other case.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Damping {
    /// (pitch, yaw), with the distance from the centre of mass to the base.
    pub by_arm: Vector2<f64>,
    /// (pitch, yaw), with the length of the vehicle.
    pub by_length: Vector2<f64>,
    pub length: f64,
    pub mach: [f64; 2],
}

impl Damping {
    fn check(&self) -> Result<(), InputError> {
        finite_all("damping", self.by_arm.iter().chain(self.by_length.iter()))?;
        non_negative("damping length", self.length)?;
        self.mach.into_iter().try_for_each(|m| non_negative("damping mach", m))?;
        if self.mach[0] > self.mach[1] {
            return Err(InputError::OutOfDomain("damping mach: lower limit above the upper"));
        }
        Ok(())
    }
}

/// The vehicle as it is flown.
#[derive(Clone, Debug)]
pub struct Truth {
    pub aero: StackAero,
    /// Constant offset of the body coefficient (pitch, yaw): its size, and the
    /// direction in which its MOMENT turns the nose. The force points the other
    /// way while the body's force acts below the centre of mass (ruling 103).
    pub aero_offset: Vector2<f64>,
    /// The side the offset stays on, 1 or -1; None: at every moment the one that turns
    /// the vehicle the way `aero_offset` points (ruling 137).
    pub offset_side: Option<f64>,
    pub mass: MassProperties,
    /// Direction in which the centre of mass lies off the axis (unit or zero).
    pub offset_direction: Vector2<f64>,
    /// Direction error of the thrust of all engines [rad] (pitch, yaw).
    pub misalignment: Vector2<f64>,
    pub damping: Damping,
    pub gimbal: Gimbal,
    /// None: the vehicle turns like a rigid body of the mass it has now.
    pub outflow: Option<Outflow>,
}

/// The vehicle as the flight computer believes it to be.
#[derive(Clone, Debug)]
pub struct Nominal {
    /// Slope C_Nα [1/rad] and C_Nα x [m/rad] against Mach number, per plane.
    pub slope: [CoeffTable; 2],
    pub slope_moment: [CoeffTable; 2],
    pub mass: MassProperties,
    pub pivot: f64,
}

/// The control law: frequency [rad/s], damping, share κ of the attitude gain
/// given to the angle of attack (0 is the case that counts), factor on the
/// gains of all three axes, attitude and rate (1; others for the checks), and
/// control period [s].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub omega: f64,
    pub zeta: f64,
    pub load_relief: f64,
    pub gain_factor: Vector2<f64>,
    pub period: f64,
    /// Integration steps per control period.
    pub substeps: u32,
}

/// Where the vehicle is told to point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reference {
    /// The table of the programme (C112).
    Table,
    /// Vertical until `time` [s], then tipped by `angle` [rad] until the
    /// Earth-relative velocity has turned as far, then along that velocity.
    GravityTurn { time: f64, angle: f64 },
}

/// A gust or one component of turbulence: speed [m/s] against height above the geoid [m], held at the
/// ends of the table, in one direction (east, north, up; unit).
#[derive(Clone, Debug)]
pub struct GustShape {
    pub speed: CoeffTable,
    pub direction: Vector3<f64>,
}

impl GustShape {
    pub fn try_at(&self, height: f64) -> Result<Vector3<f64>, InputError> {
        finite("height", height)?;
        let axis = &self.speed.axes[0];
        let speed = self.speed.try_eval(&[height.clamp(axis[0], axis[axis.len() - 1])])?.ok_or(InputError::OutOfDomain("height"))?;
        Ok(self.direction * speed)
    }
}

/// Everything that stays the same during the flight.
#[derive(Clone, Debug)]
pub struct Setup {
    pub ascent: Ascent,
    pub programme: Programme,
    pub reference: Reference,
    /// Limits on how the direction that is told turns, from the pad to hot staging
    /// (ruling 148); None: told as the reference says.
    pub command_limits: Option<CommandLimits>,
    /// Rate limiter with phase compensation between the sharing of the deflection and
    /// the actuators, one each for pitch, yaw and roll (ruling 154); None: none.
    pub compensation: Option<Compensation>,
    pub engine_count: u32,
    pub pad: Geodetic,
    /// Stack without booster propellant [kg].
    pub empty_stack: f64,
    pub truth: Truth,
    pub nominal: Nominal,
    pub law: Law,
    /// All added to the wind of the air; none is allowed.
    pub gusts: Vec<GustShape>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    HotStaging,
    OutOfPropellant,
    /// The angle of attack left the tables: not known, neither passed nor
    /// "more than the vehicle can bear" (ruling 102).
    OutsideTables,
    /// Back at the height of the pad.
    HitGround,
}

/// What one control cycle saw, true values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cycle {
    pub t: f64,
    pub height: f64,
    /// Horizontal distance from the pad [m].
    pub drift: f64,
    pub mach: f64,
    pub dynamic_pressure: f64,
    /// Angle of attack [deg] and attitude error [rad] (pitch, yaw).
    pub alpha: Vector2<f64>,
    pub error: Vector2<f64>,
    pub rate: Vector2<f64>,
    /// Deflection of the engines [rad] and the one that would balance the
    /// steady moments at this moment.
    pub deflection: Vector2<f64>,
    /// Deflection that turns the vehicle about its axis [rad].
    pub roll: f64,
    pub trim: Vector2<f64>,
    /// Set of tables the force came from.
    pub region: Region,
    /// Aerodynamic moment over the largest moment of the engines.
    pub aero_share: f64,
    /// Side of the constant offset of the body, 1 or -1; 0 without one.
    pub offset_side: f64,
    pub gains: [Gains; 2],
    /// Direction the axis is told to take, and the one the reference wants: the same
    /// without limits on the command (ECI, unit).
    pub told: Vector3<f64>,
    pub wanted: Vector3<f64>,
}

pub struct AttitudeFlight {
    setup: Setup,
    pub state: BodyState,
    pub phase: Phase,
    clear_speed: Option<f64>,
    actuators: [ActuatorState; 3],
    /// The limiters of pitch, yaw and roll.
    limiters: [Limited; 3],
    /// Command computed in the last cycle; it acts in this one.
    waiting: Vector3<f64>,
    /// What the limits on the command told last; None before the first cycle.
    told: Option<Told>,
    cycles: u64,
    ending: Option<Ending>,
}

/// Directions and speeds at one evaluation.
pub(crate) struct Local {
    pub(crate) up: Vector3<f64>,
    pub(crate) along: Vector3<f64>,
    pub(crate) ground_velocity: Vector3<f64>,
}

/// Engines at one evaluation: throttle, number, thrust of one [N], and those
/// that swing with their arm for roll.
pub(crate) struct Engines {
    pub(crate) throttle: f64,
    pub(crate) running: u32,
    each: f64,
    swinging: f64,
    roll_arm: f64,
}

impl MassProperties {
    pub(crate) fn at(table: &CoeffTable, propellant: f64) -> Result<f64, InputError> {
        finite("propellant", propellant)?;
        let axis = &table.axes[0];
        table.try_eval(&[propellant.clamp(axis[0], axis[axis.len() - 1])])?.ok_or(InputError::OutOfDomain("propellant"))
    }

    /// Change per kg of propellant: that of the stretch of the table `at` reads,
    /// so that both describe the same body; 0 where `at` holds the end value.
    pub(crate) fn slope(table: &CoeffTable, propellant: f64) -> f64 {
        let (axis, last) = (&table.axes[0], table.axes[0].len() - 1);
        if propellant < axis[0] || propellant > axis[last] {
            return 0.0;
        }
        let i = axis.partition_point(|x| *x <= propellant).clamp(1, last);
        (table.values[i] - table.values[i - 1]) / (axis[i] - axis[i - 1])
    }
}

/// Table value at `mach`, held outside its ends.
fn held(table: &CoeffTable, mach: f64) -> Result<f64, InputError> {
    MassProperties::at(table, mach)
}

impl Setup {
    fn check(&self) -> Result<(), InputError> {
        positive("empty_stack", self.empty_stack)?;
        positive("control period", self.law.period)?;
        self.command_limits.iter().try_for_each(CommandLimits::check)?;
        self.compensation.iter().try_for_each(Compensation::check)?;
        non_negative("load relief", self.law.load_relief)?;
        finite_all("gain factor", self.law.gain_factor.iter())?;
        finite_all("misalignment", self.truth.misalignment.iter())?;
        finite_all("offset direction", self.truth.offset_direction.iter())?;
        if let Some(outflow) = &self.truth.outflow {
            outflow.check()?;
        }
        if let Reference::GravityTurn { time, angle } = self.reference {
            finite_all("gravity turn", [&time, &angle])?;
        }
        self.truth.damping.check()?;
        finite_all("aerodynamic offset", self.truth.aero_offset.iter())?;
        if self.truth.offset_side.is_some_and(|side| side.abs() != 1.0) {
            return Err(InputError::OutOfDomain("offset side: neither 1 nor -1"));
        }
        finite_all("gusts", self.gusts.iter().flat_map(|g| g.direction.iter()))?;
        self.programme.check()?;
        let g = &self.truth.gimbal;
        finite_all("pivots", [&g.pivot, &self.nominal.pivot])?;
        positive("roll arm", g.roll_arm)?;
        positive("roll arm after cutoff", g.roll_arm_after_meco)?;
        g.actuator.check()?;
        g.engine.check()?;
        if self.law.substeps == 0 {
            return Err(InputError::OutOfDomain("substeps"));
        }
        if g.engines == 0 || g.engines > self.engine_count || g.engines_after_meco == 0 || g.engines_after_meco > self.programme.engines_after_meco {
            return Err(InputError::OutOfDomain("engines that swing"));
        }
        Ok(())
    }

    pub(crate) fn try_local(&self, t: f64, s: &BodyState, air: &AirRelative) -> Result<Local, InputError> {
        let era = self.ascent.try_era(t)?;
        let axes = enu_to_ecef(&air.position);
        let (sin_az, cos_az) = (crate::math::sin(self.programme.azimuth), crate::math::cos(self.programme.azimuth));
        Ok(Local {
            up: ecef_to_eci(&(axes * Vector3::z()), era)?,
            along: ecef_to_eci(&(axes * Vector3::new(sin_az, cos_az, 0.0)), era)?,
            ground_velocity: s.v - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&s.r),
        })
    }

    /// The air with the gusts added.
    pub(crate) fn try_air(&self, t: f64, s: &BodyState) -> Result<AirRelative, InputError> {
        let era = self.ascent.try_era(t)?;
        let air = self.ascent.air.try_relative(&s.r, &s.v, era, &Vector3::zeros())?;
        if self.gusts.is_empty() {
            return Ok(air);
        }
        let local = self.gusts.iter().try_fold(Vector3::zeros(), |sum, g| Ok::<_, InputError>(sum + g.try_at(air.at.height)?))?;
        let extra = ecef_to_eci(&(enu_to_ecef(&air.position) * local), era)?;
        Ok(AirRelative { velocity_eci: air.velocity_eci - extra, ..air })
    }

    pub(crate) fn try_engines(&self, s: &BodyState, air: &AirRelative, phase: Phase) -> Result<Engines, InputError> {
        let (stage, g) = (&self.ascent.stage, &self.truth.gimbal);
        let after = matches!(phase, Phase::AfterCutoff { .. });
        let running = if after { self.programme.engines_after_meco } else { self.engine_count };
        let throttle = match self.programme.throttle {
            ThrottleLaw::Full => stage.engine.throttle[stage.engine.throttle.len() - 1],
            ThrottleLaw::HoldAcceleration(a) => stage.engine.try_throttle_for((a * s.m + stage.try_axial_force(air)?) / f64::from(running), air.at.pressure)?,
        };
        let (each, _) = stage.engine.eval(throttle, air.at.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
        let (swinging, roll_arm) = if after { (g.engines_after_meco, g.roll_arm_after_meco) } else { (g.engines, g.roll_arm) };
        Ok(Engines { throttle, running, each, swinging: f64::from(swinging), roll_arm })
    }

    /// What is told `dt` [s] after `told` when the reference wants `wanted`; None
    /// without limits. The first time it is at rest where it is wanted.
    pub(crate) fn try_told(&self, told: Option<&Told>, wanted: &Vector3<f64>, dt: f64) -> Result<Option<Told>, InputError> {
        self.command_limits.map(|limits| match told {
            Some(told) => limits.try_next(told, wanted, dt),
            None => Told::try_at_rest(wanted, dt),
        }).transpose()
    }

    /// Direction the reference wants the long axis to take (ECI, unit).
    pub(crate) fn try_reference(&self, t: f64, local: &Local, clear_speed: Option<f64>) -> Result<Vector3<f64>, InputError> {
        let tipped = |from_vertical: f64| crate::math::sin(from_vertical) * local.along + crate::math::cos(from_vertical) * local.up;
        match self.reference {
            Reference::Table => {
                let pitch = self.programme.try_pitch(local.ground_velocity.norm(), clear_speed)?;
                Ok(crate::math::cos(pitch) * local.along + crate::math::sin(pitch) * local.up)
            }
            Reference::GravityTurn { time, .. } if t < time => Ok(local.up),
            Reference::GravityTurn { angle, .. } => {
                let v = &local.ground_velocity;
                let turned = v.norm() > 0.0 && crate::math::atan2(v.dot(&local.along), v.dot(&local.up)) >= angle;
                Ok(if turned { v.normalize() } else { tipped(angle) })
            }
        }
    }
}

fn on_side(plain: NormalForce, extra: Option<NormalForce>, side: f64) -> NormalForce {
    extra.map_or(plain, |x| NormalForce { force: plain.force + x.force * side, moment: plain.moment + x.moment * side, ..plain })
}

/// Angle of attack [deg] (pitch, yaw) of a stream with these body components.
fn angle_of_attack(v: &Vector3<f64>) -> Vector2<f64> {
    let across = Vector2::new(-v.y, -v.z);
    let size = across.norm();
    if size > 0.0 { across * (crate::math::atan2(size, v.x).to_degrees() / size) } else { Vector2::zeros() }
}

/// Body axes with x̂ along `axis` (unit) and ẑ as close to up × along as it can
/// be: exactly that when the axis lies in the launch plane.
fn body_axes(axis: &Vector3<f64>, local: &Local) -> Matrix3<f64> {
    let y = local.up.cross(&local.along).cross(axis).normalize();
    Matrix3::from_columns(&[*axis, y, axis.cross(&y)])
}

/// Engines at one evaluation (pitch, yaw, roll): deflection [rad] and its
/// second derivative [rad/s²], the mean over the step.
struct Swing {
    angle: Vector3<f64>,
    acceleration: Vector3<f64>,
}

/// Force [N] across the axis (pitch, yaw) and moments [N m]: roll, and the ones
/// that turn the nose towards ŷ and ẑ.
struct Across {
    force: Vector2<f64>,
    axial_loss: f64,
    roll: f64,
    moment: Vector2<f64>,
}

impl AttitudeFlight {
    /// On the pad at T+0, upright, with full tanks, released at the first step.
    pub fn try_new(setup: Setup, booster_propellant: f64) -> Result<Self, InputError> {
        setup.check()?;
        positive("booster_propellant", booster_propellant)?;
        let held = setup.ascent.try_held(&setup.pad, setup.empty_stack + booster_propellant, 0.0)?;
        let air = setup.try_air(0.0, &held)?;
        let local = setup.try_local(0.0, &held, &air)?;
        let axes = body_axes(&local.up, &local);
        let q = UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(axes)).into_inner();
        // it turns with the Earth until release
        let w = axes.transpose() * Vector3::new(0.0, 0.0, WGS84_OMEGA);
        Ok(Self { setup, state: BodyState { q, w, ..held }, phase: Phase::Rising, clear_speed: None, actuators: [ActuatorState::default(); 3], limiters: [Limited::default(); 3], waiting: Vector3::zeros(), told: None, cycles: 0, ending: None })
    }

    /// Height above the geoid [m] of a state at time `t` [s].
    pub fn try_height(&self, t: f64, state: &BodyState) -> Result<f64, InputError> {
        Ok(self.setup.try_air(t, state)?.at.height)
    }

    /// Speed of sound [m/s] there.
    pub fn try_speed_of_sound(&self, t: f64, state: &BodyState) -> Result<f64, InputError> {
        Ok(self.setup.try_air(t, state)?.at.speed_of_sound)
    }

    /// Throttle of the engines there, in the phase the flight is in.
    pub fn try_throttle(&self, t: f64, state: &BodyState) -> Result<f64, InputError> {
        Ok(self.setup.try_engines(state, &self.setup.try_air(t, state)?, self.phase)?.throttle)
    }

    /// Position [m] and speed over the ground [m/s], Earth-fixed axes.
    pub fn try_over_ground(&self, t: f64, state: &BodyState) -> Result<[Vector3<f64>; 2], InputError> {
        let era = self.setup.ascent.try_era(t)?;
        let speed = state.v - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(&state.r);
        Ok([eci_to_ecef(&state.r, era)?, eci_to_ecef(&speed, era)?])
    }

    /// What a cycle would see at time `t` [s] with this position, speed and mass
    /// and the axis exactly along `axis`, engines still, in the wind with `gusts`:
    /// the static picture for choosing the gusts, not a flight. None outside the
    /// tables. This moves the flight there: keep one for this purpose only.
    pub fn try_static(&mut self, t: f64, state: &BodyState, axis: &Vector3<f64>, gusts: Vec<GustShape>) -> Result<Option<Cycle>, InputError> {
        non_negative("t", t)?;
        state.check()?;
        if !((axis.norm() - 1.0).abs() <= f64::EPSILON.sqrt()) {
            return Err(InputError::OutOfDomain("axis: not a unit vector"));
        }
        self.setup.gusts = gusts;
        let local = self.setup.try_local(t, state, &self.setup.try_air(t, state)?)?;
        let q = UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(body_axes(axis, &local))).into_inner();
        self.state = BodyState { q, w: Vector3::zeros(), ..*state };
        self.phase = Phase::Pitching;
        self.cycles = (t / self.setup.law.period).round() as u64;
        self.actuators = [ActuatorState::default(); 3];
        self.limiters = [Limited::default(); 3];
        self.told = None;
        Ok(self.try_cycle()?.map(|c| c.1))
    }

    pub fn time(&self) -> f64 {
        self.cycles as f64 * self.setup.law.period
    }

    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    pub fn propellant(&self) -> f64 {
        self.state.m - self.setup.empty_stack
    }

    fn rotation(s: &BodyState) -> Matrix3<f64> {
        UnitQuaternion::from_quaternion(s.q).to_rotation_matrix().into_inner()
    }

    /// Coefficients of the air on the true vehicle; None outside the tables.
    fn try_aero(&self, axes: &Matrix3<f64>, air: &AirRelative, centre: f64) -> Result<Option<(NormalForce, Vector2<f64>)>, InputError> {
        let body = axes.transpose() * air.velocity_eci;
        let alpha = angle_of_attack(&body);
        let mach = air.velocity_eci.norm() / air.at.speed_of_sound;
        Ok(self.try_aero_at(mach, &alpha, centre)?.map(|f| (f, alpha)))
    }

    fn try_aero_at(&self, mach: f64, alpha: &Vector2<f64>, centre: f64) -> Result<Option<NormalForce>, InputError> {
        Ok(self.try_offset(mach, alpha)?.map(|(plain, extra)| on_side(plain, extra, self.offset_side(&extra, centre))))
    }

    /// The side on which the offset turns the vehicle the way it points itself, 1 or -1.
    /// It changes where the force of the body passes the centre of mass, and the force
    /// then jumps by twice the offset. That is our choice of the worst, no property of
    /// the air: a slope is taken with one side at both ends (ruling 133).
    fn offset_side(&self, extra: &Option<NormalForce>, centre: f64) -> f64 {
        if let Some(side) = self.setup.truth.offset_side {
            return side;
        }
        if extra.is_some_and(|x| x.about(centre).dot(&self.setup.truth.aero_offset) < 0.0) { -1.0 } else { 1.0 }
    }

    /// Without the constant offset of the body, and what the offset adds, if there is one.
    fn try_offset(&self, mach: f64, alpha: &Vector2<f64>) -> Result<Option<(NormalForce, Option<NormalForce>)>, InputError> {
        let truth = &self.setup.truth;
        let Some(plain) = truth.aero.try_eval(mach, alpha, &Vector2::zeros())? else { return Ok(None) };
        if truth.aero_offset == Vector2::zeros() {
            return Ok(Some((plain, None)));
        }
        let Some(with) = truth.aero.try_eval(mach, alpha, &truth.aero_offset)? else { return Ok(None) };
        Ok(Some((plain, Some(NormalForce { force: with.force - plain.force, moment: with.moment - plain.moment, ..plain }))))
    }

    /// Moments that act without any deflection, and the moment per radian of it.
    fn try_steady(&self, s: &BodyState, air: &AirRelative, engines: &Engines, aero: &NormalForce) -> Result<(Vector2<f64>, f64), InputError> {
        let (truth, propellant) = (&self.setup.truth, s.m - self.setup.empty_stack);
        let centre = MassProperties::at(&truth.mass.centre, propellant)?;
        let arm = centre - truth.gimbal.pivot;
        let thrust = f64::from(engines.running) * engines.each;
        let axial = self.setup.ascent.stage.try_axial_force(air)?;
        let area = self.setup.ascent.stage.reference_area;
        let offset = truth.offset_direction * MassProperties::at(&truth.mass.offset, propellant)?;
        let moment = aero.about(centre) * (air.dynamic_pressure() * area) + offset * (thrust - axial) + truth.misalignment.map(crate::math::sin) * (thrust * arm);
        Ok((moment, engines.swinging * engines.each * arm))
    }

    fn try_across(&self, s: &BodyState, air: &AirRelative, engines: &Engines, aero: &NormalForce, d: &Swing) -> Result<Across, InputError> {
        let (truth, Swing { angle: d, acceleration }) = (&self.setup.truth, d);
        let arm = MassProperties::at(&truth.mass.centre, s.m - self.setup.empty_stack)? - truth.gimbal.pivot;
        let (push, turn) = (engines.swinging * truth.gimbal.engine.push(), engines.swinging * truth.gimbal.engine.turn(arm));
        let (steady, per_radian) = self.try_steady(s, air, engines, aero)?;
        let (turned, swung) = (Vector2::new(crate::math::sin(d.x), crate::math::sin(d.y)), engines.swinging * engines.each);
        let thrust = f64::from(engines.running) * engines.each;
        let force = aero.force * (air.dynamic_pressure() * self.setup.ascent.stage.reference_area) - turned * swung - truth.misalignment.map(crate::math::sin) * thrust - acceleration.xy() * push;
        Ok(Across { force, axial_loss: swung * (1.0 - crate::math::cos(d.norm())), roll: swung * engines.roll_arm * crate::math::sin(d.z) + push * engines.roll_arm * acceleration.z, moment: steady + turned * per_radian + self.try_damping(s, air)? + acceleration.xy() * turn })
    }

    fn try_damping(&self, s: &BodyState, air: &AirRelative) -> Result<Vector2<f64>, InputError> {
        let (d, speed) = (&self.setup.truth.damping, air.velocity_eci.norm());
        let mach = speed / air.at.speed_of_sound;
        if mach < d.mach[0] || mach > d.mach[1] {
            return Ok(Vector2::zeros());
        }
        let arm = MassProperties::at(&self.setup.truth.mass.centre, s.m - self.setup.empty_stack)?;
        let size = |k: usize| (d.by_arm[k] * arm * arm).max(d.by_length[k] * d.length * d.length);
        let scale = air.at.air.density * speed * self.setup.ascent.stage.reference_area;
        Ok(Vector2::new(size(0) * s.w.z, -size(1) * s.w.y) * scale)
    }

    /// Rate of change with the engines at `d`; None
    /// outside the aerodynamic tables.
    fn try_rate(&self, t: f64, s: &BodyState, d: &Swing) -> Result<Option<BodyDeriv>, InputError> {
        let air = self.setup.try_air(t, s)?;
        let axes = Self::rotation(s);
        let centre = MassProperties::at(&self.setup.truth.mass.centre, s.m - self.setup.empty_stack)?;
        let Some((aero, _)) = self.try_aero(&axes, &air, centre)? else { return Ok(None) };
        let engines = self.setup.try_engines(s, &air, self.phase)?;
        let across = self.try_across(s, &air, &engines, &aero, d)?;
        let along = self.setup.ascent.try_rate(t, s, &air, &Command { axis: axes.column(0).into(), throttle: engines.throttle, engines: engines.running })?;
        let force = Vector3::new(-across.axial_loss, across.force.x, across.force.y);
        let propellant = s.m - self.setup.empty_stack;
        let mass = &self.setup.truth.mass;
        let torque = Vector3::new(across.roll, -across.moment.y, across.moment.x);
        let dq = s.q * Quaternion::from_parts(0.0, s.w) * 0.5;
        if let Some(outflow) = &self.setup.truth.outflow {
            let after = matches!(self.phase, Phase::AfterCutoff { .. });
            let leaving = outflow.try_leaving(s, mass, &self.setup.truth.offset_direction, propellant, along.dm, after, &torque)?;
            return Ok(Some(BodyDeriv { dv: along.dv + axes * (force + leaving.force) / s.m, dq, dw: leaving.dw, ..along }));
        }
        let wide = MassProperties::at(&mass.across, propellant)?;
        let inertia = Vector3::new(MassProperties::at(&mass.along, propellant)?, wide, wide);
        let dw = (torque - s.w.cross(&inertia.component_mul(&s.w))).component_div(&inertia);
        Ok(Some(BodyDeriv { dv: along.dv + axes * force / s.m, dq, dw, ..along }))
    }

    /// The flight computer: the command for the next cycle and what it saw.
    fn try_cycle(&self) -> Result<Option<(Vector3<f64>, Cycle, Option<Told>)>, InputError> {
        let (t, s, law) = (self.time(), &self.state, &self.setup.law);
        let air = self.setup.try_air(t, s)?;
        let axes = Self::rotation(s);
        let centre = MassProperties::at(&self.setup.truth.mass.centre, self.propellant())?;
        let Some((aero, alpha)) = self.try_aero(&axes, &air, centre)? else { return Ok(None) };
        let local = self.setup.try_local(t, s, &air)?;
        let engines = self.setup.try_engines(s, &air, self.phase)?;
        let wanted = self.setup.try_reference(t, &local, self.clear_speed)?;
        let told = self.setup.try_told(self.told.as_ref(), &wanted, law.period)?;
        let axis = told.map_or(wanted, |told| told.axis);
        let error = angle_of_attack(&(axes.transpose() * axis)).map(f64::to_radians);
        let rate = Vector2::new(s.w.z, -s.w.y);
        let mach = air.velocity_eci.norm() / air.at.speed_of_sound;
        let gains = self.try_schedule(mach, air.dynamic_pressure(), &engines)?;
        let ask = |k: usize| {
            let g = &gains[k];
            let mixed = (1.0 - law.load_relief) * error[k] + law.load_relief * alpha[k].to_radians();
            Gains { proportional: g.proportional * law.gain_factor.x, derivative: g.derivative * law.gain_factor.y }.command(mixed, rate[k])
        };
        let roll = self.try_roll_command(&engines)?;
        let limit = self.setup.truth.gimbal.actuator.angle_limit;
        let command = try_allocate(ask(0), ask(1), roll, limit)?;
        let (steady, per_radian) = self.try_steady(s, &air, &engines, &aero)?;
        let aero_moment = aero.about(centre) * (air.dynamic_pressure() * self.setup.ascent.stage.reference_area);
        let offset_side = self.try_offset(mach, &alpha)?.and_then(|(_, extra)| extra).map_or(0.0, |extra| self.offset_side(&Some(extra), centre));
        let seen = Cycle { t, height: air.at.height, drift: self.try_drift(&air.position)?, mach, dynamic_pressure: air.dynamic_pressure(), alpha, error, rate, deflection: Vector2::new(self.actuators[0].angle, self.actuators[1].angle), roll: self.actuators[2].angle, trim: -steady / per_radian, region: aero.region, aero_share: aero_moment.norm() / (per_radian * crate::math::sin(limit)), offset_side, gains, told: axis, wanted };
        Ok(Some((Vector3::new(command.pitch, command.yaw, command.roll), seen, told)))
    }

    /// Horizontal distance from the pad [m], in the horizon plane of the pad.
    fn try_drift(&self, position: &Geodetic) -> Result<f64, InputError> {
        let pad = &self.setup.pad;
        let apart = enu_to_ecef(pad).transpose() * (geodetic_to_ecef(position)? - geodetic_to_ecef(pad)?);
        let drift = apart.xy().norm();
        finite("drift", drift)?;
        Ok(drift)
    }

    /// Gains of both planes from the nominal vehicle (method, section 3).
    fn try_schedule(&self, mach: f64, pressure: f64, engines: &Engines) -> Result<[Gains; 2], InputError> {
        let (n, law) = (&self.setup.nominal, &self.setup.law);
        let centre = MassProperties::at(&n.mass.centre, self.propellant())?;
        let inertia = MassProperties::at(&n.mass.across, self.propellant())?;
        let scale = pressure * self.setup.ascent.stage.reference_area;
        let gains = |k: usize| -> Result<Gains, InputError> {
            let aero_moment = scale * (held(&n.slope_moment[k], mach)? - centre * held(&n.slope[k], mach)?);
            try_gains(&Plant { inertia, aero_moment, control_moment: engines.swinging * engines.each * (centre - n.pivot) }, law.omega, law.zeta)
        };
        Ok([gains(0)?, gains(1)?])
    }

    /// Roll is held at rest with the same frequency and damping; its error is
    /// the roll rate and the angle turned since release is not corrected.
    fn try_roll_command(&self, engines: &Engines) -> Result<f64, InputError> {
        let law = &self.setup.law;
        let gains = self.try_roll_gains(engines)?;
        Ok(Gains { derivative: gains.derivative * law.gain_factor.y, ..gains }.command(0.0, self.state.w.x))
    }

    fn try_roll_gains(&self, engines: &Engines) -> Result<Gains, InputError> {
        let (inertia, law) = (MassProperties::at(&self.setup.nominal.mass.along, self.propellant())?, &self.setup.law);
        try_gains(&Plant { inertia, aero_moment: 0.0, control_moment: engines.swinging * engines.each * engines.roll_arm }, law.omega, law.zeta)
    }

    /// One control period. The command of the cycle before acts in it (a delay
    /// of one period). None once the flight has ended.
    pub fn try_cycle_step(&mut self) -> Result<Option<Cycle>, InputError> {
        if self.ending.is_some() {
            return Ok(None);
        }
        let Some((next, seen, told)) = self.try_cycle()? else {
            self.ending = Some(Ending::OutsideTables);
            return Ok(None);
        };
        self.told = told;
        let next = self.try_compensated(next)?;
        self.try_advance(next, seen)
    }

    /// What the limiters let through of `command` [rad].
    fn try_compensated(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>, InputError> {
        let Some(compensation) = &self.setup.compensation else { return Ok(command) };
        for (k, limiter) in self.limiters.iter_mut().enumerate() {
            *limiter = compensation.try_next(limiter, command[k], self.setup.law.period)?;
        }
        Ok(Vector3::from_fn(|k, _| self.limiters[k].output))
    }

    /// The same with `command` [rad] (pitch, yaw, roll) in place of the flight
    /// computer's: for the response of the vehicle alone.
    pub fn try_commanded_step(&mut self, command: &Vector3<f64>) -> Result<Option<Cycle>, InputError> {
        finite_all("command", command.iter())?;
        if self.ending.is_some() {
            return Ok(None);
        }
        let Some((_, seen, told)) = self.try_cycle()? else {
            self.ending = Some(Ending::OutsideTables);
            return Ok(None);
        };
        self.told = told;
        self.try_advance(*command, seen)
    }

    fn try_advance(&mut self, next: Vector3<f64>, seen: Cycle) -> Result<Option<Cycle>, InputError> {
        let command = self.waiting;
        let dt = self.setup.law.period / f64::from(self.setup.law.substeps);
        for i in 0..self.setup.law.substeps {
            if !self.try_substep(self.time() + f64::from(i) * dt, &command, dt)? {
                self.ending = Some(Ending::OutsideTables);
                return Ok(Some(seen));
            }
        }
        self.waiting = next;
        self.cycles += 1;
        self.try_update_phase()?;
        Ok(Some(seen))
    }

    /// False when the flight left the tables. The engines move linearly between
    /// the ends of the actuator step.
    fn try_substep(&mut self, t: f64, command: &Vector3<f64>, dt: f64) -> Result<bool, InputError> {
        let actuator = &self.setup.truth.gimbal.actuator;
        let mut after = self.actuators;
        for (k, a) in after.iter_mut().enumerate() {
            *a = actuator.try_step(&self.actuators[k], command[k], dt)?;
        }
        let angles = |a: &[ActuatorState; 3]| Vector3::new(a[0].angle, a[1].angle, a[2].angle);
        let (from, to) = (angles(&self.actuators), angles(&after));
        let acceleration = Vector3::from_fn(|k, _| self.actuators[k].mean_acceleration(&after[k], dt));
        let mut inside = true;
        let still = BodyDeriv { dr: Vector3::zeros(), dv: Vector3::zeros(), dq: Quaternion::from_parts(0.0, Vector3::zeros()), dw: Vector3::zeros(), dm: 0.0 };
        let next = try_rk4_step(t, &self.state, dt, |at, s| -> Result<BodyDeriv, InputError> {
            let rate = self.try_rate(at, s, &Swing { angle: from + (to - from) * ((at - t) / dt), acceleration })?;
            inside &= rate.is_some();
            Ok(rate.unwrap_or(still))
        })?;
        if inside {
            self.state = next;
            self.actuators = after;
        }
        Ok(inside)
    }

    /// Mass [kg] with which a Ship of `ship_mass` reaches the target of `start`
    /// from this flight's hot staging, by the guidance of C112; None when the
    /// target is not found, an error before hot staging. Ship and stack count as
    /// the same point; the attitude left at hot staging is not used.
    pub fn try_ship_cutoff_mass(&self, start: &ShipStart, ship_mass: f64) -> Result<Option<f64>, InputError> {
        positive("ship_mass", ship_mass)?;
        if self.ending != Some(Ending::HotStaging) {
            return Err(InputError::OutOfDomain("phase: no hot staging yet"));
        }
        Ok(start.try_guidance(self.state.r, self.state.v, ship_mass)?.map(|g| start.cutoff_mass(ship_mass, &g)))
    }

    fn try_update_phase(&mut self) -> Result<(), InputError> {
        let (t, programme) = (self.time(), &self.setup.programme);
        if self.propellant() <= 0.0 {
            self.phase = Phase::OutOfPropellant;
            self.ending = Some(Ending::OutOfPropellant);
            return Ok(());
        }
        let air = self.setup.try_air(t, &self.state)?;
        if air.position.h < self.setup.pad.h {
            self.ending = Some(Ending::HitGround);
            return Ok(());
        }
        let speed = self.setup.try_local(t, &self.state, &air)?.ground_velocity.norm();
        match self.phase {
            Phase::Rising if air.position.h - self.setup.pad.h >= programme.tower_clear_height => {
                self.clear_speed = Some(speed);
                self.phase = Phase::Pitching;
            }
            Phase::Pitching if speed >= programme.meco_speed => self.phase = Phase::AfterCutoff { since: t },
            Phase::AfterCutoff { since } if t - since >= programme.meco_to_staging => {
                self.phase = Phase::HotStaging;
                self.ending = Some(Ending::HotStaging);
            }
            _ => {}
        }
        Ok(())
    }
}
