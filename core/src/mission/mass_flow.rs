//! C111, D-27 review 1 section 2: what the propellant leaving a stack does to
//! its motion, beyond the thrust. `r` and `v` are those of the instantaneous
//! centre of mass C; body axes as in `attitude_flight`.
//!
//! Rotation: Eke eq. (4.1), `physics::rigid_body` (−İω and jet damping).
//!
//! Translation 【推導】. With c from C to the exit and ṁ the mass leaving per
//! second, the momentum inside is P = m v + ṁ c (the material moves aft
//! relative to C). It changes by the outer force and by the mass that leaves
//! with the velocity of the exit, v + ω × c − ċ_b, and with the jet, whose
//! share is the thrust T; ċ_b is the velocity of C in the body, and dc/dt =
//! ω × c − ċ_b. Hence
//!   m v̇ = F + T − 2 ω × ṁ c + 2 ṁ ċ_b − m̈ c.
//! The second term is the Coriolis force of the flow in the pipes, the third
//! that of the moving centre of mass. The last one is LEFT OUT: `m̈` is the
//! change of the mass flow (throttle, cutoff). It acts along c, i.e. along the
//! axis, and only shifts the speed of C against that of the material, ṁ c / m.
//!
//! Also left out: the angular momentum of the flow itself, the turning of the
//! exits with the engines, swinging engines, slosh (C110).

use crate::check::{finite, finite_all, non_negative, InputError};
use crate::mission::attitude_flight::MassProperties;
use crate::physics::rigid_body::{try_derivative_variable, JetExit, VaryingInertia};
use crate::physics::{BodyState, Loads};
use nalgebra::{Matrix3, Vector2, Vector3};

/// Where the propellant leaves the vehicle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outflow {
    /// Height of the exit planes above the base [m].
    pub exit: f64,
    /// Mean squared distance of the exhaust from the axis in that plane, over
    /// all engines and over those that burn after main engine cutoff [m²].
    pub spread: f64,
    pub spread_after_meco: f64,
}

/// What the flow adds, body axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaving {
    /// Force besides the thrust [N].
    pub force: Vector3<f64>,
    /// Rate of the angular velocity, all of it [rad/s²].
    pub dw: Vector3<f64>,
}

impl Outflow {
    pub(crate) fn check(&self) -> Result<(), InputError> {
        finite("exit height", self.exit)?;
        non_negative("exhaust spread", self.spread)?;
        non_negative("exhaust spread after cutoff", self.spread_after_meco)
    }

    /// Effect of losing mass at `mdot` [kg/s] (not positive) with `propellant`
    /// [kg] left in the booster and `torque` [N m] about the centre of mass.
    /// `direction`: that in which the centre of mass lies off the axis. The
    /// place of the exit is measured from the centre of mass of this moment.
    pub fn try_leaving(&self, s: &BodyState, mass: &MassProperties, direction: &Vector2<f64>, propellant: f64, mdot: f64, after_meco: bool, torque: &Vector3<f64>) -> Result<Leaving, InputError> {
        self.check()?;
        non_negative("propellant", propellant)?;
        let (centre, along, across) = (mass.try_centre(propellant, direction)?, MassProperties::at(&mass.along, propellant)?, MassProperties::at(&mass.across, propellant)?);
        let (wide, narrow) = (MassProperties::slope(&mass.across, propellant) * mdot, MassProperties::slope(&mass.along, propellant) * mdot);
        let moving = Vector3::new(MassProperties::slope(&mass.centre, propellant), 0.0, 0.0) + off_axis(direction, MassProperties::slope(&mass.offset, propellant));
        let exit = Vector3::new(self.exit, 0.0, 0.0) - centre;
        // a disc of radius R has the mean squared radius R²/2
        let spread = if after_meco { self.spread_after_meco } else { self.spread };
        let jet = JetExit { centre: exit, normal: -Vector3::x(), radius: (2.0 * spread).sqrt() };
        let varying = VaryingInertia::try_new(Matrix3::from_diagonal(&Vector3::new(along, across, across)), Matrix3::from_diagonal(&Vector3::new(narrow, wide, wide)))?;
        let turn = try_derivative_variable(s, &varying, &Loads { torque_body: *torque, mdot, ..Loads::default() }, Some(&jet))?;
        let force = (s.w.cross(&exit) - moving * mdot) * (2.0 * mdot);
        finite_all("force of the outflow", force.iter())?;
        Ok(Leaving { force, dw: turn.dw })
    }
}

fn off_axis(direction: &Vector2<f64>, size: f64) -> Vector3<f64> {
    Vector3::new(0.0, direction.x * size, direction.y * size)
}

impl MassProperties {
    /// Centre of mass from the middle of the base, body axes [m].
    pub fn try_centre(&self, propellant: f64, direction: &Vector2<f64>) -> Result<Vector3<f64>, InputError> {
        Ok(Vector3::new(Self::at(&self.centre, propellant)?, 0.0, 0.0) + off_axis(direction, Self::at(&self.offset, propellant)?))
    }
}
