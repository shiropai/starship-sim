//! C57 — Nozzle with γ from the C23 combustion table (spec §15.4).
//! Pass: with γ taken from the C23 table (NASA CEA γ_s) the nozzle solution
//! satisfies the analytic area–Mach relation to ≤ 1e−6, every γ in the Rust
//! table equals the C23 file exactly, and γ's source field points to C23
//! (no swept values). Area ratio 34.34: vehicle.yaml raptor.family (S3).
//! C129 (independent reference, spec §16.9): the area–Mach check above uses the
//! closed form the solver inverts. Here the exit Mach number found with each
//! table γ is also checked against the quasi-1-D conservation-law integral
//! ln(A/A*) = ∫₁^M (m² − 1)/(m (1 + (γ−1)m²/2)) dm (derivation in
//! C24_nozzle_area_mach.rs, [推導]) to ≤ 1e−9 relative in ε, set before
//! running; an exit Mach found with a broken γ (γ − 1 halved) must fail it.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{area_ratio, mach_from_area_ratio};
#[path = "C24_nozzle_area_mach.rs"]
#[allow(dead_code)]
mod c24;
use starship_core::raptor::chamber_gamma::{GAMMA_SOURCE, GAMMA_S, OF, PC_BAR};
use starship_core::raptor::nozzle::chamber_gamma;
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

#[test]
fn c57_exit_mach_matches_conservation_law_integral() {
    let mut worst = 0.0f64;
    let mut worst_broken = f64::INFINITY;
    for row in GAMMA_S.iter() {
        for &g in row.iter() {
            let m = mach_from_area_ratio(EPS, g, true);
            worst = worst.max((c24::ln_area_ratio_ode(m, g, 4000).exp() / EPS - 1.0).abs());
            // Broken: solve with a wrong γ (γ − 1 halved), then judge with the table γ.
            let mb = mach_from_area_ratio(EPS, 1.0 + 0.5 * (g - 1.0), true);
            worst_broken = worst_broken.min((c24::ln_area_ratio_ode(mb, g, 4000).exp() / EPS - 1.0).abs());
        }
    }
    println!("C57/C129: exit Mach with table γ vs conservation-law integral: worst rel {worst:.2e}; broken γ, smallest error {worst_broken:.2e}");
    assert!(worst <= 1e-9);
    assert!(worst_broken > 1e-9, "the check would not catch a wrong γ");
}
