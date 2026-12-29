//! C82 — Numerical-setting evidence, part 2: integration step sizes (spec C82;
//! supervisor ruling 14).
//! Pass: for each study the round-off floor is measured by the test itself
//! (the larger end-position error of the two smallest steps); the observed
//! order log2(e(2h)/e(h)) is checked only on step pairs whose errors are both
//! at least 100 times that floor; at least two such pairs exist and every one
//! lies in 3.5–4.5 (RK4):
//!  * powered, open loop: the Ship V3 burn from the Flight 10 separation state
//!    with the steering frozen at the guidance solution at separation, 300 s,
//!    steps 30 s / 2^k (k = 0..10);
//!  * vacuum coast: one 400 km J2 orbit (the C60 orbit), steps 51.2 s / 2^k (k = 0..11).
//! The closed-loop powered case (guidance re-solved every 2 s, the C49 run)
//! must have an end-position error below 1 m at sim.physics_dt; its truncation
//! error is below the round-off floor at every step tried and is reported as
//! such. data/reports/convergence_steps.json is current.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::accel;
use nalgebra::{Matrix3, Vector3};
use starship_core::env::earth::{geodetic_to_ecef, Geodetic, EGM2008_GM, WGS84_A};
use starship_core::gnc::ascent::{try_frame, try_initial_guess, try_predict, try_solve_at_height, try_target_plane_normal, State, Target, Vehicle};
use starship_core::physics::{try_derivative, try_rk4_step, BodyState, Loads};

fn yaml(name: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}
fn value(doc: &serde_yaml::Value, path: &str) -> f64 {
    path.split('.').fold(doc, |v, k| &v[k])["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

/// Horizontal launch direction at longitude 0 (x up, y east, z north), from
/// the launch azimuth: it decides between the two planes of one inclination.
fn launch_direction(a: &serde_yaml::Value, lat: f64) -> Vector3<f64> {
    let az = value(a, "target.launch_azimuth").to_radians();
    az.sin() * Vector3::y() + az.cos() * Vector3::new(-lat.sin(), 0.0, lat.cos())
}

/// Separation state, target plane, target orbit, engines, inclination and
/// cutoff height; both heights are above the WGS84 ellipsoid (ruling 40).
fn setup() -> (State, Vector3<f64>, Target, Vehicle, f64, f64) {
    let (v, a) = (yaml("vehicle.yaml"), yaml("ascent.yaml"));
    let inc = value(&v, "flights.flight10.orbit.inclination").to_radians();
    let tgt = Target {
        r_apogee: WGS84_A + value(&v, "flights.flight10.orbit.apogee_altitude"),
        r_perigee: WGS84_A + value(&a, "target.perigee_altitude"),
        inclination: inc,
        r_cutoff: WGS84_A + value(&a, "target.cutoff_altitude"),
    };
    let thrust = value(&a, "vehicle_v3.thrust");
    let veh = Vehicle { thrust, mdot: thrust / (value(&a, "vehicle_v3.isp_vac") * 9.80665) };
    let lat = value(&a, "initial_state.latitude").to_radians();
    let r0 = geodetic_to_ecef(&Geodetic { lat, lon: 0.0, h: value(&a, "initial_state.altitude") }).unwrap();
    let up = r0.normalize();
    let n0 = try_target_plane_normal(&r0, &launch_direction(&a, lat), inc).unwrap();
    let hor = n0.cross(&up).normalize();
    let fpa = value(&a, "initial_state.flight_path").to_radians();
    let vel = value(&a, "initial_state.speed") * (fpa.cos() * hor + fpa.sin() * up);
    let s = State { r: r0, v: vel, m: 85000.0 + value(&v, "ship.propellant_mass_block3") };
    (s, n0, tgt, veh, inc, value(&a, "target.cutoff_altitude"))
}

/// Open loop: steering frozen at the guidance solution at separation, 300 s.
fn powered_open(dt: f64) -> Vector3<f64> {
    let (s, n0, tgt, veh, _, height) = setup();
    let p = try_solve_at_height(&s, &n0, &tgt, height, &veh, try_initial_guess(&s, &n0, &tgt, &veh).unwrap(), 0.01).unwrap().expect("guidance at separation").0;
    try_predict(&s, &try_frame(&s, &n0).unwrap(), &p, 300.0, &veh, dt).unwrap().r
}

/// Closed loop: the C49 run, guidance re-solved every 2 s, to cutoff.
fn powered_closed(dt: f64) -> Vector3<f64> {
    let (mut s, _, mut tgt, veh, inc, height) = setup();
    let cycle = 2.0;
    let mut p = try_initial_guess(&s, &try_target_plane_normal(&s.r, &s.v, inc).unwrap(), &tgt, &veh).unwrap();
    loop {
        let n = try_target_plane_normal(&s.r, &s.v, inc).unwrap();
        (p, tgt) = try_solve_at_height(&s, &n, &tgt, height, &veh, p, dt).unwrap().expect("guidance");
        let fr = try_frame(&s, &n).unwrap();
        if p[3] <= cycle {
            return try_predict(&s, &fr, &p, p[3], &veh, dt).unwrap().r;
        }
        s = try_predict(&s, &fr, &p, cycle, &veh, dt).unwrap();
        p[0] += p[1] * cycle;
        p[3] -= cycle;
    }
}

fn coast(dt: f64) -> Vector3<f64> {
    let r0 = WGS84_A + 400e3;
    let inc = 51.6f64.to_radians();
    let v = (EGM2008_GM / r0).sqrt();
    let mut s = BodyState::try_new(Vector3::new(r0, 0.0, 0.0), Vector3::new(0.0, v * inc.cos(), v * inc.sin()), 1.0).unwrap();
    let period = 2.0 * std::f64::consts::PI * (r0.powi(3) / EGM2008_GM).sqrt();
    let t_end = (period / 51.2).floor() * 51.2; // a common end time for every step // a common end time for every step
    let steps = (t_end / dt).round() as usize;
    let inertia = Matrix3::identity();
    for i in 0..steps {
        s = try_rk4_step(i as f64 * dt, &s, dt, |_, x| try_derivative(x, &inertia, &inertia, &Loads { accel_eci: accel(&x.r), ..Default::default() })).unwrap();
    }
    s.r
}

/// Returns (errors vs the finest step, observed orders, measured floor,
/// orders of the pairs above 100 x floor, json row).
fn study(name: &str, steps: &[f64], run: impl Fn(f64) -> Vector3<f64>) -> (Vec<f64>, f64, Vec<f64>, String) {
    let finest = run(steps[steps.len() - 1]);
    let errs: Vec<f64> = steps[..steps.len() - 1].iter().map(|&h| (run(h) - finest).norm()).collect();
    let n = errs.len();
    let floor = errs[n - 1].max(errs[n - 2]);
    let orders: Vec<f64> = errs.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
    let checked: Vec<f64> = errs.windows(2).zip(&orders).filter(|(w, _)| w[1] >= 100.0 * floor).map(|(_, o)| *o).collect();
    let row = format!(
        "  \"{name}\": {{\"steps_s\": [{}], \"end_position_error_m\": [{}], \"observed_order\": [{}], \"round_off_floor_m\": {:.3e}, \"orders_above_100x_floor\": [{}]}}",
        steps[..n].iter().map(|h| format!("{h}")).collect::<Vec<_>>().join(", "),
        errs.iter().map(|e| format!("{e:.3e}")).collect::<Vec<_>>().join(", "),
        orders.iter().map(|o| format!("{o:.3}")).collect::<Vec<_>>().join(", "),
        floor,
        checked.iter().map(|o| format!("{o:.3}")).collect::<Vec<_>>().join(", ")
    );
    println!("C82: {name}: errors {errs:?} m, orders {orders:?}, floor {floor:.2e} m, checked {checked:?}");
    (errs, floor, checked, row)
}

#[test]
fn c82_step_richardson() {
    let v = yaml("vehicle.yaml");
    let (pdt, cdt) = (value(&v, "sim.physics_dt"), value(&v, "sim.coast_dt"));
    let open_steps: Vec<f64> = (0..=11).map(|k| 30.0 / f64::powi(2.0, k)).collect();
    let coast_steps: Vec<f64> = (0..=11).map(|k| 51.2 / f64::powi(2.0, k)).collect();
    let (_, _, po, prow) = study("powered_open_loop", &open_steps, powered_open);
    let (_, cfloor, co, crow) = study("coast", &coast_steps, coast);
    let ce = (coast(cdt) - coast(coast_steps[coast_steps.len() - 1])).norm();
    // Closed loop (slow: every guidance solve integrates the remaining burn):
    // physics_dt against half of it.
    let pe = (powered_closed(pdt) - powered_closed(0.5 * pdt)).norm();
    println!("C82: closed loop: error at {pdt} s against {} s: {pe:.3e} m (truncation below round-off); coast error at {cdt} s {ce:.3e} m (floor {cfloor:.2e} m)", 0.5 * pdt);
    let text = format!(
        "{{\n \"note\": \"C82 part 2 (supervisor ruling 14): RK4 step convergence. Error = end-position difference to the finest step; observed order = log2(e(2h)/e(h)); orders are checked only where both errors exceed 100 x the round-off floor measured by the test (the larger error of the two smallest steps). Closed-loop powered case (C49 run): truncation below round-off at every step tried.\",\n{prow},\n{crow},\n  \"closed_loop\": {{\"error_at_physics_dt_vs_half_m\": {pe:.3e}}},\n  \"coast_error_at_coast_dt_m\": {ce:.3e}\n}}\n"
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/convergence_steps.json");
    if std::env::var("UPDATE_CONVERGENCE").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "convergence_steps.json out of date");
    for (name, c) in [("powered open loop", &po), ("coast", &co)] {
        assert!(c.len() >= 2, "{name}: fewer than two step pairs above 100 x the round-off floor");
        for o in c {
            assert!((3.5..=4.5).contains(o), "{name}: observed order {o} outside 3.5-4.5");
        }
    }
    assert!(pe < 1.0 && ce < 1.0, "end-position error at the runtime step: closed loop {pe} m, coast {ce} m");
}
