//! C76 part 2 — swept-cylinder stagnation-line heating and the heat-flux
//! limit (spec §16.3 C76, decision record 0009 for C17).
//! Pass: (1) the Tauber TP-2914 eq. (41) constants in the code equal the
//! sourced values in vehicle.yaml; (2) the implementation equals eq. (41)
//! written out independently here (≤ 1e−12) over speed, density, radius and
//! sweep 0–75°; (3) at zero sweep, eq. (41) scaled to a sphere of the same
//! radius (× √2, equal velocity gradients as eq. (41) assumes) lies within
//! the ±25 % error band of decision 0009 of the Fay–Riddell (NASA CEA
//! equilibrium air) values in data/reports/stagnation_heating.json for every
//! case; (4) the heat-flux limit in entry.yaml equals ε σ T⁴ from the TPSX
//! RCG values (≤ 0.1 %); (5) decision 0009 exists and states the ±25 % band.

use starship_core::env::constants::STEFAN_BOLTZMANN;
use starship_core::env::us1976::at_geometric;
#[path = "../support/gates.rs"]
mod gates;
use starship_core::thermo::stagnation::{
    radiative_equilibrium_flux, tauber_swept_cylinder, TAUBER_SWEEP_FACTOR, TAUBER_SWEPT_CYL_C,
};

fn yaml(file: &str) -> serde_yaml::Value {
    let p = format!("{}/../data/{file}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn c76_tauber_constants_match_source() {
    let v = yaml("vehicle.yaml");
    let a = &v["aerothermo"];
    assert_eq!(a["tauber_swept_cylinder_c"]["status"].as_str(), Some("sourced"));
    assert_eq!(a["tauber_swept_cylinder_c"]["value"].as_f64(), Some(TAUBER_SWEPT_CYL_C));
    assert_eq!(a["tauber_sweep_factor"]["value"].as_f64(), Some(TAUBER_SWEEP_FACTOR));
}

#[test]
fn c76_implementation_equals_eq41() {
    let mut worst = 0.0f64;
    for &v in &[3000.0f64, 5000.0, 7400.0] {
        for &rho in &[1e-5f64, 1e-4, 1e-3] {
            for &r in &[1.0f64, 4.5] {
                for k in 0..=5 {
                    let lam = (15.0 * k as f64).to_radians();
                    let (h_inf, h_w) = (2.2e5, 1.2e6);
                    let f = 1.0 - 0.18 * lam.sin().powi(2);
                    let h_aw = h_inf + 0.5 * v * v * f;
                    let by_hand = 1.29e-4 * (rho / r).sqrt() * f * v.powi(3) * (1.0 - h_w / h_aw) * lam.cos();
                    let q = tauber_swept_cylinder(rho, v, r, lam, h_inf, h_w);
                    worst = worst.max(((q - by_hand) / by_hand).abs());
                }
            }
        }
    }
    println!("C76: eq. (41) implementation vs written-out formula, worst relative difference {worst:.1e}");
    gates::gate("C76.eq41_implementation", worst);
    assert!(worst <= 1e-12);
}

#[test]
fn c76_zero_sweep_within_decision_band_of_fay_riddell() {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("../../data/reports/stagnation_heating.json")).unwrap();
    let rn = json["nose_radius_m"].as_f64().unwrap();
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for c in json["cases"].as_array().unwrap() {
        let z = c["altitude_m"].as_f64().unwrap();
        let v = c["velocity_m_s"].as_f64().unwrap();
        let h_s = c["h_stag_J_kg"].as_f64().unwrap();
        let h_w = c["h_wall_J_kg"].as_f64().unwrap();
        let rho = at_geometric(z).unwrap().density;
        let h_inf = h_s - 0.5 * v * v;
        let q_sphere = std::f64::consts::SQRT_2 * tauber_swept_cylinder(rho, v, rn, 0.0, h_inf, h_w);
        let ratio = q_sphere / c["q_fay_riddell_W_m2"].as_f64().unwrap();
        lo = lo.min(ratio);
        hi = hi.max(ratio);
    }
    println!("C76: eq. (41) × √2 / Fay–Riddell = {lo:.3} … {hi:.3} (decision 0009 band 0.75 … 1.25)");
    assert!(lo >= 0.75 && hi <= 1.25);
}

#[test]
fn c76_heat_flux_limit_is_radiative_equilibrium() {
    let e = yaml("entry.yaml");
    let l = &e["limits"];
    let eps = l["tile_emissivity"]["value"].as_f64().unwrap();
    let t = l["tile_temperature_limit"]["value"].as_f64().unwrap();
    let q = l["heat_flux_tps"]["value"].as_f64().unwrap();
    let q_rad = radiative_equilibrium_flux(eps, t);
    assert!((eps * STEFAN_BOLTZMANN * t.powi(4) - q_rad).abs() < 1e-9 * q_rad);
    println!("C76: heat-flux limit {q:.0} W/m² vs eps sigma T^4 = {q_rad:.0} W/m²");
    assert!(((q - q_rad) / q_rad).abs() <= 1e-3);
    assert_eq!(l["tile_emissivity"]["status"].as_str(), Some("analog"));
    assert_eq!(l["tile_temperature_limit"]["status"].as_str(), Some("analog"));
}

#[test]
fn c76_decision_record_exists() {
    let p = format!("{}/../docs/decisions/0009-entry-heating-model.md", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(p).expect("decision 0009 missing");
    assert!(text.contains("±25 %"));
    assert!(text.contains("TP-2914"));
}
