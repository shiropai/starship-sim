// Navigation errors of the closed loop (C136_closed_loop_method.md, section 14;
// ruling 127, section 3): the filter of C137 (`InsEkf`) runs along the real
// flight, so position, speed, attitude and both biases go wrong together, with
// one set of random numbers. Everything here is an error model of an assumed
// inertial unit and receiver: no navigation data of the Ship is public.
#![allow(dead_code)]

use super::entry_c50::{yaml, ENV};
use nalgebra::{Matrix3, Quaternion, Rotation3, UnitQuaternion, Vector3};
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use starship_core::env::earth::{EGM2008_GM, WGS84_OMEGA};
use starship_core::gnc::ekf::{GnssBlackout, InsCov, InsEkf, InsErr, InsNoise};
use starship_core::gnc::entry3d::{ellipsoid_height, State3};
use starship_core::gnc::entry_free::AttitudeError;
use starship_core::math::{asin, atan2, cos, sin};
use starship_core::sensors::{BiasedSensor, Sensor, SensorSpec};

/// 1σ of each axis of the attitude at the entry [deg]: 0.4 deg, 3σ, of Orion EFT-1
/// (NTRS 20130003311, p. 2; no star tracker) 【類比】, and the same number as 1σ.
pub const ATTITUDE: f64 = 0.4 / 3.0;
pub const ATTITUDE_REPORT_ONLY: f64 = 0.4;
/// 1σ of each axis at the entry [m, m/s]: those of C137.
const POSITION: f64 = 10.0;
const SPEED: f64 = 0.1;
/// Seconds between two fixes that are used (ruling 127).
const FIX_EVERY: f64 = 1.0;
/// Orion EFT-1, as in C137 (NTRS 20150001919, p. 7) 【類比】.
const EFT1: GnssBlackout = GnssBlackout { start: 33.0, resume: 187.0 };
/// Highest beginning and lowest end of RAM C-I [m] (NASA TN D-5615, table IV) 【類比】.
const RAM_C: [f64; 2] = [21_300.0, 81_400.0];
/// Two times are the same [s].
const SAME: f64 = 1e-6;

/// When no fix comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outage {
    Eft1,
    Never,
    /// From 81.4 down to 21.3 km.
    RamC,
}

impl Outage {
    fn try_available(self, t: f64, h: f64) -> Result<bool, InputError> {
        match self {
            Self::Eft1 => EFT1.try_available(t),
            Self::Never => Ok(true),
            Self::RamC => Ok(!(RAM_C[0]..=RAM_C[1]).contains(&h)),
        }
    }
}

/// One inertial axis of data/sensors.yaml in SI and radians.
#[derive(Clone, Copy, Debug)]
struct Axis {
    rate: f64,
    noise: f64,
    quantum: f64,
    full_scale: f64,
    bias: f64,
    bias_walk: f64,
}

impl Axis {
    /// The known latency of the unit is taken as made up for by its time stamps: 0.
    fn try_sensor(&self, bias: f64, seed: u64) -> Result<BiasedSensor, InputError> {
        let spec = SensorSpec { sample_rate: self.rate, noise_sigma: self.noise, latency: 0.0, quantum: self.quantum, range_min: -self.full_scale, range_max: self.full_scale };
        BiasedSensor::try_new(Sensor::try_new(spec, seed)?, bias, self.bias_walk, seed + 6)
    }

    fn density(&self) -> f64 {
        self.noise * self.noise / self.rate
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    gyro: Axis,
    accelerometer: Axis,
    /// 1σ of a fix, each axis [m].
    fix: f64,
    /// 1σ of each axis at the entry [m, m/s].
    position: f64,
    speed: f64,
}

impl Unit {
    pub fn load() -> Self {
        let file = yaml("sensors.yaml");
        let all = file["sensors"].as_sequence().unwrap();
        let read = |id: &str, field: &str| all.iter().find(|s| s["id"].as_str() == Some(id)).unwrap()[field]["value"].as_f64().unwrap_or_else(|| panic!("{id}.{field}"));
        let axis = |id: &str, unit: f64| Axis {
            rate: read(id, "sample_rate"),
            noise: read(id, "noise_sigma") * unit,
            quantum: read(id, "quantum") * unit,
            full_scale: read(id, "range_max") * unit,
            bias: read(id, "bias_turn_on") * unit,
            bias_walk: read(id, "bias_random_walk") * unit,
        };
        Self { gyro: axis("ss_imu_rate_roll", 1f64.to_radians()), accelerometer: axis("ss_imu_accel_axial", 1.0), fix: read("ss_nav_altitude", "noise_sigma"), position: POSITION, speed: SPEED }
    }

    /// Every error but that of the fixes `k` times as large, 0 for none: for the checks.
    pub fn times(self, k: f64) -> Self {
        let some = |a: Axis| Axis { noise: k * a.noise, quantum: k * a.quantum, bias: k * a.bias, bias_walk: k * a.bias_walk, ..a };
        Self { gyro: some(self.gyro), accelerometer: some(self.accelerometer), position: k * self.position, speed: k * self.speed, ..self }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Navigation {
    pub unit: Unit,
    /// [deg]
    pub attitude: f64,
    pub outage: Outage,
    /// Fastest turning of the body [rad/s].
    pub fastest: f64,
}

/// The fastest a bank can turn with an angular acceleration of `limit` [deg/s²]:
/// half a turn from rest to rest, sqrt(180 deg x limit) [rad/s].
pub fn fastest(limit: f64) -> f64 {
    (180.0 * limit).sqrt().to_radians()
}

/// The real flight at one time: state and ordered angles [deg, rad].
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub t: f64,
    pub state: State3,
    pub alpha: f64,
    pub bank: f64,
}

/// How the real attitude lies to the ordered one; `sideslip` [rad] turns the body
/// of the inertial unit but not the forces: the coefficients know no sideslip.
#[derive(Clone, Copy, Debug, Default)]
pub struct Off {
    pub error: AttitudeError,
    pub sideslip: f64,
}

/// Axes of the body (columns: x, y, z) for a velocity at `alpha` [rad] and
/// `sideslip`, with the lift at `bank`, on the axes of `s`.
pub fn body_axes(s: &State3, alpha: f64, bank: f64, sideslip: f64) -> UnitQuaternion<f64> {
    let (ahead, up) = wind(s);
    let lift = up * cos(bank) + ahead.cross(&up) * sin(bank);
    let across = ahead.cross(&lift);
    let along = ahead * cos(sideslip) - across * sin(sideslip);
    let y = across * cos(sideslip) + ahead * sin(sideslip);
    let (s, c) = (sin(alpha), cos(alpha));
    let axes = Matrix3::from_columns(&[along * c + lift * s, y, along * s - lift * c]);
    UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(axes))
}

/// The other way round: angle of attack, bank and sideslip [rad].
pub fn angles_of(s: &State3, q: &UnitQuaternion<f64>) -> [f64; 3] {
    let (ahead, up) = wind(s);
    let [x, y, z] = [Vector3::x(), Vector3::y(), Vector3::z()].map(|e| q * e);
    let lift = y.cross(&ahead);
    [atan2(z.dot(&ahead), x.dot(&ahead)), atan2(lift.dot(&ahead.cross(&up)), lift.dot(&up)), asin(y.dot(&ahead).clamp(-1.0, 1.0))]
}

fn wind(s: &State3) -> (Vector3<f64>, Vector3<f64>) {
    let (ahead, up) = (s.v.normalize(), s.r.normalize());
    (ahead, (up - ahead * up.dot(&ahead)).normalize())
}

/// The Earth-fixed axes at `t` [s] on those that do not turn.
fn earth(t: f64) -> UnitQuaternion<f64> {
    rotation(&(Vector3::z() * (WGS84_OMEGA * ENV.spin * t)))
}

fn spin() -> Vector3<f64> {
    Vector3::z() * (WGS84_OMEGA * ENV.spin)
}

fn inertial(s: &State3, t: f64) -> State3 {
    State3 { r: earth(t) * s.r, v: earth(t) * (s.v + spin().cross(&s.r)) }
}

fn earth_fixed(s: &State3, t: f64) -> State3 {
    let r = earth(t).inverse() * s.r;
    State3 { r, v: earth(t).inverse() * s.v - spin().cross(&r) }
}

fn wrapped(angle: f64) -> f64 {
    atan2(sin(angle), cos(angle))
}

/// exp(θ) as in `gnc::ekf`, with the sine and cosine of `starship_core::math`: those of
/// nalgebra are the ones of the machine (spec §5, determinism).
fn rotation(theta: &Vector3<f64>) -> UnitQuaternion<f64> {
    let a = theta.norm();
    if a == 0.0 {
        return UnitQuaternion::identity();
    }
    let s = sin(0.5 * a) / a;
    UnitQuaternion::new_normalize(Quaternion::new(cos(0.5 * a), s * theta.x, s * theta.y, s * theta.z))
}

/// The other way round: axis times angle [rad], of the shorter turn.
fn turn_of(q: &UnitQuaternion<f64>) -> Vector3<f64> {
    let (v, w) = (q.imag(), q.w);
    let n = v.norm();
    if n == 0.0 {
        return Vector3::zeros();
    }
    v * (2.0 * atan2(n, w.abs()) / n * 1f64.copysign(w))
}

pub struct Navigator {
    filter: InsEkf,
    unit: Unit,
    outage: Outage,
    fastest: f64,
    sensors: [BiasedSensor; 6],
    fixes: SplitMix64,
    /// Real attitude on axes that do not turn.
    attitude: UnitQuaternion<f64>,
    /// Reading less truth of the last sample, body axes [m/s²].
    load: Vector3<f64>,
}

fn three(source: &mut SplitMix64, sigma: f64) -> Vector3<f64> {
    Vector3::from_fn(|_, _| source.gaussian()) * sigma
}

impl Navigator {
    /// At the entry with the ordered angles of `start`; numbers from `seed` on, 16.
    pub fn try_new(n: &Navigation, start: &Knot, seed: u64) -> Result<Self, InputError> {
        let (gyro, accelerometer) = (n.unit.gyro, n.unit.accelerometer);
        let seed = seed * 16;
        let mut first = SplitMix64(seed + 12);
        let [r, v, turned] = [n.unit.position, n.unit.speed, n.attitude.to_radians()].map(|s| three(&mut first, s));
        let (bias_g, bias_a) = (three(&mut first, gyro.bias), three(&mut first, accelerometer.bias));
        let real = inertial(&start.state, start.t);
        let believed = State3 { r: real.r + r, v: real.v + v };
        let q = earth(start.t) * body_axes(&earth_fixed(&believed, start.t), start.alpha.to_radians(), start.bank, 0.0);
        let spread = [n.unit.position, n.unit.speed, n.attitude.to_radians(), gyro.bias, accelerometer.bias];
        let p = InsCov::from_diagonal(&InsErr::from_fn(|i, _| spread[i / 3] * spread[i / 3]));
        let noise = InsNoise { gyro_psd: gyro.density(), accel_psd: accelerometer.density(), gyro_bias_psd: gyro.bias_walk * gyro.bias_walk, accel_bias_psd: accelerometer.bias_walk * accelerometer.bias_walk, sigma_gnss: n.unit.fix };
        let sensor = |i: usize| if i < 3 { gyro.try_sensor(bias_g[i], seed + i as u64) } else { accelerometer.try_sensor(bias_a[i - 3], seed + i as u64) };
        Ok(Self {
            filter: InsEkf { r: believed.r, v: believed.v, q, bg: Vector3::zeros(), ba: Vector3::zeros(), p, noise },
            unit: n.unit, outage: n.outage, fastest: n.fastest,
            sensors: [sensor(0)?, sensor(1)?, sensor(2)?, sensor(3)?, sensor(4)?, sensor(5)?],
            fixes: SplitMix64(seed + 13),
            attitude: rotation(&turned) * q,
            load: bias_a,
        })
    }

    /// The state the filter believes in, Earth-fixed.
    pub fn seen(&self, t: f64) -> State3 {
        earth_fixed(&State3 { r: self.filter.r, v: self.filter.v }, t)
    }

    /// The control holds the attitude that the filter believes in at the ordered
    /// angles, on the state it believes in: what the real angles then are.
    pub fn off(&self, real: &Knot) -> Off {
        let wrong = self.attitude * self.filter.q.inverse();
        let wanted = body_axes(&self.seen(real.t), real.alpha.to_radians(), real.bank, 0.0);
        let q = earth(real.t).inverse() * wrong * earth(real.t) * wanted;
        let [alpha, bank, sideslip] = angles_of(&real.state, &q);
        Off { error: AttitudeError { alpha: alpha.to_degrees() - real.alpha, bank: wrapped(bank - real.bank) }, sideslip }
    }

    /// About whatever axis [deg].
    pub fn attitude_error(&self) -> f64 {
        turn_of(&(self.attitude * self.filter.q.inverse())).norm().to_degrees()
    }

    /// Normal and axial [m/s²]: what the reading is wrong by, and what of it the
    /// filter takes for bias. The normal force lies against z, the axial against x.
    pub fn load_errors(&self) -> ([f64; 2], [f64; 2]) {
        let of = |v: &Vector3<f64>| [-v.z, -v.x];
        (of(&self.load), of(&self.filter.ba))
    }

    /// Runs over the `knots` of one cycle, flown with the angles wrong by `off`.
    pub fn try_advance(&mut self, knots: &[Knot], off: &Off) -> Result<(), InputError> {
        let (Some(first), Some(last)) = (knots.first(), knots.last()) else { return Err(InputError::OutOfDomain("knots")) };
        let rate = self.unit.accelerometer.rate;
        let (samples, dt) = (((last.t - first.t) * rate).round() as usize, 1.0 / rate);
        let forces = forces(knots);
        let (mut k, every) = (0, (FIX_EVERY * rate).round() as usize);
        for i in 0..samples {
            let (from, to) = (first.t + i as f64 * dt, first.t + (i + 1) as f64 * dt);
            while k + 2 < knots.len() && knots[k + 1].t <= from + SAME {
                k += 1;
            }
            let (force, end) = (mean(&forces, k, from, to), at(knots, k, to));
            let wanted = earth(to) * body_axes(&end.state, (end.alpha + off.error.alpha).to_radians(), end.bank + off.error.bank, off.sideslip);
            // Where the flight is vertical "bank" has no direction to start from, and
            // the flown attitude turns by any angle at once. The body follows as fast
            // as it can; the forces are those of the flight.
            let turned = turn_of(&(self.attitude.inverse() * wanted));
            let turned = turned * (self.fastest * dt / turned.norm()).min(1.0);
            let next = self.attitude * rotation(&turned);
            let load = (self.attitude * rotation(&(turned * 0.5))).inverse() * force;
            let truth = [turned / dt, load];
            let mut read = [Vector3::zeros(); 2];
            for (j, s) in self.sensors.iter_mut().enumerate() {
                read[j / 3][j % 3] = s.try_measure(truth[j / 3][j % 3], dt)?;
            }
            self.filter.try_predict(&read[0], &read[1], dt)?;
            (self.attitude, self.load) = (next, read[1] - load);
            if (i + 1) % every == 0 {
                self.try_fix(knots, to)?;
            }
        }
        Ok(())
    }

    /// The numbers are drawn whether the fix arrives or not.
    fn try_fix(&mut self, knots: &[Knot], t: f64) -> Result<(), InputError> {
        let here = knots.iter().find(|k| (k.t - t).abs() < SAME).ok_or(InputError::OutOfDomain("no knot at the fix"))?;
        let wrong = three(&mut self.fixes, self.unit.fix);
        if self.outage.try_available(t, ellipsoid_height(&here.state.r))? {
            self.filter.try_update_gnss(&(inertial(&here.state, t).r + wrong))?;
        }
        Ok(())
    }

    /// What the filter says of its own position, three axes together, 1σ [m].
    pub fn position_sigma(&self) -> f64 {
        (0..3).map(|i| self.filter.p[(i, i)]).sum::<f64>().sqrt()
    }

    /// Errors ÷ their covariance (NEES) of the 15 states; chi-square with 15.
    pub fn nees(&self, real: &Knot) -> Option<f64> {
        let truth = inertial(&real.state, real.t);
        let bias = |i: usize| Vector3::new(self.sensors[i].bias, self.sensors[i + 1].bias, self.sensors[i + 2].bias);
        let e = self.filter.error_from(&truth.r, &truth.v, &self.attitude, &bias(0), &bias(3));
        self.filter.p.cholesky().map(|c| e.dot(&c.solve(&e)))
    }
}

/// Between two knots each: end [s] and the mean of what is not gravity [m/s²], on
/// axes that do not turn. It comes from the change of the speed, so the readings
/// add up to the flight itself. The gravity is that of the filter, a point mass:
/// J2 is counted as known to it.
fn forces(knots: &[Knot]) -> Vec<(f64, Vector3<f64>)> {
    let pair = |w: &[Knot]| {
        let (a, b) = (inertial(&w[0].state, w[0].t), inertial(&w[1].state, w[1].t));
        let r = (a.r + b.r) * 0.5;
        let time = w[1].t - w[0].t;
        let pull = if time > SAME { (b.v - a.v) / time + r * (EGM2008_GM / (r.norm_squared() * r.norm())) } else { Vector3::zeros() };
        (w[1].t, pull)
    };
    knots.windows(2).map(pair).collect()
}

/// Mean over `from` to `to`, which begins in piece `k`.
fn mean(forces: &[(f64, Vector3<f64>)], k: usize, from: f64, to: f64) -> Vector3<f64> {
    let (mut sum, mut t) = (Vector3::zeros(), from);
    for (i, (end, force)) in forces.iter().enumerate().skip(k) {
        let until = if i + 1 == forces.len() { to } else { end.min(to) };
        sum += force * (until - t).max(0.0);
        t = t.max(until);
        if t >= to {
            break;
        }
    }
    sum / (to - from)
}

/// State and ordered angles between two knots: only directions are read from it.
fn at(knots: &[Knot], k: usize, t: f64) -> Knot {
    let k = (k..knots.len() - 1).find(|i| knots[i + 1].t >= t - SAME).unwrap_or(knots.len() - 2);
    let (a, b) = (&knots[k], &knots[k + 1]);
    let f = if b.t - a.t > SAME { ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0) } else { 1.0 };
    let mix = |x: f64, y: f64| x + (y - x) * f;
    Knot { t, state: State3 { r: a.state.r + (b.state.r - a.state.r) * f, v: a.state.v + (b.state.v - a.state.v) * f }, alpha: mix(a.alpha, b.alpha), bank: mix(a.bank, b.bank) }
}
