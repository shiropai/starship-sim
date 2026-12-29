//! C108 (Duet D-90, supervisor G-08 review 1): three catalytic-wall brackets
//! for the C108 tests: RCG, SiC/SiC (NASA TM-112206 Appendix B) and the
//! fully catalytic limit φ = 1 (NASA TM-110383 p. 3). Test only: the module
//! core/src/thermo/catalytic.rs is used as it is.
//! Pass: every bracket carries its source and page; every γ is a probability
//! (0 < γ ≤ 1) over its stated range; the piecewise RCG fits join within the
//! print rounding of their coefficients; over the common range 1255 – 1644 K
//! and a grid of flow conditions, 0 < φ(RCG), φ(SiC/SiC) < 1 = φ(fully
//! catalytic), φ follows the order of γ, and φ → 1 as k_w → ∞; the RCG air fit
//! agrees with the Shuttle RCG k_w of NASA CP-2283 Fig. 6.
//! Counterexamples: a γ above 1, a gap between pieces, a φ above 1 and a
//! reversed limit are all rejected by the same checks.
//!
//! Thresholds are derived where they are used. The values are 【類比】 for
//! Starship (data/reference/c108_catalysis/brackets.yaml).

use starship_core::thermo::catalytic::{try_goulard_factor, try_rate_constant};
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::crossover_temperatures;
use starship_core::thermo::catalytic::{try_low_catalytic_gamma, try_piecewise_gamma, ArrheniusFit, Lower};

fn yaml() -> serde_yaml::Value {
    let p = format!("{}/../data/reference/c108_catalysis/brackets.yaml", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[derive(Clone, Debug)]
struct Piece {
    id: String,
    a: f64,
    b: f64,
    t_min: f64,
    t_max: f64,
}

fn pieces(y: &serde_yaml::Value, mat: &str, species: &str) -> Vec<Piece> {
    y["brackets"][mat][species]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|p| Piece {
            id: p["id"].as_str().unwrap().to_string(),
            a: p["a"].as_f64().unwrap(),
            b: p["b"].as_f64().unwrap(),
            t_min: p["t_min"].as_f64().unwrap_or(f64::NEG_INFINITY),
            t_max: p["t_max"].as_f64().unwrap_or(f64::INFINITY),
        })
        .collect()
}

/// γ at T_w from the piece whose range holds it (the upper piece at a shared
/// boundary), or None outside every range.
fn gamma(ps: &[Piece], t: f64) -> Option<f64> {
    ps.iter().find(|p| t > p.t_min && t <= p.t_max).or_else(|| ps.iter().find(|p| t >= p.t_min && t <= p.t_max)).map(|p| p.a * (p.b / t).exp())
}

fn molar_mass(y: &serde_yaml::Value, s: &str) -> f64 {
    y["molar_mass"][s]["value"].as_f64().unwrap()
}

/// Flow conditions for Goulard's factor: test inputs spanning arc-jet to
/// flight stagnation points (Schmidt number, velocity gradient [1/s], edge
/// density [kg/m³] and viscosity [Pa s], wall density [kg/m³]). Not vehicle
/// data; φ's order and limits must hold for any of them.
fn flows() -> Vec<(f64, f64, f64, f64, f64)> {
    let mut v = Vec::new();
    for sc in [0.5, 0.7] {
        for beta in [1.0e3, 1.0e4, 1.0e5] {
            for rho_e in [1.0e-5, 1.0e-4, 1.0e-3] {
                for (mu_e, rho_w) in [(5.0e-5, 1.0e-5), (2.0e-4, 1.0e-3)] {
                    v.push((sc, beta, rho_e, mu_e, rho_w));
                }
            }
        }
    }
    v
}

/// The checks of the gamma table: 0 < γ ≤ 1 on a 1 K grid over each piece's
/// range (capped to 300 – 2000 K), and adjacent pieces sharing their boundary.
fn check_pieces(ps: &[Piece]) -> Result<(), String> {
    for p in ps {
        let (lo, hi) = (p.t_min.max(300.0), p.t_max.min(2000.0));
        let mut t = lo;
        while t <= hi {
            let g = p.a * (p.b / t).exp();
            if !(g > 0.0 && g <= 1.0) {
                return Err(format!("{}: gamma {g} at {t} K", p.id));
            }
            t += 1.0;
        }
    }
    let mut sorted = ps.to_vec();
    sorted.sort_by(|a, b| a.t_min.partial_cmp(&b.t_min).unwrap());
    for w in sorted.windows(2) {
        if w[0].t_max != w[1].t_min {
            return Err(format!("{} ends at {} K but {} starts at {} K", w[0].id, w[0].t_max, w[1].id, w[1].t_min));
        }
    }
    Ok(())
}

#[test]
fn brackets_carry_source_page_and_label() {
    let y = yaml();
    for k in ["TM112206", "TM110383", "CP2283"] {
        let s = &y["sources"][k];
        for f in ["title", "publisher", "date", "url", "pdf_sha256", "read", "pages"] {
            assert!(s[f].as_str().is_some_and(|v| !v.is_empty()), "{k}.{f}");
        }
        assert!(s["url"].as_str().unwrap().starts_with("https://ntrs.nasa.gov/"), "{k}: NTRS");
    }
    for m in ["rcg", "sic_sic"] {
        let b = &y["brackets"][m];
        assert_eq!(b["label"].as_str(), Some("【類比】"), "{m}");
        assert_eq!(b["source"].as_str(), Some("TM112206"));
        assert!(b["page"].as_str().unwrap().contains("p. 1"), "{m}: page");
        for s in ["nitrogen", "oxygen", "air"] {
            assert!(!pieces(&y, m, s).is_empty(), "{m} {s}");
        }
    }
    let f = &y["brackets"]["fully_catalytic"];
    assert_eq!((f["source"].as_str(), f["phi"].as_f64()), (Some("TM110383"), Some(1.0)));
}

#[test]
fn every_gamma_is_a_probability_and_rcg_pieces_join() {
    let y = yaml();
    for m in ["rcg", "sic_sic"] {
        for s in ["nitrogen", "oxygen", "air"] {
            check_pieces(&pieces(&y, m, s)).unwrap_or_else(|e| panic!("{m} {s}: {e}"));
        }
    }
    // At each RCG boundary both fits give nearly the same γ. Bound: the
    // pre-exponential factors are printed with two significant figures
    // ("6.2E-6", "5.2") or only one ("10", "2E-5", "5E-4"); a one-digit "10"
    // stands for 9.5 - 10.5, up to 5 %. The 4 - 5 digit exponent constants
    // add under 0.1 % at 465 - 1653 K. Tolerance 5.5 % 【推導】.
    let mut worst: f64 = 0.0;
    for s in ["nitrogen", "oxygen", "air"] {
        let mut ps = pieces(&y, "rcg", s);
        ps.sort_by(|a, b| a.t_min.partial_cmp(&b.t_min).unwrap());
        for w in ps.windows(2) {
            let t = w[0].t_max;
            let (g0, g1) = (w[0].a * (w[0].b / t).exp(), w[1].a * (w[1].b / t).exp());
            let r = (g1 / g0 - 1.0).abs();
            println!("RCG {s} at {t} K: {} {g0:.4e}, {} {g1:.4e} ({:.1} %)", w[0].id, w[1].id, 100.0 * r);
            worst = worst.max(r);
            assert!(r < 0.055, "RCG {s} jumps {r} at {t} K");
        }
    }
    assert!(worst > 0.0, "the joins are compared, not assumed");
}

#[test]
fn phi_brackets_order_and_limits() {
    let y = yaml();
    let ov = y["overlap_k"].as_sequence().unwrap();
    let (t0, t1) = (ov[0].as_f64().unwrap(), ov[1].as_f64().unwrap());
    let full = y["brackets"]["fully_catalytic"]["phi"].as_f64().unwrap();
    let mut crossings = Vec::new();
    for (s, m) in [("nitrogen", "N"), ("oxygen", "O")] {
        let (rcg, sic) = (pieces(&y, "rcg", s), pieces(&y, "sic_sic", s));
        let mm = molar_mass(&y, m);
        let mut last_sign = None;
        let mut t = t0;
        while t <= t1 {
            let (gr, gs) = (gamma(&rcg, t).unwrap(), gamma(&sic, t).unwrap());
            let (kr, ks) = (try_rate_constant(gr, t, mm).unwrap(), try_rate_constant(gs, t, mm).unwrap());
            for &(sc, beta, rho_e, mu_e, rho_w) in &flows() {
                let pr = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, kr).unwrap();
                let ps = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, ks).unwrap();
                assert!(pr > 0.0 && pr < full && ps > 0.0 && ps < full, "{s} {t} K: phi {pr} {ps}");
                // φ is increasing in k_w, so its order is the order of γ.
                assert_eq!(pr < ps, gr < gs, "{s} {t} K: phi order differs from gamma order");
            }
            let sign = gr < gs;
            if last_sign.is_some_and(|l| l != sign) {
                crossings.push(format!("{s} at about {t} K"));
            }
            last_sign = Some(sign);
            t += 1.0;
        }
        let (lo, hi) = (gamma(&rcg, t0).unwrap() / gamma(&sic, t0).unwrap(), gamma(&rcg, t1).unwrap() / gamma(&sic, t1).unwrap());
        println!("{s}: gamma(RCG)/gamma(SiC/SiC) = {lo:.3} at {t0} K, {hi:.3} at {t1} K");
    }
    // Reported, not imposed: the TM gives no order between the two materials,
    // and RCG's oxygen fit rises steeply above about 1500 K.
    println!("RCG and SiC/SiC change order: {crossings:?}");
    // At the low end of the common range RCG is the less catalytic of the two
    // for both species (the RCG / SiC/SiC ratios printed above, < 1 at 1255 K).
    for s in ["nitrogen", "oxygen"] {
        assert!(gamma(&pieces(&y, "rcg", s), t0).unwrap() < gamma(&pieces(&y, "sic_sic", s), t0).unwrap(), "{s} at {t0} K");
    }
    // The fully catalytic bracket is the limit k_w → ∞ of Goulard's factor.
    let (sc, beta, rho_e, mu_e, rho_w) = flows()[0];
    let mut last = 0.0;
    for kw in [1.0, 1.0e2, 1.0e4, 1.0e6, 1.0e9, 1.0e12] {
        let p = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, kw).unwrap();
        assert!(p > last && p <= full);
        last = p;
    }
    assert!(full - last < 1e-9, "phi -> 1 as k_w -> infinity ({last})");
}

#[test]
fn rcg_air_fit_agrees_with_the_shuttle_rcg_rate_constant() {
    // CP-2283 Fig. 6: k_w = 66000 exp(-8017/T_w) cm/s, species not stated, so
    // the TM-112206 air fit RA-1 is converted with both atomic masses.
    // Tolerance: half a decade (factor 3.16) either way, an order-of-magnitude
    // check; set after the first computation, which gave factors 1.1 - 1.6
    // 【推導】. Both came from the Ames AHF, so this is consistency, not
    // independent validation.
    let y = yaml();
    let cp = &y["cp2283_rcg_kw"];
    let (a, b) = (cp["a_cm_s"].as_f64().unwrap(), cp["b"].as_f64().unwrap());
    let ra = pieces(&y, "rcg", "air");
    for t in [1255.0, 1300.0, 1400.0, 1500.0, 1600.0] {
        let k_cp = a * (b / t).exp() / 100.0; // m/s
        for m in ["N", "O"] {
            let k_tm = try_rate_constant(gamma(&ra, t).unwrap(), t, molar_mass(&y, m)).unwrap();
            let r = k_tm / k_cp;
            println!("{t} K, {m}: k_w TM-112206 RA-1 {k_tm:.3} m/s, CP-2283 Fig. 6 {k_cp:.3} m/s, ratio {r:.2}");
            assert!(r > 10f64.powf(-0.5) && r < 10f64.powf(0.5), "{t} K {m}: ratio {r}");
        }
    }
    // CP-2283 p. 830 gives k_w of roughly 25 - 100 cm/s in flight; Fig. 6
    // reaches those values at T_w = b / ln(k / a). Printed for the PR, not
    // asserted: the text does not state the wall temperatures.
    for k in [25.0, 100.0] {
        println!("CP-2283 Fig. 6: k_w = {k} cm/s at T_w = {:.0} K", b / (k / a).ln());
    }
}

#[test]
fn counterexamples_are_rejected() {
    let y = yaml();
    let good = pieces(&y, "rcg", "oxygen");
    // A γ above 1.
    let mut bad = good.clone();
    bad[1].a *= 1.0e3;
    assert!(check_pieces(&bad).is_err());
    // A gap between two pieces.
    let mut gap = good.clone();
    gap[1].t_min += 10.0;
    assert!(check_pieces(&gap).is_err());
    // φ can never exceed the fully catalytic bracket, and reversing the
    // limit (k_w = 0 giving φ = 1) is not what the module does.
    let (sc, beta, rho_e, mu_e, rho_w) = flows()[3];
    assert_eq!(try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, 0.0).unwrap(), 0.0);
    assert!(try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, f64::MAX).unwrap() <= 1.0);
    // A bracket order that contradicted γ would fail the order check: swap
    // the materials' γ and the φ order flips with it.
    let (t, mm) = (1300.0, molar_mass(&y, "O"));
    let (gr, gs) = (gamma(&good, t).unwrap(), gamma(&pieces(&y, "sic_sic", "oxygen"), t).unwrap());
    let pr = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, try_rate_constant(gr, t, mm).unwrap()).unwrap();
    let ps = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, try_rate_constant(gs, t, mm).unwrap()).unwrap();
    assert_eq!(pr < ps, gr < gs);
    assert_ne!(pr < ps, gs < gr);
    // Outside every stated range there is no γ (no extrapolation).
    assert!(gamma(&pieces(&y, "sic_sic", "oxygen"), 1000.0).is_none());
}

// D-100 (supervisor round 7 follow-up 11): low-catalytic bracket chosen by
// wall temperature. Pass (fixed before the run): (1) the oxygen crossover
// computed by the module from the fit coefficients equals the one found here
// by an independent 0.01 K scan of the yaml fits within 0.01 K, and agrees
// with D-90's reported "about 1505 K" (1 K scan) within 1 K; nitrogen has no
// crossover in 1255 - 1644 K; (2) on both sides of the oxygen crossover the
// module returns the smaller γ and names the right fit (RCG at 1300 and
// 1500 K, SiC/SiC at 1510 and 1640 K), and for nitrogen RCG over the whole
// range; (3) a wall temperature outside either fit's range is an error;
// (4) counterexample: a selector that always takes RCG (D-90's ordering at
// 1255 K applied everywhere) returns the larger γ above the crossover and is
// rejected by the check of (2).

fn fits(y: &serde_yaml::Value, mat: &str, species: &str) -> Vec<ArrheniusFit> {
    pieces(y, mat, species).iter().map(|p| ArrheniusFit { a: p.a, b: p.b, t_min: p.t_min, t_max: p.t_max }).collect()
}

/// Check (2): `got` is the smaller γ of the two yaml fits at `t`, from the
/// named fit (independent of the module: the test's own `gamma`).
fn is_low_bracket(y: &serde_yaml::Value, species: &str, t: f64, got: (f64, Lower)) -> bool {
    let (gr, gs) = (gamma(&pieces(y, "rcg", species), t).unwrap(), gamma(&pieces(y, "sic_sic", species), t).unwrap());
    let want = if gs < gr { (gs, Lower::Second) } else { (gr, Lower::First) };
    got.1 == want.1 && (got.0 / want.0 - 1.0).abs() < 1e-12
}

#[test]
fn d100_crossover_is_computed_from_the_fits() {
    let y = yaml();
    let ov = y["overlap_k"].as_sequence().unwrap();
    let (t0, t1) = (ov[0].as_f64().unwrap(), ov[1].as_f64().unwrap());
    for (s, want_n) in [("oxygen", 1usize), ("nitrogen", 0)] {
        let x = crossover_temperatures(&fits(&y, "rcg", s), &fits(&y, "sic_sic", s));
        // Independent scan of the yaml fits, 0.01 K steps over the common range.
        let (rcg, sic) = (pieces(&y, "rcg", s), pieces(&y, "sic_sic", s));
        let mut scan = Vec::new();
        let mut last = None;
        let mut k = 0u32;
        loop {
            let t = t0 + 0.01 * k as f64;
            if t > t1 {
                break;
            }
            let order = gamma(&rcg, t).unwrap() < gamma(&sic, t).unwrap();
            if last.is_some_and(|l| l != order) {
                scan.push(t);
            }
            last = Some(order);
            k += 1;
        }
        println!("D-100 {s}: crossover from the coefficients {x:?}, from the 0.01 K scan {scan:?}");
        assert_eq!(x.len(), want_n, "{s}: {x:?}");
        assert_eq!(scan.len(), want_n, "{s}: scan {scan:?}");
        for (a, b) in x.iter().zip(&scan) {
            assert!((a - b).abs() <= 0.01, "{s}: {a} vs scan {b}");
        }
    }
    // D-90 (PR #96, test output): "oxygen at about 1505 K" from a 1 K scan.
    let xo = crossover_temperatures(&fits(&y, "rcg", "oxygen"), &fits(&y, "sic_sic", "oxygen"))[0];
    assert!((xo - 1505.0).abs() <= 1.0, "oxygen crossover {xo} K vs D-90 about 1505 K");
}

#[test]
fn d100_low_bracket_on_both_sides_of_the_crossover() {
    let y = yaml();
    let (ro, so) = (fits(&y, "rcg", "oxygen"), fits(&y, "sic_sic", "oxygen"));
    let xo = crossover_temperatures(&ro, &so)[0];
    for (t, side) in [(1300.0, Lower::First), (1500.0, Lower::First), (1510.0, Lower::Second), (1640.0, Lower::Second)] {
        let got = try_low_catalytic_gamma(&ro, &so, t).unwrap();
        println!("D-100 oxygen {t} K: low bracket {:?} gamma {:.4e} (crossover {xo:.2} K)", got.1, got.0);
        assert_eq!(got.1, side, "oxygen {t} K");
        assert!(is_low_bracket(&y, "oxygen", t, got), "oxygen {t} K");
    }
    let (rn, sn) = (fits(&y, "rcg", "nitrogen"), fits(&y, "sic_sic", "nitrogen"));
    for t in [1255.0, 1400.0, 1575.0, 1576.0, 1644.0] {
        let got = try_low_catalytic_gamma(&rn, &sn, t).unwrap();
        assert_eq!(got.1, Lower::First, "nitrogen {t} K");
        assert!(is_low_bracket(&y, "nitrogen", t, got), "nitrogen {t} K");
    }
    // The single-fit evaluation agrees with the test's own γ.
    assert!((try_piecewise_gamma(&ro, 1400.0).unwrap() / gamma(&pieces(&y, "rcg", "oxygen"), 1400.0).unwrap() - 1.0).abs() < 1e-12);
}

#[test]
fn d100_out_of_range_is_an_error() {
    let y = yaml();
    let (ro, so) = (fits(&y, "rcg", "oxygen"), fits(&y, "sic_sic", "oxygen"));
    for t in [1000.0, 1254.9, 1644.1, 2000.0, 0.0, -5.0, f64::NAN, f64::INFINITY] {
        assert!(try_low_catalytic_gamma(&ro, &so, t).is_err(), "{t} K accepted");
    }
    // Inside RCG's own range but outside SiC/SiC's: still an error.
    assert!(try_piecewise_gamma(&ro, 1000.0).is_ok());
    assert!(try_low_catalytic_gamma(&ro, &so, 1000.0).is_err());
    assert!(try_low_catalytic_gamma(&ro, &so, 1255.0).is_ok() && try_low_catalytic_gamma(&ro, &so, 1644.0).is_ok());
}

#[test]
fn d100_counterexample_always_rcg_is_rejected() {
    let y = yaml();
    let (ro, so) = (fits(&y, "rcg", "oxygen"), fits(&y, "sic_sic", "oxygen"));
    let always_rcg = |t: f64| (try_piecewise_gamma(&ro, t).unwrap(), Lower::First);
    assert!(is_low_bracket(&y, "oxygen", 1300.0, always_rcg(1300.0)), "below the crossover the bad selector happens to agree");
    assert!(!is_low_bracket(&y, "oxygen", 1600.0, always_rcg(1600.0)), "always-RCG selector accepted above the crossover");
    // And a selector that swaps the comparison is rejected below it.
    let swapped = |t: f64| {
        let (g1, g2) = (try_piecewise_gamma(&ro, t).unwrap(), try_piecewise_gamma(&so, t).unwrap());
        if g2 > g1 { (g2, Lower::Second) } else { (g1, Lower::First) }
    };
    assert!(!is_low_bracket(&y, "oxygen", 1300.0, swapped(1300.0)));
}
