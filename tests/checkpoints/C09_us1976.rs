//! C09 — Standard atmosphere sampling (spec §13.3).
//! Pass: T, P, ρ within 0.1 % of the official U.S. Standard Atmosphere 1976
//! Table I at every reference row (data/reference/us1976_table1.yaml).

use starship_core::env::us1976::{at_geometric, m0};
#[path = "../support/gates.rs"]
mod gates;

fn parse_rows() -> Vec<(f64, f64, f64, f64, String)> {
    let text = include_str!("../../data/reference/us1976_table1.yaml");
    let mut rows = Vec::new();
    for line in text.lines().filter(|l| l.trim_start().starts_with("- { z:")) {
        let get = |key: &str| -> String {
            let start = line.find(&format!("{key}:")).unwrap() + key.len() + 1;
            let rest = &line[start..];
            let end = rest.find(',').unwrap_or(rest.len());
            rest[..end].trim().trim_end_matches('}').trim().trim_matches('"').to_string()
        };
        rows.push((
            get("z").parse().unwrap(),
            get("t").parse().unwrap(),
            get("p_mb").parse::<f64>().unwrap() * 100.0,
            get("rho").parse().unwrap(),
            get("page"),
        ));
    }
    rows
}

#[test]
fn c09_mean_molecular_weight() {
    // Table 3 composition must reproduce the standard's M₀ = 28.9644 kg/kmol.
    let m = m0();
    println!("C09: M0 from Table 3 = {m:.6} kg/kmol");
    assert!((m - 28.9644).abs() < 5e-5);
}

#[test]
fn c09_matches_official_table() {
    let rows = parse_rows();
    assert!(rows.len() >= 15, "reference file not parsed");
    let mut worst = (0.0f64, 0.0, "");
    for (z, t, p, rho, page) in &rows {
        let a = at_geometric(*z).expect("in range");
        for (name, sim, refv) in [("T", a.temperature, *t), ("P", a.pressure, *p), ("rho", a.density, *rho)] {
            let rel = ((sim - refv) / refv).abs();
            println!("C09: z = {z:>6} m {name:>3}: sim {sim:.6e}, table {refv:.6e} (p. {page}), rel {rel:.2e}");
            if rel > worst.0 {
                worst = (rel, *z, name);
            }
            assert!(rel < 1e-3, "{name} at {z} m off by {rel}");
        }
    }
    println!("C09: worst relative error {:.2e} ({} at {} m)", worst.0, worst.2, worst.1);
    gates::gate("C09.worst_rel_error", worst.0);
}

#[test]
fn c09_out_of_range_is_none() {
    assert!(at_geometric(86_001.0).is_none());
    assert!(at_geometric(-5_001.0).is_none());
}
