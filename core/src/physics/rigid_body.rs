//! Variable-mass 6DOF rigid body (spec §3.2).
//!
//! Translation is integrated in ECI; rotation uses Euler's equations in the
//! body frame with a unit quaternion `q` that rotates body vectors into ECI.

use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};

/// Full state of one rigid body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState {
    /// Position of the centre of mass in ECI [m].
    pub r: Vector3<f64>,
    /// Velocity in ECI [m/s].
    pub v: Vector3<f64>,
    /// Attitude, body → ECI. Stored raw and re-normalised after each step.
    pub q: Quaternion<f64>,
    /// Angular velocity in body axes [rad/s].
    pub w: Vector3<f64>,
    /// Mass [kg].
    pub m: f64,
}

/// Time derivative of [`BodyState`].
#[derive(Clone, Copy, Debug)]
pub struct BodyDeriv {
    pub dr: Vector3<f64>,
    pub dv: Vector3<f64>,
    pub dq: Quaternion<f64>,
    pub dw: Vector3<f64>,
    pub dm: f64,
}

/// External loads acting on the body at a given instant.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loads {
    /// Total force in ECI [N] (gravity may instead be given as `accel_eci`).
    pub force_eci: Vector3<f64>,
    /// Mass-independent acceleration in ECI [m/s²], e.g. gravity.
    pub accel_eci: Vector3<f64>,
    /// Torque about the centre of mass in body axes [N·m].
    pub torque_body: Vector3<f64>,
    /// Mass flow rate [kg/s] (negative while burning propellant).
    pub mdot: f64,
}

impl BodyState {
    pub fn new(r: Vector3<f64>, v: Vector3<f64>, m: f64) -> Self {
        Self { r, v, q: Quaternion::identity(), w: Vector3::zeros(), m }
    }

    pub fn attitude(&self) -> UnitQuaternion<f64> {
        UnitQuaternion::from_quaternion(self.q)
    }

    /// `self + h * d`, used by the integrator stages.
    pub fn add_scaled(&self, d: &BodyDeriv, h: f64) -> Self {
        Self {
            r: self.r + d.dr * h,
            v: self.v + d.dv * h,
            q: self.q + d.dq * h,
            w: self.w + d.dw * h,
            m: self.m + d.dm * h,
        }
    }

    pub fn normalize(&mut self) {
        let n = self.q.norm();
        if n > 0.0 {
            self.q /= n;
        }
    }

    /// Rotational kinetic energy ½ ωᵀ I ω [J].
    pub fn rotational_energy(&self, inertia: &Matrix3<f64>) -> f64 {
        0.5 * self.w.dot(&(inertia * self.w))
    }

    /// Angular momentum about the centre of mass, in ECI [kg·m²/s].
    pub fn angular_momentum_eci(&self, inertia: &Matrix3<f64>) -> Vector3<f64> {
        self.attitude() * (inertia * self.w)
    }
}

/// Equations of motion: Newton for translation, Euler for rotation,
/// quaternion kinematics q̇ = ½ q ⊗ (0, ω).
pub fn derivative(s: &BodyState, inertia: &Matrix3<f64>, inertia_inv: &Matrix3<f64>, loads: &Loads) -> BodyDeriv {
    let dv = loads.force_eci / s.m + loads.accel_eci;
    let iw = inertia * s.w;
    let dw = inertia_inv * (loads.torque_body - s.w.cross(&iw));
    let omega = Quaternion::new(0.0, s.w.x, s.w.y, s.w.z);
    let dq = s.q * omega * 0.5;
    BodyDeriv { dr: s.v, dv, dq, dw, dm: loads.mdot }
}
