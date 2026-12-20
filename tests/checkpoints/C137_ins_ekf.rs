//! C137 — INS error-state EKF with attitude and sensor-bias states, GNSS
//! blackout, and a coupled sensor → EKF → guidance → control → actuator chain
//! (Duet D-17; spec §16.9 CH row for C137).
//!
//! Filter under test: `starship_core::gnc::ekf::InsEkf` (15 error states:
//! δr, δv, δθ, δb_g, δb_a). Sensors under test: `sensors::BiasedSensor`
//! (bias plus bias random walk on top of the catalog sensor).
//!
//! Pass criteria, all fixed before any run (thresholds are not tuned to the
//! results):
//!   A. Matched model: ANEES of the full 15-state error over N = 40 Monte
//!      Carlo runs lies inside the two-sided χ² interval at every check epoch.
//!      Interval: [χ²_{α/2}(N·n), χ²_{1−α/2}(N·n)] / N with n = 15 degrees of
//!      freedom (Bar-Shalom, Li & Kirubarajan, "Estimation with Applications
//!      to Tracking and Navigation", Wiley 2001, §5.4.2).
//!      With k check epochs the per-epoch level is α = 0.05 / k (Bonferroni),
//!      so the whole test keeps a 5 % false-alarm probability. χ² quantiles by
//!      Wilson–Hilferty (as in C30).
//!   B. Model mismatch is decidable: the same interval classifies each case
//!      as consistent, overconfident (above the interval at some epoch, never
//!      below) or conservative (below at some epoch, never above). Expected
//!      classes are written before the run:
//!        - GNSS truth σ 20 m, filter σ 20 m       → consistent
//!        - GNSS truth σ 20 m, filter σ 11.55 m    → overconfident
//!        - GNSS truth σ 11.55 m, filter σ 20 m    → conservative
//!        - gyro bias truth σ 10 °/h, filter prior 1 °/h → overconfident
//!      The GNSS cases use the position-error NEES (n = 3), the gyro-bias case
//!      the full NEES (n = 15).
//!      D-05 (data/sensors.yaml GNSS note, C102): L31349 p. 1 gives "< 20 m"
//!      with no statistic; the file's 11.55 m is a/√3. The filter therefore
//!      assumes 20 m (the bound read as 1σ, G-06-review-1 item 1), which this
//!      test shows is consistent or conservative for either reading and never
//!      overconfident; assuming 11.55 m would be overconfident if the bound is
//!      1σ.
//!   C. GNSS blackout. Window [33 s, 187 s) after entry interface, 【類比】
//!      from Orion EFT-1: Barth, Mamich & Hoelscher, "Post-Flight Analysis of
//!      the Guidance, Navigation, and Control Performance during Orion
//!      Exploration Flight Test 1", AAS 15-134, NASA NTRS 20150001919
//!      (2015), p. 7: GPS lost at EI+33 s, reacquisition started at EI+153 s,
//!      GPS accepted by the navigation filter from EI+187 s. Orion is a
//!      capsule on a lunar-return-like entry, not Starship; no Starship
//!      blackout timing with timestamps was found (【找不到】), so this window
//!      is a scenario input. Pass: (i) σ_pos = √tr P_rr never decreases at any
//!      IMU step inside the window and is larger at the end than at the start;
//!      (ii) P stays finite and positive definite (Cholesky) at every step;
//!      (iii) ANEES stays inside the Bonferroni χ² interval at epochs inside
//!      and after the window (the growth matches the true error growth, i.e.
//!      no divergence); (iv) σ_pos drops after GNSS returns. Counterexample: a
//!      filter with zero process noise must leave the interval.
//!   D. Coupled chain: BiasedSensor IMU and GNSS → InsEkf → ascent::try_steer
//!      guidance from the estimated state → PD attitude control on the
//!      estimate → two-axis gimbal saturated at the vehicle.yaml limit
//!      (tvc.gimbal_limit 10.5°, 【類比】 SSME, NSTS 1988) → rigid-body
//!      rotation. Pass: gimbal never beyond the limit, the limit is reached
//!      (saturation is exercised), the true thrust axis ends within 0.5° of
//!      the guidance direction computed from the true state, and the
//!      navigation error ends inside 5σ. Counterexamples: no saturation
//!      exceeds the limit; a controller that uses the inverse attitude does
//!      not converge.
//!
//! Inputs from data/sensors.yaml (ship IMU and nav entries, read at run time):
//! IMU 200 Hz; gyro σ 0.0164992 °/s per sample (LN-200 ARW 0.07 °/√h,
//! 【類比】); accelerometer σ 0.00424 m/s² per sample (ISA-100C, 【類比】);
//! GNSS 10 Hz, σ 11.55 m. The catalog has no gyro bias, no bias random walk,
//! no latency and no quantisation step (【找不到】), so the bias values below
//! are labelled test inputs, not vehicle values; latency and quantisation are
//! 0. The accelerometer bias σ 0.1 mg is the "bias instability" figure quoted
//! in the catalog's text for the ISA-100C, used here only as a test input.
//!
//! Truth is generated independently of the filter: exact constant-rate
//! attitude q0 ⊗ exp(ω t) (nalgebra's own exponential, not the filter's), an
//! RK4 position integration written in this file that re-evaluates the
//! rotating thrust direction at each RK4 stage (the filter holds the mid-step
//! attitude), and per-axis BiasedSensor measurements.
//!
//! The run writes data/reports/c137_ins_ekf.json; the test fails if the
//! committed report differs from what this code produces (regenerate with
//! UPDATE_C137=1 cargo test --release --test C137_ins_ekf).
use nalgebra::{Matrix3, UnitQuaternion, Vector3};
use serde_json::json;
use starship_core::env::constants::{MU_EARTH, R_EARTH_EQ};
use starship_core::gnc::ascent;
use starship_core::gnc::ekf::{GnssBlackout, InsCov, InsEkf, InsErr, InsNoise};
use starship_core::sensors::{BiasedSensor, Sensor, SensorSpec};

const DEG: f64 = std::f64::consts::PI / 180.0;
/// One degree per hour in rad/s.
const DEG_H: f64 = DEG / 3600.0;
/// Standard gravity [m/s²] (CGPM 1901), for the mg unit.
const G0: f64 = 9.80665;

// ---- Test inputs (not vehicle values; see module comment) ----
/// Gyro constant-bias σ per axis: 1 °/h, a test input.
/// 【找不到】 no gyro bias in data/sensors.yaml.
const GYRO_BIAS_SIGMA: f64 = 1.0 * DEG_H;
/// Accelerometer constant-bias σ per axis: 0.1 mg (catalog text, ISA-100C).
const ACCEL_BIAS_SIGMA: f64 = 0.1e-3 * G0;
/// Bias random-walk coefficients [unit/√s] (test inputs, 【找不到】).
const GYRO_BIAS_RW: f64 = 0.01 * DEG_H;
const ACCEL_BIAS_RW: f64 = 1.0e-5;
/// Initial position, velocity and attitude σ per axis.
const P0_POS: f64 = 10.0;
const P0_VEL: f64 = 0.1;
const P0_ATT: f64 = 0.1 * DEG;
/// Thrust specific force along body x [m/s²] and body rate [rad/s].
const F_BODY: f64 = 5.0;
fn body_rate() -> Vector3<f64> {
    Vector3::new(0.0, 0.2 * DEG, 0.5 * DEG)
}

/// GNSS readings of the bound (L31349 p. 1, "< 20 m").
const GNSS_BOUND: f64 = 20.0;

const RUNS: usize = 40;

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn sensor<'a>(doc: &'a serde_yaml::Value, id: &str) -> &'a serde_yaml::Value {
    doc["sensors"].as_sequence().unwrap().iter().find(|s| s["id"].as_str() == Some(id)).unwrap_or_else(|| panic!("sensor {id} missing"))
}

fn num(v: &serde_yaml::Value, path: &[&str]) -> f64 {
    let mut x = v;
    for k in path {
        x = &x[*k];
    }
    x.as_f64().unwrap_or_else(|| panic!("{} is not a number", path.join(".")))
}

/// Catalog values used by this test.
#[derive(Clone, Copy, Debug)]
struct Catalog {
    imu_hz: f64,
    /// Gyro σ per sample [°/s] and accelerometer σ per sample [m/s²].
    gyro_sigma_deg: f64,
    gyro_range_deg: f64,
    accel_sigma: f64,
    accel_range: f64,
    gnss_hz: f64,
    gnss_sigma: f64,
    gimbal_limit: f64,
}

fn catalog() -> Catalog {
    let doc: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(root("data/sensors.yaml")).unwrap()).unwrap();
    let veh: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(root("data/vehicle.yaml")).unwrap()).unwrap();
    let g = sensor(&doc, "ss_imu_rate_roll");
    let a = sensor(&doc, "ss_imu_accel_axial");
    let n = sensor(&doc, "ss_nav_altitude");
    assert_eq!(g["unit"].as_str(), Some("deg/s"));
    assert_eq!(num(g, &["sample_rate", "value"]), num(a, &["sample_rate", "value"]));
    assert_eq!(veh["tvc"]["gimbal_limit"]["unit"].as_str(), Some("deg"));
    Catalog {
        imu_hz: num(g, &["sample_rate", "value"]),
        gyro_sigma_deg: num(g, &["noise_sigma", "value"]),
        gyro_range_deg: num(g, &["range_max", "value"]),
        accel_sigma: num(a, &["noise_sigma", "value"]),
        accel_range: num(a, &["range_max", "value"]),
        gnss_hz: num(n, &["sample_rate", "value"]),
        gnss_sigma: num(n, &["noise_sigma", "value"]),
        gimbal_limit: num(&veh, &["tvc", "gimbal_limit", "value"]) * DEG,
    }
}

/// χ² quantile (Wilson–Hilferty); z is the standard-normal quantile.
fn chi2_quantile(k: f64, z: f64) -> f64 {
    let a = 2.0 / (9.0 * k);
    k * (1.0 - a + z * a.sqrt()).powi(3)
}

/// Standard-normal quantile Φ⁻¹(1 − 0.025/k) for k Bonferroni epochs
/// (values from Python's statistics.NormalDist.inv_cdf, checked in
/// `c137_interval_constants` against an independent Φ).
fn bonferroni_z(k: usize) -> f64 {
    match k {
        4 => 2.497_705_474_412_374,
        5 => 2.575_829_303_548_900,
        6 => 2.638_257_273_476_751,
        _ => panic!("no Bonferroni quantile tabulated for k = {k}"),
    }
}

/// ANEES interval for `n` degrees of freedom, `runs` runs, `k` epochs.
fn interval(n: f64, runs: usize, k: usize) -> (f64, f64) {
    let z = bonferroni_z(k);
    let d = runs as f64 * n;
    (chi2_quantile(d, -z) / runs as f64, chi2_quantile(d, z) / runs as f64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Consistent,
    Overconfident,
    Conservative,
    Mixed,
}

fn classify(a: &[f64], lo: f64, hi: f64) -> Class {
    let above = a.iter().any(|x| *x >= hi);
    let below = a.iter().any(|x| *x <= lo);
    match (above, below) {
        (false, false) => Class::Consistent,
        (true, false) => Class::Overconfident,
        (false, true) => Class::Conservative,
        (true, true) => Class::Mixed,
    }
}

fn gauss(rng: &mut starship_core::determinism::SplitMix64) -> Vector3<f64> {
    Vector3::new(rng.gaussian(), rng.gaussian(), rng.gaussian())
}

/// Point-mass gravity, written out here (independent of the filter's).
fn gravity(r: &Vector3<f64>) -> Vector3<f64> {
    let n = r.norm();
    -MU_EARTH / (n * n * n) * r
}

/// RK4 step of (r, v) with an inertial specific force that depends on time.
fn rk4(r: &Vector3<f64>, v: &Vector3<f64>, t: f64, dt: f64, a: &dyn Fn(f64) -> Vector3<f64>) -> (Vector3<f64>, Vector3<f64>) {
    let f = |r: &Vector3<f64>, v: &Vector3<f64>, t: f64| (*v, gravity(r) + a(t));
    let (k1r, k1v) = f(r, v, t);
    let (k2r, k2v) = f(&(r + 0.5 * dt * k1r), &(v + 0.5 * dt * k1v), t + 0.5 * dt);
    let (k3r, k3v) = f(&(r + 0.5 * dt * k2r), &(v + 0.5 * dt * k2v), t + 0.5 * dt);
    let (k4r, k4v) = f(&(r + dt * k3r), &(v + dt * k3v), t + dt);
    (r + dt / 6.0 * (k1r + 2.0 * k2r + 2.0 * k3r + k4r), v + dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v))
}

/// Nominal start: 400 km circular LEO, body x along the velocity.
fn nominal() -> (Vector3<f64>, Vector3<f64>, UnitQuaternion<f64>) {
    let r0 = R_EARTH_EQ + 400e3;
    let r = Vector3::new(r0, 0.0, 0.0);
    let v = Vector3::new(0.0, (MU_EARTH / r0).sqrt(), 0.0);
    let q = UnitQuaternion::rotation_between(&Vector3::x(), &v.normalize()).unwrap();
    (r, v, q)
}

fn p0(gyro_bias_sigma: f64) -> InsCov {
    let mut d = InsErr::zeros();
    for i in 0..3 {
        d[i] = P0_POS * P0_POS;
        d[i + 3] = P0_VEL * P0_VEL;
        d[i + 6] = P0_ATT * P0_ATT;
        d[i + 9] = gyro_bias_sigma * gyro_bias_sigma;
        d[i + 12] = ACCEL_BIAS_SIGMA * ACCEL_BIAS_SIGMA;
    }
    InsCov::from_diagonal(&d)
}

/// The six IMU channels of one run (gyro in °/s as in the catalog).
struct Imu {
    gyro: [BiasedSensor; 3],
    accel: [BiasedSensor; 3],
}

impl Imu {
    fn new(cat: &Catalog, bg: &Vector3<f64>, ba: &Vector3<f64>, seed: u64) -> Self {
        let spec = |sigma: f64, range: f64| SensorSpec { sample_rate: cat.imu_hz, noise_sigma: sigma, latency: 0.0, quantum: 0.0, range_min: -range, range_max: range };
        let gs = spec(cat.gyro_sigma_deg, cat.gyro_range_deg);
        let as_ = spec(cat.accel_sigma, cat.accel_range);
        let g = |i: usize| BiasedSensor::try_new(Sensor::new(gs, seed * 16 + i as u64), bg[i] / DEG, GYRO_BIAS_RW / DEG, seed * 16 + 8 + i as u64).unwrap();
        let a = |i: usize| BiasedSensor::try_new(Sensor::new(as_, seed * 16 + 3 + i as u64), ba[i], ACCEL_BIAS_RW, seed * 16 + 11 + i as u64).unwrap();
        Self { gyro: [g(0), g(1), g(2)], accel: [a(0), a(1), a(2)] }
    }

    /// One sample: rates in rad/s and specific force in m/s², body axes.
    fn sample(&mut self, w: &Vector3<f64>, f: &Vector3<f64>, dt: f64) -> (Vector3<f64>, Vector3<f64>) {
        let mut wm = Vector3::zeros();
        let mut fm = Vector3::zeros();
        for i in 0..3 {
            wm[i] = self.gyro[i].try_measure(w[i] / DEG, dt).unwrap() * DEG;
            fm[i] = self.accel[i].try_measure(f[i], dt).unwrap();
        }
        (wm, fm)
    }

    fn bg(&self) -> Vector3<f64> {
        Vector3::new(self.gyro[0].bias, self.gyro[1].bias, self.gyro[2].bias) * DEG
    }

    fn ba(&self) -> Vector3<f64> {
        Vector3::new(self.accel[0].bias, self.accel[1].bias, self.accel[2].bias)
    }
}

/// One Monte Carlo configuration.
#[derive(Clone, Copy, Debug)]
struct Case {
    duration: f64,
    /// Check epochs [s] (multiples of the IMU step).
    epochs: &'static [f64],
    gnss_truth_sigma: f64,
    gnss_filter_sigma: f64,
    gyro_bias_truth_sigma: f64,
    gyro_bias_filter_sigma: f64,
    /// Scale on every filter process-noise PSD (1 = matched, 0 = none).
    q_scale: f64,
    blackout: Option<GnssBlackout>,
    /// Position-only NEES (n = 3) instead of the full NEES (n = 15).
    position_only: bool,
}

/// Per-run results: NEES at each epoch, plus (run 0 only) the blackout trace.
struct RunOut {
    nees: Vec<f64>,
    /// σ_pos at every IMU step inside the blackout window.
    sigma_blackout: Vec<f64>,
    /// σ_pos 3 s after GNSS returns.
    sigma_after: f64,
    /// Every P was finite and positive definite.
    spd: bool,
}

fn noise(cat: &Catalog, case: &Case, dt: f64) -> InsNoise {
    let q = case.q_scale;
    InsNoise {
        gyro_psd: q * (cat.gyro_sigma_deg * DEG).powi(2) * dt,
        accel_psd: q * cat.accel_sigma.powi(2) * dt,
        gyro_bias_psd: q * GYRO_BIAS_RW * GYRO_BIAS_RW,
        accel_bias_psd: q * ACCEL_BIAS_RW * ACCEL_BIAS_RW,
        sigma_gnss: case.gnss_filter_sigma,
    }
}

fn run(cat: &Catalog, case: &Case, seed: u64, trace: bool) -> RunOut {
    let dt = 1.0 / cat.imu_hz;
    let steps = (case.duration * cat.imu_hz).round() as usize;
    let gnss_every = (cat.imu_hz / cat.gnss_hz).round() as usize;
    let epoch_steps: Vec<usize> = case.epochs.iter().map(|e| (e * cat.imu_hz).round() as usize).collect();
    let mut rng = starship_core::determinism::SplitMix64(0xC137_0000 + seed);
    let (r_nom, v_nom, q_nom) = nominal();
    // Truth: a draw from the filter's prior (with the case's true bias σ).
    let mut r = r_nom + gauss(&mut rng) * P0_POS;
    let mut v = v_nom + gauss(&mut rng) * P0_VEL;
    let q0 = UnitQuaternion::from_scaled_axis(gauss(&mut rng) * P0_ATT) * q_nom;
    let bg0 = gauss(&mut rng) * case.gyro_bias_truth_sigma;
    let ba0 = gauss(&mut rng) * ACCEL_BIAS_SIGMA;
    let mut imu = Imu::new(cat, &bg0, &ba0, seed);
    // Filter prior: the truth prior, except the gyro-bias block in case B4.
    let p = p0(case.gyro_bias_filter_sigma);
    let mut f = InsEkf { r: r_nom, v: v_nom, q: q_nom, bg: Vector3::zeros(), ba: Vector3::zeros(), p, noise: noise(cat, case, dt) };
    let w = body_rate();
    let fb = Vector3::new(F_BODY, 0.0, 0.0);
    let att = |t: f64| q0 * UnitQuaternion::from_scaled_axis(w * t);
    let mut out = RunOut { nees: Vec::new(), sigma_blackout: Vec::new(), sigma_after: f64::NAN, spd: true };
    let mut ei = 0;
    for k in 1..=steps {
        let t0 = (k - 1) as f64 * dt;
        let (rn, vn) = rk4(&r, &v, t0, dt, &|t| att(t) * fb);
        r = rn;
        v = vn;
        let (wm, fm) = imu.sample(&w, &fb, dt);
        f.try_predict(&wm, &fm, dt).unwrap();
        let t = k as f64 * dt;
        let avail = case.blackout.map_or(true, |b| b.available(t));
        if k % gnss_every == 0 && avail {
            let z = r + gauss(&mut rng) * case.gnss_truth_sigma;
            f.try_update_gnss(&z).unwrap();
        }
        if trace {
            if f.p.cholesky().is_none() || !f.p.iter().all(|x| x.is_finite()) {
                out.spd = false;
            }
            if let Some(b) = case.blackout {
                let s = f.p.fixed_view::<3, 3>(0, 0).trace().sqrt();
                if t >= b.start && t < b.resume {
                    out.sigma_blackout.push(s);
                }
                if out.sigma_after.is_nan() && t >= b.resume + 3.0 {
                    out.sigma_after = s;
                }
            }
        }
        if ei < epoch_steps.len() && k == epoch_steps[ei] {
            let e = f.error_from(&r, &v, &att(t), &imu.bg(), &imu.ba());
            let nees = if case.position_only {
                let er = e.fixed_rows::<3>(0).into_owned();
                let prr: Matrix3<f64> = f.p.fixed_view::<3, 3>(0, 0).into_owned();
                (er.transpose() * prr.cholesky().unwrap().inverse() * er)[(0, 0)]
            } else {
                (e.transpose() * f.p.cholesky().unwrap().inverse() * e)[(0, 0)]
            };
            out.nees.push(nees);
            ei += 1;
        }
    }
    assert_eq!(ei, epoch_steps.len(), "every epoch must be checked");
    out
}

/// ANEES per epoch over RUNS runs (runs spread over threads, summed in run
/// order so the result does not depend on scheduling), and run 0's trace.
fn anees(cat: &Catalog, case: &Case) -> (Vec<f64>, RunOut) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(RUNS);
    let mut outs: Vec<Option<RunOut>> = (0..RUNS).map(|_| None).collect();
    std::thread::scope(|s| {
        let chunks: Vec<_> = outs.chunks_mut(RUNS.div_ceil(threads)).enumerate().collect();
        for (ci, chunk) in chunks {
            let start = ci * RUNS.div_ceil(threads);
            s.spawn(move || {
                for (j, slot) in chunk.iter_mut().enumerate() {
                    let i = start + j;
                    *slot = Some(run(cat, case, i as u64, i == 0));
                }
            });
        }
    });
    let outs: Vec<RunOut> = outs.into_iter().map(|o| o.unwrap()).collect();
    let mut sums = vec![0.0; case.epochs.len()];
    for o in &outs {
        for (s, x) in sums.iter_mut().zip(&o.nees) {
            *s += x;
        }
    }
    let a = sums.iter().map(|s| s / RUNS as f64).collect();
    (a, outs.into_iter().next().unwrap())
}

const EPOCHS_A: &[f64] = &[20.0, 40.0, 60.0, 90.0, 120.0];
const EPOCHS_B: &[f64] = &[10.0, 20.0, 30.0, 45.0, 60.0];
/// Before, inside (three) and after the blackout window.
const EPOCHS_C: &[f64] = &[30.0, 60.0, 120.0, 186.0, 200.0, 220.0];

fn eft1_blackout() -> GnssBlackout {
    GnssBlackout { start: 33.0, resume: 187.0 }
}

fn case_a() -> Case {
    Case {
        duration: 120.0,
        epochs: EPOCHS_A,
        gnss_truth_sigma: GNSS_BOUND,
        gnss_filter_sigma: GNSS_BOUND,
        gyro_bias_truth_sigma: GYRO_BIAS_SIGMA,
        gyro_bias_filter_sigma: GYRO_BIAS_SIGMA,
        q_scale: 1.0,
        blackout: None,
        position_only: false,
    }
}

fn case_b(gnss_truth: f64, gnss_filter: f64, bg_truth: f64, position_only: bool) -> Case {
    Case {
        duration: 60.0,
        epochs: EPOCHS_B,
        gnss_truth_sigma: gnss_truth,
        gnss_filter_sigma: gnss_filter,
        gyro_bias_truth_sigma: bg_truth,
        gyro_bias_filter_sigma: GYRO_BIAS_SIGMA,
        q_scale: 1.0,
        blackout: None,
        position_only,
    }
}

fn case_c(q_scale: f64) -> Case {
    Case {
        duration: 220.0,
        epochs: EPOCHS_C,
        gnss_truth_sigma: GNSS_BOUND,
        gnss_filter_sigma: GNSS_BOUND,
        gyro_bias_truth_sigma: GYRO_BIAS_SIGMA,
        gyro_bias_filter_sigma: GYRO_BIAS_SIGMA,
        q_scale,
        blackout: Some(eft1_blackout()),
        position_only: false,
    }
}

// ---------------------------------------------------------------- D: chain

/// Control-loop test inputs (not vehicle values).
/// Angular acceleration per radian of gimbal deflection [1/s²] (T·l/I).
const K_TVC: f64 = 0.2;
/// PD gains on angular acceleration: ω_n = 0.5 rad/s, ζ = 0.7.
const KP: f64 = 0.25;
const KD: f64 = 0.7;
/// Initial pointing offset below the guidance direction.
const OFFSET0: f64 = 30.0 * DEG;
/// Guidance parameters for ascent::try_steer: u ∝ ĥ + (p0 + p1 τ) r̂ + p2 n̂.
const P_STEER: [f64; 4] = [0.2, 0.0, 0.0, 0.0];

#[derive(Debug)]
struct ChainOut {
    max_cmd: f64,
    max_applied: f64,
    saturated_steps: usize,
    /// Largest |true thrust axis − true guidance direction| angle over the last 10 s.
    final_pointing: f64,
    /// Navigation position error / σ at the end.
    nav_err_sigma: f64,
    spd: bool,
}

fn angle(a: &Vector3<f64>, b: &Vector3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

fn chain(cat: &Catalog, saturate: bool, inverse_attitude: bool) -> ChainOut {
    let dt = 1.0 / cat.imu_hz;
    let duration = 60.0;
    let steps = (duration * cat.imu_hz).round() as usize;
    let gnss_every = (cat.imu_hz / cat.gnss_hz).round() as usize;
    let mut rng = starship_core::determinism::SplitMix64(0xC137_D000);
    let (mut r, mut v, _) = nominal();
    let n_hat = r.cross(&v).normalize();
    let p = nalgebra::Vector4::from(P_STEER);
    let guide = |r: &Vector3<f64>, v: &Vector3<f64>, t: f64| -> Vector3<f64> {
        let fr = ascent::try_frame(&ascent::State { r: *r, v: *v, m: 1.0 }, &n_hat).unwrap();
        ascent::try_steer(&fr, &p, t).unwrap()
    };
    // Body x starts OFFSET0 below the guidance direction, rotated about n̂.
    let u0 = guide(&r, &v, 0.0);
    let x0 = UnitQuaternion::from_scaled_axis(n_hat * -OFFSET0) * u0;
    let mut q = UnitQuaternion::rotation_between(&Vector3::x(), &x0).unwrap();
    let mut w = Vector3::<f64>::zeros();
    let bg0 = gauss(&mut rng) * GYRO_BIAS_SIGMA;
    let ba0 = gauss(&mut rng) * ACCEL_BIAS_SIGMA;
    let mut imu = Imu::new(cat, &bg0, &ba0, 0xD0);
    let case = case_b(cat.gnss_sigma, GNSS_BOUND, GYRO_BIAS_SIGMA, false);
    let mut f = InsEkf {
        r: r + gauss(&mut rng) * P0_POS,
        v: v + gauss(&mut rng) * P0_VEL,
        q: UnitQuaternion::from_scaled_axis(gauss(&mut rng) * P0_ATT) * q,
        bg: Vector3::zeros(),
        ba: Vector3::zeros(),
        p: p0(GYRO_BIAS_SIGMA),
        noise: noise(cat, &case, dt),
    };
    let mut out = ChainOut { max_cmd: 0.0, max_applied: 0.0, saturated_steps: 0, final_pointing: 0.0, nav_err_sigma: 0.0, spd: true };
    let mut delta = nalgebra::Vector2::<f64>::zeros();
    for k in 1..=steps {
        let t = k as f64 * dt;
        // Plant: rigid-body rotation from gimbal torque (pitch about body y,
        // yaw about body z), constant angular acceleration over the step.
        let alpha = Vector3::new(0.0, K_TVC * delta[0], K_TVC * delta[1]);
        let w_mean = w + 0.5 * alpha * dt;
        let q_mid = q * UnitQuaternion::from_scaled_axis(w_mean * (0.5 * dt));
        let fb = F_BODY * Vector3::new(delta[0].cos() * delta[1].cos(), delta[1].sin(), -delta[0].sin());
        let (rn, vn) = rk4(&r, &v, t - dt, dt, &|_| q_mid * fb);
        r = rn;
        v = vn;
        q = q * UnitQuaternion::from_scaled_axis(w_mean * dt);
        w += alpha * dt;
        // Sensors → navigation.
        let (wm, fm) = imu.sample(&w_mean, &fb, dt);
        f.try_predict(&wm, &fm, dt).unwrap();
        if k % gnss_every == 0 {
            let z = r + gauss(&mut rng) * cat.gnss_sigma;
            f.try_update_gnss(&z).unwrap();
        }
        if f.p.cholesky().is_none() {
            out.spd = false;
        }
        // Guidance on the estimate → attitude control → gimbal.
        let u = guide(&f.r, &f.v, t);
        let q_used = if inverse_attitude { f.q.inverse() } else { f.q };
        let x_est = q_used * Vector3::x();
        let ax = x_est.cross(&u);
        let err_i = if ax.norm() > 0.0 { ax.normalize() * angle(&x_est, &u) } else { Vector3::zeros() };
        let err_b = q_used.inverse() * err_i;
        let w_est = wm - f.bg;
        let cmd = nalgebra::Vector2::new((KP * err_b.y - KD * w_est.y) / K_TVC, (KP * err_b.z - KD * w_est.z) / K_TVC);
        out.max_cmd = out.max_cmd.max(cmd.amax());
        delta = if saturate { cmd.map(|c| c.clamp(-cat.gimbal_limit, cat.gimbal_limit)) } else { cmd };
        if saturate && cmd.amax() > cat.gimbal_limit {
            out.saturated_steps += 1;
        }
        out.max_applied = out.max_applied.max(delta.amax());
        if t > duration - 10.0 {
            out.final_pointing = out.final_pointing.max(angle(&(q * Vector3::x()), &guide(&r, &v, t)));
        }
    }
    let prr = f.p.fixed_view::<3, 3>(0, 0).trace().sqrt();
    out.nav_err_sigma = (r - f.r).norm() / prr;
    out
}

// ------------------------------------------------------------------ tests

fn sig(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let d = 6 - 1 - x.abs().log10().floor() as i32;
    let m = 10f64.powi(d);
    (x * m).round() / m
}

fn class_name(c: Class) -> &'static str {
    match c {
        Class::Consistent => "consistent",
        Class::Overconfident => "overconfident",
        Class::Conservative => "conservative",
        Class::Mixed => "mixed",
    }
}

/// Φ(z) by Abramowitz & Stegun 26.2.17 (|error| < 7.5e-8), independent of
/// the tabulated quantiles.
fn phi(z: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * z.abs());
    let poly = t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if z >= 0.0 {
        1.0 - tail
    } else {
        tail
    }
}

#[test]
fn c137_interval_constants() {
    for k in [4usize, 5, 6] {
        let z = bonferroni_z(k);
        assert!((phi(z) - (1.0 - 0.025 / k as f64)).abs() < 1e-6, "k = {k}: Φ({z}) = {}", phi(z));
    }
    // Wilson–Hilferty against exact χ² quantiles from tables (Abramowitz &
    // Stegun Table 26.8, ν = 100: χ²_{0.025} = 74.2219, χ²_{0.975} = 129.561).
    assert!((chi2_quantile(100.0, -1.959964) - 74.2219).abs() < 0.05);
    assert!((chi2_quantile(100.0, 1.959964) - 129.561).abs() < 0.05);
}

#[test]
fn c137_ins_ekf_consistency_blackout_and_chain() {
    let cat = catalog();
    let mut report = serde_json::Map::new();

    // ---- A: matched model, full NEES (n = 15).
    let ca = case_a();
    let (lo_a, hi_a) = interval(15.0, RUNS, EPOCHS_A.len());
    let (a, _) = anees(&cat, &ca);
    for (e, x) in EPOCHS_A.iter().zip(&a) {
        println!("C137 A: t = {e:>5} s  ANEES {x:.3}  interval [{lo_a:.3}, {hi_a:.3}]");
    }
    let class_a = classify(&a, lo_a, hi_a);
    report.insert("A_matched".into(), json!({
        "dof": 15, "runs": RUNS, "epochs_s": EPOCHS_A, "interval": [sig(lo_a), sig(hi_a)],
        "anees": a.iter().map(|x| sig(*x)).collect::<Vec<_>>(), "class": class_name(class_a)
    }));

    // ---- B: mismatch classification.
    let (lo3, hi3) = interval(3.0, RUNS, EPOCHS_B.len());
    let (lo15, hi15) = interval(15.0, RUNS, EPOCHS_B.len());
    let cases: [(&str, Case, Class, (f64, f64)); 4] = [
        ("gnss_truth20_filter20", case_b(GNSS_BOUND, GNSS_BOUND, GYRO_BIAS_SIGMA, true), Class::Consistent, (lo3, hi3)),
        ("gnss_truth20_filter11.55", case_b(GNSS_BOUND, cat.gnss_sigma, GYRO_BIAS_SIGMA, true), Class::Overconfident, (lo3, hi3)),
        ("gnss_truth11.55_filter20", case_b(cat.gnss_sigma, GNSS_BOUND, GYRO_BIAS_SIGMA, true), Class::Conservative, (lo3, hi3)),
        ("gyro_bias_truth10_filter1_deg_h", case_b(GNSS_BOUND, GNSS_BOUND, 10.0 * GYRO_BIAS_SIGMA, false), Class::Overconfident, (lo15, hi15)),
    ];
    let mut b_json = serde_json::Map::new();
    let mut b_classes = Vec::new();
    for (name, case, expect, (lo, hi)) in cases.iter() {
        let (x, _) = anees(&cat, case);
        let c = classify(&x, *lo, *hi);
        println!("C137 B: {name}: ANEES {:.3?} interval [{lo:.3}, {hi:.3}] → {} (expected {})", x, class_name(c), class_name(*expect));
        b_json.insert((*name).into(), json!({
            "dof": if case.position_only { 3 } else { 15 }, "interval": [sig(*lo), sig(*hi)],
            "anees": x.iter().map(|v| sig(*v)).collect::<Vec<_>>(), "class": class_name(c), "expected": class_name(*expect)
        }));
        b_classes.push((name, c, *expect));
    }
    report.insert("B_mismatch".into(), json!({ "runs": RUNS, "epochs_s": EPOCHS_B, "cases": b_json }));

    // ---- C: blackout, matched and with Q = 0.
    let (lo_c, hi_c) = interval(15.0, RUNS, EPOCHS_C.len());
    let (c_ok, trace) = anees(&cat, &case_c(1.0));
    let (c_q0, _) = anees(&cat, &case_c(0.0));
    let sb = &trace.sigma_blackout;
    let monotone = sb.windows(2).all(|w| w[1] >= w[0]);
    let (s_start, s_end) = (sb[0], *sb.last().unwrap());
    println!("C137 C: ANEES {c_ok:.3?} interval [{lo_c:.3}, {hi_c:.3}]; Q = 0: {c_q0:.3?}");
    println!("C137 C: σ_pos blackout start {s_start:.2} m, end {s_end:.2} m, 3 s after resume {:.2} m; monotone {monotone}; SPD {}", trace.sigma_after, trace.spd);
    let class_c = classify(&c_ok, lo_c, hi_c);
    let class_q0 = classify(&c_q0, lo_c, hi_c);
    report.insert("C_blackout".into(), json!({
        "window_s": [33.0, 187.0], "source": "AAS 15-134 (NTRS 20150001919) p. 7, Orion EFT-1, analog",
        "dof": 15, "runs": RUNS, "epochs_s": EPOCHS_C, "interval": [sig(lo_c), sig(hi_c)],
        "anees": c_ok.iter().map(|x| sig(*x)).collect::<Vec<_>>(), "class": class_name(class_c),
        "anees_q0": c_q0.iter().map(|x| sig(*x)).collect::<Vec<_>>(), "class_q0": class_name(class_q0),
        "sigma_pos_m": { "start": sig(s_start), "end": sig(s_end), "after_resume_3s": sig(trace.sigma_after) },
        "monotone": monotone, "spd": trace.spd
    }));

    // ---- D: coupled chain.
    let d = chain(&cat, true, false);
    let d_nosat = chain(&cat, false, false);
    let d_inv = chain(&cat, true, true);
    println!("C137 D: {d:?}");
    println!("C137 D (no saturation): max |δ| {:.2}°; (inverse attitude): final pointing {:.2}°", d_nosat.max_applied / DEG, d_inv.final_pointing / DEG);
    report.insert("D_chain".into(), json!({
        "gimbal_limit_deg": sig(cat.gimbal_limit / DEG),
        "max_command_deg": sig(d.max_cmd / DEG), "max_applied_deg": sig(d.max_applied / DEG),
        "saturated_steps": d.saturated_steps, "final_pointing_deg": sig(d.final_pointing / DEG),
        "nav_error_sigma": sig(d.nav_err_sigma), "spd": d.spd,
        "no_saturation_max_deg": sig(d_nosat.max_applied / DEG),
        "inverse_attitude_final_pointing_deg": sig(d_inv.final_pointing / DEG)
    }));

    // ---- Report: compare with the committed file (or regenerate).
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap() + "\n";
    let path = root("data/reports/c137_ins_ekf.json");
    if std::env::var("UPDATE_C137").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }

    // ---- Verdicts (after the report so a failing run can still be inspected).
    assert_eq!(class_a, Class::Consistent, "A: matched filter not consistent: {a:?}");
    for (name, c, expect) in &b_classes {
        assert_eq!(c, expect, "B: {name} classified {} (expected {})", class_name(*c), class_name(*expect));
    }
    assert!(monotone, "C: σ_pos decreased inside the blackout");
    assert!(s_end > s_start, "C: σ_pos did not grow over the blackout");
    assert!(trace.spd, "C: P lost positive definiteness");
    assert_eq!(class_c, Class::Consistent, "C: filter not consistent through the blackout: {c_ok:?}");
    assert!(trace.sigma_after < s_end, "C: σ_pos did not drop after GNSS returned");
    assert_ne!(class_q0, Class::Consistent, "C: a filter with Q = 0 passed the consistency test");
    assert!(d.max_applied <= cat.gimbal_limit, "D: gimbal beyond the limit");
    assert!(d.saturated_steps > 0, "D: saturation never exercised");
    assert!(d.final_pointing < 0.5 * DEG, "D: pointing error {:.3}° ≥ 0.5°", d.final_pointing / DEG);
    assert!(d.nav_err_sigma < 5.0 && d.spd, "D: navigation error {:.2}σ", d.nav_err_sigma);
    assert!(d_nosat.max_applied > cat.gimbal_limit, "D counterexample: unsaturated command stayed inside the limit");
    assert!(d_inv.final_pointing >= 0.5 * DEG, "D counterexample: inverse-attitude controller converged");

    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(committed, text, "data/reports/c137_ins_ekf.json is out of date; regenerate with UPDATE_C137=1");
}
