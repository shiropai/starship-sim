//! C131 part 1 — pitching moment through the rarefied regime (spec §16.9;
//! Duet D-119). This part alone does not make C131 pass.
//!
//! Pass (this part only; it does not tick C131), fixed before the first run
//! (dispatch D-119):
//! 1. Stardust shape (data/reference/c131/stardust/stardust.yaml, Wilmoth et
//!    al. 1997 PDF p. 2) about its centre of gravity: statically unstable at
//!    Kn = 12.8 (dCm/dα > 0 at α = 0) and stable at Kn = 0.001 (dCm/dα < 0),
//!    as the paper states (PDF p. 6).
//! 2. With the sine-squared bridge on the moment coefficient (paper eqs. 1-2,
//!    limits Kn 0.001 and 10), dCm/dα changes sign exactly once over Kn.
//! 3. The neutral-point Kn is reported only (the paper says it "approaches
//!    neutral stability at Kn=0.136"; its coefficient plots are not read, so no
//!    number is compared).
//! 4. Each geometry value carries its page; the profile closes and matches
//!    the six numbers.
//! 5. The erf-log bridge (C15/C81) on the same coefficients: report the
//!    neutral Kn and the weight difference to the sine-squared bridge.
//! Free molecular uses `rarefied::fm_panel` with no panel shading (the body
//! is convex); a Starship result would carry "未計遮蔽，只報告".

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::bridge;
use nalgebra::Vector3;
use starship_core::aero::rarefied::Bridge;
use starship_core::aero::rarefied_moment::{try_bridged, try_limit_loads, try_sine_squared_weight, SphereCone};
use starship_core::check::InputError;
use std::f64::consts::PI;

type V3 = Vector3<f64>;

const DALPHA: f64 = 0.02; // rad, central difference about α = 0
const N_ARC: usize = 24;
const N_LEN: usize = 4;
const N_CIRC: usize = 180;

fn data() -> serde_yaml::Value {
    let p = format!("{}/../data/reference/c131/stardust/stardust.yaml", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn geo(d: &serde_yaml::Value, k: &str) -> f64 {
    let v = &d["geometry"][k];
    let x = v["value"].as_f64().unwrap();
    assert!(v["page_pdf"].as_u64().is_some() && v["quote"].as_str().unwrap().contains(&format!("{x}")), "{k} needs page and quote");
    x
}

fn stardust(d: &serde_yaml::Value) -> SphereCone {
    SphereCone {
        nose_radius: geo(d, "nose_radius_m"),
        shoulder_radius: geo(d, "shoulder_radius_m"),
        max_radius: 0.5 * geo(d, "overall_diameter_m"),
        fore_half_angle: geo(d, "fore_half_angle_deg").to_radians(),
        aft_half_angle: geo(d, "aft_half_angle_deg").to_radians(),
        base_radius: geo(d, "base_radius_m"),
    }
}

/// Speed ratio V/√(2 R* T / M̄): R* = 8.31432e3 J/(kmol K) and molar masses
/// N2 28.0134, O2 31.9988 kg/kmol from the U.S. Standard Atmosphere 1976
/// (core/src/env/us1976.rs); atomic O = O2/2 (【推導】).
fn speed_ratio(st: &serde_yaml::Value) -> f64 {
    let x = &st["mole_fraction"];
    let m = x["o2"].as_f64().unwrap() * 31.9988 + x["n2"].as_f64().unwrap() * 28.0134 + x["o"].as_f64().unwrap() * 31.9988 / 2.0;
    let f = |k: &str| st[k].as_f64().unwrap();
    f("velocity_m_s") / (2.0 * 8.31432e3 * f("t_inf_k") / m).sqrt()
}

struct Slopes {
    fm: f64,
    cont: f64,
}

/// dCm/dα at α = 0 in both limits, Cm = M_y/(q π R_b² D_b), α positive with
/// the flow v̂ = (cos α, 0, sin α) in body axes (x aft from the nose), so a
/// restoring moment is M_y < 0 for α > 0.
fn slopes(n_circ: usize) -> Slopes {
    let d = data();
    let body = stardust(&d);
    let panels = body.try_panels(N_ARC, N_LEN, n_circ).unwrap();
    let cg = V3::new(geo(&d, "cg_from_nose_m"), 0.0, 0.0);
    let (rb, db) = (body.max_radius, geo(&d, "overall_diameter_m"));
    let ql = PI * rb * rb * db;
    let fm_state = &d["states"][0];
    let c_state = &d["states"][1];
    let s = speed_ratio(fm_state);
    let tau = fm_state["t_wall_k"].as_f64().unwrap() / fm_state["t_inf_k"].as_f64().unwrap();
    let mach = c_state["mach"].as_f64().unwrap();
    let cm = |a: f64| {
        let v = V3::new(a.cos(), 0.0, a.sin());
        let l = try_limit_loads(&panels, &v, &cg, s, tau, mach, 1.4).unwrap();
        (l.moment_fm.y / ql, l.moment_cont.y / ql)
    };
    let (p, m) = (cm(DALPHA), cm(-DALPHA));
    Slopes { fm: (p.0 - m.0) / (2.0 * DALPHA), cont: (p.1 - m.1) / (2.0 * DALPHA) }
}

#[test]
fn c131_stardust_profile_matches_the_paper() {
    let d = data();
    let body = stardust(&d);
    let pts = body.try_profile(N_ARC).unwrap();
    let rmax = pts.iter().fold(0.0f64, |m, p| m.max(p.1));
    assert!((rmax - 0.4064).abs() < 1e-12);
    assert_eq!(pts[0], (0.0, 0.0));
    let last = pts[pts.len() - 1];
    assert!((last.1 - 0.2116).abs() < 1e-12);
    // Forebody cone slope tan 60°, afterbody slope −tan 30°.
    let cone = (pts[N_ARC + 1].1 - pts[N_ARC].1) / (pts[N_ARC + 1].0 - pts[N_ARC].0);
    assert!((cone - 60f64.to_radians().tan()).abs() < 1e-9);
    let aft = (last.1 - pts[pts.len() - 2].1) / (last.0 - pts[pts.len() - 2].0);
    assert!((aft + 30f64.to_radians().tan()).abs() < 1e-9);
    let cg = geo(&d, "cg_from_nose_m");
    assert!((cg / geo(&d, "overall_diameter_m") - 0.3675).abs() < 5e-5);
    println!("C131: Stardust profile length {:.4} m, max radius {rmax} m, cg {cg} m", last.0);
}

#[test]
fn c131_stardust_stability_flips_once() {
    let sl = slopes(N_CIRC);
    println!("C131: dCm/dα at α = 0: free molecular (Kn 12.8) {:+.4} /rad, Newtonian (Kn 0.001) {:+.4} /rad", sl.fm, sl.cont);
    // Acceptance 1.
    assert!(sl.fm > 0.0, "free molecular must be unstable");
    assert!(sl.cont < 0.0, "continuum must be stable");
    // Panel-count check: the slopes change by less than 1 % from 180 to 360
    // panels around.
    let fine = slopes(2 * N_CIRC);
    assert!(((fine.fm - sl.fm) / sl.fm).abs() < 0.01 && ((fine.cont - sl.cont) / sl.cont).abs() < 0.01);
    // Acceptance 2: one sign change over Kn 1e-4 .. 1e2 (50 points per decade).
    let kns: Vec<f64> = (0..=300).map(|i| 10f64.powf(-4.0 + i as f64 / 50.0)).collect();
    let slope_at = |w: f64| try_bridged(sl.cont, sl.fm, w).unwrap();
    let sine: Vec<f64> = kns.iter().map(|&k| slope_at(try_sine_squared_weight(k, 0.001, 10.0).unwrap())).collect();
    let flips = sine.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
    assert_eq!(flips, 1);
    assert!(sine[0] < 0.0 && sine[sine.len() - 1] > 0.0);
    // Acceptance 3 and 5: neutral Kn, reported only.
    let w_star = -sl.cont / (sl.fm - sl.cont);
    let neutral = |f: &dyn Fn(f64) -> f64| {
        let (mut lo, mut hi) = (1e-4f64, 1e2f64);
        for _ in 0..200 {
            let mid = (lo * hi).sqrt();
            if f(mid) < w_star { lo = mid } else { hi = mid }
        }
        (lo * hi).sqrt()
    };
    let kn_sine = neutral(&|k| try_sine_squared_weight(k, 0.001, 10.0).unwrap());
    // erf-log with WBM1998's universal ΔKn and its Stardust centre Knm =
    // 0.0756 (Table 2 p. 6, as recorded in data/vehicle.yaml bridge_kn_m note).
    let stardust_erf = Bridge { delta_kn: 6.2146, kn_m: 0.0756 };
    let kn_erf = neutral(&|k| bridge(k, &stardust_erf));
    let erf: Vec<f64> = kns.iter().map(|&k| slope_at(bridge(k, &stardust_erf))).collect();
    assert_eq!(erf.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count(), 1);
    println!("C131: neutral weight {w_star:.4}; neutral Kn: sine-squared {kn_sine:.4}, erf-log (Knm 0.0756) {kn_erf:.4}; paper text: approaches neutral at Kn 0.136 (report only)");
}

#[test]
fn c131_bridge_weights_compared() {
    // Starship force bridge (data/vehicle.yaml: ΔKn 6.2146, Knm 0.1805, analog)
    // against the sine-squared form, report only: the moment difference is
    // (w_sin − w_erf)(Cm_fm − Cm_cont) for any body.
    let ship = Bridge { delta_kn: 6.2146, kn_m: 0.1805 };
    let mut worst = (0.0f64, 0.0f64);
    for i in 0..=60 {
        let kn = 10f64.powf(-3.0 + i as f64 / 15.0);
        let ws = try_sine_squared_weight(kn, 0.001, 10.0).unwrap();
        let we = bridge(kn, &ship);
        if (ws - we).abs() > worst.1.abs() {
            worst = (kn, ws - we);
        }
        if i % 15 == 0 {
            println!("C131: Kn {kn:.0e}: sine-squared {ws:.4}, erf-log (Knm 0.1805) {we:.4}");
        }
    }
    println!("C131: largest weight difference {:+.4} at Kn {:.3} (Starship: 未計遮蔽，只報告)", worst.1, worst.0);
    // Both are 0 in the continuum limit region and approach 1 in free molecular.
    assert_eq!(try_sine_squared_weight(1e-4, 0.001, 10.0).unwrap(), 0.0);
    assert_eq!(try_sine_squared_weight(20.0, 0.001, 10.0).unwrap(), 1.0);
    // Midpoint of the sine-squared bridge at Kn 0.1 (the 【推導】 in
    // data/reference/c131/sources.yaml: a1 3/8, a2 1/8).
    assert!((try_sine_squared_weight(0.1, 0.001, 10.0).unwrap() - 0.5).abs() < 1e-12);
}

#[test]
fn c131_free_molecular_limit_checks() {
    // A flat plate of area A facing the flow (sin θ = 1) gets the closed-form
    // Cp of fm_panel; summed over a sphere, fm_panel integrates to a drag
    // coefficient that tends to 2 + (2√π/3)√τ / s at large s (【推導】: the
    // s → ∞ limit of the integral of fm_panel over the sphere), checked
    // within 1 % at s = 30, τ = 1. This checks the panel summation, not
    // fm_panel itself (C15 checks that).
    let d = data();
    let body = stardust(&d);
    let panels = body.try_panels(N_ARC, N_LEN, N_CIRC).unwrap();
    let v = V3::new(1.0, 0.0, 0.0);
    let l = try_limit_loads(&panels, &v, &V3::zeros(), 30.0, 1.0, 30.0, 1.4).unwrap();
    // Axisymmetric at α = 0: no side force, no pitching moment.
    assert!(l.force_fm.y.abs() < 1e-10 && l.force_fm.z.abs() < 1e-10 && l.moment_fm.y.abs() < 1e-10);
    assert!(l.force_fm.x > 0.0 && l.force_cont.x > 0.0);
    let sphere = unwrapped::sphere(1.0, 200, 200);
    let ls = try_limit_loads(&sphere, &v, &V3::zeros(), 30.0, 1.0, 30.0, 1.4).unwrap();
    let cd = ls.force_fm.x / PI;
    let limit = 2.0 + 2.0 * PI.sqrt() / 3.0 / 30.0;
    println!("C131: sphere free-molecular CD at s = 30, τ = 1: {cd:.5} (large-s form {limit:.5})");
    assert!((cd / limit - 1.0).abs() < 0.01);
}

#[test]
fn c131_illegal_inputs() {
    let d = data();
    let b = stardust(&d);
    assert!(matches!(SphereCone { base_radius: 0.5, ..b }.try_profile(8), Err(InputError::OutOfDomain(_))));
    assert!(matches!(SphereCone { fore_half_angle: 1.6, ..b }.try_profile(8), Err(InputError::OutOfDomain(_))));
    assert!(matches!(SphereCone { nose_radius: 0.0, ..b }.try_profile(8), Err(InputError::OutOfDomain(_))));
    assert!(matches!(b.try_profile(0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_sine_squared_weight(0.1, 10.0, 0.001), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_sine_squared_weight(-1.0, 0.001, 10.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_bridged(1.0, 2.0, 1.5), Err(InputError::OutOfDomain(_))));
    let p = b.try_panels(8, 2, 16).unwrap();
    assert!(matches!(try_limit_loads(&p, &V3::new(2.0, 0.0, 0.0), &V3::zeros(), 10.0, 1.0, 20.0, 1.4), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_limit_loads(&p, &V3::new(1.0, 0.0, 0.0), &V3::zeros(), 0.0, 1.0, 20.0, 1.4), Err(InputError::OutOfDomain(_))));
}
