//! C119 part 1 (Duet D-117): one single-stage, uncontrolled rocket flown by
//! the core's 6DOF and by RocketPy 1.14.0 (an external tool; its output is
//! committed in data/reference/c119/rocketpy_results.json and read here, CI
//! does not run RocketPy). Plan, committed before either side was run:
//! data/reference/c119/plan.yaml. Case (test inputs only, no flight data):
//! data/reference/c119/case.json, read by both sides.
//!
//! Core side, assembled here from core modules:
//! - rigid body with C106's variable-mass rotation (`try_derivative_variable`,
//!   `VaryingInertia`, jet damping of a `JetExit` at the nozzle) and RK4
//!   (`try_rk4_step`);
//! - ECI with the WGS84 Earth rotating at `WGS84_OMEGA`, ECI = ECEF at t = 0;
//!   point-mass + J2 gravity (`env::gravity::accel`); US 1976 density at the
//!   geodetic height (`env::us1976`); air co-rotating with the Earth;
//! - the rail: 1-DOF along the rail axis fixed to the Earth, with thrust, the
//!   rocket's drag and the axial component of gravity minus the centrifugal
//!   term (the Coriolis term is normal to the rail), until the centre of mass
//!   has moved the rail length (RocketPy: rail without buttons, the centre of
//!   dry mass travels `rail_length`);
//! - aerodynamics as RocketPy defines its inputs: the rocket's drag
//!   −½ρV²A C_D along −z body (flight.py `u_dot_generalized`), and the
//!   LinearGenericSurface at the centre of pressure, with α = atan2(v_y, v_z),
//!   β = atan2(v_x, v_z) of the surface's velocity relative to the air, the
//!   force R = R_x(α) R_y(β) (side, −lift, −drag) and the moment
//!   (pitch, yaw, roll) + cp × R (generic_surface.py
//!   `compute_forces_and_moments`, linear_generic_surface.py
//!   `_compute_from_coefficients`); these are the definitions of the shared
//!   inputs, so they are written the same way on both sides.
//! Differences that remain (stated, not tuned): the Earth model (RocketPy: a
//! flat Earth-fixed frame with the Coriolis term and Somigliana normal
//! gravity; core: ECI, ellipsoid, J2), the atmosphere (RocketPy's standard
//! atmosphere against US 1976), RocketPy's extra mass-flow terms in the
//! translation equation (2ṁ ω × r_noz; ṁ is constant so the ṁ̈ term is 0),
//! and the integrators (RocketPy LSODA at rtol 1e-9; core RK4).
//!
//! Asserted, as the plan says: both sides converged (each quantity changes by
//! less than 0.1 % between the last two settings), the same mass properties
//! on both sides, and every compared quantity within 1 % (spec §16.9 C119).
//! Pass (of this comparison, not of C119): all three conditions hold.

use nalgebra::{Matrix3, Rotation3, UnitQuaternion, Vector3};
use serde_json::Value;
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::accel;
use starship_core::env::earth::{ecef_to_geodetic, geodetic_to_ecef, Geodetic, WGS84_OMEGA};
use starship_core::env::us1976::try_at_geometric;
use starship_core::physics::rigid_body::{try_derivative_variable, JetExit, VaryingInertia};
use starship_core::physics::{try_rk4_step, BodyState, InputError, Loads};

fn json(name: &str) -> Value {
    let path = format!("{}/../data/reference/c119/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn num(v: &Value, path: &[&str]) -> f64 {
    path.iter().fold(v, |a, k| &a[*k]).as_f64().unwrap_or_else(|| panic!("{path:?}"))
}

/// Everything the core side needs from case.json, in SI.
struct Case {
    lat: f64,
    lon: f64,
    elev: f64,
    rail_len: f64,
    incl: f64,
    heading: f64,
    radius: f64,
    m_rocket: f64,
    i_rocket: (f64, f64),
    cm: f64,
    cd_on: f64,
    cd_off: f64,
    thrust: f64,
    burn: f64,
    m_prop0: f64,
    ch_r: f64,
    ch_h: f64,
    m_motor_dry: f64,
    i_motor_dry: (f64, f64),
    nozzle_r: f64,
    nozzle_z: f64,
    cp: f64,
    cl_a: f64,
    cq_b: f64,
    cm_q: f64,
    cn_r: f64,
}

fn case() -> Case {
    let c = json("case.json");
    let deg = std::f64::consts::PI / 180.0;
    assert_eq!(num(&c, &["motor", "position_m"]), 0.0);
    // The layout the case promises: rocket, motor dry mass and propellant
    // all centred at axial_cm_m.
    let cm = num(&c, &["rocket", "axial_cm_m"]);
    assert_eq!(num(&c, &["motor", "chamber_position_m"]), cm);
    assert_eq!(num(&c, &["motor", "center_of_dry_mass_position_m"]), cm);
    Case {
        lat: num(&c, &["site", "latitude_deg"]) * deg,
        lon: num(&c, &["site", "longitude_deg"]) * deg,
        elev: num(&c, &["site", "elevation_m"]),
        rail_len: num(&c, &["rail", "length_m"]),
        incl: num(&c, &["rail", "inclination_deg"]) * deg,
        heading: num(&c, &["rail", "heading_deg"]) * deg,
        radius: num(&c, &["rocket", "radius_m"]),
        m_rocket: num(&c, &["rocket", "mass_without_motor_kg"]),
        i_rocket: (num(&c, &["rocket", "inertia_without_motor_kg_m2", "i11"]), num(&c, &["rocket", "inertia_without_motor_kg_m2", "i33"])),
        cm,
        cd_on: num(&c, &["rocket", "drag_coefficient", "power_on"]),
        cd_off: num(&c, &["rocket", "drag_coefficient", "power_off"]),
        thrust: num(&c, &["motor", "thrust_n"]),
        burn: num(&c, &["motor", "burn_time_s"]),
        m_prop0: num(&c, &["motor", "propellant_initial_mass_kg"]),
        ch_r: num(&c, &["motor", "chamber_radius_m"]),
        ch_h: num(&c, &["motor", "chamber_height_m"]),
        m_motor_dry: num(&c, &["motor", "dry_mass_kg"]),
        i_motor_dry: (num(&c, &["motor", "dry_inertia_kg_m2", "i11"]), num(&c, &["motor", "dry_inertia_kg_m2", "i33"])),
        nozzle_r: num(&c, &["motor", "nozzle_radius_m"]),
        nozzle_z: num(&c, &["motor", "nozzle_position_m"]),
        cp: num(&c, &["aero", "cp_position_m"]),
        cl_a: num(&c, &["aero", "cL_alpha"]),
        cq_b: num(&c, &["aero", "cQ_beta"]),
        cm_q: num(&c, &["aero", "cm_q"]),
        cn_r: num(&c, &["aero", "cn_r"]),
    }
}

impl Case {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    /// Propellant mass flow while burning [kg/s] (GenericMotor: −thrust /
    /// exhaust velocity, exhaust velocity = total impulse / propellant mass).
    fn mdot(&self) -> f64 {
        -self.thrust / (self.thrust * self.burn / self.m_prop0)
    }
    fn prop_mass(&self, t: f64) -> f64 {
        (self.m_prop0 + self.mdot() * t.min(self.burn)).max(0.0)
    }
    fn mass(&self, t: f64) -> f64 {
        self.m_rocket + self.m_motor_dry + self.prop_mass(t)
    }
    /// Propellant as a solid cylinder (GenericMotor propellant_I_11, _I_33):
    /// per unit mass, (3r² + h²)/12 across and r²/2 along the axis.
    fn prop_inertia_per_kg(&self) -> (f64, f64) {
        ((3.0 * self.ch_r * self.ch_r + self.ch_h * self.ch_h) / 12.0, 0.5 * self.ch_r * self.ch_r)
    }
    /// Central inertia and its rate (all parts centred at the same point).
    fn inertia(&self, t: f64, burning: bool) -> VaryingInertia {
        let (a, b) = self.prop_inertia_per_kg();
        let mp = self.prop_mass(t);
        let i11 = self.i_rocket.0 + self.i_motor_dry.0 + mp * a;
        let i33 = self.i_rocket.1 + self.i_motor_dry.1 + mp * b;
        let md = if burning { self.mdot() } else { 0.0 };
        VaryingInertia::try_new(Matrix3::from_diagonal(&Vector3::new(i11, i11, i33)), Matrix3::from_diagonal(&Vector3::new(md * a, md * a, md * b))).unwrap()
    }
    fn exit(&self) -> JetExit {
        JetExit { centre: Vector3::new(0.0, 0.0, self.nozzle_z - self.cm), normal: -Vector3::z(), radius: self.nozzle_r }
    }
}

fn rot_z(a: f64) -> Matrix3<f64> {
    Matrix3::new(a.cos(), -a.sin(), 0.0, a.sin(), a.cos(), 0.0, 0.0, 0.0, 1.0)
}

/// Launch site: ECEF position and local east, north, up (geodetic).
struct Site {
    r0: Vector3<f64>,
    east: Vector3<f64>,
    north: Vector3<f64>,
    up: Vector3<f64>,
}

fn enu(lat: f64, lon: f64) -> (Vector3<f64>, Vector3<f64>, Vector3<f64>) {
    let east = Vector3::new(-lon.sin(), lon.cos(), 0.0);
    let north = Vector3::new(-lat.sin() * lon.cos(), -lat.sin() * lon.sin(), lat.cos());
    let up = Vector3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());
    (east, north, up)
}

fn site(c: &Case) -> Site {
    let r0 = geodetic_to_ecef(&Geodetic { lat: c.lat, lon: c.lon, h: c.elev }).unwrap();
    let (east, north, up) = enu(c.lat, c.lon);
    Site { r0, east, north, up }
}

fn omega_e() -> Vector3<f64> {
    Vector3::new(0.0, 0.0, WGS84_OMEGA)
}

/// ECEF position and Earth-relative velocity of an ECI state at time t.
fn to_ecef(s: &BodyState, t: f64) -> (Vector3<f64>, Vector3<f64>) {
    let r = rot_z(-WGS84_OMEGA * t);
    (r * s.r, r * (s.v - omega_e().cross(&s.r)))
}

fn height(s: &BodyState, t: f64) -> f64 {
    ecef_to_geodetic(&to_ecef(s, t).0).unwrap().h
}

/// Vertical speed relative to the ground along the local geodetic up.
fn vertical_speed(s: &BodyState, t: f64) -> f64 {
    let (r, v) = to_ecef(s, t);
    let g = ecef_to_geodetic(&r).unwrap();
    v.dot(&enu(g.lat, g.lon).2)
}

/// Derivative in free flight (see the module notes for every term).
fn derivative(c: &Case, t: f64, s: &BodyState, burning: bool) -> Result<starship_core::physics::BodyDeriv, InputError> {
    let att = s.try_attitude()?;
    let (r_ecef, _) = to_ecef(s, t);
    let h = ecef_to_geodetic(&r_ecef).map_err(|_| InputError::OutOfDomain("geodetic"))?.h;
    let rho = try_at_geometric(h).map_err(|_| InputError::OutOfDomain("atmosphere"))?.density;
    let v_air = att.inverse_transform_vector(&(s.v - omega_e().cross(&s.r)));
    let w = s.w;
    let area = c.area();
    let lref = 2.0 * c.radius;
    let cd = if burning { c.cd_on } else { c.cd_off };
    let r3_drag = -0.5 * rho * v_air.norm_squared() * area * cd;
    let cp = Vector3::new(0.0, 0.0, c.cp - c.cm);
    let sv = v_air + w.cross(&cp);
    let speed = sv.norm();
    let alpha = sv.y.atan2(sv.z);
    let beta = sv.x.atan2(sv.z);
    let q_a = 0.5 * rho * speed * speed * area;
    let damp = 0.5 * rho * speed * area * lref * lref * 0.5;
    let lift = q_a * c.cl_a * alpha;
    let side = q_a * c.cq_b * beta;
    let pitch = damp * c.cm_q * w.x;
    let yaw = damp * c.cn_r * w.y;
    let rot = Matrix3::new(1.0, 0.0, 0.0, 0.0, alpha.cos(), -alpha.sin(), 0.0, alpha.sin(), alpha.cos())
        * Matrix3::new(beta.cos(), 0.0, -beta.sin(), 0.0, 1.0, 0.0, beta.sin(), 0.0, beta.cos());
    let r_aero = rot * Vector3::new(side, -lift, 0.0);
    let moment = Vector3::new(pitch, yaw, 0.0) + cp.cross(&r_aero);
    let thrust = if burning { c.thrust } else { 0.0 };
    let f_body = r_aero + Vector3::new(0.0, 0.0, r3_drag + thrust);
    let loads = Loads { force_eci: att.transform_vector(&f_body), accel_eci: accel(&s.r), torque_body: moment, mdot: if burning { c.mdot() } else { 0.0 } };
    let exit = c.exit();
    try_derivative_variable(s, &c.inertia(t, burning), &loads, if burning { Some(&exit) } else { None })
}

/// One RK4 step of the free flight, burning for the whole step or not.
fn step(c: &Case, t: f64, s: &BodyState, h: f64, burning: bool) -> BodyState {
    try_rk4_step(t, s, h, |tt, ss| derivative(c, tt, ss, burning)).unwrap()
}

/// Bisect the sub-step length in (0, h] at which `g` changes sign from s.
fn locate<G: Fn(&BodyState, f64) -> f64>(c: &Case, t: f64, s: &BodyState, h: f64, burning: bool, g: G) -> (f64, BodyState) {
    let g0 = g(s, t);
    let (mut lo, mut hi) = (0.0, h);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        let sm = step(c, t, s, mid, burning);
        if (g(&sm, t + mid) > 0.0) == (g0 > 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let hm = 0.5 * (lo + hi);
    (t + hm, step(c, t, s, hm, burning))
}

/// Rail phase: (s, ṡ) along the rail, Earth-fixed. Returns (time, speed) at
/// rail exit.
fn rail(c: &Case, st: &Site, axis: &Vector3<f64>, dt: f64) -> (f64, f64) {
    let acc = |t: f64, s: f64, sd: f64| {
        let r = st.r0 + axis * s;
        let r_eci = rot_z(WGS84_OMEGA * t) * r;
        let g = rot_z(-WGS84_OMEGA * t) * accel(&r_eci) - omega_e().cross(&omega_e().cross(&r));
        let h = ecef_to_geodetic(&r).unwrap().h;
        let rho = try_at_geometric(h).unwrap().density;
        let drag = 0.5 * rho * sd * sd * c.area() * c.cd_on;
        (c.thrust - drag) / c.mass(t) + g.dot(axis)
    };
    let rk = |t: f64, s: f64, sd: f64, h: f64| {
        let (k1s, k1v) = (sd, acc(t, s, sd));
        let (k2s, k2v) = (sd + 0.5 * h * k1v, acc(t + 0.5 * h, s + 0.5 * h * k1s, sd + 0.5 * h * k1v));
        let (k3s, k3v) = (sd + 0.5 * h * k2v, acc(t + 0.5 * h, s + 0.5 * h * k2s, sd + 0.5 * h * k2v));
        let (k4s, k4v) = (sd + h * k3v, acc(t + h, s + h * k3s, sd + h * k3v));
        (s + h / 6.0 * (k1s + 2.0 * k2s + 2.0 * k3s + k4s), sd + h / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v))
    };
    let (mut t, mut s, mut sd) = (0.0, 0.0, 0.0);
    loop {
        let (s1, sd1) = rk(t, s, sd, dt);
        if s1 >= c.rail_len {
            let (mut lo, mut hi) = (0.0, dt);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if rk(t, s, sd, mid).0 < c.rail_len { lo = mid } else { hi = mid }
            }
            let hm = 0.5 * (lo + hi);
            return (t + hm, rk(t, s, sd, hm).1);
        }
        t += dt;
        s = s1;
        sd = sd1;
    }
}

#[derive(Clone, Copy, Debug)]
struct Result4 {
    burnout_speed: f64,
    apogee_altitude: f64,
    apogee_time: f64,
    range: f64,
    rail_exit_time: f64,
    rail_exit_speed: f64,
    impact_time: f64,
}

fn fly(c: &Case, dt: f64) -> Result4 {
    let st = site(c);
    let axis = st.east * (c.incl.cos() * c.heading.sin()) + st.north * (c.incl.cos() * c.heading.cos()) + st.up * c.incl.sin();
    let (te, ve) = rail(c, &st, &axis, dt);
    assert!(te < c.burn);
    // Body axes fixed to the Earth on the rail: z along the rail; x, y any
    // pair across it (the rocket is axially symmetric in mass and aero).
    let x_b = st.up.cross(&axis).normalize();
    let y_b = axis.cross(&x_b);
    let r_b_ecef = Matrix3::from_columns(&[x_b, y_b, axis]);
    let rot = rot_z(WGS84_OMEGA * te);
    let r_ecef = st.r0 + axis * c.rail_len;
    let r_eci = rot * r_ecef;
    let v_eci = rot * (axis * ve + omega_e().cross(&r_ecef));
    let q = UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(rot * r_b_ecef));
    let mut s = BodyState::try_new(r_eci, v_eci, c.mass(te)).unwrap();
    s.q = q.into_inner();
    s.w = (rot * r_b_ecef).transpose() * omega_e();
    // First a partial step to the dt grid, then whole steps.
    let mut t = te;
    let k = (te / dt).ceil();
    let mut h = k * dt - te;
    if h < 1e-12 {
        h = dt;
    }
    let mut burnout_speed = f64::NAN;
    let mut apogee: Option<(f64, f64)> = None;
    loop {
        let burning = t < c.burn - 1e-12;
        if burning && t + h > c.burn + 1e-12 {
            h = c.burn - t;
        }
        let n = step(c, t, &s, h, burning);
        let mut tn = t + h;
        if burning && (tn - c.burn).abs() < 1e-9 {
            tn = c.burn;
            burnout_speed = to_ecef(&n, tn).1.norm();
        }
        if apogee.is_none() && vertical_speed(&s, t) > 0.0 && vertical_speed(&n, tn) <= 0.0 {
            let (ta, sa) = locate(c, t, &s, h, burning, vertical_speed);
            apogee = Some((ta, height(&sa, ta) - c.elev));
        }
        if apogee.is_some() && height(&n, tn) - c.elev <= 0.0 {
            let (ti, si) = locate(c, t, &s, h, burning, |x, tt| height(x, tt) - c.elev);
            let d = to_ecef(&si, ti).0 - st.r0;
            let (ap_t, ap_h) = apogee.unwrap();
            return Result4 {
                burnout_speed,
                apogee_altitude: ap_h,
                apogee_time: ap_t,
                range: (d.dot(&st.east).powi(2) + d.dot(&st.north).powi(2)).sqrt(),
                rail_exit_time: te,
                rail_exit_speed: ve,
                impact_time: ti,
            };
        }
        s = n;
        t = tn;
        h = dt;
        assert!(t < 600.0, "no impact");
    }
}

#[test]
fn c119_same_mass_properties_as_rocketpy() {
    let c = case();
    let rp = json("rocketpy_results.json");
    assert_eq!(rp["rocketpy_version"].as_str(), Some("1.14.0"));
    assert!((num(&rp, &["nozzle_to_cdm_m"]) - (c.cm - c.nozzle_z)).abs() < 1e-12);
    for row in rp["mass_properties"].as_array().unwrap() {
        let t = num(row, &["t_s"]);
        // RocketPy's table counts the burn as the closed interval [0, burn]
        // (it gives the full mass flow at t = burn); the flight below uses
        // the half-open one. Only the row at exactly t = burn depends on this.
        let burning = t <= c.burn;
        let vi = c.inertia(t, burning);
        let pairs = [
            (num(row, &["total_mass_kg"]), c.mass(t)),
            (num(row, &["center_of_mass_m"]), c.cm),
            (num(row, &["i11_cdm_kg_m2"]), vi.inertia[(0, 0)]),
            (num(row, &["i33_cdm_kg_m2"]), vi.inertia[(2, 2)]),
            (num(row, &["mass_flow_kg_s"]), if burning { c.mdot() } else { 0.0 }),
        ];
        for (a, b) in pairs {
            assert!((a - b).abs() <= 1e-12 * a.abs().max(1.0), "t = {t}: RocketPy {a}, core {b}");
        }
    }
    let g_rp = num(&rp, &["environment", "gravity_at_launch_m_s2"]);
    let st = site(&c);
    let g_core = (accel(&st.r0) - omega_e().cross(&omega_e().cross(&st.r0))).norm();
    println!("C119 gravity at the launch point: RocketPy Somigliana {g_rp:.6}, core point mass + J2 - centrifugal {g_core:.6} m/s^2 ({:+.2e})", g_core / g_rp - 1.0);
}

#[test]
fn c119_against_rocketpy_within_one_percent() {
    let c = case();
    let rp = json("rocketpy_results.json");
    let runs = rp["runs"].as_array().unwrap();
    let get = |r: &Value, k: &str| num(r, &[k]);
    let keys = ["burnout_speed_m_s", "apogee_altitude_m", "apogee_time_s", "range_m"];
    // RocketPy convergence (plan: < 0.1 % between its two settings).
    for k in keys {
        let (a, b) = (get(&runs[0], k), get(&runs[1], k));
        println!("C119 RocketPy {k}: rtol 1e-6 {a:.6}, rtol 1e-9 {b:.6} ({:+.2e})", a / b - 1.0);
        assert!((a / b - 1.0).abs() < 1e-3);
    }
    let reference = &runs[1];
    assert_eq!(reference["setting"].as_str(), Some("rtol_1e-9"));
    // Core convergence (plan: RK4 at 2, 1, 0.5 ms; < 0.1 % between the last two).
    let res: Vec<Result4> = [2e-3, 1e-3, 5e-4].iter().map(|&dt| fly(&c, dt)).collect();
    for (dt, r) in [2e-3, 1e-3, 5e-4].iter().zip(res.iter()) {
        println!("C119 core dt {dt}: {r:?}");
    }
    let vals = |r: &Result4| [r.burnout_speed, r.apogee_altitude, r.apogee_time, r.range];
    let (v1, v2) = (vals(&res[1]), vals(&res[2]));
    for (i, k) in keys.iter().enumerate() {
        println!("C119 core {k}: 1 ms {:.6}, 0.5 ms {:.6} ({:+.2e})", v1[i], v2[i], v1[i] / v2[i] - 1.0);
        assert!((v1[i] / v2[i] - 1.0).abs() < 1e-3);
    }
    // The comparison (plan: <= 1 %, spec §16.9 C119).
    let core = &res[2];
    println!(
        "C119 rail exit: RocketPy {:.5} s at {:.4} m/s; core {:.5} s at {:.4} m/s; impact RocketPy {:.3} s, core {:.3} s",
        get(reference, "out_of_rail_time_s"),
        get(reference, "out_of_rail_speed_m_s"),
        core.rail_exit_time,
        core.rail_exit_speed,
        get(reference, "impact_time_s"),
        core.impact_time
    );
    for (i, k) in keys.iter().enumerate() {
        let r = get(reference, k);
        let d = v2[i] / r - 1.0;
        println!("C119 {k}: RocketPy {r:.4}, core {:.4}, difference {:+.4} %", v2[i], 100.0 * d);
        assert!(d.abs() <= 0.01, "{k}: {:+.3} % over the 1 % of spec §16.9", 100.0 * d);
    }
}
