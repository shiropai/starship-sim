//! C26 — Method validation at an independent published operating point
//! (spec §13.3; definition chosen by the user on 2026-12-01, option 1).
//! Pass: with the 2019 booster engine's published chamber pressure and throat
//! (FAA Draft PEA Appendix G, source FAA_APPG), the model's predicted total
//! mass flow is within ±3 % of the flow the same report implies
//! (13.89 lb/s film = 1.2 % of total → 525.03 kg/s).
//!
//! Why not Raptor 2's 230 tf: Raptor 2's chamber pressure and throat are not
//! public, so the only way to hit 230 tf would be to back-solve Pc from 230 tf
//! itself — circular, not a validation.
//!
//! Inputs, all from data/vehicle.yaml: Pc 2019, throat radius 2019, c* efficiency
//! 2019 (FAA_APPG); O/F 3.60 (the report's own engine O/F, p.1 §2.0, equal to
//! the S3 family value). The ideal c* comes from the NASA CEA table (C25
//! tools). No value is calibrated: the Raptor 3 calibrated Pc is not involved.
//!
//! Report-only (supervisor review 1, P2-1; docs/decisions/0006): the report's
//! Pc is the injector-face stagnation pressure, while the model uses Pc as the
//! nozzle-inlet stagnation pressure (infinite contraction ratio). The test
//! prints the Rayleigh total-pressure loss for a range of contraction ratios
//! (Raptor's is not public); not a gate. The report's 349.6 s Isp is used to
//! derive the CF efficiency (review 3 R3-1), so it is no longer compared here
//! (review S2-1); that derivation is checked in C47. The gate (ṁ) does not
//! depend on CF, so C26 stays an independent hold-out.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::mach_from_area_ratio;
use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{thrust_chamber, L1Params};
use starship_core::raptor::nozzle::chamber_gamma;

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

fn sourced(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    assert_eq!(v["status"].as_str(), Some("sourced"), "{path} must be sourced");
    v["value"].as_f64().unwrap()
}

fn design(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().unwrap()
}

#[test]
fn c26_2019_operating_point_mass_flow() {
    let doc = vehicle();
    let pc = sourced(&doc, "raptor.family.chamber_pressure_2019");
    let r = sourced(&doc, "raptor.family.throat_radius_2019");
    let flow_ref = sourced(&doc, "raptor.family.total_flow_2019");
    // Turbomachinery fields do not enter ṁ = Pc·A*/(η c*); they are now
    // unverified (C73), so C26 does not read them at all (NaN = unused).
    let l1 = |_k: &str| f64::NAN;
    // Only the thrust-chamber relations are used (ṁ = Pc·A*/(η c*)); the
    // turbomachinery design values below do not affect ṁ.
    let p = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: sourced(&doc, "raptor.family.nozzle_area_ratio_booster"),
        chamber_pressure: pc,
        mixture_ratio: sourced(&doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: sourced(&doc, "raptor.family.cstar_efficiency_2019"),
        cf_efficiency: design(&doc, "raptor.raptor3.l1.cf_efficiency"),
        film_fraction: sourced(&doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l1("opb_mixture_ratio"),
        fpb_mixture_ratio: l1("fpb_mixture_ratio"),
        eta_pump_ox: l1("eta_pump_ox"),
        eta_pump_fuel: l1("eta_pump_fuel"),
        eta_turbine_ox: l1("eta_turbine_ox"),
        eta_turbine_fuel: l1("eta_turbine_fuel"),
        k_main_injector: l1("k_main_injector"),
        k_preburner_injector: l1("k_preburner_injector"),
        k_cooling_jacket: l1("k_cooling_jacket"),
        pump_inlet_ox: l1("pump_inlet_ox"),
        pump_inlet_fuel: l1("pump_inlet_fuel"),
    };
    let (mdot, cstar, _, _, thrust_sl) = thrust_chamber(&p, P0).unwrap();
    let rel = (mdot - flow_ref) / flow_ref;
    println!(
        "C26: Pc {:.1} bar, A* {:.5} m², c*_eff {:.1} m/s → ṁ {:.1} kg/s vs FAA-implied {:.1} kg/s ({:+.2} %); F_sl {:.0} kN (not a gate)",
        pc / 1e5,
        p.throat_area,
        cstar,
        mdot,
        flow_ref,
        100.0 * rel,
        thrust_sl / 1e3
    );
    assert!(rel.abs() <= 0.03, "mass flow off by {:.2} %", 100.0 * rel);

    // ---- Report-only (P2-1) ----
    // (a) Injector-face vs nozzle-inlet stagnation pressure. Heat addition in
    // a constant-area chamber from M≈0 at the injector face to M1 at the
    // nozzle inlet (Rayleigh flow): momentum gives p_inj = p1(1 + γM1²), and
    // p01 = p1(1 + (γ−1)/2·M1²)^(γ/(γ−1)); M1 is the subsonic Mach number for
    // A_chamber/A* = CR. ṁ scales with p01 (c* changes negligibly).
    let gamma = chamber_gamma(p.mixture_ratio, pc / 1e5).unwrap();
    let mut row = String::new();
    for cr in [2.0, 2.5, 3.0, 4.0, 5.0] {
        let m1 = mach_from_area_ratio(cr, gamma, false);
        let ratio = (1.0 + 0.5 * (gamma - 1.0) * m1 * m1).powf(gamma / (gamma - 1.0)) / (1.0 + gamma * m1 * m1);
        row += &format!(" CR {cr}: p01/p_inj {ratio:.4} → ṁ {:+.2} %;", 100.0 * ((mdot * ratio - flow_ref) / flow_ref));
    }
    println!("C26 report-only: chamber γ {gamma:.4}; Rayleigh loss if Pc is the injector-face pressure (contraction ratio CR not public):{row}");
}
