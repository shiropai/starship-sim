//! C111 part 1 — linear stability margin tool (spec §16.9; Duet D-116).
//! This file does not make C111 pass and says nothing about whether any
//! control is adequate; it checks the tool only.
//!
//! Each case is checked against something the tool does not compute:
//! - closed forms worked out here (【推導】 from the definitions: |L(jω)| = 1,
//!   ∠L(jω) = −180°, PM = 180° + ∠L, delay margin PM/ω);
//! - closed-loop poles: roots of den(s) + g·K·num(s) from a companion matrix
//!   built in this file; at each reported phase crossover the loop scaled by
//!   its gain factor must have a pole pair on the axis at that frequency;
//! - Routh–Hurwitz / root-count boundaries for the conditionally stable and
//!   open-loop unstable cases, and the classical root count of s + K e^(−sT)
//!   (two right-half-plane roots for π/2 < KT < 5π/2) for the delay case.
//! The pure delay is always e^(−jωT); a first-order Padé (1 − sT/2)/(1 + sT/2)
//! is run beside it only to list how much it would change the answer.
//! Grid evidence: every case is rerun with 25 to 400 points per decade and
//! with a range 100 times wider each way; the crossings must not change.

use nalgebra::{Complex, DMatrix};
use starship_core::check::InputError;
use starship_core::gnc::margins::{GridOptions, LoopTf, Margin, Margins};

type C = Complex<f64>;

fn re(x: f64) -> C {
    C::new(x, 0.0)
}

/// Polynomial (descending powers) of Π(s − rᵢ), real parts only.
fn poly(roots: &[C]) -> Vec<f64> {
    let mut p = vec![re(1.0)];
    for r in roots {
        let mut q = vec![re(0.0); p.len() + 1];
        for (i, c) in p.iter().enumerate() {
            q[i] += c;
            q[i + 1] -= c * r;
        }
        p = q;
    }
    p.iter().map(|c| c.re).collect()
}

/// Roots of a real polynomial (descending powers) from its companion matrix.
fn roots(p: &[f64]) -> Vec<C> {
    let k = p.len() - 1;
    let mut m = DMatrix::<f64>::zeros(k, k);
    for j in 0..k {
        m[(0, j)] = -p[j + 1] / p[0];
    }
    for i in 1..k {
        m[(i, i - 1)] = 1.0;
    }
    m.complex_eigenvalues().iter().copied().collect()
}

/// Closed-loop poles of g·L for a rational L: den + g K num = 0.
fn closed_loop(l: &LoopTf, g: f64) -> Vec<C> {
    let (n, d) = (poly(&l.zeros), poly(&l.poles));
    let mut c = d.clone();
    let off = d.len() - n.len();
    for (i, x) in n.iter().enumerate() {
        c[off + i] += g * l.gain * x;
    }
    roots(&c)
}

fn rhp(r: &[C]) -> usize {
    r.iter().filter(|z| z.re > 1e-9).count()
}

fn value(m: Margin) -> f64 {
    match m {
        Margin::Value(v) => v,
        Margin::NoCrossing => panic!("expected a crossing"),
    }
}

/// The scaled loop has a closed-loop pole pair on the axis at the crossover.
fn check_phase_crossovers(name: &str, l: &LoopTf, m: &Margins) {
    for p in &m.phase_crossovers {
        let cl = closed_loop(l, p.gain_factor);
        let near = cl.iter().map(|z| (z - C::new(0.0, p.omega)).norm()).fold(f64::INFINITY, f64::min);
        println!("C111: {name}: phase crossover ω = {:.9}, factor {:.9}: nearest closed-loop pole to jω at distance {near:.2e}", p.omega, p.gain_factor);
        assert!(near < 1e-6 * (1.0 + p.omega), "{name}: no closed-loop pole at j{}", p.omega);
    }
}

/// Same crossings for finer and wider grids (relative 1e-12, same counts).
fn grid_converged(name: &str, l: &LoopTf) -> Margins {
    let base = l.try_margins(&GridOptions::default()).unwrap();
    for ppd in [25, 50, 100, 400] {
        for widen in [1.0, 100.0] {
            let opt = GridOptions { omega_min: Some(base.range.0 / widen), omega_max: Some(base.range.1 * if l.delay > 0.0 { 1.0 } else { widen }), points_per_decade: Some(ppd), refine_resonances: true };
            let m = l.try_margins(&opt).unwrap();
            let lowest = |v: &Margins| v.gain_crossovers.iter().filter(|c| c.omega >= base.range.0).count();
            assert_eq!(lowest(&m), base.gain_crossovers.len(), "{name}: gain crossovers changed at {ppd}/dec ×{widen}");
            let pc: Vec<_> = m.phase_crossovers.iter().filter(|p| p.omega <= base.range.1 && (p.omega >= base.range.0 || p.omega == 0.0)).collect();
            assert_eq!(pc.len(), base.phase_crossovers.len(), "{name}: phase crossovers changed at {ppd}/dec ×{widen}");
            for (a, b) in m.gain_crossovers.iter().filter(|c| c.omega >= base.range.0).zip(&base.gain_crossovers) {
                assert!((a.omega - b.omega).abs() <= 1e-12 * b.omega && (a.phase_margin_deg - b.phase_margin_deg).abs() <= 1e-10);
            }
            for (a, b) in pc.iter().zip(&base.phase_crossovers) {
                assert!((a.omega - b.omega).abs() <= 1e-12 * b.omega.max(1e-300) && (a.gain_factor - b.gain_factor).abs() <= 1e-12 * b.gain_factor);
            }
        }
    }
    println!(
        "C111: {name}: grid {} points over [{:.3e}, {:.3e}] rad/s; {} gain and {} phase crossovers, unchanged at 25-400 points/decade and a range 100× wider",
        base.grid_points,
        base.range.0,
        base.range.1,
        base.gain_crossovers.len(),
        base.phase_crossovers.len()
    );
    base
}

#[test]
fn c111_second_order_closed_form() {
    // L = ω_n² / (s (s + 2ζω_n)): ω_gc = ω_n √(√(1 + 4ζ⁴) − 2ζ²),
    // PM = atan(2ζω_n/ω_gc); the phase never reaches −180°.
    let wn = 3.0;
    for zeta in [0.2, 0.5, 0.8] {
        let l = LoopTf::try_new(wn * wn, vec![], vec![re(0.0), re(-2.0 * zeta * wn)], 0.0).unwrap();
        let m = grid_converged(&format!("second order ζ = {zeta}"), &l);
        let wgc = wn * ((1.0 + 4.0 * zeta.powi(4)).sqrt() - 2.0 * zeta * zeta).sqrt();
        let pm = (2.0 * zeta * wn / wgc).atan().to_degrees();
        assert_eq!(m.gain_crossovers.len(), 1);
        let g = m.gain_crossovers[0];
        println!("C111: ζ = {zeta}: ω_gc = {:.12} (closed form {wgc:.12}), PM = {:.10}° (closed form {pm:.10}°)", g.omega, g.phase_margin_deg);
        assert!((g.omega - wgc).abs() < 1e-12 * wgc && (g.phase_margin_deg - pm).abs() < 1e-9);
        assert_eq!(m.upper_gain_margin(), Margin::NoCrossing);
        assert_eq!(m.lower_gain_margin(), Margin::NoCrossing);
        assert!(m.phase_crossovers.is_empty());
    }
}

#[test]
fn c111_third_order_hand_example() {
    // L = K / (s (s + 1)(s + 2)): ∠L = −90° − atan ω − atan(ω/2) = −180° at
    // ω = √2, |L(j√2)| = K/6, so the gain can rise 6/K (Routh: stable for K < 6).
    let k = 2.0;
    let l = LoopTf::try_new(k, vec![], vec![re(0.0), re(-1.0), re(-2.0)], 0.0).unwrap();
    let m = grid_converged("third order", &l);
    assert_eq!(m.phase_crossovers.len(), 1);
    let p = m.phase_crossovers[0];
    println!("C111: third order: ω_pc = {:.12} (√2), factor {:.12} (6/K = 3)", p.omega, p.gain_factor);
    assert!((p.omega - 2f64.sqrt()).abs() < 1e-12 && (p.gain_factor - 6.0 / k).abs() < 1e-12);
    assert!((value(m.upper_gain_margin()) - 3.0).abs() < 1e-12);
    check_phase_crossovers("third order", &l, &m);
    // Closed-loop root count either side of the margin.
    assert_eq!(rhp(&closed_loop(&l, 2.99)), 0);
    assert_eq!(rhp(&closed_loop(&l, 3.01)), 2);
    // Gain crossover: |L| = 1 and PM from the closed-form phase.
    assert_eq!(m.gain_crossovers.len(), 1);
    let g = m.gain_crossovers[0];
    let w = g.omega;
    let mag = k / (w * (w * w + 1.0).sqrt() * (w * w + 4.0).sqrt());
    let pm = 90.0 - w.atan().to_degrees() - (w / 2.0).atan().to_degrees();
    println!("C111: third order: ω_gc = {w:.12}, |L| = {mag:.15}, PM = {:.10}° (closed form {pm:.10}°)", g.phase_margin_deg);
    assert!((mag - 1.0).abs() < 1e-13 && (g.phase_margin_deg - pm).abs() < 1e-9);
    // Same answer from polynomial coefficients.
    let lp = LoopTf::try_from_polynomials(&[k], &[1.0, 3.0, 2.0, 0.0], 0.0).unwrap();
    let mp = lp.try_margins(&GridOptions::default()).unwrap();
    assert!((mp.phase_crossovers[0].gain_factor - 3.0).abs() < 1e-10 && (mp.gain_crossovers[0].phase_margin_deg - g.phase_margin_deg).abs() < 1e-8);
    // Nyquist: stable at K = 2, two right-half-plane poles at K = 8.
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    let l8 = LoopTf { gain: 8.0, ..l.clone() };
    assert_eq!(l8.try_nyquist().unwrap().closed_loop_rhp_poles, 2);
}

#[test]
fn c111_pure_delay_exact() {
    // L = K e^(−sT)/s: ω_gc = K, PM = 90° − KT (rad → deg), delay margin
    // (π/2 − KT)/K; phase crossovers at ω_k = (π/2 + 2πk)/T with factor ω_k/K.
    let (k, t) = (1.0, 1.0);
    let l = LoopTf::try_new(k, vec![], vec![re(0.0)], t).unwrap();
    let m = grid_converged("pure delay", &l);
    assert_eq!(m.gain_crossovers.len(), 1);
    let g = m.gain_crossovers[0];
    let pm = 90.0 - (k * t).to_degrees();
    println!("C111: delay: ω_gc = {:.12}, PM = {:.10}° (closed form {pm:.10}°), delay margin {:.12} s", g.omega, g.phase_margin_deg, g.delay_margin.unwrap());
    assert!((g.omega - k).abs() < 1e-12 && (g.phase_margin_deg - pm).abs() < 1e-9);
    assert!((g.delay_margin.unwrap() - (std::f64::consts::FRAC_PI_2 - k * t) / k).abs() < 1e-12);
    // Many phase crossovers in the range; each at (π/2 + 2πk)/T.
    assert!(m.phase_crossovers.len() > 100, "{}", m.phase_crossovers.len());
    for (i, p) in m.phase_crossovers.iter().enumerate() {
        let wk = (std::f64::consts::FRAC_PI_2 + 2.0 * std::f64::consts::PI * i as f64) / t;
        assert!((p.omega - wk).abs() < 1e-12 * wk && (p.gain_factor - wk / k).abs() < 1e-12 * wk, "crossover {i}");
    }
    assert!((value(m.upper_gain_margin()) - std::f64::consts::FRAC_PI_2 / (k * t)).abs() < 1e-12);
    // Nyquist with the exact delay: s + K e^(−sT) has no right-half-plane
    // root for KT < π/2 and two for π/2 < KT < 5π/2.
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    assert_eq!(LoopTf { gain: 2.0, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles, 2);
    assert_eq!(LoopTf { gain: 1.55, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    assert_eq!(LoopTf { gain: 1.60, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles, 2);
    // Not used anywhere, listed only: first-order Padé in place of e^(−sT).
    let pade = LoopTf::try_new(-k, vec![re(2.0 / t)], vec![re(0.0), re(-2.0 / t)], 0.0).unwrap();
    let mp = pade.try_margins(&GridOptions::default()).unwrap();
    let (pm_p, gm_p) = (value(mp.phase_margin()), value(mp.upper_gain_margin()));
    let (pm_e, gm_e) = (value(m.phase_margin()), value(m.upper_gain_margin()));
    println!("C111: delay: exact PM {pm_e:.4}°, upper gain factor {gm_e:.4}; first-order Padé PM {pm_p:.4}° ({:+.4}°), factor {gm_p:.4} ({:+.2} %)", pm_p - pm_e, 100.0 * (gm_p / gm_e - 1.0));
    assert!((gm_p / gm_e - 1.0).abs() > 0.1, "the approximation should visibly differ here");
}

#[test]
fn c111_multiple_crossovers_resonance() {
    // L = K ω_r² / (s (s² + 2ζω_r s + ω_r²)), K = 0.5, ω_r = 10, ζ = 0.01:
    // |L| crosses 1 near 0.5 rad/s and twice around the resonance (peak
    // K/(2ζω_r) = 2.5); the phase is exactly −180° at ω_r, factor 0.4.
    let (k, wr, z) = (0.5, 10.0, 0.01);
    let pr = C::new(-z * wr, wr * (1.0 - z * z).sqrt());
    let l = LoopTf::try_new(k * wr * wr, vec![], vec![re(0.0), pr, pr.conj()], 0.0).unwrap();
    let m = grid_converged("resonance", &l);
    assert_eq!(m.gain_crossovers.len(), 3, "{:?}", m.gain_crossovers);
    assert_eq!(m.phase_crossovers.len(), 1);
    let p = m.phase_crossovers[0];
    println!("C111: resonance: gain crossovers {:?}; phase crossover ω = {:.12}, factor {:.12}", m.gain_crossovers.iter().map(|c| c.omega).collect::<Vec<_>>(), p.omega, p.gain_factor);
    assert!((p.omega - wr).abs() < 1e-12 * wr && (p.gain_factor - 2.0 * z * wr / k).abs() < 1e-12);
    check_phase_crossovers("resonance", &l, &m);
    for c in &m.gain_crossovers {
        assert!((l.eval(c.omega).norm() - 1.0).abs() < 1e-12);
    }
    // Closed loop: s³ + 0.2 s² + 100 s + 50 has two right-half-plane roots;
    // Nyquist agrees.
    assert_eq!(rhp(&closed_loop(&l, 1.0)), 2);
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 2);
    // Counterexample: 4 points per decade without the resonance band misses
    // the two crossings at the peak.
    let coarse = l.try_margins(&GridOptions { omega_min: Some(1.1e-3), points_per_decade: Some(4), refine_resonances: false, ..Default::default() }).unwrap();
    println!("C111: resonance on a coarse grid: {} gain crossovers", coarse.gain_crossovers.len());
    assert!(coarse.gain_crossovers.len() < 3);
}

#[test]
fn c111_conditionally_stable() {
    // L = K (s + 1)² / (s³ (s/20 + 1)²): the phase rises above −180° and falls
    // back, so there are two phase crossovers: the gain can fall to the lower
    // factor and rise to the upper one. Boundaries from closed-loop roots.
    let k = 400.0 * 3.0;
    let l = LoopTf::try_new(k, vec![re(-1.0), re(-1.0)], vec![re(0.0), re(0.0), re(0.0), re(-20.0), re(-20.0)], 0.0).unwrap();
    let m = grid_converged("conditionally stable", &l);
    assert_eq!(m.phase_crossovers.len(), 2, "{:?}", m.phase_crossovers);
    check_phase_crossovers("conditionally stable", &l, &m);
    let (lo, hi) = (value(m.lower_gain_margin()), value(m.upper_gain_margin()));
    assert!(lo < 1.0 && hi > 1.0);
    // Stable at the nominal gain, unstable just outside both factors.
    assert_eq!(rhp(&closed_loop(&l, 1.0)), 0);
    assert_eq!(rhp(&closed_loop(&l, lo * 0.99)), 2);
    assert_eq!(rhp(&closed_loop(&l, lo * 1.01)), 0);
    assert_eq!(rhp(&closed_loop(&l, hi * 0.99)), 0);
    assert_eq!(rhp(&closed_loop(&l, hi * 1.01)), 2);
    println!("C111: conditionally stable: lower factor {lo:.9} ({:.3} dB), upper factor {hi:.9} ({:.3} dB)", 20.0 * lo.log10(), 20.0 * hi.log10());
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    assert_eq!(LoopTf { gain: k * lo * 0.9, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles, 2);
}

#[test]
fn c111_open_loop_unstable() {
    // L = K (s + 1) / (s (s − 1)): P = 1; closed loop s² + (K − 1)s + K is
    // stable only for K > 1; ∠L = −180° at ω = 1 where |L| = K, factor 1/K.
    for (k, z_expected, n_expected) in [(2.0, 0, -1), (0.5, 2, 1)] {
        let l = LoopTf::try_new(k, vec![re(-1.0)], vec![re(0.0), re(1.0)], 0.0).unwrap();
        let m = grid_converged(&format!("open-loop unstable K = {k}"), &l);
        assert_eq!(m.phase_crossovers.len(), 1);
        let p = m.phase_crossovers[0];
        assert!((p.omega - 1.0).abs() < 1e-12 && (p.gain_factor - 1.0 / k).abs() < 1e-12);
        check_phase_crossovers("open-loop unstable", &l, &m);
        let ny = l.try_nyquist().unwrap();
        println!("C111: open-loop unstable K = {k}: {ny:?}; closed-loop roots {:?}", closed_loop(&l, 1.0));
        assert_eq!(ny.open_loop_rhp_poles, 1);
        assert_eq!(ny.clockwise_encirclements, n_expected);
        assert_eq!(ny.closed_loop_rhp_poles, z_expected);
        assert_eq!(rhp(&closed_loop(&l, 1.0)) as i64, z_expected);
    }
    // A negative real DC gain is a phase crossover at ω = 0:
    // L = 3 (s + 2) / ((s − 1)(s + 3)), L(0) = −2, factor 0.5; at 0.5 × 3 the
    // closed loop s² + 3.5 s has a root at 0.
    let l = LoopTf::try_new(3.0, vec![re(-2.0)], vec![re(1.0), re(-3.0)], 0.0).unwrap();
    let m = grid_converged("DC crossover", &l);
    assert_eq!(m.phase_crossovers.len(), 1);
    assert!(m.phase_crossovers[0].omega == 0.0 && (m.phase_crossovers[0].gain_factor - 0.5).abs() < 1e-15);
    check_phase_crossovers("DC crossover", &l, &m);
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
}

#[test]
fn c111_no_crossing_is_not_infinite() {
    let l = LoopTf::try_new(0.1, vec![], vec![re(-1.0)], 0.0).unwrap();
    let m = l.try_margins(&GridOptions::default()).unwrap();
    assert!(m.gain_crossovers.is_empty() && m.phase_crossovers.is_empty());
    assert_eq!(m.phase_margin(), Margin::NoCrossing);
    assert_eq!(m.upper_gain_margin(), Margin::NoCrossing);
    assert_eq!(m.lower_gain_margin(), Margin::NoCrossing);
}

#[test]
fn c111_illegal_inputs() {
    assert!(matches!(LoopTf::try_new(0.0, vec![], vec![re(-1.0)], 0.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(LoopTf::try_new(1.0, vec![], vec![re(-1.0)], -0.1), Err(InputError::OutOfDomain(_))));
    assert!(matches!(LoopTf::try_new(1.0, vec![], vec![C::new(-1.0, 2.0)], 0.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(LoopTf::try_new(f64::NAN, vec![], vec![re(-1.0)], 0.0), Err(InputError::NotFinite(_))));
    assert!(matches!(LoopTf::try_from_polynomials(&[0.0], &[1.0, 1.0], 0.0), Err(InputError::OutOfDomain(_))));
    let l = LoopTf::try_new(1.0, vec![], vec![re(-1.0)], 0.0).unwrap();
    assert!(matches!(l.try_margins(&GridOptions { omega_min: Some(10.0), omega_max: Some(1.0), ..Default::default() }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(l.try_margins(&GridOptions { points_per_decade: Some(0), ..Default::default() }), Err(InputError::OutOfDomain(_))));
    // Nyquist needs a strictly proper rational part.
    let bi = LoopTf::try_new(1.0, vec![re(-2.0)], vec![re(-1.0)], 0.0).unwrap();
    assert!(matches!(bi.try_nyquist(), Err(InputError::OutOfDomain(_))));
    // −1 on the contour (closed-loop pole on the axis) is refused, not counted.
    let marginal = LoopTf::try_new(6.0, vec![], vec![re(0.0), re(-1.0), re(-2.0)], 0.0).unwrap();
    assert!(marginal.try_nyquist().is_err());
}
