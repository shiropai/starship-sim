//! C57 — Nozzle with γ from the C23 combustion table (spec §15.4).
//! Pass: with γ taken from the C23 table (NASA CEA γ_s) the nozzle solution
//! satisfies the analytic area–Mach relation to ≤ 1e−6, every γ in the Rust
//! table equals the C23 file exactly, and γ's source field points to C23
//! (no swept values). Area ratio 34.34: vehicle.yaml raptor.family (S3).

use starship_core::raptor::chamber_gamma::{GAMMA_SOURCE, GAMMA_S, OF, PC_BAR};
use starship_core::raptor::nozzle::{area_ratio, chamber_gamma, mach_from_area_ratio};
#[path = "../support/gates.rs"]
mod gates;

const EPS: f64 = 34.34;

#[test]
fn c57_gamma_source_points_to_c23() {
    assert!(GAMMA_SOURCE.starts_with("C23:"));
    assert!(GAMMA_SOURCE.contains("data/combustion/ch4_lox_chamber.json"));
}

#[test]
fn c57_table_equals_c23_file() {
    let json: serde_json::Value = serde_json::from_str(include_str!("../../data/combustion/ch4_lox_chamber.json")).unwrap();
    let rows = json["rows"].as_array().unwrap();
    assert_eq!(rows.len(), OF.len() * PC_BAR.len());
    for r in rows {
        let of = r["of"].as_f64().unwrap();
        let pc = r["pc_bar"].as_f64().unwrap();
        let g = r["cea"]["gamma_s"].as_f64().unwrap();
        let i = OF.iter().position(|&x| x == of).unwrap();
        let j = PC_BAR.iter().position(|&x| x == pc).unwrap();
        assert_eq!(GAMMA_S[i][j], g, "γ at O/F {of}, {pc} bar");
        assert_eq!(chamber_gamma(of, pc), Some(g));
    }
}

#[test]
fn c57_nozzle_with_table_gamma_matches_analytic() {
    let mut worst = 0.0f64;
    for (i, &of) in OF.iter().enumerate() {
        for (j, &pc) in PC_BAR.iter().enumerate() {
            let g = GAMMA_S[i][j];
            let m = mach_from_area_ratio(EPS, g, true);
            worst = worst.max(((area_ratio(m, g) - EPS) / EPS).abs());
            if of == 3.6 && pc == 253.0 {
                println!("C57: O/F 3.6, 253 bar: γ_s = {g:.5} ({GAMMA_SOURCE}) → M_e = {m:.5} at ε = {EPS}");
            }
        }
    }
    println!("C57: worst |A/A*(M_e) − ε|/ε over {} table points = {worst:.2e}", OF.len() * PC_BAR.len());
    gates::gate("C57.area_ratio_worst_rel", worst);
    assert!(worst <= 1e-6);
    assert!(chamber_gamma(5.0, 253.0).is_none(), "outside the table must not extrapolate");
}
