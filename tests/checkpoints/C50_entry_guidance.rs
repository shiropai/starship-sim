//! C50 — Ship entry guidance: nominal and Monte Carlo (spec §13.6).
//! Pass: with closed-loop bank-angle guidance (re-solved every 2 s), the Ship
//! reaches the flip altitude within `limits.flip_miss` of the target range,
//! and peak stagnation heat flux (Sutton–Graves, C17) and peak dynamic
//! pressure stay below their limits — in the nominal case and in every
//! Monte Carlo run (entry flight-path angle, speed, density and aero
//! dispersions). All settings are design values in data/entry.yaml, fixed
//! before the runs; aero coefficients come from the modified-Newtonian panel
//! model (C14) of a cylinder with the sourced Ship length and diameter.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use nalgebra::Vector3;
use starship_core::aero::newtonian::{cylinder, force_over_q};
use starship_core::determinism::SplitMix64;
use starship_core::gnc::entry::{guidance, loads, step, EntryModel, EntryState};

fn yaml(p: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(d: &serde_yaml::Value, a: &str, b: &str) -> f64 {
    d[a][b]["value"].as_f64().or(d[a][b]["placeholder"].as_f64()).unwrap_or_else(|| panic!("{a}.{b}"))
}

/// CL, CD at angle of attack α from the panel model (reference area = sref).
fn aero(len: f64, dia: f64, alpha_deg: f64, sref: f64) -> (f64, f64) {
    let panels = cylinder(0.5 * dia, len, 60, 72);
    let a = alpha_deg.to_radians();
    // Body axis +x; flow at α in the x–z plane, coming from −x/+z towards the belly (−z side faces flow).
    let v = Vector3::new(a.cos(), 0.0, a.sin());
    let (f, _) = force_over_q(&panels, &v, 20.0, 1.4);
    let drag = f.dot(&v);
    let lift_dir = Vector3::new(-a.sin(), 0.0, a.cos());
    (f.dot(&lift_dir) / sref, drag / sref)
}

struct Run {
    miss: f64,
    q_max: f64,
    heat_max: f64,
}

fn fly(e: &serde_yaml::Value, nominal: &EntryModel, truth: &EntryModel, s0: EntryState) -> Run {
    let target = val(e, "entry", "target_range");
    let h_flip = val(e, "entry", "flip_altitude");
    let mut s = s0;
    let (mut q_max, mut heat_max) = (0.0f64, 0.0f64);
    let mut sigma = guidance(&s, nominal, target, h_flip);
    let dt = 0.1;
    let mut t = 0.0;
    loop {
        if (t / 2.0f64).fract() < 1e-9 || (t / 2.0f64).fract() > 1.0 - 1e-9 {
            sigma = guidance(&s, nominal, target, h_flip);
        }
        let n = step(&s, sigma, truth, dt);
        let (heat, q) = loads(&n, truth);
        heat_max = heat_max.max(heat);
        q_max = q_max.max(q);
        if n.h <= h_flip {
            let f = (s.h - h_flip) / (s.h - n.h);
            let range = s.range + f * (n.range - s.range);
            return Run { miss: range - target, q_max, heat_max };
        }
        s = n;
        t = ((t + dt) * 10.0).round() / 10.0;
        assert!(t < 5000.0, "entry did not finish");
    }
}

#[test]
fn c50_nominal_and_monte_carlo() {
    let e = yaml("entry.yaml");
    let v = yaml("vehicle.yaml");
    let len = v["ship"]["height_block2"]["value"].as_f64().or(v["ship"]["height_block2"]["placeholder"].as_f64()).unwrap();
    let dia = v["ship"]["diameter"]["value"].as_f64().or(v["ship"]["diameter"]["placeholder"].as_f64()).unwrap();
    let sref = val(&e, "vehicle", "reference_area");
    assert!((sref - len * dia).abs() < 0.5, "reference area must be length × diameter");
    let (cl, cd) = aero(len, dia, val(&e, "vehicle", "angle_of_attack"), sref);
    println!("C50: panel aero at α {}°: CL {cl:.3}, CD {cd:.3}, L/D {:.3}", val(&e, "vehicle", "angle_of_attack"), cl / cd);
    let model = EntryModel {
        mass: val(&e, "vehicle", "entry_mass"),
        sref,
        cl,
        cd,
        nose_radius: val(&e, "vehicle", "nose_radius"),
        wall_enthalpy: val(&e, "vehicle", "wall_enthalpy"),
        density_scale: 1.0,
        aero_scale_l: 1.0,
        aero_scale_d: 1.0,
    };
    let s0 = EntryState {
        h: val(&e, "entry", "interface_altitude"),
        range: 0.0,
        v: val(&e, "entry", "interface_speed"),
        gamma: val(&e, "entry", "interface_fpa").to_radians(),
    };
    let (miss_lim, heat_lim, q_lim) = (val(&e, "limits", "flip_miss"), val(&e, "limits", "heat_flux"), val(&e, "limits", "dynamic_pressure"));

    let nom = fly(&e, &model, &model, s0);
    println!("C50: nominal: flip miss {:.1} m, peak heat {:.0} kW/m², peak q {:.1} kPa", nom.miss, nom.heat_max / 1e3, nom.q_max / 1e3);
    assert!(nom.miss.abs() <= miss_lim && nom.heat_max <= heat_lim && nom.q_max <= q_lim);

    let runs = val(&e, "monte_carlo", "runs") as usize;
    let mut rng = SplitMix64(50);
    let (mut worst_miss, mut worst_heat, mut worst_q) = (0.0f64, 0.0f64, 0.0f64);
    let mut fails = 0;
    for _ in 0..runs {
        let mut truth = model;
        truth.density_scale = 1.0 + val(&e, "monte_carlo", "density_scale") * rng.next_signed();
        truth.aero_scale_l = 1.0 + val(&e, "monte_carlo", "aero_scale") * rng.next_signed();
        truth.aero_scale_d = 1.0 + val(&e, "monte_carlo", "aero_scale") * rng.next_signed();
        let mut s = s0;
        s.gamma += val(&e, "monte_carlo", "sigma_fpa").to_radians() * rng.gaussian();
        s.v += val(&e, "monte_carlo", "sigma_speed") * rng.gaussian();
        let r = fly(&e, &model, &truth, s);
        worst_miss = worst_miss.max(r.miss.abs());
        worst_heat = worst_heat.max(r.heat_max);
        worst_q = worst_q.max(r.q_max);
        if r.miss.abs() > miss_lim || r.heat_max > heat_lim || r.q_max > q_lim {
            fails += 1;
        }
    }
    println!(
        "C50: Monte Carlo {runs} runs: failures {fails}; worst flip miss {worst_miss:.0} m (limit {miss_lim}), worst heat {:.0} kW/m² (limit {:.0}), worst q {:.1} kPa (limit {:.1})",
        worst_heat / 1e3,
        heat_lim / 1e3,
        worst_q / 1e3,
        q_lim / 1e3
    );
    assert_eq!(fails, 0);
}
