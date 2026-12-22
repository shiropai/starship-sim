//! C50 — is the planar entry model good enough with the Earth's rotation?
//! (supervisor ruling 36 §4.2; thresholds written there before the runs.)
//! The question: from Flight 10's entry interface to the flip altitude, zero
//! bank, do the planar model with `omega_normal` = Ω cos i and the 3-DOF model
//! `entry3d` with the real rotation and J2 differ by less than 21 km in ground
//! range (1 sigma of the target range) and by less than 2.5 % in peak dynamic
//! pressure and in peak heat flux (a tenth of decision 0009's original ±25 %)? Every
//! angle of attack (64°, 28°, 38°, ruling 16), three masses, six positions on
//! the track derived back from Flight 10's landing point (ruling 37).
//!
//! The answer is no: every range difference is outside, so C50 flies
//! `entry3d`. This file keeps the comparison as the reason. Pass:
//!  1. at least one case is outside the limits (if none were, the choice of
//!     the 3-DOF model would have to be looked at again);
//!  2. the guidance's predictor (1 s steps) lands within 1 km of the flight
//!     loop here (0.1 s steps) for every case, a twentieth of the 21 km.

#[path = "../support/entry_aero.rs"]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_aero::{aero, Table};
use entry_atm::atmospheres;
use nalgebra::Vector3;
use starship_core::env::earth::{WGS84_OMEGA, WGS84_A};
use starship_core::gnc::entry::{try_loads, try_step as step_planar, DensityModel, EntryModel, EntryState};
use starship_core::gnc::entry3d::{ellipsoid_height, track_length, try_from_spherical, try_predict, try_step as step_3d, Aero3, Env3, State3};

/// Flight 10's inclination [deg]: Jonathan's Space Report No. 849 (unofficial).
const INCLINATION_DEG: f64 = 26.5;
const FLIP_ALTITUDE: f64 = 700.0;
const DT: f64 = 0.1;
const RANGE_LIMIT_M: f64 = 21_000.0;
const PEAK_LIMIT: f64 = 0.025;
const PREDICTOR_LIMIT_M: f64 = 1_000.0;
/// Latitude [deg] and whether the track runs north-east there: entry, southern
/// extreme (26.4°) and landing latitude, with points between.
const TRACK: [(f64, bool); 6] = [(-23.31, false), (-25.0, false), (-26.4, false), (-25.0, true), (-22.0, true), (-19.0, true)];

#[derive(Clone, Copy)]
struct Result3 {
    range: f64,
    q: f64,
    heat: f64,
    time: f64,
    top: f64,
}

fn planar(m: &EntryModel, s0: EntryState, air: &Table) -> Result3 {
    let mut s = s0;
    let mut out = Result3 { range: 0.0, q: 0.0, heat: 0.0, time: 0.0, top: s0.h };
    while s.h > FLIP_ALTITUDE {
        let n = step_planar(&s, 0.0, m, DT, air).unwrap();
        let (heat, q) = try_loads(&n, m, air).unwrap();
        let f = ((s.h - FLIP_ALTITUDE) / (s.h - n.h)).clamp(0.0, 1.0);
        out = Result3 { range: s.range + if n.h <= FLIP_ALTITUDE { f } else { 1.0 } * (n.range - s.range), q: out.q.max(q), heat: out.heat.max(heat), time: out.time + DT, top: out.top.max(n.h) };
        s = n;
        assert!(out.time < 20_000.0, "planar entry did not finish");
    }
    out
}

fn vector(m: &EntryModel, s0: State3, air: &Table) -> Result3 {
    let a = Aero3 { mass: m.mass, sref: m.sref, cl: m.cl, cd: m.cd };
    let env = Env3 { spin: 1.0, j2: 1.0 };
    let height = |s: &State3| ellipsoid_height(&s.r);
    let rho = |r: &Vector3<f64>| air.try_density(ellipsoid_height(r)).unwrap();
    let mut s = s0;
    let mut out = Result3 { range: 0.0, q: 0.0, heat: 0.0, time: 0.0, top: height(&s0) };
    while height(&s) > FLIP_ALTITUDE {
        let n = step_3d(&s, &a, 0.0, env, &rho, DT).unwrap();
        let point = EntryState { h: height(&n), range: 0.0, v: n.v.norm(), gamma: 0.0 };
        let (heat, q) = try_loads(&point, m, air).unwrap();
        let (h0, h1) = (height(&s), point.h);
        let part = if h1 <= FLIP_ALTITUDE { (h0 - FLIP_ALTITUDE) / (h0 - h1) } else { 1.0 };
        let arc = track_length(&s.r, &n.r);
        out = Result3 { range: out.range + part * arc, q: out.q.max(q), heat: out.heat.max(heat), time: out.time + DT, top: out.top.max(h1) };
        s = n;
        assert!(out.time < 20_000.0, "3-DOF entry did not finish");
    }
    out
}

/// Start state on an orbit plane of inclination `i` at latitude `phi`, with
/// Earth-relative speed `v` and flight-path angle `gamma`.
fn start(i: f64, phi: f64, north: bool, h: f64, v: f64, gamma: f64) -> State3 {
    // cos i = cos φ sin ψ for the inertial heading ψ.
    let sin_psi = i.cos() / phi.cos();
    let cos_psi = (1.0 - sin_psi * sin_psi).max(0.0).sqrt() * if north { 1.0 } else { -1.0 };
    let on_surface = try_from_spherical(phi, 0.0, WGS84_A, 0.0, 0.0, 0.0).unwrap();
    let r = WGS84_A - ellipsoid_height(&on_surface.r) + h;
    let surface = WGS84_OMEGA * r * phi.cos();
    let horizontal = v * gamma.cos();
    let inertial = surface * sin_psi + (horizontal * horizontal - (surface * cos_psi).powi(2)).sqrt();
    try_from_spherical(phi, 0.0, r, v, gamma, (inertial * sin_psi - surface).atan2(inertial * cos_psi)).unwrap()
}

#[test]
fn c50_planar_model_against_the_vector_model_to_the_flip() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/entry.yaml")).unwrap();
    let e: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let f10 = |k: &str| e["interface_states"]["flight10"][k]["value"].as_f64().unwrap();
    let h0 = e["interface_states"]["interface_altitude"]["value"].as_f64().unwrap();
    let (v0, g0) = (f10("speed"), f10("flight_path_angle").to_radians());
    let (_, sim) = atmospheres("flight10");
    let air = Table::new(&sim);
    let inclination = INCLINATION_DEG.to_radians();
    let (len, dia) = (52.0, 9.0);
    let cases: Vec<(f64, f64)> = [64.0, 28.0, 38.0].iter().flat_map(|&a| [40_784.0, 157_000.0, 361_190.0].map(|m| (a, m))).collect();
    let results: Vec<(String, bool)> = std::thread::scope(|scope| {
        let handles: Vec<_> = cases
            .iter()
            .map(|&(alpha, mass)| {
                let air = &air;
                scope.spawn(move || {
                    let sref = len * dia;
                    let (cl, cd) = aero(len, dia, alpha, sref);
                    let m = EntryModel { mass, sref, cl, cd, nose_radius: 0.5 * dia, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal: WGS84_OMEGA * inclination.cos() };
                    let p = planar(&m, EntryState { h: h0, range: 0.0, v: v0, gamma: g0 }, air);
                    let mut ok = true;
                    let mut text = format!("α {alpha}°, {:.1} t: planar {:.0} km, {:.0} s, top {:.1} km, q {:.2} kPa, heat {:.0} kW/m²\n", mass / 1e3, p.range / 1e3, p.time, p.top / 1e3, p.q / 1e3, p.heat / 1e3);
                    for (lat, north) in TRACK {
                        let s0 = start(inclination, lat.to_radians(), north, h0, v0, g0);
                        let r = vector(&m, s0, air);
                        let quick = try_predict(&s0, &Aero3 { mass, sref, cl, cd }, 0.0, Env3 { spin: 1.0, j2: 1.0 }, FLIP_ALTITUDE, 1.0, air).unwrap().range;
                        assert!((quick - r.range).abs() < PREDICTOR_LIMIT_M, "α {alpha}°, {mass} kg, {lat}°: predictor {quick} m, flight {} m", r.range);
                        let (dx, dq, dh) = (r.range - p.range, r.q / p.q - 1.0, r.heat / p.heat - 1.0);
                        let fine = dx.abs() < RANGE_LIMIT_M && dq.abs() < PEAK_LIMIT && dh.abs() < PEAK_LIMIT;
                        ok &= fine;
                        text += &format!("   lat {lat:>6}° {}: predictor {:+.0} m; Δrange {:+.1} km, Δq {:+.2} %, Δheat {:+.2} % {}\n", if north { "NE" } else { "SE" }, quick - r.range, dx / 1e3, dq * 100.0, dh * 100.0, if fine { "ok" } else { "OUTSIDE" });
                    }
                    (text, ok)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (text, _) in &results {
        print!("C50 {text}");
    }
    assert!(results.iter().any(|(_, ok)| !ok), "the planar model is within ruling 36's limits everywhere: look at the choice of entry3d again");
}
