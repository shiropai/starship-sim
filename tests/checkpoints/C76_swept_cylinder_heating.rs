//! C76 part 2 — swept-cylinder stagnation-line heating and the heat-flux
//! limit (spec §16.3 C76, decision record 0009 for C17).
//! Pass: (1) the Tauber TP-2914 eq. (41) constants in the code equal the
//! sourced values in vehicle.yaml; (2) the regression gate on the
//! implementation (C82; not evidence of correctness, see (3)–(5)): eq. (41)
//! at zero sweep and the eq. (36)-derived sweep law of Duet D-81 (review 1
//! ruling (b)) written out again, 36a and 36b branches;
//! (3) the sweep dependence q(Λ)/q(0) of the implementation, cold wall,
//! lies within the ±25 % band of decision 0009 of the exact similarity
//! solutions of Reshotko & Beckwith, NACA Report 1379 (1958): eq. (68) with
//! Table III(a) (Pr = 1) at every tabulated yaw parameter, Λ = 24°–67°;
//! (4) the same against Table III(b) (Pr = 0.7, air) 【推導】, restored as a
//! pass condition by D-81 (decision 0009 band, set before the rerun), with
//! the pre-D-81 eq. (41) cos Λ law as a counterexample; (5) the radius
//! and density scaling at fixed speed and temperatures equals the r^−1/2 and
//! ρ^1/2 of NACA 1379 eq. (65) (≤ 1e−12); (6) at zero sweep, eq. (41) scaled
//! to a sphere of the same radius (× √2, equal velocity gradients as eq. (41)
//! assumes) lies within the ±25 % error band of decision 0009 of the
//! Fay–Riddell (NASA CEA equilibrium air) values in
//! data/reports/stagnation_heating.json for every case; (7) the heat-flux
//! limit in entry.yaml equals ε σ T⁴ from the TPSX RCG values (≤ 0.1 %), and
//! radiative_equilibrium_flux equals ε σ T⁴ with σ = 2π⁵k⁴/(15h³c²) from the
//! exact h, k, c of the 2019 SI (≤ 1e−10); (8) decision 0009 exists and
//! states the ±25 % band of this check and the error range 0.60–1.45. Reference values: data/reference/c76/.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use starship_core::env::constants::STEFAN_BOLTZMANN;
use starship_core::env::us1976::at_geometric;
#[path = "../support/gates.rs"]
mod gates;
use unwrapped::stagnation::{
    radiative_equilibrium_flux, swept_edge_enthalpy, tauber_swept_cylinder, try_tp2914_rho_mu_ratio, TAUBER_SWEEP_FACTOR,
    TAUBER_SWEPT_CYL_C, TP2914_N_36A, TP2914_N_36B, TP2914_VISCOSITY_EXPONENT,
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
/// at zero sweep and the D-81 eq. (36) sweep law, both written out again
/// here, so it guards against an accidental edit but is not evidence that
/// the law is right. The evidence is in the three tests that follow
/// (independent solutions of NACA Report 1379).
#[test]
fn c76_implementation_equals_eq41() {
    assert_eq!((TP2914_VISCOSITY_EXPONENT, TP2914_N_36A, TP2914_N_36B), (0.71, 0.45, 0.67));
    let omega = 0.71;
    let by_hand = |rho: f64, v: f64, r: f64, lam: f64, h_inf: f64, h_w: f64| -> f64 {
        let h_aw0 = h_inf + 0.5 * v * v;
        let h_aw = h_inf + 0.5 * v * v * (1.0 - 0.18 * lam.sin().powi(2));
        let q0 = 1.29e-4 * (rho / r).sqrt() * v.powi(3) * (1.0 - h_w / h_aw0);
        let (he0, he) = (h_inf + 0.5 * v * v, h_inf + 0.5 * v * v * lam.cos().powi(2));
        let rr = |he: f64| (h_w / he).powf(1.0 - omega);
        let wall = if h_w > 0.0 && rr(he) >= 1.0 { rr(he).powf(0.67) / rr(he0).powf(0.45) } else { (he0 / he).powf(0.45 * (1.0 - omega)) };
        q0 * lam.cos().powf(1.5) * wall * (h_aw - h_w) / (h_aw0 - h_w)
    };
    let mut worst = 0.0f64;
    let mut branches = [0usize; 2];
    for &v in &[3000.0f64, 5000.0, 7400.0] {
        for &rho in &[1e-5f64, 1e-4, 1e-3] {
            for &r in &[1.0f64, 4.5] {
                for k in 0..=5 {
                    let lam = (15.0 * k as f64).to_radians();
                    for (h_inf, h_w) in [(2.2e5, 1.2e6), (2.2e5, 0.0), (0.0, 0.0), (2.2e5, 6.0e6)] {
                        let he = h_inf + 0.5 * v * v * lam.cos().powi(2);
                        branches[usize::from(h_w > 0.0 && (h_w / he).powf(1.0 - omega) >= 1.0)] += 1;
                        let e = by_hand(rho, v, r, lam, h_inf, h_w);
                        let q = tauber_swept_cylinder(rho, v, r, lam, h_inf, h_w);
                        let d = if e == 0.0 { q.abs() } else { ((q - e) / e).abs() };
                        worst = worst.max(d);
                    }
                }
            }
        }
    }
    assert!(branches[0] > 0 && branches[1] > 0, "both branches exercised: {branches:?}");
    // At zero sweep the law is eq. (41) itself.
    for &v in &[3000.0f64, 7400.0] {
        let (h_inf, h_w) = (2.2e5, 1.2e6);
        let h_aw = h_inf + 0.5 * v * v;
        let eq41 = 1.29e-4 * (1e-4f64 / 4.5).sqrt() * v.powi(3) * (1.0 - h_w / h_aw);
        assert!((tauber_swept_cylinder(1e-4, v, 4.5, 0.0, h_inf, h_w) / eq41 - 1.0).abs() < 1e-14);
    }
    println!("C76: D-81 sweep-law implementation vs written-out formula, worst relative difference {worst:.1e} (36a/36b cases {branches:?})");
    gates::gate("C76.eq41_implementation", worst);
    assert!(worst <= 1e-12);
}

/// D-81 (review 1 ruling (b), condition 1): the discriminant of eq. (36) is
/// evaluated at every sweep from the actual wall enthalpy and the
/// stagnation-line edge enthalpy, not fixed to a cold wall. Hand values:
/// h_e = h∞ + ½V²cos²Λ, (ρ_e μ_e/ρ_w μ_w)_s = (h_w/h_e)^0.29.
#[test]
fn c76_eq36_discriminant_switches_with_wall_and_sweep() {
    let (v, h_inf) = (7400.0f64, 2.2e5);
    for (lam_deg, h_w) in [(0.0f64, 0.0f64), (0.0, 1.2e6), (60.0, 1.2e6), (66.91, 6.0e6), (80.0, 2.0e6)] {
        let lam = lam_deg.to_radians();
        let he = h_inf + 0.5 * v * v * lam.cos().powi(2);
        assert!((swept_edge_enthalpy(v, lam, h_inf) / he - 1.0).abs() < 1e-14);
        let want = if h_w > 0.0 { (h_w / he).powf(0.29) } else { 0.0 };
        assert!((try_tp2914_rho_mu_ratio(he, h_w).unwrap() - want).abs() < 1e-14);
    }
    // A cold wall never reaches 1 (eq. (36a) throughout, as in NACA 1379's
    // t_w = 0 tables); a hot wall at large sweep does (eq. (36b)).
    assert_eq!(try_tp2914_rho_mu_ratio(swept_edge_enthalpy(v, 1.3, h_inf), 0.0).unwrap(), 0.0);
    let hot = 6.0e6;
    let lam = 66.91f64.to_radians();
    assert!(try_tp2914_rho_mu_ratio(swept_edge_enthalpy(v, lam, h_inf), hot).unwrap() >= 1.0);
    assert!(try_tp2914_rho_mu_ratio(swept_edge_enthalpy(v, 0.0, h_inf), hot).unwrap() < 1.0);
    // The two branches meet at the switch: just below and above R = 1 the
    // flux is continuous (the factor R^n is 1 for either n there).
    let he_at = |lam: f64| swept_edge_enthalpy(v, lam, h_inf);
    let (mut a, mut b) = (0.0f64, 1.5f64);
    for _ in 0..80 {
        let m = 0.5 * (a + b);
        if try_tp2914_rho_mu_ratio(he_at(m), hot).unwrap() < 1.0 { a = m } else { b = m }
    }
    let (q_lo, q_hi) = (tauber_swept_cylinder(1e-4, v, 4.5, a, h_inf, hot), tauber_swept_cylinder(1e-4, v, 4.5, b, h_inf, hot));
    println!("C76: eq. (36) switch for h_w = {hot:.1e} J/kg at Λ = {:.3}°: q {q_lo:.6e} / {q_hi:.6e}", a.to_degrees());
    assert!((q_hi / q_lo - 1.0).abs() < 1e-9);
    // Counterexample: a law that picks n = 0.67 for the cold wall (as if the
    // discriminant were ignored) gives a different flux at large sweep.
    let ignore = |lam: f64| {
        let q0 = tauber_swept_cylinder(1e-4, v, 4.5, 0.0, h_inf, 0.0);
        let (he0, he) = (he_at(0.0), he_at(lam));
        let drive = (h_inf + 0.5 * v * v * (1.0 - 0.18 * lam.sin().powi(2))) / (h_inf + 0.5 * v * v);
        q0 * lam.cos().powf(1.5) * (he0 / he).powf(0.67 * 0.29) * drive
    };
    assert!((ignore(lam) / tauber_swept_cylinder(1e-4, v, 4.5, lam, h_inf, 0.0) - 1.0).abs() > 0.05);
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
            "C76: Λ {:5.2}°  NACA 1379 eq. (68) Pr 1 {:.4}  D-81 law {:.4}  ratio {:.3}",
            lam.to_degrees(),
            reference,
            ratio_of(&q_impl, lam),
            ratio_of(&q_impl, lam) / reference
        );
    }
    let (lo, hi) = band_vs(&rows, &q_impl);
    println!("C76: D-81 sweep ratio / NACA 1379 Pr 1 = {lo:.3} … {hi:.3} (band {:.2} … {:.2})", 1.0 - BAND, 1.0 + BAND);
    for (name, law) in broken_laws() {
        let (blo, bhi) = band_vs(&rows, law.as_ref());
        println!("C76: counterexample eq. (41) {name}: {blo:.3} … {bhi:.3}");
        assert!(blo < 1.0 - BAND || bhi > 1.0 + BAND, "counterexample {name} stays in the band");
    }
    assert!(lo >= 1.0 - BAND && hi <= 1.0 + BAND);
}

/// Pass condition restored by D-81 (review 1 ruling (b), condition 4;
/// decision 0009 band, the D-30 threshold fixed before any result): every
/// one of the three Pr 0.7 points within ±25 %. The pre-D-81 eq. (41) law
/// (cos Λ) gave 1.289 at Λ = 66.9° and is kept as a counterexample. The band
/// is not narrowed to the Λ range in use.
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
            "C76: Λ {:5.2}°  NACA 1379 Table III(b) Pr 0.7 {:.4}  D-81 law {:.4}  ratio {:.3}",
            lam.to_degrees(),
            reference,
            ratio_of(&q_impl, lam),
            ratio_of(&q_impl, lam) / reference
        );
    }
    let (lo, hi) = band_vs(&rows, &q_impl);
    println!("C76: D-81 sweep ratio / NACA 1379 Pr 0.7 = {lo:.3} … {hi:.3} (band {:.2} … {:.2})", 1.0 - BAND, 1.0 + BAND);
    for (name, law) in broken_laws() {
        let (blo, bhi) = band_vs(&rows, law.as_ref());
        println!("C76: counterexample eq. (41) {name}: {blo:.3} … {bhi:.3}");
        assert!(blo < 1.0 - BAND || bhi > 1.0 + BAND, "counterexample {name} stays in the band");
    }
    // Counterexample: the pre-D-81 eq. (41) sweep law (cos Λ) leaves the band.
    let eq41 = |lam: f64| (1.0 - 0.18 * lam.sin().powi(2)) * lam.cos();
    let (elo, ehi) = band_vs(&rows, &eq41);
    println!("C76: counterexample pre-D-81 eq. (41) cos Λ: {elo:.3} … {ehi:.3}");
    assert!(elo < 1.0 - BAND || ehi > 1.0 + BAND, "the pre-D-81 law stays in the band");
    assert!(lo >= 1.0 - BAND && hi <= 1.0 + BAND, "Pr 0.7: {lo:.3} … {hi:.3}");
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

fn stagnation_report() -> serde_json::Value {
    serde_json::from_str(include_str!("../../data/reports/stagnation_heating.json")).unwrap()
}

/// The report and the air table of the turbulent barrel count enthalpy from one
/// zero, 0 K: the wall at 1,000 K has the enthalpy of the table there, between its
/// two nodes in pressure. The table is written with `.0f`, hence 1 J/kg.
#[test]
fn c76_the_report_counts_enthalpy_from_0_k() {
    let json = stagnation_report();
    assert_eq!((json["enthalpy_zero_K"].as_f64(), json["wall_temperature_K"].as_f64()), (Some(0.0), Some(1000.0)));
    let table = include_str!("../../data/reference/c76/equilibrium_air.csv");
    let row: Vec<(f64, f64)> = table.lines().filter_map(|l| l.strip_prefix("1000,")).map(|l| l.split(',').map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>()).map(|x| (10f64.powf(x[0]), x[1])).collect();
    for c in json["cases"].as_array().unwrap() {
        let (p, h) = (c["p_stag_pa"].as_f64().unwrap(), c["h_wall_J_kg"].as_f64().unwrap());
        let pair = row.windows(2).find(|w| w[0].0 <= p && p < w[1].0).unwrap();
        let (low, high) = (pair[0].1.min(pair[1].1), pair[0].1.max(pair[1].1));
        assert!((low - 1.0..=high + 1.0).contains(&h), "{h} J/kg at {p} Pa, table {low} to {high}");
        // the still air ahead of the vehicle, colder than 298.15 K but not than 0 K
        let still = c["h_stag_J_kg"].as_f64().unwrap() - 0.5 * c["velocity_m_s"].as_f64().unwrap().powi(2);
        assert!((1.5e5..3.0e5).contains(&still), "{still}");
    }
}

#[test]
fn c76_zero_sweep_within_decision_band_of_fay_riddell() {
    let json = stagnation_report();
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
    assert!(text.contains("±25 %") && text.contains("0.60–1.45"));
    assert!(text.contains("TP-2914"));
}

/// D-81 (report only; the model change is in `tauber_swept_cylinder`, review
/// 1 ruling (b)). The table below is the comparison that led to the ruling.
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
