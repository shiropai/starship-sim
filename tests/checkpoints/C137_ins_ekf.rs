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
//!        - gyro bias truth σ 10 × the catalog's bias_turn_on, filter prior
//!          1 × (D-96: 40 °/h against 4 °/h; was 10 against 1 °/h) → overconfident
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
//! Inputs from data/sensors.yaml (ship IMU and nav entries, read at run time;
//! D-96, test-review-2026-12-18-a (a)): every IMU number below comes from the
//! STIM377H entries D-83 wrote (TS1673 rev.6, 【類比】 same-class hardware):
//! sample rate, white noise per sample (noise_sigma), range, the turn-on bias
//! σ (bias_turn_on, BiasedSensor bias0), the bias random walk (bias_random_walk,
//! 【推導】 upper bound; the real value lies between 0 and it, so both ends are
//! run: A at the bound, A_rw0 at 0), the output latency (latency, 【推導】 lower
//! bound, realised as whole samples; the filter does not model it) and the
//! resolution (quantum). In cases A, B and C the true body rate and specific
//! force are constant, and a constant delayed by two samples is the same
//! constant, so these cases are insensitive to the latency: they say nothing
//! about whether an unmodelled latency is harmless (D-96 review 1).
//! E (report only, D-96 review 1): the true rate about a fixed body axis steps
//! from 0 to 2 °/s and to 10 °/s between 10 s and 12 s (test inputs, not
//! vehicle values), each run with the catalog latency and with 0; the attitude
//! then lags by Δω × latency, which the filter does not know. Phases with large
//! changes of body rate (the Ship flip, entry) need the navigation filter to
//! compensate the IMU latency or to raise its process noise before it can be
//! called consistent; that is the producer's work (C138), not done here. bias_instability is recorded in the report only: it is
//! the flat part of the Allan curve, not a random walk (review D-83-1). GNSS
//! rate and σ come from ss_nav_altitude. No IMU number is written in this file
//! (checked by `c137_imu_parameters_come_from_sensors_yaml`).
//!
//! Blackout sensitivity (D-96 (b), report only): case C is also run with no
//! blackout; the report lists the position error and σ_pos at the same epochs
//! for both ends. RAM C frequency note (【推導】): the critical electron density
//! of a plasma is proportional to the square of the signal frequency (RAM C,
//! data/reference/blackout/sources.yaml critical_density: 6.3e8 cm⁻³ at
//! 225.7 MHz), so Starlink's Ku-band link staying up through entry (SpaceX
//! Flights 3 and 4, not V3) does not imply that the lower-frequency L-band
//! GNSS link stays up; V3 has no first-hand blackout timestamps, so the
//! window stays a scenario input.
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
use starship_core::env::earth::{EGM2008_GM, WGS84_A};
use starship_core::gnc::ascent;
use starship_core::gnc::ekf::{GnssBlackout, InsCov, InsEkf, InsErr, InsNoise};
use starship_core::sensors::{BiasedSensor, Sensor, SensorSpec};

const DEG: f64 = std::f64::consts::PI / 180.0;

// ---- Test inputs (not vehicle values; see module comment) ----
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
    /// Turn-on bias σ: gyro [rad/s], accelerometer [m/s²] (bias_turn_on).
    gyro_bias0: f64,
    accel_bias0: f64,
    /// Bias random walk upper bounds: gyro [rad/s/√s], accelerometer [m/s²/√s].
    gyro_bias_rw: f64,
    accel_bias_rw: f64,
    /// Output latency [s] and resolution (gyro [°/s], accelerometer [m/s²]).
    gyro_latency: f64,
    accel_latency: f64,
    gyro_quantum_deg: f64,
    accel_quantum: f64,
    /// Allan-deviation minima, recorded only (gyro [°/s], accel [m/s²]).
    gyro_bias_instability_deg: f64,
    accel_bias_instability: f64,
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
    let unit = |s: &serde_yaml::Value, k: &str, u: &str| assert_eq!(s[k]["unit"].as_str(), Some(u), "{k} unit");
    unit(g, "bias_turn_on", "deg/s");
    unit(g, "bias_random_walk", "deg/s/sqrt(s)");
    unit(g, "latency", "s");
    unit(g, "quantum", "deg/s");
    unit(g, "bias_instability", "deg/s");
    unit(a, "bias_turn_on", "m/s^2");
    unit(a, "bias_random_walk", "m/s^2/sqrt(s)");
    unit(a, "latency", "s");
    unit(a, "quantum", "m/s^2");
    unit(a, "bias_instability", "m/s^2");
    assert_eq!(num(g, &["sample_rate", "value"]), num(a, &["sample_rate", "value"]));
    assert_eq!(veh["tvc"]["gimbal_limit"]["unit"].as_str(), Some("deg"));
    Catalog {
        imu_hz: num(g, &["sample_rate", "value"]),
        gyro_sigma_deg: num(g, &["noise_sigma", "value"]),
        gyro_range_deg: num(g, &["range_max", "value"]),
        accel_sigma: num(a, &["noise_sigma", "value"]),
        accel_range: num(a, &["range_max", "value"]),
        gyro_bias0: num(g, &["bias_turn_on", "value"]) * DEG,
        accel_bias0: num(a, &["bias_turn_on", "value"]),
        gyro_bias_rw: num(g, &["bias_random_walk", "value"]) * DEG,
        accel_bias_rw: num(a, &["bias_random_walk", "value"]),
        gyro_latency: num(g, &["latency", "value"]),
        accel_latency: num(a, &["latency", "value"]),
        gyro_quantum_deg: num(g, &["quantum", "value"]),
        accel_quantum: num(a, &["quantum", "value"]),
        gyro_bias_instability_deg: num(g, &["bias_instability", "value"]),
        accel_bias_instability: num(a, &["bias_instability", "value"]),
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
    -EGM2008_GM / (n * n * n) * r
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
    let r0 = WGS84_A + 400e3;
    let r = Vector3::new(r0, 0.0, 0.0);
    let v = Vector3::new(0.0, (EGM2008_GM / r0).sqrt(), 0.0);
    let q = UnitQuaternion::rotation_between(&Vector3::x(), &v.normalize()).unwrap();
    (r, v, q)
}

fn p0(gyro_bias_sigma: f64, accel_bias_sigma: f64) -> InsCov {
    let mut d = InsErr::zeros();
    for i in 0..3 {
        d[i] = P0_POS * P0_POS;
        d[i + 3] = P0_VEL * P0_VEL;
        d[i + 6] = P0_ATT * P0_ATT;
        d[i + 9] = gyro_bias_sigma * gyro_bias_sigma;
        d[i + 12] = accel_bias_sigma * accel_bias_sigma;
    }
    InsCov::from_diagonal(&d)
}

/// The six IMU channels of one run (gyro in °/s as in the catalog).
struct Imu {
    gyro: [BiasedSensor; 3],
    accel: [BiasedSensor; 3],
}

impl Imu {
    /// `rw_scale` multiplies the catalog's bias random-walk bounds (1 = the
    /// bound, 0 = none).
    fn new(cat: &Catalog, bg: &Vector3<f64>, ba: &Vector3<f64>, rw_scale: f64, seed: u64) -> Self {
        let spec = |sigma: f64, range: f64, latency: f64, quantum: f64| SensorSpec { sample_rate: cat.imu_hz, noise_sigma: sigma, latency, quantum, range_min: -range, range_max: range };
        let gs = spec(cat.gyro_sigma_deg, cat.gyro_range_deg, cat.gyro_latency, cat.gyro_quantum_deg);
        let as_ = spec(cat.accel_sigma, cat.accel_range, cat.accel_latency, cat.accel_quantum);
        let g = |i: usize| BiasedSensor::try_new(Sensor::try_new(gs, seed * 16 + i as u64).unwrap(), bg[i] / DEG, rw_scale * cat.gyro_bias_rw / DEG, seed * 16 + 8 + i as u64).unwrap();
        let a = |i: usize| BiasedSensor::try_new(Sensor::try_new(as_, seed * 16 + 3 + i as u64).unwrap(), ba[i], rw_scale * cat.accel_bias_rw, seed * 16 + 11 + i as u64).unwrap();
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
    accel_bias_sigma: f64,
    /// Scale on the catalog's bias random-walk bounds, truth and filter alike.
    bias_rw_scale: f64,
    /// Scale on every filter process-noise PSD (1 = matched, 0 = none).
    q_scale: f64,
    blackout: Option<GnssBlackout>,
    /// Case E: true body rate stepping from 0 to this many °/s between 10 s
    /// and 12 s about the fixed axis of body_rate() (test input); None keeps
    /// the constant body_rate().
    rate_step_deg_s: Option<f64>,
    /// Position-only NEES (n = 3) instead of the full NEES (n = 15).
    position_only: bool,
}

/// Per-run results: NEES at each epoch, plus (run 0 only) the blackout trace.
struct RunOut {
    nees: Vec<f64>,
    /// Squared true position error and σ_pos² at each epoch.
    pos_err2: Vec<f64>,
    sigma_pos2: Vec<f64>,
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
        gyro_bias_psd: q * (case.bias_rw_scale * cat.gyro_bias_rw).powi(2),
        accel_bias_psd: q * (case.bias_rw_scale * cat.accel_bias_rw).powi(2),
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
    let ba0 = gauss(&mut rng) * case.accel_bias_sigma;
    let mut imu = Imu::new(cat, &bg0, &ba0, case.bias_rw_scale, seed);
    // Filter prior: the truth prior, except the gyro-bias block in case B4.
    let p = p0(case.gyro_bias_filter_sigma, case.accel_bias_sigma);
    let mut f = InsEkf { r: r_nom, v: v_nom, q: q_nom, bg: Vector3::zeros(), ba: Vector3::zeros(), p, noise: noise(cat, case, dt) };
    let axis = body_rate().normalize();
    // Rate magnitude and its integral for case E (0 before 10 s, linear to the
    // final rate at 12 s, constant after); the axis is fixed, so the attitude
    // is exact: q0 ⊗ exp(axis ∫ω dt).
    let (rate, angle): (Box<dyn Fn(f64) -> Vector3<f64> + Sync>, Box<dyn Fn(f64) -> Vector3<f64> + Sync>) = match case.rate_step_deg_s {
        None => (Box::new(|_| body_rate()), Box::new(|t| body_rate() * t)),
        Some(x) => {
            let wf = x * DEG;
            (
                Box::new(move |t| axis * if t < 10.0 { 0.0 } else if t < 12.0 { wf * (t - 10.0) / 2.0 } else { wf }),
                Box::new(move |t| axis * if t < 10.0 { 0.0 } else if t < 12.0 { wf * (t - 10.0).powi(2) / 4.0 } else { wf * (1.0 + (t - 12.0)) }),
            )
        }
    };
    let fb = Vector3::new(F_BODY, 0.0, 0.0);
    let att = |t: f64| q0 * UnitQuaternion::from_scaled_axis(angle(t));
    let mut out = RunOut { nees: Vec::new(), pos_err2: Vec::new(), sigma_pos2: Vec::new(), sigma_blackout: Vec::new(), sigma_after: f64::NAN, spd: true };
    let mut ei = 0;
    for k in 1..=steps {
        let t0 = (k - 1) as f64 * dt;
        let (rn, vn) = rk4(&r, &v, t0, dt, &|t| att(t) * fb);
        r = rn;
        v = vn;
        let (wm, fm) = imu.sample(&rate(k as f64 * dt), &fb, dt);
        f.try_predict(&wm, &fm, dt).unwrap();
        let t = k as f64 * dt;
        let avail = case.blackout.map_or(true, |b| b.try_available(t).unwrap());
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
            out.pos_err2.push(e.fixed_rows::<3>(0).norm_squared());
            out.sigma_pos2.push(f.p.fixed_view::<3, 3>(0, 0).trace());
            ei += 1;
        }
    }
    assert_eq!(ei, epoch_steps.len(), "every epoch must be checked");
    out
}

/// ANEES per epoch over RUNS runs (runs spread over threads, summed in run
/// order so the result does not depend on scheduling), and run 0's trace.
fn anees(cat: &Catalog, case: &Case) -> (Vec<f64>, RunOut) {
    let (a, _, _, first) = anees_full(cat, case);
    (a, first)
}

/// ANEES, RMS true position error and RMS σ_pos per epoch, and run 0's trace.
fn anees_full(cat: &Catalog, case: &Case) -> (Vec<f64>, Vec<f64>, Vec<f64>, RunOut) {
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
    let rms = |get: &dyn Fn(&RunOut) -> &Vec<f64>| -> Vec<f64> {
        (0..case.epochs.len()).map(|i| (outs.iter().map(|o| get(o)[i]).sum::<f64>() / RUNS as f64).sqrt()).collect()
    };
    let pe = rms(&|o| &o.pos_err2);
    let sp = rms(&|o| &o.sigma_pos2);
    (a, pe, sp, outs.into_iter().next().unwrap())
}

const EPOCHS_A: &[f64] = &[20.0, 40.0, 60.0, 90.0, 120.0];
const EPOCHS_B: &[f64] = &[10.0, 20.0, 30.0, 45.0, 60.0];
/// Before, inside (three) and after the blackout window.
const EPOCHS_C: &[f64] = &[30.0, 60.0, 120.0, 186.0, 200.0, 220.0];

fn eft1_blackout() -> GnssBlackout {
    GnssBlackout { start: 33.0, resume: 187.0 }
}

fn case_a(cat: &Catalog, bias_rw_scale: f64) -> Case {
    Case {
        duration: 120.0,
        epochs: EPOCHS_A,
        gnss_truth_sigma: GNSS_BOUND,
        gnss_filter_sigma: GNSS_BOUND,
        gyro_bias_truth_sigma: cat.gyro_bias0,
        gyro_bias_filter_sigma: cat.gyro_bias0,
        accel_bias_sigma: cat.accel_bias0,
        bias_rw_scale,
        q_scale: 1.0,
        blackout: None,
        rate_step_deg_s: None,
        position_only: false,
    }
}

fn case_b(cat: &Catalog, gnss_truth: f64, gnss_filter: f64, bg_truth: f64, position_only: bool) -> Case {
    Case {
        duration: 60.0,
        epochs: EPOCHS_B,
        gnss_truth_sigma: gnss_truth,
        gnss_filter_sigma: gnss_filter,
        gyro_bias_truth_sigma: bg_truth,
        gyro_bias_filter_sigma: cat.gyro_bias0,
        accel_bias_sigma: cat.accel_bias0,
        bias_rw_scale: 1.0,
        q_scale: 1.0,
        blackout: None,
        rate_step_deg_s: None,
        position_only,
    }
}

fn case_c(cat: &Catalog, q_scale: f64, blackout: Option<GnssBlackout>) -> Case {
    Case {
        duration: 220.0,
        epochs: EPOCHS_C,
        gnss_truth_sigma: GNSS_BOUND,
        gnss_filter_sigma: GNSS_BOUND,
        gyro_bias_truth_sigma: cat.gyro_bias0,
        gyro_bias_filter_sigma: cat.gyro_bias0,
        accel_bias_sigma: cat.accel_bias0,
        bias_rw_scale: 1.0,
        q_scale,
        blackout,
        rate_step_deg_s: None,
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
    let bg0 = gauss(&mut rng) * cat.gyro_bias0;
    let ba0 = gauss(&mut rng) * cat.accel_bias0;
    let mut imu = Imu::new(cat, &bg0, &ba0, 1.0, 0xD0);
    let case = case_b(cat, cat.gnss_sigma, GNSS_BOUND, cat.gyro_bias0, false);
    let mut f = InsEkf {
        r: r + gauss(&mut rng) * P0_POS,
        v: v + gauss(&mut rng) * P0_VEL,
        q: UnitQuaternion::from_scaled_axis(gauss(&mut rng) * P0_ATT) * q,
        bg: Vector3::zeros(),
        ba: Vector3::zeros(),
        p: p0(cat.gyro_bias0, cat.accel_bias0),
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
    let ca = case_a(&cat, 1.0);
    let (lo_a, hi_a) = interval(15.0, RUNS, EPOCHS_A.len());
    let (a, _) = anees(&cat, &ca);
    let (a0, _) = anees(&cat, &case_a(&cat, 0.0));
    for (e, x) in EPOCHS_A.iter().zip(&a) {
        println!("C137 A: t = {e:>5} s  ANEES {x:.3}  interval [{lo_a:.3}, {hi_a:.3}]");
    }
    let class_a = classify(&a, lo_a, hi_a);
    report.insert("A_matched".into(), json!({
        "dof": 15, "runs": RUNS, "epochs_s": EPOCHS_A, "interval": [sig(lo_a), sig(hi_a)],
        "anees": a.iter().map(|x| sig(*x)).collect::<Vec<_>>(), "class": class_name(class_a),
        "bias_random_walk": "catalog upper bound (truth and filter)"
    }));
    let class_a0 = classify(&a0, lo_a, hi_a);
    println!("C137 A (bias random walk 0): ANEES {a0:.3?} → {}", class_name(class_a0));
    report.insert("A_matched_rw0".into(), json!({
        "dof": 15, "runs": RUNS, "epochs_s": EPOCHS_A, "interval": [sig(lo_a), sig(hi_a)],
        "anees": a0.iter().map(|x| sig(*x)).collect::<Vec<_>>(), "class": class_name(class_a0),
        "bias_random_walk": "0 (lower end; truth and filter)"
    }));
    report.insert("imu_inputs".into(), json!({
        "source": "data/sensors.yaml ss_imu_rate_roll and ss_imu_accel_axial (STIM377H TS1673 rev.6, analog; D-83)",
        "sample_rate_hz": cat.imu_hz,
        "gyro": { "noise_sigma_deg_s": cat.gyro_sigma_deg, "bias_turn_on_deg_s": sig(cat.gyro_bias0 / DEG), "bias_random_walk_deg_s_sqrt_s": sig(cat.gyro_bias_rw / DEG), "latency_s": cat.gyro_latency, "latency_samples": (cat.gyro_latency * cat.imu_hz).round(), "quantum_deg_s": cat.gyro_quantum_deg, "bias_instability_deg_s_recorded_only": cat.gyro_bias_instability_deg },
        "accel": { "noise_sigma_m_s2": cat.accel_sigma, "bias_turn_on_m_s2": cat.accel_bias0, "bias_random_walk_m_s2_sqrt_s": cat.accel_bias_rw, "latency_s": cat.accel_latency, "latency_samples": (cat.accel_latency * cat.imu_hz).round(), "quantum_m_s2": cat.accel_quantum, "bias_instability_m_s2_recorded_only": cat.accel_bias_instability },
        "filter_models_latency": false,
        "latency_note": "Cases A, B and C have constant true rate and specific force, so they are insensitive to the latency; see E_rate_step_latency.",
        "gnss_catalog_hz": cat.gnss_hz,
        "gnss_effective_hz": sig(cat.imu_hz / (cat.imu_hz / cat.gnss_hz).round()),
        "gnss_note": "GNSS updates every round(imu_hz / gnss_hz) IMU samples; truth and filter use the same schedule"
    }));
    // ---- E: changing body rate, latency at the catalog value and 0 (report only).
    let cat0 = Catalog { gyro_latency: 0.0, accel_latency: 0.0, ..cat };
    let mut e_json = serde_json::Map::new();
    for x in [2.0, 10.0] {
        let case = Case { rate_step_deg_s: Some(x), ..case_a(&cat, 1.0) };
        let (with, _) = anees(&cat, &case);
        let (without, _) = anees(&cat0, &case);
        println!("C137 E: rate step to {x} °/s: ANEES latency catalog {with:.3?} ({}), latency 0 {without:.3?} ({})", class_name(classify(&with, lo_a, hi_a)), class_name(classify(&without, lo_a, hi_a)));
        e_json.insert(format!("step_to_{x}_deg_s"), json!({
            "latency_catalog": { "anees": with.iter().map(|v| sig(*v)).collect::<Vec<_>>(), "class": class_name(classify(&with, lo_a, hi_a)) },
            "latency_0": { "anees": without.iter().map(|v| sig(*v)).collect::<Vec<_>>(), "class": class_name(classify(&without, lo_a, hi_a)) },
        }));
    }
    report.insert("E_rate_step_latency".into(), json!({
        "report_only": true,
        "rate_profile": "0 before 10 s, linear to the final rate at 12 s, then constant, about the fixed axis of the A body rate; final rates 2 and 10 deg/s are test inputs, not vehicle values",
        "dof": 15, "runs": RUNS, "epochs_s": EPOCHS_A, "interval": [sig(lo_a), sig(hi_a)],
        "cases": e_json,
        "note": "The filter does not model the IMU latency. With a changing rate the attitude lags by about delta-omega times the latency; phases with large rate changes (Ship flip, entry) need latency compensation or more process noise before the filter can be called consistent (producer, C138)."
    }));

    // ---- B: mismatch classification.
    let (lo3, hi3) = interval(3.0, RUNS, EPOCHS_B.len());
    let (lo15, hi15) = interval(15.0, RUNS, EPOCHS_B.len());
    let cases: [(&str, Case, Class, (f64, f64)); 4] = [
        ("gnss_truth20_filter20", case_b(&cat, GNSS_BOUND, GNSS_BOUND, cat.gyro_bias0, true), Class::Consistent, (lo3, hi3)),
        ("gnss_truth20_filter11.55", case_b(&cat, GNSS_BOUND, cat.gnss_sigma, cat.gyro_bias0, true), Class::Overconfident, (lo3, hi3)),
        ("gnss_truth11.55_filter20", case_b(&cat, cat.gnss_sigma, GNSS_BOUND, cat.gyro_bias0, true), Class::Conservative, (lo3, hi3)),
        ("gyro_bias_truth10x_filter1x_catalog", case_b(&cat, GNSS_BOUND, GNSS_BOUND, 10.0 * cat.gyro_bias0, false), Class::Overconfident, (lo15, hi15)),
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
    let (c_ok, c_pe, c_sp, trace) = anees_full(&cat, &case_c(&cat, 1.0, Some(eft1_blackout())));
    let (c_q0, _) = anees(&cat, &case_c(&cat, 0.0, Some(eft1_blackout())));
    // D-96 (b): the same case with no blackout (report only).
    let (n_a, n_pe, n_sp, _) = anees_full(&cat, &case_c(&cat, 1.0, None));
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
    let r3 = |v: &[f64]| v.iter().map(|x| sig(*x)).collect::<Vec<_>>();
    report.insert("C_blackout_sensitivity".into(), json!({
        "report_only": true,
        "epochs_s": EPOCHS_C,
        "no_blackout": { "anees": r3(&n_a), "rms_position_error_m": r3(&n_pe), "rms_sigma_pos_m": r3(&n_sp), "class": class_name(classify(&n_a, lo_c, hi_c)) },
        "orion_eft1_window_33_187_s": { "anees": r3(&c_ok), "rms_position_error_m": r3(&c_pe), "rms_sigma_pos_m": r3(&c_sp), "class": class_name(class_c) },
        "ram_c_frequency_note": "【推導】 The critical electron density of a plasma is proportional to the square of the signal frequency (RAM C: 6.3e8 electrons/cm3 at 225.7 MHz, data/reference/blackout/sources.yaml critical_density, with the f² check there). A Ku-band link (Starlink, which SpaceX says stayed up through entry on Flights 3 and 4, not V3) needs a much higher electron density to black out than an L-band GNSS link, so Starlink staying up does not imply that GNSS does. V3 has no first-hand blackout timestamps; the window stays a scenario input.",
        "window_flag": "【類比】 Orion EFT-1 (AAS 15-134, NTRS 20150001919, p. 7); not Starship"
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

/// D-96 (a): the IMU numbers come from data/sensors.yaml, not from this file.
/// Structural check: the catalog reader returns the YAML values (read here a
/// second way, by line), and no constant in this file names an IMU error term.
#[test]
fn c137_imu_parameters_come_from_sensors_yaml() {
    let cat = catalog();
    let text = std::fs::read_to_string(root("data/sensors.yaml")).unwrap();
    // The value line under `key:` inside the block of sensor `id`.
    let value = |id: &str, key: &str| -> f64 {
        let start = text.find(&format!("- id: {id}\n")).unwrap_or_else(|| panic!("{id}"));
        let block = &text[start..];
        let end = block[1..].find("\n  - id: ").map_or(block.len(), |e| e + 1);
        let block = &block[..end];
        let k = block.find(&format!("\n    {key}:\n")).unwrap_or_else(|| panic!("{id}.{key}"));
        let v = block[k..].find("value: ").unwrap() + k + 7;
        block[v..].lines().next().unwrap().trim().parse().unwrap()
    };
    let g = "ss_imu_rate_roll";
    let a = "ss_imu_accel_axial";
    assert_eq!(cat.gyro_bias0, value(g, "bias_turn_on") * DEG);
    assert_eq!(cat.gyro_bias_rw, value(g, "bias_random_walk") * DEG);
    assert_eq!(cat.gyro_latency, value(g, "latency"));
    assert_eq!(cat.gyro_quantum_deg, value(g, "quantum"));
    assert_eq!(cat.gyro_sigma_deg, value(g, "noise_sigma"));
    assert_eq!(cat.accel_bias0, value(a, "bias_turn_on"));
    assert_eq!(cat.accel_bias_rw, value(a, "bias_random_walk"));
    assert_eq!(cat.accel_latency, value(a, "latency"));
    assert_eq!(cat.accel_quantum, value(a, "quantum"));
    assert_eq!(cat.accel_sigma, value(a, "noise_sigma"));
    assert_eq!(cat.imu_hz, value(g, "sample_rate"));
    let src = include_str!("C137_ins_ekf.rs");
    for line in src.lines().filter(|l| l.trim_start().starts_with("const ")) {
        let name = line.trim_start()[6..].split(':').next().unwrap().trim();
        for bad in ["BIAS", "_RW", "LATENCY", "QUANTUM", "NOISE", "ARW", "VRW"] {
            assert!(!name.contains(bad), "constant {name} names an IMU error term; read it from data/sensors.yaml");
        }
    }
}
