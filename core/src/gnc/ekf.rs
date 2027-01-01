//! Navigation EKF (spec §5.3, C30): position/velocity in ECI, propagated with
//! point-mass gravity plus measured (noisy) specific force, updated with
//! position fixes. Noise levels come from the sensor catalog / design values.

use crate::check::{self, InputError};
use crate::env::earth::EGM2008_GM;
use nalgebra::{Matrix3, Matrix6, Matrix3x6, Quaternion, SMatrix, SVector, UnitQuaternion, Vector3, Vector6};

pub type State = Vector6<f64>;

fn gravity(r: &Vector3<f64>) -> Vector3<f64> {
    let n = r.norm();
    -EGM2008_GM / (n * n * n) * r
}

fn gravity_gradient(r: &Vector3<f64>) -> Matrix3<f64> {
    let n = r.norm();
    let u = r / n;
    EGM2008_GM / (n * n * n) * (3.0 * u * u.transpose() - Matrix3::identity())
}

/// RK4 propagation of (r, v) with constant specific force `a` over `dt`.
pub(crate) fn propagate(x: &State, a: &Vector3<f64>, dt: f64) -> State {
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

/// Discrete covariance of a white noise of PSD `q` integrated once and twice
/// over `dt`: (q dt³/3, q dt²/2, q dt) for (integral², integral·noise,
/// noise²) per axis (Bar-Shalom, Li & Kirubarajan 2001, §6.2.2, continuous
/// white-noise acceleration model).
fn white_noise_q(q: f64, dt: f64) -> (f64, f64, f64) {
    (q * dt * dt * dt / 3.0, q * dt * dt / 2.0, q * dt)
}

/// PSD [m²/s³] of white noise whose samples, taken every `dt` [s], have
/// standard deviation `sigma` [m/s²]: q = σ²·dt (the variance of the
/// velocity increment over dt is then σ²·dt², as for one held sample).
pub(crate) fn psd_from_sample_sigma(sigma: f64, dt: f64) -> f64 {
    sigma * sigma * dt
}

#[derive(Clone, Debug)]
pub struct Ekf {
    pub x: State,
    pub p: Matrix6<f64>,
    /// Accelerometer white-noise power spectral density [m²/s³] per axis
    /// (spec C88). An accelerometer giving samples with standard deviation
    /// σ [m/s²] at interval dt has PSD σ²·dt (see [`psd_from_sample_sigma`]).
    pub accel_psd: f64,
    /// Position-fix σ [m].
    pub sigma_r: f64,
}

impl Ekf {
    pub(crate) fn predict(&mut self, a_meas: &Vector3<f64>, dt: f64) {
        let r = Vector3::new(self.x[0], self.x[1], self.x[2]);
        let mut fm = Matrix6::<f64>::identity();
        // Discrete transition, first order in dt for the Jacobian.
        let g = gravity_gradient(&r);
        fm.fixed_view_mut::<3, 3>(0, 3).copy_from(&(Matrix3::identity() * dt));
        fm.fixed_view_mut::<3, 3>(3, 0).copy_from(&(g * dt));
        // Process noise of continuous white acceleration noise with PSD q
        // [m²/s³] (per axis): Q = q [dt³/3, dt²/2; dt²/2, dt] (spec C88; the
        // former field was a per-sample σ in m/s² used as if it were a PSD,
        // external audit #5).
        let (q11, q12, q22) = white_noise_q(self.accel_psd, dt);
        let mut qm = Matrix6::<f64>::zeros();
        for i in 0..3 {
            qm[(i, i)] = q11;
            qm[(i, i + 3)] = q12;
            qm[(i + 3, i)] = q12;
            qm[(i + 3, i + 3)] = q22;
        }
        self.x = propagate(&self.x, a_meas, dt);
        self.p = fm * self.p * fm.transpose() + qm;
    }

    /// Position-fix update. Returns false (and leaves the state unchanged)
    /// if the innovation covariance cannot be inverted (external audit #5).
    pub(crate) fn update_position(&mut self, z: &Vector3<f64>) -> bool {
        // C113: a non-finite fix would pass the Cholesky test (S does not
        // depend on z) and write NaN into the state; refuse it instead.
        if !z.iter().all(|x| x.is_finite()) {
            return false;
        }
        let mut h = Matrix3x6::<f64>::zeros();
        h.fixed_view_mut::<3, 3>(0, 0).copy_from(&Matrix3::identity());
        let r = Matrix3::identity() * self.sigma_r * self.sigma_r;
        let s = h * self.p * h.transpose() + r;
        // S must be symmetric positive definite: Cholesky fails on a singular,
        // indefinite or NaN S (re-audit #17; try_inverse let NaN through).
        let Some(ch) = s.cholesky() else { return false };
        let s_inv = ch.inverse();
        if !s_inv.iter().all(|x| x.is_finite()) {
            return false;
        }
        let k: SMatrix<f64, 6, 3> = self.p * h.transpose() * s_inv;
        let innov = z - Vector3::new(self.x[0], self.x[1], self.x[2]);
        self.x += k * innov;
        // Joseph form keeps P symmetric positive definite.
        let ikh = Matrix6::identity() - k * h;
        self.p = ikh * self.p * ikh.transpose() + k * r * k.transpose();
        true
    }

    fn check(&self) -> Result<(), InputError> {
        check::finite_all("ekf.x", self.x.iter())?;
        check::nonzero("ekf.x position", &Vector3::new(self.x[0], self.x[1], self.x[2]))?;
        check::finite_all("ekf.p", self.p.iter())?;
        check::non_negative("ekf.accel_psd", self.accel_psd)?;
        check::positive("ekf.sigma_r", self.sigma_r)
    }

    /// Checked [`Ekf::predict`] (C113): state, covariance and PSD finite,
    /// specific force finite, dt > 0; on error the filter is unchanged.
    pub fn try_predict(&mut self, a_meas: &Vector3<f64>, dt: f64) -> Result<(), InputError> {
        self.check()?;
        check::finite_all("a_meas", a_meas.iter())?;
        check::positive("dt", dt)?;
        let mut n = self.clone();
        n.predict(a_meas, dt);
        check::finite_result("ekf.predict", n.x.iter().chain(n.p.iter()))?;
        *self = n;
        Ok(())
    }

    /// Checked [`Ekf::update_position`] (C113): σ_r > 0, finite fix; an
    /// innovation covariance that is not positive definite is an error too.
    /// On error the filter is unchanged.
    pub fn try_update_position(&mut self, z: &Vector3<f64>) -> Result<(), InputError> {
        self.check()?;
        check::finite_all("z", z.iter())?;
        let mut n = self.clone();
        if !n.update_position(z) {
            return Err(InputError::OutOfDomain("innovation covariance not positive definite"));
        }
        check::finite_result("ekf.update_position", n.x.iter().chain(n.p.iter()))?;
        *self = n;
        Ok(())
    }
}

/// Checked [`propagate`] (C113): r ≠ 0, finite state and force, dt > 0.
pub fn try_propagate(x: &State, a: &Vector3<f64>, dt: f64) -> Result<State, InputError> {
    check::finite_all("x", x.iter())?;
    check::nonzero("x position", &Vector3::new(x[0], x[1], x[2]))?;
    check::finite_all("a", a.iter())?;
    check::positive("dt", dt)?;
    let n = propagate(x, a, dt);
    check::finite_result("propagate", n.iter())?;
    Ok(n)
}

/// Checked [`psd_from_sample_sigma`] (C113): σ ≥ 0, dt > 0.
pub fn try_psd_from_sample_sigma(sigma: f64, dt: f64) -> Result<f64, InputError> {
    check::non_negative("sigma", sigma)?;
    check::positive("dt", dt)?;
    let q = psd_from_sample_sigma(sigma, dt);
    check::finite_result("psd", [q].iter())?;
    Ok(q)
}

// ---------------------------------------------------------------------------
// C137 (Duet D-17): strapdown INS / GNSS error-state EKF with attitude, gyro
// bias and accelerometer bias states. The position/velocity `Ekf` above is
// unchanged (C30, C113).
//
// Nominal state: position r and velocity v in ECI [m, m/s], attitude q
// (body → ECI), gyro bias b_g [rad/s] and accelerometer bias b_a [m/s²] in
// body axes. Error state (15): δr, δv, δθ, δb_g, δb_a, with the attitude error
// defined on the ECI side, R_true = exp([δθ]×) R_est. Linearised error
// dynamics (Groves, "Principles of GNSS, Inertial, and Multisensor Integrated
// Navigation Systems", 2nd ed., 2013, §14.2.1 eqs. 14.18–14.20, inertial
// frame; Farrell, "Aided Navigation", 2008, §11.2):
//   δṙ   = δv
//   δv̇   = G(r) δr − [C f̂]× δθ − C δb_a − C w_a
//   δθ̇   = −C δb_g − C w_g
//   δḃ_g = w_bg,   δḃ_a = w_ba
// with C = R_est, f̂ = f_meas − b̂_a, G the gravity gradient, and white noises
// of power spectral density q_g [rad²/s], q_a [m²/s³], q_bg [rad²/s³],
// q_ba [m²/s⁵] per axis.


/// Number of error states of [`InsEkf`].
pub const INS_N: usize = 15;
pub type InsCov = SMatrix<f64, INS_N, INS_N>;
pub type InsErr = SVector<f64, INS_N>;

/// White-noise power spectral densities per axis (see module comment).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InsNoise {
    /// Gyro angle random walk PSD q_g [rad²/s] (ARW² with ARW in rad/√s).
    pub gyro_psd: f64,
    /// Accelerometer velocity random walk PSD q_a [m²/s³] (VRW² in (m/s)/√s).
    pub accel_psd: f64,
    /// Gyro bias random-walk PSD q_bg [rad²/s³]; 0 = constant bias.
    pub gyro_bias_psd: f64,
    /// Accelerometer bias random-walk PSD q_ba [m²/s⁵]; 0 = constant bias.
    pub accel_bias_psd: f64,
    /// GNSS position σ per axis [m].
    pub sigma_gnss: f64,
}

/// Skew-symmetric matrix [v]× (so that [v]× w = v × w).
fn skew(v: &Vector3<f64>) -> Matrix3<f64> {
    Matrix3::new(0.0, -v.z, v.y, v.z, 0.0, -v.x, -v.y, v.x, 0.0)
}

/// Rotation exp(θ) as a unit quaternion, with the crate's deterministic sin
/// and cos (spec §5 determinism); exact for any angle.
pub(crate) fn quat_exp(theta: &Vector3<f64>) -> UnitQuaternion<f64> {
    let a = theta.norm();
    if a == 0.0 {
        return UnitQuaternion::identity();
    }
    let h = 0.5 * a;
    let s = crate::math::sin(h) / a;
    UnitQuaternion::new_normalize(Quaternion::new(crate::math::cos(h), s * theta.x, s * theta.y, s * theta.z))
}

/// The other way round: axis times angle [rad], of the shorter turn.
pub(crate) fn quat_log(q: &UnitQuaternion<f64>) -> Vector3<f64> {
    let v = q.imag();
    let n = v.norm();
    if n == 0.0 {
        return Vector3::zeros();
    }
    v * (2.0 * crate::math::atan2(n, q.w.abs()) / n * 1f64.copysign(q.w))
}

#[derive(Clone, Debug)]
pub struct InsEkf {
    pub r: Vector3<f64>,
    pub v: Vector3<f64>,
    /// Body → ECI attitude.
    pub q: UnitQuaternion<f64>,
    pub bg: Vector3<f64>,
    pub ba: Vector3<f64>,
    pub p: InsCov,
    pub noise: InsNoise,
}

impl InsEkf {
    /// Error-state transition and process noise for one IMU interval, with
    /// C = attitude at the middle of the interval and a_i = C f̂.
    fn transition(&self, c: &Matrix3<f64>, a_i: &Vector3<f64>, dt: f64) -> (InsCov, InsCov) {
        let mut f = InsCov::zeros();
        f.fixed_view_mut::<3, 3>(0, 3).copy_from(&Matrix3::identity());
        f.fixed_view_mut::<3, 3>(3, 0).copy_from(&gravity_gradient(&self.r));
        f.fixed_view_mut::<3, 3>(3, 6).copy_from(&(-skew(a_i)));
        f.fixed_view_mut::<3, 3>(3, 12).copy_from(&(-c));
        f.fixed_view_mut::<3, 3>(6, 9).copy_from(&(-c));
        // Φ = exp(F dt) to second order (F dt is small at IMU rates).
        let fd = f * dt;
        let phi = InsCov::identity() + fd + 0.5 * fd * fd;
        // Q_d per axis (C orthogonal, so C q I Cᵀ = q I). Terms kept: the
        // velocity noise integrated into δr (as in `Ekf::predict`), and each
        // bias random walk integrated once into δθ or δv, with the cross
        // covariance −C·q dt²/2 between the inertial error and the body-axis
        // bias. Bias random walk integrated twice into δr (order dt⁴ and
        // higher) is dropped.
        let n = &self.noise;
        let (a11, a12, a22) = white_noise_q(n.accel_psd, dt);
        let (g11, g12, g22) = white_noise_q(n.gyro_bias_psd, dt);
        let (b11, b12, b22) = white_noise_q(n.accel_bias_psd, dt);
        let mut qd = InsCov::zeros();
        for i in 0..3 {
            qd[(i, i)] = a11;
            qd[(i, i + 3)] = a12;
            qd[(i + 3, i)] = a12;
            qd[(i + 3, i + 3)] = a22 + b11;
            qd[(i + 6, i + 6)] = n.gyro_psd * dt + g11;
            qd[(i + 9, i + 9)] = g22;
            qd[(i + 12, i + 12)] = b22;
        }
        qd.fixed_view_mut::<3, 3>(6, 9).copy_from(&(-g12 * c));
        qd.fixed_view_mut::<3, 3>(9, 6).copy_from(&(-g12 * c.transpose()));
        qd.fixed_view_mut::<3, 3>(3, 12).copy_from(&(-b12 * c));
        qd.fixed_view_mut::<3, 3>(12, 3).copy_from(&(-b12 * c.transpose()));
        (phi, qd)
    }

    /// Strapdown propagation with one IMU sample: gyro rate `w_meas` [rad/s]
    /// and specific force `f_meas` [m/s²], both in body axes, held over `dt`.
    pub(crate) fn predict(&mut self, w_meas: &Vector3<f64>, f_meas: &Vector3<f64>, dt: f64) {
        let w = w_meas - self.bg;
        let fb = f_meas - self.ba;
        let dq = quat_exp(&(w * dt));
        let q_mid = self.q * quat_exp(&(w * (0.5 * dt)));
        let c = q_mid.to_rotation_matrix().into_inner();
        let a_i = c * fb;
        let (phi, qd) = self.transition(&c, &a_i, dt);
        let x = State::new(self.r.x, self.r.y, self.r.z, self.v.x, self.v.y, self.v.z);
        let xn = propagate(&x, &a_i, dt);
        self.r = Vector3::new(xn[0], xn[1], xn[2]);
        self.v = Vector3::new(xn[3], xn[4], xn[5]);
        self.q = self.q * dq;
        let p = phi * self.p * phi.transpose() + qd;
        self.p = 0.5 * (p + p.transpose());
    }

    /// GNSS position update (during a blackout only `predict` runs). Returns
    /// false and leaves the filter unchanged when the fix is not finite or the
    /// innovation covariance is not positive definite.
    pub(crate) fn update_gnss(&mut self, z: &Vector3<f64>) -> bool {
        if !z.iter().all(|x| x.is_finite()) {
            return false;
        }
        let mut h = SMatrix::<f64, 3, INS_N>::zeros();
        h.fixed_view_mut::<3, 3>(0, 0).copy_from(&Matrix3::identity());
        let rm = Matrix3::identity() * self.noise.sigma_gnss * self.noise.sigma_gnss;
        let s = h * self.p * h.transpose() + rm;
        let Some(ch) = s.cholesky() else { return false };
        let s_inv = ch.inverse();
        if !s_inv.iter().all(|x| x.is_finite()) {
            return false;
        }
        let k: SMatrix<f64, INS_N, 3> = self.p * h.transpose() * s_inv;
        let dx: InsErr = k * (z - self.r);
        self.inject(&dx);
        let ikh = InsCov::identity() - k * h;
        let p = ikh * self.p * ikh.transpose() + k * rm * k.transpose();
        self.p = 0.5 * (p + p.transpose());
        true
    }

    /// Add an error-state correction to the nominal state (the error state is
    /// then reset to zero; the reset Jacobian is taken as I, first order).
    fn inject(&mut self, dx: &InsErr) {
        self.r += dx.fixed_rows::<3>(0);
        self.v += dx.fixed_rows::<3>(3);
        self.q = quat_exp(&dx.fixed_rows::<3>(6).into_owned()) * self.q;
        self.bg += dx.fixed_rows::<3>(9);
        self.ba += dx.fixed_rows::<3>(12);
    }

    /// Error of this estimate with respect to a true state, in the filter's
    /// error-state convention (δθ from R_true = exp([δθ]×) R_est).
    pub fn error_from(&self, r: &Vector3<f64>, v: &Vector3<f64>, q: &UnitQuaternion<f64>, bg: &Vector3<f64>, ba: &Vector3<f64>) -> InsErr {
        let mut e = InsErr::zeros();
        e.fixed_rows_mut::<3>(0).copy_from(&(r - self.r));
        e.fixed_rows_mut::<3>(3).copy_from(&(v - self.v));
        e.fixed_rows_mut::<3>(6).copy_from(&quat_log(&(q * self.q.inverse())));
        e.fixed_rows_mut::<3>(9).copy_from(&(bg - self.bg));
        e.fixed_rows_mut::<3>(12).copy_from(&(ba - self.ba));
        e
    }

    fn check(&self) -> Result<(), InputError> {
        check::finite_all("ins.r", self.r.iter())?;
        check::nonzero("ins.r", &self.r)?;
        check::finite_all("ins.v", self.v.iter())?;
        check::finite_all("ins.q", self.q.coords.iter())?;
        check::finite_all("ins.bg", self.bg.iter())?;
        check::finite_all("ins.ba", self.ba.iter())?;
        check::finite_all("ins.p", self.p.iter())?;
        let n = &self.noise;
        check::non_negative("ins.gyro_psd", n.gyro_psd)?;
        check::non_negative("ins.accel_psd", n.accel_psd)?;
        check::non_negative("ins.gyro_bias_psd", n.gyro_bias_psd)?;
        check::non_negative("ins.accel_bias_psd", n.accel_bias_psd)?;
        check::positive("ins.sigma_gnss", n.sigma_gnss)
    }

    /// Checked [`InsEkf::predict`] (C113 pattern): finite filter and samples,
    /// dt > 0; on error the filter is unchanged.
    pub fn try_predict(&mut self, w_meas: &Vector3<f64>, f_meas: &Vector3<f64>, dt: f64) -> Result<(), InputError> {
        self.check()?;
        check::finite_all("w_meas", w_meas.iter())?;
        check::finite_all("f_meas", f_meas.iter())?;
        check::positive("dt", dt)?;
        let mut n = self.clone();
        n.predict(w_meas, f_meas, dt);
        check::finite_result("ins.predict", n.r.iter().chain(n.v.iter()).chain(n.p.iter()))?;
        *self = n;
        Ok(())
    }

    /// Checked [`InsEkf::update_gnss`]; on error the filter is unchanged.
    pub fn try_update_gnss(&mut self, z: &Vector3<f64>) -> Result<(), InputError> {
        self.check()?;
        check::finite_all("z", z.iter())?;
        let mut n = self.clone();
        if !n.update_gnss(z) {
            return Err(InputError::OutOfDomain("innovation covariance not positive definite"));
        }
        check::finite_result("ins.update_gnss", n.r.iter().chain(n.v.iter()).chain(n.p.iter()))?;
        *self = n;
        Ok(())
    }
}

/// GNSS availability during entry: no fixes from `start` until `resume`
/// (both seconds after entry interface). A plasma blackout window is a
/// scenario input; its source is recorded where it is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GnssBlackout {
    pub start: f64,
    pub resume: f64,
}

impl GnssBlackout {
    /// Whether a fix taken `t` seconds after entry interface may be used.
    /// NaN would count as "may be used", so all three times must be finite.
    pub fn try_available(&self, t: f64) -> Result<bool, InputError> {
        check::finite_all("blackout", [&t, &self.start, &self.resume])?;
        Ok(!(t >= self.start && t < self.resume))
    }
}
