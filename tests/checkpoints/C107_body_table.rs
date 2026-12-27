//! C107 part 2a, stored Newtonian table of the Ship's body without flaps
//! (supervisor rulings 49 and 53; docs/findings/C107_body_table.md).
//!
//! Pass (set before the first run):
//! 1. the panel program and a one-dimensional integral that is closed around
//!    the circumference agree within 0.2 % of the largest coefficient;
//! 2. interpolation half way between nodes is within 0.2 % of the largest;
//! 3. a flow with sideslip gives the loads of the panels in that flow (0.2 %);
//! 4. outside 0–90° and for bad input the table returns an error;
//! 5. the real-gas Cp_max equals the Rayleigh pitot value within 0.5 % when it
//!    is given perfect air;
//! 6. wrong tables (moment sign, moment station, lateral direction) fail 1 or 3.
//! These check the program. The model error is the measured range of ruling 53,
//! stored next to the table; moments of nose and barrel together are unverified.
//!
//! UPDATE_C107_BODY=1 rewrites the table.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::cp_max;
#[path = "../support/c50_report.rs"]
mod c50_report;
#[path = "../support/nose_shape.rs"]
#[allow(dead_code)]
mod nose_shape;
use c50_report::{air_table, json_file, root, text_of};
use nalgebra::Vector3;
use nose_shape::{fit, Profile, Shape, Shift, FAMILIES};
use serde_json::{json, Value};
use starship_core::aero::body_table::{try_real_gas_cp_max, BodyTable, Coefficients};
use starship_core::aero::flapped_body::{loads, Revolution};
use starship_core::check::InputError;
use starship_core::env::us1976::try_at_geometric;
use starship_core::thermo::attachment_line::AirProperties;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

type V3 = Vector3<f64>;

const TABLE: &str = "data/models/ship_body_newtonian.json";
const TOL: f64 = 2e-3; // of the largest value of that coefficient
const GAS_TOL: f64 = 5e-3;
const STEP_DEG: f64 = 2.5;
const NODES: usize = 37;
const NOSE_POINTS: usize = 80;
const RINGS: usize = 4;
const AROUND: usize = 180;
const GAMMA: f64 = 1.4;
const GAS_CONSTANT: f64 = 287.053;

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(root(p)).unwrap()).unwrap()
}

fn ship_length() -> f64 {
    yaml("data/vehicle.yaml")["ship"]["height_block3"]["value"].as_f64().unwrap()
}

fn photo() -> Profile {
    let y = yaml("data/models/ship_nose_profile.yaml");
    let list = |k: &str| y[k].as_sequence().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let one = |k: &str| y[k].as_f64().unwrap();
    Profile { rows_from_tip: list("rows_px").iter().map(|r| r - one("tip_row")).collect(), radius: list("radius_m"), pixel: one("scale_m") / one("scale_px"), barrel: 0.5 * one("scale_m") }
}

/// Profile (x, r) from the tip: nose points closer together at the tip, then
/// the barrel as one piece.
fn outline(s: &Shape, barrel: f64, length: f64) -> Vec<(f64, f64)> {
    let (mut low, mut high) = (0.0, length);
    for _ in 0..60 {
        let mid = 0.5 * (low + high);
        if s.radius_at(mid) >= barrel * (1.0 - 1e-9) { high = mid } else { low = mid }
    }
    let nose = (0..=NOSE_POINTS).map(|k| high * (k as f64 / NOSE_POINTS as f64).powi(2)).map(|x| (x, s.radius_at(x)));
    nose.take(NOSE_POINTS).chain([(high, barrel), (length, barrel)]).collect()
}

/// The coefficients for one outline, closed form around the circumference and
/// Simpson's rule along each piece (exact for the powers that occur).
fn ring_integral(points: &[(f64, f64)], angle: f64) -> Coefficients {
    let (length, barrel) = points[points.len() - 1];
    let (mut fx, mut fz, mut my) = (0.0, 0.0, 0.0);
    for w in points.windows(2) {
        let (dx, dr) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let ds = dx.hypot(dr);
        // −n̂·v̂ = a + b cos φ, φ from the windward line
        let (a, b) = (angle.cos() * dr / ds, angle.sin() * dx / ds);
        let edge = if a >= b { PI } else { (-a / b).acos() };
        let (s, c) = edge.sin_cos();
        let i0 = (a * a + 0.5 * b * b) * 2.0 * edge + 4.0 * a * b * s + b * b * s * c;
        let i1 = 2.0 * a * a * s + 2.0 * a * b * (edge + s * c) + b * b * (2.0 * s - 2.0 / 3.0 * s.powi(3));
        for (t, weight) in [(0.0, 1.0 / 6.0), (0.5, 4.0 / 6.0), (1.0, 1.0 / 6.0)] {
            let (x, r) = (w[0].0 + t * dx, w[0].1 + t * dr);
            fx += weight * i0 * r * dr;
            fz += weight * i1 * r * dx;
            my += weight * i1 * r * ((length - x) * dx - r * dr);
        }
    }
    let area = PI * barrel * barrel;
    Coefficients { ca: fx / area, cn: fz / area, cm: my / (area * length) }
}

struct Setup {
    points: Vec<(f64, f64)>,
    area: f64,
    length: f64,
    rows: Vec<Coefficients>,
    allowed: Vec<Vec<(f64, f64)>>,
    chosen: (usize, [f64; 2], f64),
}

fn angles() -> Vec<f64> {
    (0..NODES).map(|k| if k + 1 == NODES { FRAC_PI_2 } else { (k as f64 * STEP_DEG).to_radians() }).collect()
}

/// Loads of the panel program for flow `v`, about the base station.
fn panels(points: &[(f64, f64)], v: &V3) -> (V3, V3) {
    let body = Revolution::try_new(points).expect("convex");
    let base = V3::new(points[points.len() - 1].0, 0.0, 0.0);
    // the body is convex: nothing shades it
    let l = loads(&body.panels(RINGS, AROUND), &[], &v.normalize(), &base);
    (l.force, l.moment)
}

fn setup() -> &'static Setup {
    static S: OnceLock<Setup> = OnceLock::new();
    S.get_or_init(|| {
        let (p, length) = (photo(), ship_length());
        let none = Shift { tip: 0.0, foreshortening: 0.0 };
        let misfit = |s: &Shape| (p.radius.iter().enumerate().map(|(i, r)| (s.radius_at(p.x(i, &none)) - r).powi(2)).sum::<f64>() / p.radius.len() as f64).sqrt();
        let found = fit(&p);
        let best = found.allowed.iter().min_by(|a, b| misfit(a).total_cmp(&misfit(b))).unwrap();
        let points = outline(best, p.barrel, length);
        let area = PI * p.barrel * p.barrel;
        let row = |a: &f64| {
            let (f, m) = panels(&points, &V3::new(a.cos(), 0.0, a.sin()));
            Coefficients { ca: f.x / area, cn: f.z / area, cm: m.y / (area * length) }
        };
        let rows = angles().iter().map(row).collect();
        let allowed = found.allowed.iter().map(|s| outline(s, p.barrel, length)).collect();
        Setup { area, length, rows, allowed, chosen: (best.family, best.parameters, misfit(best)), points }
    })
}

const PARTS: [(&str, fn(&Coefficients) -> f64); 3] = [("CA", |c| c.ca), ("CN", |c| c.cn), ("Cm", |c| c.cm)];

fn largest(f: fn(&Coefficients) -> f64) -> f64 {
    setup().rows.iter().map(|r| f(r).abs()).fold(0.0, f64::max)
}

fn agree(a: &Coefficients, b: &Coefficients) -> bool {
    PARTS.iter().all(|(_, f)| (f(a) - f(b)).abs() <= TOL * largest(*f))
}

fn table_of(rows: &[Coefficients]) -> BodyTable {
    BodyTable::try_new(&angles(), rows, setup().area, setup().length).unwrap()
}

/// Half-way angles and flows with sideslip against the panels themselves.
fn table_ok(t: &BodyTable) -> bool {
    let s = setup();
    let (force, moment) = (largest(|c| c.cn) * s.area, largest(|c| c.cm) * s.area * s.length);
    let between = (0..NODES - 1).all(|k| {
        let a = ((k as f64 + 0.5) * STEP_DEG).to_radians();
        agree(&t.try_at(a).unwrap(), &ring_integral(&s.points, a))
    });
    let sideslip = [(20.0, 5.0), (45.0, -20.0), (70.0, 20.0), (0.0, 10.0), (90.0, 15.0)].iter().all(|(alpha, beta): &(f64, f64)| {
        let (a, b) = (alpha.to_radians(), beta.to_radians());
        let v = V3::new((a.cos() * b.cos()).max(0.0), b.sin(), a.sin() * b.cos());
        let ((f, m), (g, n)) = (t.try_loads(&v).unwrap(), panels(&s.points, &v));
        (f - g).norm() <= TOL * force && (m - n).norm() <= TOL * moment
    });
    between && sideslip
}

#[test]
fn c107_body_two_programs_agree() {
    let s = setup();
    for (a, row) in angles().iter().zip(&s.rows) {
        assert!(agree(row, &ring_integral(&s.points, *a)), "{} deg: {row:?} {:?}", a.to_degrees(), ring_integral(&s.points, *a));
    }
    // bare cylinder across the flow: Cp integrates to 2/3 of diameter times length
    let bar = ring_integral(&[(0.0, 4.5), (52.0, 4.5)], FRAC_PI_2);
    assert!((bar.cn * PI * 4.5 * 4.5 - 2.0 / 3.0 * 9.0 * 52.0).abs() < 1e-9 && (bar.cm / bar.cn - 0.5).abs() < 1e-12);
}

#[test]
fn c107_body_table_between_nodes_and_with_sideslip() {
    let s = setup();
    assert!(table_ok(&table_of(&s.rows)));
    let changed = |f: fn(&Coefficients) -> Coefficients| s.rows.iter().map(f).collect::<Vec<_>>();
    assert!(!table_ok(&table_of(&changed(|c| Coefficients { cm: -c.cm, ..*c }))));
    // moment about the middle of the body instead of the base
    assert!(!table_ok(&table_of(&changed(|c| Coefficients { cm: c.cm - 0.5 * c.cn, ..*c }))));
    assert!(!table_ok(&table_of(&changed(|c| Coefficients { cn: -c.cn, ..*c }))));
}

#[test]
fn c107_body_table_refuses_what_it_does_not_hold() {
    let s = setup();
    let t = table_of(&s.rows);
    assert!(t.try_at(-1e-9).is_err() && t.try_at(FRAC_PI_2 + 1e-9).is_err() && t.try_at(f64::NAN).is_err());
    assert_eq!(t.try_loads(&V3::zeros()), Err(InputError::OutOfDomain("flow direction")));
    assert!(t.try_loads(&V3::new(-0.1, 0.0, 1.0)).is_err() && t.try_loads(&V3::new(f64::INFINITY, 0.0, 1.0)).is_err());
    let (f, m) = t.try_loads(&V3::new(7.0, 0.0, 0.0)).unwrap();
    assert!(f.y == 0.0 && f.z == 0.0 && m.norm() == 0.0 && (f.x - s.rows[0].ca * s.area).abs() < 1e-12);
    let bad = Coefficients { ca: f64::NAN, ..s.rows[0] };
    assert!(BodyTable::try_new(&[0.0, 1.0], &[s.rows[0], bad], s.area, s.length).is_err());
    assert!(BodyTable::try_new(&[1.0, 0.0], &s.rows[..2], s.area, s.length).is_err());
    assert!(BodyTable::try_new(&[0.0], &s.rows[..1], s.area, s.length).is_err());
    assert!(BodyTable::try_new(&[0.0, 1.0], &s.rows[..2], 0.0, s.length).is_err());
}

struct PerfectAir;

impl AirProperties for PerfectAir {
    fn temperature(&self, h: f64, _: f64) -> Result<f64, InputError> {
        Ok(h * (GAMMA - 1.0) / (GAMMA * GAS_CONSTANT))
    }
    fn enthalpy(&self, t: f64, _: f64) -> Result<f64, InputError> {
        Ok(t * GAMMA * GAS_CONSTANT / (GAMMA - 1.0))
    }
    fn density(&self, t: f64, p: f64) -> Result<f64, InputError> {
        Ok(p / (GAS_CONSTANT * t))
    }
    fn viscosity(&self, _: f64, _: f64) -> Result<f64, InputError> {
        Err(InputError::OutOfDomain("not needed"))
    }
}

#[test]
fn c107_real_gas_cp_max() {
    let (t, p) = (220.0, 10.0);
    let sound = (GAMMA * GAS_CONSTANT * t).sqrt();
    let h = PerfectAir.enthalpy(t, p).unwrap();
    for mach in [5.0, 6.86, 10.0, 20.0] {
        let got = try_real_gas_cp_max(&PerfectAir, p / (GAS_CONSTANT * t), p, h, mach * sound).unwrap();
        assert!((got / cp_max(mach, GAMMA) - 1.0).abs() < GAS_TOL, "Mach {mach}: {got} {}", cp_max(mach, GAMMA));
    }
    // slower than sound there is no shock
    assert!(try_real_gas_cp_max(&PerfectAir, p / (GAS_CONSTANT * t), p, h, 0.9 * sound).is_err());
    assert!(try_real_gas_cp_max(&PerfectAir, 0.0, p, h, 3e3).is_err() && try_real_gas_cp_max(&PerfectAir, 1e-4, p, h, f64::NAN).is_err());
    // outside the air data: an error, no extrapolation
    assert!(try_real_gas_cp_max(&air_table(), 1e-4, p, 2.2e5, 5e4).is_err());
}

fn round(x: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (x * k).round() / k
}

fn cp_max_examples() -> Vec<Value> {
    let air = air_table();
    let states = [(50e3, 3e3), (55e3, 4e3), (60e3, 5e3), (65e3, 6e3), (70e3, 7e3), (75e3, 7.5e3)];
    states
        .iter()
        .map(|&(z, v)| {
            let s = try_at_geometric(z).unwrap();
            let h = air.enthalpy(s.temperature, s.pressure).unwrap();
            let mach = v / s.speed_of_sound;
            json!({"altitude_m": z, "speed_m_s": v, "mach": round(mach, 2), "equilibrium_air": round(try_real_gas_cp_max(&air, s.density, s.pressure, h, v).unwrap(), 4), "gamma_1.4": round(cp_max(mach, GAMMA), 4)})
        })
        .collect()
}

fn document() -> Value {
    let s = setup();
    let all: Vec<Vec<Coefficients>> = angles().iter().map(|a| s.allowed.iter().map(|p| ring_integral(p, *a)).collect()).collect();
    let column = |f: fn(&Coefficients) -> f64| {
        let edge = |pick: fn(f64, f64) -> f64, from: f64| all.iter().map(|row| round(row.iter().map(f).fold(from, pick), 6)).collect::<Vec<_>>();
        json!({"value": s.rows.iter().map(|r| round(f(r), 6)).collect::<Vec<_>>(), "lowest_nose": edge(f64::min, f64::INFINITY), "highest_nose": edge(f64::max, f64::NEG_INFINITY)})
    };
    json!({
        "status": "simulated",
        "note": "Modified Newtonian coefficients of the Ship's body without flaps, for Cp_max = 1. Approximate shape (nose from a photo). Not validated: see model_error. Only for Mach 5 and above. Written by tests/checkpoints/C107_body_table.rs.",
        "unverified": "The moment of nose and barrel together was not compared with any measurement (supervisor ruling 50). Below 15 deg nothing may be concluded (ruling 49).",
        "left_out": ["leeward pressure (taken as 0)", "friction", "base suction", "Mach number and real-gas effect on the moment", "raceways, tiles and other parts on the surface", "rarefied flow (separate bridging)", "all four flaps"],
        "axes": "+x from the nose tip to the base; the normal force acts along the lateral flow direction; Cm turns the nose away from the oncoming flow, about the base plane at x = length",
        "reference_area_m2": round(s.area, 6),
        "reference_length_m": s.length,
        "moment_station_m_from_tip": s.length,
        "nose": {"family": FAMILIES[s.chosen.0], "parameters": s.chosen.1, "rms_misfit_m": round(s.chosen.2, 4), "shapes_within_the_photo_error": s.allowed.len(),
                 "outline_m": s.points.iter().map(|p| json!([round(p.0, 4), round(p.1, 4)])).collect::<Vec<_>>()},
        "angle_deg": (0..NODES).map(|k| k as f64 * STEP_DEG).collect::<Vec<_>>(),
        "CA": column(|c| c.ca), "CN": column(|c| c.cn), "Cm": column(|c| c.cm),
        "model_error": {
            "source": "supervisor ruling 53 section 3d, from data/reference/c107/comparison_corrected.json",
            "meaning": "CN and CA: calculated / measured, so divide by both ends. centre_of_pressure: (calculated - measured) / length, positive towards the base. At 30 and 60 deg take the wider of the two rows.",
            "caution": "CA comes from sharp cones; the Ship is blunt. The ranges belong to single bodies, not to nose and barrel together.",
            "rows": [{"from_deg": 15, "to_deg": 30, "CN": [0.75, 1.20], "centre_of_pressure": [-0.025, 0.020], "CA": [0.40, 1.0]},
                     {"from_deg": 30, "to_deg": 60, "CN": [0.80, 1.0], "centre_of_pressure": [-0.015, 0.025], "CA": [0.70, 1.0]},
                     {"from_deg": 60, "to_deg": 90, "CN": [0.90, 1.0], "centre_of_pressure": [-0.010, 0.020], "CA": [0.65, 1.0]}]},
        "cp_max_examples": {"note": "US1976 atmosphere; altitude and speed pairs only show the size, they are no trajectory", "rows": cp_max_examples()},
    })
}

#[test]
fn c107_body_table_is_the_stored_one() {
    let doc = document();
    if std::env::var("UPDATE_C107_BODY").is_ok() {
        std::fs::write(root(TABLE), text_of(&doc)).unwrap();
    }
    let stored = json_file(TABLE);
    assert_eq!(stored, doc, "rerun with UPDATE_C107_BODY=1");
    let list = |k: &str| stored[k]["value"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let (ca, cn, cm) = (list("CA"), list("CN"), list("Cm"));
    let rows: Vec<Coefficients> = (0..NODES).map(|k| Coefficients { ca: ca[k], cn: cn[k], cm: cm[k] }).collect();
    assert!(table_ok(&table_of(&rows)));
    for (name, f) in PARTS {
        let end = |k: &str, i: usize| stored[name][k][i].as_f64().unwrap();
        assert!((0..NODES).all(|i| end("lowest_nose", i) - TOL * largest(f) <= f(&rows[i]) && f(&rows[i]) <= end("highest_nose", i) + TOL * largest(f)));
    }
}
