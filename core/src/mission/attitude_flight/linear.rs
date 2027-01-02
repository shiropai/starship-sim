//! C111 (method, sections 2.4 and 5): the flight at one moment as the linear
//! system of `gnc::ascent_linear`, one plane at a time, for the margins.
//!
//! `try_planes` takes every coefficient from the functions the flight itself
//! uses. `try_planes_by_difference` turns, moves and spins the vehicle a little
//! and looks only at the rate of change of the whole flight; the two are
//! compared, relative differences only (supervisor ruling 110, section 5 item 3).
//!
//! Left out: what `gnc::ascent_linear` leaves out. The slope of the air is that
//! at the angle of attack of this moment, that of the constant offset of the
//! body coefficient with it: its force is fixed, where it acts is not.

use super::{AttitudeFlight, MassProperties, Phase, Swing};
use crate::check::{non_negative, InputError};
use crate::gnc::ascent_linear::{AscentPlane, RollAxis};
use crate::gnc::attitude::Gains;
use crate::mission::mass_flow::Leaving;
use crate::physics::BodyState;
use nalgebra::{Quaternion, Rotation3, Unit, UnitQuaternion, Vector2, Vector3};

/// Half-width of the differences: angle of attack [deg] (the vehicle turned or
/// the stream moved by as much), deflection [rad], angular velocity [rad/s],
/// acceleration of the engines [rad/s²].
const ALPHA_STEP: f64 = 0.01;
const ANGLE_STEP: f64 = 1e-4;
const RATE_STEP: f64 = 1e-4;
const SWING_STEP: f64 = 1e-2;

/// Force [N] and moment [N m] in one plane.
type Pair = [f64; 2];

fn slope(up: Pair, down: Pair, step: f64) -> Pair {
    [0, 1].map(|i| (up[i] - down[i]) / (2.0 * step))
}

fn unit(k: usize) -> Vector2<f64> {
    if k == 0 { Vector2::x() } else { Vector2::y() }
}

/// Body axis about which the nose turns towards ŷ (pitch) or ẑ (yaw).
fn about(k: usize) -> Vector3<f64> {
    if k == 0 { Vector3::z() } else { -Vector3::y() }
}

fn still() -> Swing {
    Swing { angle: Vector3::zeros(), acceleration: Vector3::zeros() }
}

impl AttitudeFlight {
    /// Pitch and yaw at this moment; None outside the aerodynamic tables.
    pub fn try_planes(&self) -> Result<Option<[AscentPlane; 2]>, InputError> {
        let (s, setup) = (&self.state, &self.setup);
        let (truth, propellant) = (&setup.truth, self.propellant());
        non_negative("propellant", propellant)?;
        let air = setup.try_air(self.time(), s)?;
        let engines = setup.try_engines(s, &air, self.phase)?;
        let centre = MassProperties::at(&truth.mass.centre, propellant)?;
        let inertia = MassProperties::at(&truth.mass.across, propellant)?;
        let (speed, arm) = (air.velocity_eci.norm(), centre - truth.gimbal.pivot);
        let scale = air.dynamic_pressure() * setup.ascent.stage.reference_area;
        let thrust = f64::from(engines.running) * engines.each;
        let axial = thrust - setup.ascent.stage.try_axial_force(&air)?;
        let alpha = super::angle_of_attack(&(Self::rotation(s).transpose() * air.velocity_eci));
        let mach = speed / air.at.speed_of_sound;
        let Some((_, extra)) = self.try_offset(mach, &alpha)? else { return Ok(None) };
        let side = self.offset_side(&extra, centre);
        let mut out = Vec::with_capacity(2);
        for k in 0..2 {
            let at = |end: f64| -> Result<Option<Pair>, InputError> {
                let read = self.try_offset(mach, &(alpha + unit(k) * (end * ALPHA_STEP)))?;
                Ok(read.map(|(plain, extra)| super::on_side(plain, extra, side)).map(|f| [f.force[k] * scale, f.about(centre)[k] * scale]))
            };
            let (Some(up), Some(down)) = (at(1.0)?, at(-1.0)?) else { return Ok(None) };
            let [normal_force, aero_moment] = slope(up, down, ALPHA_STEP.to_radians());
            let spun = |side: f64| self.spinning(k, side * RATE_STEP);
            let damping = |side: f64| -> Result<f64, InputError> { Ok(self.try_damping(&spun(side), &air)?[k]) };
            let flow = |side: f64| self.try_flow(k, &spun(side), inertia);
            let [rate_force, jet] = slope(flow(1.0)?, flow(-1.0)?, RATE_STEP);
            out.push(AscentPlane {
                mass: s.m,
                inertia,
                airspeed: speed,
                axial,
                normal_force,
                aero_moment,
                rate_moment: (damping(1.0)? - damping(-1.0)?) / (2.0 * RATE_STEP) + jet,
                rate_force,
                control_force: engines.swinging * engines.each,
                control_moment: engines.swinging * engines.each * arm,
                swing_force: engines.swinging * truth.gimbal.engine.push(),
                swing_moment: engines.swinging * truth.gimbal.engine.turn(arm),
            });
        }
        Ok(Some([out[0], out[1]]))
    }

    /// What the flight computer believes it steers (method, section 5 condition
    /// 1): a rigid body with the nominal tables, nothing that follows the rate.
    pub fn try_nominal_planes(&self) -> Result<[AscentPlane; 2], InputError> {
        let (s, setup) = (&self.state, &self.setup);
        let n = &setup.nominal;
        let air = setup.try_air(self.time(), s)?;
        let engines = setup.try_engines(s, &air, self.phase)?;
        let centre = MassProperties::at(&n.mass.centre, self.propellant())?;
        let inertia = MassProperties::at(&n.mass.across, self.propellant())?;
        let (speed, control_force) = (air.velocity_eci.norm(), engines.swinging * engines.each);
        let mach = speed / air.at.speed_of_sound;
        let scale = air.dynamic_pressure() * setup.ascent.stage.reference_area;
        let axial = f64::from(engines.running) * engines.each - setup.ascent.stage.try_axial_force(&air)?;
        let plane = |k: usize| -> Result<AscentPlane, InputError> {
            let (cn, moment) = (super::held(&n.slope[k], mach)?, super::held(&n.slope_moment[k], mach)?);
            Ok(AscentPlane {
                mass: s.m,
                inertia,
                airspeed: speed,
                axial,
                normal_force: scale * cn,
                aero_moment: scale * (moment - centre * cn),
                rate_moment: 0.0,
                rate_force: 0.0,
                control_force,
                control_moment: control_force * (centre - n.pivot),
                swing_force: 0.0,
                swing_moment: 0.0,
            })
        };
        Ok([plane(0)?, plane(1)?])
    }

    /// Turning about the long axis at this moment, from the functions of the flight
    /// (ruling 156): the vehicle as it is flown and as the flight computer believes it,
    /// with the gains it uses, factor included.
    pub fn try_roll_axis(&self) -> Result<([RollAxis; 2], Gains), InputError> {
        let (s, setup) = (&self.state, &self.setup);
        let (truth, propellant) = (&setup.truth, self.propellant());
        non_negative("propellant", propellant)?;
        let air = setup.try_air(self.time(), s)?;
        let engines = setup.try_engines(s, &air, self.phase)?;
        let inertia = MassProperties::at(&truth.mass.along, propellant)?;
        let flow = |rate: f64| -> Result<f64, InputError> { Ok(self.try_leaving_at(&self.rolling(rate))?.map_or(0.0, |x| x.dw.x * inertia)) };
        let control_moment = engines.swinging * engines.each * engines.roll_arm;
        let flown = RollAxis {
            inertia,
            rate_moment: (flow(RATE_STEP)? - flow(-RATE_STEP)?) / (2.0 * RATE_STEP),
            control_moment,
            swing_moment: engines.swinging * truth.gimbal.engine.push() * engines.roll_arm,
        };
        let believed = RollAxis { inertia: MassProperties::at(&setup.nominal.mass.along, propellant)?, rate_moment: 0.0, control_moment, swing_moment: 0.0 };
        let gains = self.try_roll_gains(&engines)?;
        Ok(([flown, believed], Gains { derivative: gains.derivative * setup.law.gain_factor.y, ..gains }))
    }

    /// The vehicle as it is flown, of `try_roll_axis`, from the rate of change of the
    /// whole flight; None outside the aerodynamic tables.
    pub fn try_roll_axis_by_difference(&self) -> Result<Option<RollAxis>, InputError> {
        let inertia = MassProperties::at(&self.setup.truth.mass.along, self.propellant())?;
        let still_body = self.rolling(0.0);
        let look = |s: &BodyState, d: &Swing| -> Result<Option<f64>, InputError> { Ok(self.try_rate(self.time(), s, d)?.map(|r| r.dw.x * inertia)) };
        let both = |step: f64, change: &dyn Fn(f64) -> (BodyState, Swing)| -> Result<Option<f64>, InputError> {
            let ((a, b), (c, d)) = (change(step), change(-step));
            Ok(look(&a, &b)?.zip(look(&c, &d)?).map(|(up, down)| (up - down) / (2.0 * step)))
        };
        let spun = both(RATE_STEP, &|x| (self.rolling(x), still()))?;
        let steered = both(ANGLE_STEP, &|x| (still_body, Swing { angle: Vector3::z() * x, ..still() }))?;
        let swung = both(SWING_STEP, &|x| (still_body, Swing { acceleration: Vector3::z() * x, ..still() }))?;
        let (Some(rate_moment), Some(control_moment), Some(swing_moment)) = (spun, steered, swung) else { return Ok(None) };
        Ok(Some(RollAxis { inertia, rate_moment, control_moment, swing_moment }))
    }

    fn rolling(&self, rate: f64) -> BodyState {
        BodyState { w: Vector3::x() * rate, ..self.state }
    }

    /// The same as `try_planes` from the rate of change of the whole flight.
    pub fn try_planes_by_difference(&self) -> Result<Option<[AscentPlane; 2]>, InputError> {
        let s = BodyState { w: Vector3::zeros(), ..self.state };
        let inertia = MassProperties::at(&self.setup.truth.mass.across, self.propellant())?;
        let stream = self.setup.try_air(self.time(), &s)?.velocity_eci;
        let speed = stream.norm();
        let axes = Self::rotation(&s);
        let mut out = Vec::with_capacity(2);
        for k in 0..2 {
            // the direction across the path does not turn with the vehicle
            let across: Vector3<f64> = axes.column(k + 1).into();
            // the stream turns at the same speed, as the linear model has it
            let sideways = (across - stream * (across.dot(&stream) / (speed * speed))).normalize();
            let look = |s: &BodyState, d: &Swing| -> Result<Option<Pair>, InputError> {
                let rate = self.try_rate(self.time(), s, d)?;
                Ok(rate.map(|r| [r.dv.dot(&across) * s.m, r.dw.dot(&about(k)) * inertia]))
            };
            let both = |step: f64, change: &dyn Fn(f64) -> (BodyState, Swing)| -> Result<Option<Pair>, InputError> {
                let ((a, b), (c, d)) = (change(step), change(-step));
                Ok(look(&a, &b)?.zip(look(&c, &d)?).map(|(up, down)| slope(up, down, step)))
            };
            let engines = |angle: f64, acceleration: f64| Swing { angle: unit(k).push(0.0) * angle, acceleration: unit(k).push(0.0) * acceleration };
            let turned = both(ALPHA_STEP.to_radians(), &|x| (BodyState { q: turn(&s.q, &about(k), x), ..s }, still()))?;
            let moved = both(speed * ALPHA_STEP.to_radians(), &|x| (BodyState { v: s.v + sideways * x, ..s }, still()))?;
            let spun = both(RATE_STEP, &|x| (BodyState { w: about(k) * x, ..s }, still()))?;
            let steered = both(ANGLE_STEP, &|x| (s, engines(x, 0.0)))?;
            let swung = both(SWING_STEP, &|x| (s, engines(0.0, x)))?;
            let (Some(turned), Some(moved), Some(spun), Some(steered), Some(swung)) = (turned, moved, spun, steered, swung) else { return Ok(None) };
            let normal_force = -moved[0] * speed;
            out.push(AscentPlane {
                mass: s.m,
                inertia,
                airspeed: speed,
                axial: turned[0] - normal_force,
                normal_force,
                aero_moment: turned[1],
                rate_moment: spun[1],
                rate_force: spun[0],
                control_force: -steered[0],
                control_moment: steered[1],
                swing_force: -swung[0],
                swing_moment: swung[1],
            });
        }
        Ok(Some([out[0], out[1]]))
    }

    fn spinning(&self, k: usize, rate: f64) -> BodyState {
        BodyState { w: about(k) * rate, ..self.state }
    }

    /// Force and moment of the mass that flows and leaves, without any torque.
    fn try_flow(&self, k: usize, s: &BodyState, inertia: f64) -> Result<Pair, InputError> {
        Ok(self.try_leaving_at(s)?.map_or([0.0; 2], |leaving| [leaving.force[k + 1], leaving.dw.dot(&about(k)) * inertia]))
    }

    /// What the mass that flows and leaves does at `s` without any torque; None when it is
    /// left out.
    fn try_leaving_at(&self, s: &BodyState) -> Result<Option<Leaving>, InputError> {
        let truth = &self.setup.truth;
        let Some(outflow) = &truth.outflow else { return Ok(None) };
        let air = self.setup.try_air(self.time(), s)?;
        let engines = self.setup.try_engines(s, &air, self.phase)?;
        let (_, mdot) = self.setup.ascent.stage.engine.eval(engines.throttle, air.at.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
        let after = matches!(self.phase, Phase::AfterCutoff { .. });
        outflow.try_leaving(s, &truth.mass, &truth.offset_direction, self.propellant(), -mdot * f64::from(engines.running), after, &Vector3::zeros()).map(Some)
    }
}

/// Attitude turned by `angle` about the body axis `axis`.
fn turn(q: &Quaternion<f64>, axis: &Vector3<f64>, angle: f64) -> Quaternion<f64> {
    q * UnitQuaternion::from_rotation_matrix(&Rotation3::from_axis_angle(&Unit::new_unchecked(*axis), angle)).into_inner()
}
