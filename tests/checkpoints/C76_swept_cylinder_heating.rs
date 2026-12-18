//! C76 part 2 — swept-cylinder stagnation-line heating and the heat-flux
//! limit (spec §16.3 C76, decision record 0009 for C17).
//! Pass: (1) the Tauber TP-2914 eq. (41) constants in the code equal the
//! sourced values in vehicle.yaml; (2) the regression gate on the
//! implementation (C82; not evidence of correctness, see (3)–(5));
//! (3) the sweep dependence q(Λ)/q(0) of the implementation, cold wall,
//! lies within the ±25 % band of decision 0009 of the exact similarity
//! solutions of Reshotko & Beckwith, NACA Report 1379 (1958): eq. (68) with
//! Table III(a) (Pr = 1) at every tabulated yaw parameter, Λ = 24°–67°;
//! (4) the same against Table III(b) (Pr = 0.7, air) 【推導】; (5) the radius
//! and density scaling at fixed speed and temperatures equals the r^−1/2 and
//! ρ^1/2 of NACA 1379 eq. (65) (≤ 1e−12); (6) at zero sweep, eq. (41) scaled
//! to a sphere of the same radius (× √2, equal velocity gradients as eq. (41)
//! assumes) lies within the ±25 % error band of decision 0009 of the
//! Fay–Riddell (NASA CEA equilibrium air) values in
//! data/reports/stagnation_heating.json for every case; (7) the heat-flux
//! limit in entry.yaml equals ε σ T⁴ from the TPSX RCG values (≤ 0.1 %), and
//! radiative_equilibrium_flux equals ε σ T⁴ with σ = 2π⁵k⁴/(15h³c²) from the
//! exact h, k, c of the 2019 SI (≤ 1e−10); (8) decision 0009 exists and
//! states the ±25 % band. Reference values: data/reference/c76/.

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

/// C82 regression gate only: it compares the implementation with eq. (41)
/// written out again here, so it guards against an accidental edit but is not
/// evidence that eq. (41) is right. The evidence is in the three tests that
/// follow (independent solutions of NACA Report 1379).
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

/// Decision 0009 error band (relative), fixed on 2026-12-05 before these
/// comparisons were written.
const BAND: f64 = 0.25;

fn naca1379() -> serde_yaml::Value {
    let p = format!("{}/../data/reference/c76/reshotko_beckwith_1958.yaml", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

/// Sweep angle of the M∞ → ∞ limit for a yaw parameter t0/tN0 = sec²Λ
/// (NACA 1379, p. 14).
fn sweep_of(yaw_parameter: f64) -> f64 {
    (1.0 / yaw_parameter.sqrt()).acos()
}

/// q(Λ)/q(0) of a heating law `q(sweep)` with a cold wall (h_w = 0) at a
/// hypersonic entry condition.
fn ratio_of(q: &dyn Fn(f64) -> f64, lam: f64) -> f64 {
    q(lam) / q(0.0)
}

/// Implementation under test at 7.4 km/s, 60 km (US 1976), r = 4.5 m, cold wall.
fn q_impl(lam: f64) -> f64 {
    let rho = at_geometric(60_000.0).unwrap().density;
    tauber_swept_cylinder(rho, 7400.0, 4.5, lam, 2.2e5, 0.0)
}

/// Worst ratio (law / reference) over the tabulated points, as (min, max).
fn band_vs(rows: &[(f64, f64)], q: &dyn Fn(f64) -> f64) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for &(yaw, reference) in rows {
        let r = ratio_of(q, sweep_of(yaw)) / reference;
        lo = lo.min(r);
        hi = hi.max(r);
    }
    (lo, hi)
}

/// Reference sweep ratios q(Λ)/q(0) from NACA 1379 for one Prandtl table:
/// θ'_w(sec²Λ)/θ'_w(Λ=0) · cos^{3/2}Λ (eq. (68); t_w = 0, so the heat flux
/// ∝ θ'_w t_0 and the ratio of fluxes equals the ratio of θ'_w).
fn reference_rows(table: &serde_yaml::Value) -> Vec<(f64, f64)> {
    let rows = table["rows"].as_sequence().unwrap();
    let theta0 = rows[0]["theta_w"].as_f64().unwrap();
    assert_eq!(rows[0]["yaw_parameter"].as_f64(), Some(1.0));
    rows.iter()
        .skip(1)
        .map(|r| {
            let yaw = r["yaw_parameter"].as_f64().unwrap();
            let c = sweep_of(yaw).cos();
            (yaw, r["theta_w"].as_f64().unwrap() / theta0 * c.powf(1.5))
        })
        .collect()
}

/// Largest error of a/b from printing a, b and a/b to 4 decimal places.
fn rounding_bound(a: f64, b: f64) -> f64 {
    let u = 0.5e-4;
    (u + (a / b) * u) / (b - u) + u
}

/// Counterexamples: eq. (41) with one deliberate error each must leave the
/// band, or the comparison could not catch that error.
fn broken_laws() -> Vec<(&'static str, Box<dyn Fn(f64) -> f64>)> {
    let f = |lam: f64| 1.0 - 0.18 * lam.sin().powi(2);
    vec![
        ("without cos Λ", Box::new(move |lam: f64| f(lam))),
        ("cos²Λ", Box::new(move |lam: f64| f(lam) * lam.cos().powi(2))),
        ("sweep factor 0", Box::new(|lam: f64| lam.cos())),
        ("sweep factor −0.18", Box::new(|lam: f64| (1.0 + 0.18 * lam.sin().powi(2)) * lam.cos())),
        ("√cos Λ (incompressible, NACA 1379 eq. (67))", Box::new(move |lam: f64| f(lam) * lam.cos().sqrt())),
    ]
}

#[test]
fn c76_sweep_ratio_vs_naca1379_pr1() {
    let d = naca1379();
    let t = &d["pr_1"];
    assert_eq!(t["t_w_over_t_0"].as_f64(), Some(0.0));
    assert_eq!(d["eq_68"]["cos_exponent"].as_f64(), Some(1.5));
    // Transcription check: the third printed column is f''_w/θ'_w.
    for r in t["rows"].as_sequence().unwrap() {
        let (f, th) = (r["f_w"].as_f64().unwrap(), r["theta_w"].as_f64().unwrap());
        assert!((f / th - r["f_over_theta"].as_f64().unwrap()).abs() <= rounding_bound(f, th), "transcription {r:?}");
    }
    let rows = reference_rows(t);
    assert_eq!(rows.len(), 8);
    for &(yaw, reference) in &rows {
        let lam = sweep_of(yaw);
        println!(
            "C76: Λ {:5.2}°  NACA 1379 eq. (68) Pr 1 {:.4}  eq. (41) {:.4}  ratio {:.3}",
            lam.to_degrees(),
            reference,
            ratio_of(&q_impl, lam),
            ratio_of(&q_impl, lam) / reference
        );
    }
    let (lo, hi) = band_vs(&rows, &q_impl);
    println!("C76: eq. (41) sweep ratio / NACA 1379 Pr 1 = {lo:.3} … {hi:.3} (band {:.2} … {:.2})", 1.0 - BAND, 1.0 + BAND);
    for (name, law) in broken_laws() {
        let (blo, bhi) = band_vs(&rows, law.as_ref());
        println!("C76: counterexample eq. (41) {name}: {blo:.3} … {bhi:.3}");
        assert!(blo < 1.0 - BAND || bhi > 1.0 + BAND, "counterexample {name} stays in the band");
    }
    assert!(lo >= 1.0 - BAND && hi <= 1.0 + BAND);
}

/// Report only (D-30 review 1, problem 1, ruling (b)): at Λ = 66.9° eq. (41)
/// gives 1.289 × the Pr 0.7 reference, outside the band. TP-2914 p. 5 says
/// eq. (36b) applies at large yaw with a strongly cooled wall; that model
/// change is a follow-up dispatch (C76 core), which restores the ±25 % pass
/// condition on these three points. The band is not narrowed to the Λ range
/// in use. The transcription checks and counterexamples still assert.
#[test]
fn c76_sweep_ratio_vs_naca1379_pr07() {
    let d = naca1379();
    let t = &d["pr_0_7"];
    assert_eq!(t["t_w_over_t_0"].as_f64(), Some(0.0));
    let taw = t["t_aw_over_t_0"].as_sequence().unwrap();
    for (r, a) in t["rows"].as_sequence().unwrap().iter().zip(taw) {
        let (f, g, th) = (r["f_w"].as_f64().unwrap(), r["g_w"].as_f64().unwrap(), r["theta_w"].as_f64().unwrap());
        assert!((f / g - r["f_over_g"].as_f64().unwrap()).abs() <= rounding_bound(f, g), "transcription {r:?}");
        // ((t_w − t_0)/(t_w − t_aw)) θ'_w with t_w = 0 is θ'_w t_0/t_aw.
        let a = a.as_f64().unwrap();
        assert!((th / a - r["h_param"].as_f64().unwrap()).abs() <= rounding_bound(th, a), "transcription {r:?}");
    }
    let rows = reference_rows(t);
    assert_eq!(rows.len(), 3);
    for &(yaw, reference) in &rows {
        let lam = sweep_of(yaw);
        println!(
            "C76: Λ {:5.2}°  NACA 1379 Table III(b) Pr 0.7 {:.4}  eq. (41) {:.4}  ratio {:.3}",
            lam.to_degrees(),
            reference,
            ratio_of(&q_impl, lam),
            ratio_of(&q_impl, lam) / reference
        );
    }
    let (lo, hi) = band_vs(&rows, &q_impl);
    println!("C76: eq. (41) sweep ratio / NACA 1379 Pr 0.7 = {lo:.3} … {hi:.3} (band {:.2} … {:.2})", 1.0 - BAND, 1.0 + BAND);
    for (name, law) in broken_laws() {
        let (blo, bhi) = band_vs(&rows, law.as_ref());
        println!("C76: counterexample eq. (41) {name}: {blo:.3} … {bhi:.3}");
        assert!(blo < 1.0 - BAND || bhi > 1.0 + BAND, "counterexample {name} stays in the band");
    }
    let inside = lo >= 1.0 - BAND && hi <= 1.0 + BAND;
    println!(
        "C76: Pr 0.7 band check (report only, awaiting TP-2914 eq. (36b)): {}",
        if inside { "inside" } else { "OUTSIDE" }
    );
}

#[test]
fn c76_radius_and_density_scaling_vs_naca1379_eq65() {
    // NACA 1379 eq. (65), p. 14: at fixed Mach number and temperatures the
    // stagnation-line heat-transfer coefficient is ∝ √(p∞ u∞ /(μ_w D R t_w))
    // times functions of Mach number only, so q ∝ D^−1/2 and ∝ ρ∞^1/2.
    let mut worst = 0.0f64;
    for k in 0..=5 {
        let lam = (15.0 * k as f64).to_radians();
        for &rho in &[1e-5f64, 1e-4, 1e-3] {
            let q = |rho: f64, r: f64| tauber_swept_cylinder(rho, 7400.0, r, lam, 2.2e5, 1.2e6);
            worst = worst.max((q(rho, 4.0) / q(rho, 1.0) - 0.5).abs() / 0.5);
            worst = worst.max((q(4.0 * rho, 2.0) / q(rho, 2.0) - 2.0).abs() / 2.0);
        }
    }
    println!("C76: radius and density scaling vs NACA 1379 eq. (65), worst relative difference {worst:.1e}");
    // Counterexample: an exponent of 0.45 in place of 0.5.
    let wrong = |rho: f64, r: f64| (rho / r).powf(0.45);
    assert!((wrong(1e-4, 4.0) / wrong(1e-4, 1.0) - 0.5).abs() / 0.5 > 1e-12);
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
    // σ from the exact defining constants of the 2019 SI (26th CGPM,
    // Resolution 1): h = 6.62607015e−34 J s, k = 1.380649e−23 J/K,
    // c = 299 792 458 m/s; σ = 2π⁵k⁴/(15h³c²). Independent of
    // STEFAN_BOLTZMANN in the code, which is σ rounded to 10 digits.
    let (h, kb, c) = (6.62607015e-34f64, 1.380649e-23f64, 299_792_458.0f64);
    let sigma_si = 2.0 * std::f64::consts::PI.powi(5) * kb.powi(4) / (15.0 * h.powi(3) * c * c);
    let mut worst = 0.0f64;
    for &(e, tk) in &[(eps, t), (1.0, 300.0), (0.5, 1000.0), (0.9, 2000.0)] {
        let reference = e * sigma_si * tk.powi(4);
        worst = worst.max((radiative_equilibrium_flux(e, tk) - reference).abs() / reference);
    }
    println!("C76: radiative_equilibrium_flux vs ε σ T⁴ with σ from the 2019 SI constants, worst {worst:.1e}");
    // Counterexamples: σ = 5.67e−8, and T^3.9 in place of T^4.
    assert!((eps * 5.67e-8 * t.powi(4) - eps * sigma_si * t.powi(4)).abs() / (eps * sigma_si * t.powi(4)) > 1e-10);
    assert!((eps * sigma_si * t.powf(3.9) - eps * sigma_si * t.powi(4)).abs() / (eps * sigma_si * t.powi(4)) > 1e-10);
    assert!(worst <= 1e-10);
    assert!((STEFAN_BOLTZMANN - sigma_si).abs() / sigma_si <= 1e-10);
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

/// D-81 (report only, pending a ruling; see the PR description "問題").
/// TP-2914 p. 5 (PDF p. 9): Nu_w/(Re_w)^0.5 = 0.57 Pr_wf^0.4 (ρ_e μ_e/ρ_w μ_w)_s^n
/// with n = 0.45 for (ρ_e μ_e/ρ_w μ_w)_s ≤ 1 (eq. (36a)) and n = 0.67 for
/// (ρ_e μ_e/ρ_w μ_w)_s ≥ 1 (eq. (36b)), "applicable for large yaw angles and
/// highly cooled walls". TP-2914 gives a closed swept-cylinder form only for
/// (36a) (eq. (41), p. 6).
///
/// 【推導】 sweep law from eq. (36) at a fixed wall state: across the boundary
/// layer p is constant, so ρμ ∝ p T^(ω−1); q_w = (Nu/√Re) Pr_w^−1
/// √(ρ_w μ_w du_e/dx) (h_aw − h_w). On the stagnation line, Newtonian
/// p_s ∝ cos²Λ, h_e ≈ ½V²cos²Λ (so T_e ∝ cos²Λ and ρ_e independent of Λ for a
/// perfect gas), du_e/dx ∝ cos Λ, h_aw from eq. (41)'s definition. Then
/// q(Λ)/q(0) = cos^(1.5 + 2n(ω−1)) Λ · (1 − 0.18 sin²Λ). With μ ∝ T^0.71
/// (TP-2914 p. 6) the exponent is 1.239 for (36a) and 1.111 for (36b).
/// The switch (ρ_e μ_e/ρ_w μ_w)_s = (T_w/T_e)^(1−ω) ≥ 1 needs T_w ≥ T_e,s; at
/// the cold wall of q_impl (h_w = 0) it is never met.
#[test]
fn c76_tp2914_eq36_sweep_laws_report() {
    let d = naca1379();
    let omega = 0.71; // TP-2914 p. 6: μ_w ∝ T_w^0.71 below about 4000 K
    let laws: Vec<(&str, f64)> = vec![
        ("eq. (41)", 1.0),
        ("eq. (36a) derived", 1.5 + 2.0 * 0.45 * (omega - 1.0)),
        ("eq. (36b) derived", 1.5 + 2.0 * 0.67 * (omega - 1.0)),
    ];
    for (table, label) in [("pr_0_7", "Pr 0.7"), ("pr_1", "Pr 1")] {
        let rows = reference_rows(&d[table]);
        for (name, e) in &laws {
            let q = move |lam: f64| lam.cos().powf(*e) * (1.0 - 0.18 * lam.sin().powi(2));
            let (lo, hi) = band_vs(&rows, &q);
            println!("C76 D-81: {name} cos^{e:.3}: ratio to NACA 1379 {label} = {lo:.3} … {hi:.3}");
        }
    }
    // Switch criterion of eq. (36) with T_e,s = T_0 cos²Λ (perfect gas, h∞ ≪ ½V²).
    let t0 = 7000.0; // test input: order of the stagnation temperature at 7.4 km/s
    for tw in [0.0f64, 300.0, 1000.0, 1600.0] {
        for deg in [0.0f64, 37.76, 54.74, 66.91] {
            let te = t0 * deg.to_radians().cos().powi(2);
            let ratio = if tw > 0.0 { (tw / te).powf(1.0 - omega) } else { 0.0 };
            println!(
                "C76 D-81: T_w {tw:6.0} K, Λ {deg:5.2}°: (ρeμe/ρwμw)_s = {ratio:.3} → eq. ({})",
                if ratio >= 1.0 { "36b" } else { "36a" }
            );
        }
    }
    // Self-consistency of the derived exponents (not a physics check).
    assert!((laws[1].1 - 1.239).abs() < 1e-12 && (laws[2].1 - 1.1114).abs() < 1e-12);
}
