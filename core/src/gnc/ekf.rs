//! Navigation EKF (spec §5.3, C30): position/velocity in ECI, propagated with
//! point-mass gravity plus measured (noisy) specific force, updated with
//! position fixes. Noise levels come from the sensor catalog / design values.

use crate::env::constants::MU_EARTH;
use nalgebra::{Matrix3, Matrix6, Matrix3x6, SMatrix, Vector3, Vector6};

pub type State = Vector6<f64>;

fn gravity(r: &Vector3<f64>) -> Vector3<f64> {
    let n = r.norm();
    -MU_EARTH / (n * n * n) * r
}

fn gravity_gradient(r: &Vector3<f64>) -> Matrix3<f64> {
    let n = r.norm();
    let u = r / n;
    MU_EARTH / (n * n * n) * (3.0 * u * u.transpose() - Matrix3::identity())
}

/// RK4 propagation of (r, v) with constant specific force `a` over `dt`.
pub fn propagate(x: &State, a: &Vector3<f64>, dt: f64) -> State {
    let f = |x: &State| -> State {
        let r = Vector3::new(x[0], x[1], x[2]);
        let acc = gravity(&r) + a;
        State::new(x[3], x[4], x[5], acc.x, acc.y, acc.z)
    };
    let k1 = f(x);
    let k2 = f(&(x + 0.5 * dt * k1));
    let k3 = f(&(x + 0.5 * dt * k2));
    let k4 = f(&(x + dt * k3));
    x + dt / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
}

#[derive(Clone, Debug)]
pub struct Ekf {
    pub x: State,
    pub p: Matrix6<f64>,
    /// Accelerometer white-noise σ [m/s²] (per axis), position-fix σ [m].
    pub sigma_a: f64,
    pub sigma_r: f64,
}

impl Ekf {
    pub fn predict(&mut self, a_meas: &Vector3<f64>, dt: f64) {
        let r = Vector3::new(self.x[0], self.x[1], self.x[2]);
        let mut fm = Matrix6::<f64>::identity();
        // Discrete transition, first order in dt for the Jacobian.
        let g = gravity_gradient(&r);
        fm.fixed_view_mut::<3, 3>(0, 3).copy_from(&(Matrix3::identity() * dt));
        fm.fixed_view_mut::<3, 3>(3, 0).copy_from(&(g * dt));
        // Process noise of white acceleration noise (per axis).
        let q = self.sigma_a * self.sigma_a;
        let mut qm = Matrix6::<f64>::zeros();
        for i in 0..3 {
            qm[(i, i)] = q * dt * dt * dt / 3.0;
            qm[(i, i + 3)] = q * dt * dt / 2.0;
            qm[(i + 3, i)] = q * dt * dt / 2.0;
            qm[(i + 3, i + 3)] = q * dt;
        }
        self.x = propagate(&self.x, a_meas, dt);
        self.p = fm * self.p * fm.transpose() + qm;
    }

    pub fn update_position(&mut self, z: &Vector3<f64>) {
        let mut h = Matrix3x6::<f64>::zeros();
        h.fixed_view_mut::<3, 3>(0, 0).copy_from(&Matrix3::identity());
        let r = Matrix3::identity() * self.sigma_r * self.sigma_r;
        let s = h * self.p * h.transpose() + r;
        let k: SMatrix<f64, 6, 3> = self.p * h.transpose() * s.try_inverse().unwrap();
        let innov = z - Vector3::new(self.x[0], self.x[1], self.x[2]);
        self.x += k * innov;
        // Joseph form keeps P symmetric positive definite.
        let ikh = Matrix6::identity() - k * h;
        self.p = ikh * self.p * ikh.transpose() + k * r * k.transpose();
    }
}
