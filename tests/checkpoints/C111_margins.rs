//! C111 part 1 — linear stability margin tool (spec §16.9; Duet D-116).
//! This file does not make C111 pass and says nothing about whether any
//! control is adequate; it checks the tool only.
//!
//! Each case is checked against something the tool does not compute:
//! - closed forms worked out here (【推導】 from the definitions: |L(jω)| = 1,
//!   ∠L(jω) = −180°, PM = 180° + ∠L, delay margin = the lag still allowed
//!   over ω);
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
//!
//! Pass (of the tool, not of C111): closed-form crossover frequencies and gain
//! factors to 1e-12 relative and phase margins to 1e-9 deg; every phase
//! crossover has a closed-loop pole on the axis within 1e-6 (1 + ω); the
//! Nyquist count equals the independent closed-loop root count in every case,
//! random systems included; illegal inputs return an error.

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
    println!("C111: delay: ω_gc = {:.12}, PM = {:.10}° (closed form {pm:.10}°), delay margin {:.12} s", g.omega, g.phase_margin_deg, g.delay_margin);
    assert!((g.omega - k).abs() < 1e-12 && (g.phase_margin_deg - pm).abs() < 1e-9);
    assert!((g.delay_margin - (std::f64::consts::FRAC_PI_2 - k * t) / k).abs() < 1e-12);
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
    let (pm_p, gm_p) = (value(mp.phase_lag_margin()), value(mp.upper_gain_margin()));
    let (pm_e, gm_e) = (value(m.phase_lag_margin()), value(m.upper_gain_margin()));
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
    // 4 points per decade without the resonance band missed the two crossings
    // at the peak until review D-116-2; the turning point of |L| finds them.
    let coarse = l.try_margins(&GridOptions { omega_min: Some(1.1e-3), points_per_decade: Some(4), refine_resonances: false, ..Default::default() }).unwrap();
    println!("C111: resonance on a coarse grid: {} gain crossovers", coarse.gain_crossovers.len());
    assert_eq!(coarse.gain_crossovers.len(), 3);
    for (c, f) in coarse.gain_crossovers.iter().zip(&m.gain_crossovers) {
        assert!((c.omega / f.omega - 1.0).abs() < 1e-12);
    }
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

/// Ruling 128, section 4 (a): at frequency 0 the loop is a real number, and
/// rounding in the product of complex roots must not hide the crossing.
#[test]
fn c111_crossing_at_zero_with_complex_roots() {
    let (mut systems, mut rounded) = (0, 0);
    for unstable in [0.01, 0.1, 0.3, 0.7, 1.3, 2.0] {
        for natural in [3.0, 7.0, 11.0, 18.0, 31.0, 47.0] {
            for damping in [0.1, 0.3, 0.5] {
                let pair = C::new(-damping * natural, natural * f64::sqrt(1.0 - damping * damping));
                // L(0) = -2 by hand: gain / (-unstable · |pair|²)
                let l = LoopTf::try_new(2.0 * unstable * pair.norm_sqr(), vec![], vec![re(unstable), pair, pair.conj()], 0.03).unwrap();
                rounded += usize::from(l.eval(0.0).im != 0.0);
                systems += 1;
                let at_zero = l.try_margins(&GridOptions::default()).unwrap().phase_crossovers.iter().find(|p| p.omega == 0.0).map(|p| p.gain_factor);
                assert!(at_zero.is_some_and(|f| (f - 0.5).abs() < 1e-12), "{unstable} {natural} {damping}: {at_zero:?}");
            }
        }
    }
    println!("C111: {systems} systems, {rounded} with an imaginary part from rounding");
    assert!(systems >= 50 && rounded > 0);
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
    assert_eq!(m.phase_lag_margin(), Margin::NoCrossing);
    assert_eq!(m.phase_lead_margin(), Margin::NoCrossing);
    assert_eq!(m.delay_margin(), Margin::NoCrossing);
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

// ---- Review D-116-1 (2026-12-27): cases the first version got wrong. ----

/// Z from closed-loop poles computed in this file (rational L only).
fn z_from_poles(l: &LoopTf) -> usize {
    rhp(&closed_loop(l, 1.0))
}

#[test]
fn c111_review1_double_pole_at_origin() {
    // 2(s + 0.5)/s²: closed loop (s + 1)², Z = 0 (the first version gave −1).
    let a = LoopTf::try_new(2.0, vec![re(-0.5)], vec![re(0.0), re(0.0)], 0.0).unwrap();
    // 1/(s²(s + 1)): closed loop s³ + s² + 1, Z = 2 (the first version gave 1).
    let b = LoopTf::try_new(1.0, vec![], vec![re(0.0), re(0.0), re(-1.0)], 0.0).unwrap();
    for (name, l, z) in [("2(s+0.5)/s²", &a, 0), ("1/(s²(s+1))", &b, 2)] {
        let ny = l.try_nyquist().unwrap();
        println!("C111 review 1: {name}: Z = {} (closed-loop poles in this file: {})", ny.closed_loop_rhp_poles, z_from_poles(l));
        assert_eq!(ny.closed_loop_rhp_poles, z);
        assert_eq!(z_from_poles(l), z as usize);
    }
    // Rigid attitude loop with an actuator lag and a delay:
    // L = K (s + a) / (s² (τ s + 1)) e^(−sT). With no delay it is stable
    // (closed-loop poles here); the gain crossover ω_c and the lag still
    // allowed there are found in this file by bisection on |L(jω)| = 1, and
    // the closed loop stays stable for T below lag/ω_c and has one pole pair
    // in the right half plane just past it (the pair crosses at ±jω_c).
    let (k, a0, tau) = (1.0, 0.3, 0.05);
    let l0 = LoopTf::try_new(k / tau, vec![re(-a0)], vec![re(0.0), re(0.0), re(-1.0 / tau)], 0.0).unwrap();
    assert_eq!(z_from_poles(&l0), 0);
    let mag = |w: f64| k * (w * w + a0 * a0).sqrt() / (w * w * (tau * tau * w * w + 1.0).sqrt());
    let (mut lo, mut hi) = (1e-3, 1e3);
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if mag(m) > 1.0 { lo = m } else { hi = m }
    }
    let wc = 0.5 * (lo + hi);
    let lag = (wc / a0).atan() - (tau * wc).atan(); // 180° + ∠L at ω_c [rad]
    let dm = lag / wc;
    let m = l0.try_margins(&GridOptions::default()).unwrap();
    assert_eq!(m.gain_crossovers.len(), 1);
    println!("C111 review 1: actuator + delay: ω_c {wc:.12} (tool {:.12}), delay margin {dm:.12} s (tool {:.12})", m.gain_crossovers[0].omega, m.gain_crossovers[0].delay_margin);
    assert!((m.gain_crossovers[0].omega - wc).abs() < 1e-10 * wc && (m.gain_crossovers[0].delay_margin - dm).abs() < 1e-10);
    for (t, z) in [(0.5 * dm, 0), (0.99 * dm, 0), (1.01 * dm, 2), (dm + 0.25 * 2.0 * std::f64::consts::PI / wc, 2)] {
        let ny = LoopTf { delay: t, ..l0.clone() }.try_nyquist().unwrap();
        println!("C111 review 1: actuator + delay T = {t:.6} s: Z = {}", ny.closed_loop_rhp_poles);
        assert_eq!(ny.closed_loop_rhp_poles, z, "T = {t}");
    }
}

#[test]
fn c111_review1_repeated_axis_poles_and_long_delay() {
    // (s + 0.5)/(s² + 4)²: Z = 2 (the first version gave 0).
    let l = LoopTf::try_new(1.0, vec![re(-0.5)], vec![C::new(0.0, -2.0), C::new(0.0, 2.0), C::new(0.0, -2.0), C::new(0.0, 2.0)], 0.0).unwrap();
    let ny = l.try_nyquist().unwrap();
    println!("C111 review 1: (s+0.5)/(s²+4)²: Z = {} (closed-loop poles here: {})", ny.closed_loop_rhp_poles, z_from_poles(&l));
    assert_eq!(ny.closed_loop_rhp_poles, 2);
    assert_eq!(z_from_poles(&l), 2);
    // K e^(−sT)/s: the roots of s + K e^(−sT) cross into the right half
    // plane in pairs at KT = π/2 + 2πn, so Z = 2⌈(KT − π/2)/2π⌉.
    for (k, t) in [(2000.0, 1.0), (40.0, 1.0), (7.0, 0.5)] {
        let l = LoopTf::try_new(k, vec![], vec![re(0.0)], t).unwrap();
        let expect = 2 * ((k * t - std::f64::consts::FRAC_PI_2) / (2.0 * std::f64::consts::PI)).ceil() as i64;
        let ny = l.try_nyquist().unwrap();
        println!("C111 review 1: {k} e^(−{t}s)/s: Z = {} (2⌈(KT − π/2)/2π⌉ = {expect})", ny.closed_loop_rhp_poles);
        assert_eq!(ny.closed_loop_rhp_poles, expect);
    }
}

/// SplitMix64 (Steele, Lea & Flood 2014), for a fixed set of test systems.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

/// A random real root or conjugate pair: magnitude 0.1 to 10, damping
/// ratio from 0.003, either half plane.
fn random_roots(rng: &mut Rng, out: &mut Vec<C>) {
    let m = 10f64.powf(rng.range(-1.0, 1.0));
    let sign = if rng.next() < 0.25 { 1.0 } else { -1.0 };
    if rng.next() < 0.5 {
        out.push(re(sign * m));
    } else {
        let zeta = 10f64.powf(rng.range(-2.5, 0.0)).max(0.003);
        let (a, b) = (sign * zeta * m, m * (1.0 - zeta * zeta).sqrt());
        out.push(C::new(a, -b));
        out.push(C::new(a, b));
    }
}

#[test]
fn c111_review1_random_systems_against_closed_loop_poles() {
    let mut rng = Rng(0x00C1_1101);
    let mut by_origin = [0usize; 4];
    let (mut compared, mut skipped) = (0usize, 0usize);
    while compared < 1000 {
        let origin = rng.pick(4);
        let mut poles = vec![re(0.0); origin];
        for _ in 0..1 + rng.pick(3) {
            random_roots(&mut rng, &mut poles);
        }
        let mut zeros = vec![];
        for _ in 0..rng.pick(3) {
            let mut z = vec![];
            random_roots(&mut rng, &mut z);
            if zeros.len() + z.len() < poles.len() {
                zeros.extend(z);
            }
        }
        let gain = (if rng.next() < 0.2 { -1.0 } else { 1.0 }) * 10f64.powf(rng.range(-2.0, 2.0));
        let l = LoopTf::try_new(gain, zeros, poles, 0.0).unwrap();
        // Leave out systems with a closed-loop pole within 1e-6 (1 + |p|) of
        // the axis: the count is not decided there.
        let cl = closed_loop(&l, 1.0);
        if cl.iter().any(|p| p.re.abs() < 1e-6 * (1.0 + p.norm())) {
            skipped += 1;
            continue;
        }
        let truth = cl.iter().filter(|p| p.re > 0.0).count() as i64;
        let ny = l.try_nyquist().unwrap_or_else(|e| panic!("system {compared}: {e:?} for {l:?}"));
        assert_eq!(ny.closed_loop_rhp_poles, truth, "system {compared}: {l:?}");
        by_origin[origin] += 1;
        compared += 1;
    }
    println!("C111 review 1: {compared} random systems, Z equal to the closed-loop pole count in every one; by poles at the origin 0..3: {by_origin:?}; {skipped} left out as marginal");
    assert!(by_origin.iter().all(|&n| n >= 150), "{by_origin:?}");
}

#[test]
fn c111_review1_crossover_next_to_axis_pole() {
    // L = 0.009/(s (s² + 9)): |L(jω)| = 0.009/(ω |9 − ω²|) = 1 at ω ≈ 0.001
    // and on both sides of 3, at about 2.9995 and 3.0005 (bisection here).
    let l = LoopTf::try_new(0.009, vec![], vec![re(0.0), C::new(0.0, -3.0), C::new(0.0, 3.0)], 0.0).unwrap();
    let f = |w: f64| (w * (9.0 - w * w).abs()).ln() - 0.009f64.ln();
    let solve = |mut a: f64, mut b: f64| {
        let fa = f(a);
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if (f(m) > 0.0) == (fa > 0.0) { a = m } else { b = m }
        }
        0.5 * (a + b)
    };
    let expect = [solve(1e-5, 0.1), solve(2.9, 3.0 - 1e-9), solve(3.0 + 1e-9, 3.1)];
    let m = l.try_margins(&GridOptions::default()).unwrap();
    let got: Vec<f64> = m.gain_crossovers.iter().map(|g| g.omega).collect();
    println!("C111 review 1: 0.009/(s(s²+9)): gain crossovers {got:?}, here {expect:?}");
    assert_eq!(got.len(), 3);
    for (g, e) in got.iter().zip(expect) {
        assert!((g - e).abs() < 1e-11 * e);
    }
}

#[test]
fn c111_review1_polynomial_zero_roots() {
    // den s³ + 10 s² (two exact roots at 0), num s + 1: closed loop
    // s³ + 10 s² + s + 1 is stable (Routh: 10·1 − 1 > 0). ∠L = −180° +
    // atan ω − atan(ω/10) > −180° for ω > 0, so there is no phase crossover
    // and no gain margin either side (the first version listed a lower
    // factor of 2.9e-19 and counted P = 2).
    let l = LoopTf::try_from_polynomials(&[1.0, 1.0], &[1.0, 10.0, 0.0, 0.0], 0.0).unwrap();
    let at_origin = l.poles.iter().filter(|p| p.re == 0.0 && p.im == 0.0).count();
    println!("C111 review 1: poles {:?}", l.poles);
    assert_eq!(at_origin, 2);
    assert_eq!(l.rhp_poles(), 0);
    let m = l.try_margins(&GridOptions::default()).unwrap();
    assert!(m.phase_crossovers.is_empty());
    assert_eq!(m.lower_gain_margin(), Margin::NoCrossing);
    assert_eq!(m.upper_gain_margin(), Margin::NoCrossing);
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    assert_eq!(z_from_poles(&l), 0);
}

#[test]
fn c111_review1_two_sided_phase_and_delay_margins() {
    // Stable loop with a lightly damped pole pair below a zero pair:
    // L = 1.9 (s² + 2·0.013·70 s + 70²) / ((s² + 2·0.005·25 s + 25²) s (s + 0.7)).
    // Three gain crossovers; the one past the resonance has a signed PM near
    // −148°, but the loop is stable (closed-loop poles here), so the signed
    // minimum is not a margin. The two sides are.
    let (wz, zz, wp, zp) = (70.0, 0.013, 25.0, 0.005);
    let pair = |w: f64, z: f64| [C::new(-z * w, -w * (1.0 - z * z).sqrt()), C::new(-z * w, w * (1.0 - z * z).sqrt())];
    let mut poles = pair(wp, zp).to_vec();
    poles.extend([re(0.0), re(-0.7)]);
    let l = LoopTf::try_new(1.9, pair(wz, zz).to_vec(), poles, 0.0).unwrap();
    assert_eq!(z_from_poles(&l), 0);
    assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    let m = grid_converged("two-sided margins", &l);
    assert_eq!(m.gain_crossovers.len(), 3);
    let signed_min = m.gain_crossovers.iter().map(|g| g.phase_margin_deg).fold(f64::INFINITY, f64::min);
    let (lag, lead) = (value(m.phase_lag_margin()), value(m.phase_lead_margin()));
    println!("C111 review 1: signed PM per crossover {:?}; lag margin {lag:.4}°, lead margin {lead:.4}°", m.gain_crossovers.iter().map(|g| g.phase_margin_deg).collect::<Vec<_>>());
    assert!(signed_min < -140.0 && lag > 0.0 && lead > 0.0);
    for g in &m.gain_crossovers {
        assert!((g.phase_lag_margin_deg + g.phase_lead_margin_deg - 360.0).abs() < 1e-9);
        // The delay margin turns this crossover to exactly −180°, also when
        // the signed PM is negative (the first version gave None there).
        let v = l.eval(g.omega) * C::new((g.omega * g.delay_margin).cos(), -(g.omega * g.delay_margin).sin());
        println!("C111 review 1: ω {:.6}: PM {:+.4}°, delay margin {:.6} s, |L e^(−jωΔT) + 1| = {:.2e}", g.omega, g.phase_margin_deg, g.delay_margin, (v + re(1.0)).norm());
        assert!((v + re(1.0)).norm() < 1e-9);
    }
    // The smallest delay margin: stable just below it, not just above.
    let dm = value(m.delay_margin());
    assert_eq!(LoopTf { delay: 0.999 * dm, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles, 0);
    assert!(LoopTf { delay: 1.001 * dm, ..l.clone() }.try_nyquist().unwrap().closed_loop_rhp_poles > 0);
}

#[test]
fn c111_review1_crossing_on_a_grid_point_listed_once() {
    // |L| = ω rises through 1 at the grid point ω = 1 (grid 0.5, 1, 2).
    let l = LoopTf::try_new(1.0, vec![re(0.0)], vec![], 0.0).unwrap();
    let opt = GridOptions { omega_min: Some(0.5), omega_max: Some(2.0), points_per_decade: Some(2), refine_resonances: false };
    let m = l.try_margins(&opt).unwrap();
    assert_eq!(m.grid_points, 3);
    assert_eq!(m.gain_crossovers.len(), 1, "{:?}", m.gain_crossovers);
    assert_eq!(m.gain_crossovers[0].omega, 1.0);
}

// ------------------------------------------------ review D-116-2, section 3

/// 1. A gain crossing outside the default (or given) range is still found.
#[test]
fn c111_review2_crossing_outside_the_default_range() {
    // 1e8/(s(s + 1)): |L| = 1 where ω²(ω² + 1) = 1e16.
    let l = LoopTf::try_new(1.0e8, vec![], vec![re(0.0), re(-1.0)], 0.0).unwrap();
    let want = ((-1.0 + (1.0f64 + 4.0e16).sqrt()) / 2.0).sqrt();
    // 2000 e^(−s)/s: ω = 2000. 1e-9/(s + 1e-3)² has none; 1e-5/s has ω = 1e-5.
    let delayed = LoopTf::try_new(2000.0, vec![], vec![re(0.0)], 1.0).unwrap();
    let slow = LoopTf::try_new(1.0e-5, vec![], vec![re(0.0)], 0.0).unwrap();
    for (name, l, want) in [("1e8/(s(s+1))", &l, want), ("2000 e^-s/s", &delayed, 2000.0), ("1e-5/s", &slow, 1.0e-5)] {
        let given = GridOptions { omega_min: Some(0.1), omega_max: Some(1.0), ..Default::default() };
        for opt in [GridOptions::default(), given] {
            let m = l.try_margins(&opt).unwrap();
            println!("C111 {name}: crossings {:?}, range {:?}", m.gain_crossovers.iter().map(|c| c.omega).collect::<Vec<_>>(), m.range);
            assert_eq!(m.gain_crossovers.len(), 1);
            assert!((m.gain_crossovers[0].omega / want - 1.0).abs() < 1e-12);
        }
    }
    // |L| → 1 at high or low frequency: no range can show there is no crossing.
    let biproper = LoopTf::try_new(1.0, vec![re(-1.0)], vec![re(-2.0)], 0.0).unwrap();
    let unit_dc = LoopTf::try_new(1.0, vec![], vec![re(-1.0)], 0.0).unwrap();
    assert!(biproper.try_margins(&GridOptions::default()).is_err() && unit_dc.try_margins(&GridOptions::default()).is_err());
}

/// 2. A resonance whose peak passes 1 by a hair gives its two crossings.
#[test]
fn c111_review2_peak_that_grazes_one() {
    // K/(s² + 2ζω₀s + ω₀²): peak K/(2ζω₀²√(1 − ζ²)) at ω² = ω₀²(1 − 2ζ²).
    let w0 = 7.3;
    for zeta in [0.02, 0.2] {
        for over in [2.0e-3, 1.0e-4, 1.0e-8, -1.0e-4] {
            let peak = 2.0 * zeta * w0 * w0 * (1.0f64 - zeta * zeta).sqrt();
            let k = peak * (1.0 + over);
            let p = C::new(-zeta * w0, w0 * (1.0f64 - zeta * zeta).sqrt());
            let l = LoopTf::try_new(k, vec![], vec![p, p.conj()], 0.0).unwrap();
            // |L| = 1: x² − 2ω₀²(1 − 2ζ²)x + ω₀⁴ − K² = 0 with x = ω².
            let b = w0 * w0 * (1.0 - 2.0 * zeta * zeta);
            let half = (k * k - peak * peak).max(0.0).sqrt();
            let want = if over > 0.0 { vec![(b - half).sqrt(), (b + half).sqrt()] } else { vec![] };
            for refine in [true, false] {
                let m = l.try_margins(&GridOptions { refine_resonances: refine, ..Default::default() }).unwrap();
                let got: Vec<f64> = m.gain_crossovers.iter().map(|c| c.omega).collect();
                println!("C111 peak {over:+.0e} over 1, zeta {zeta}: {got:?}, closed form {want:?}");
                assert_eq!(got.len(), want.len());
                assert!(got.iter().zip(&want).all(|(g, w)| (g / w - 1.0).abs() < 1e-7));
            }
        }
    }
}

/// 2, the same for the phase: a dip that just passes −180°, or just not.
#[test]
fn c111_review2_phase_that_grazes_minus_180() {
    // 5/(s(s + 1)) · (s² + 2ζ₁ω₀s + ω₀²)/(s² + 2ζ₂ω₀s + ω₀²): for ζ₁ < ζ₂ the
    // phase dips near ω₀. The ζ₁ at which the dip only touches −180° is found
    // here from the factor angles, without the module.
    let (w0, z2): (f64, f64) = (7.3, 0.02);
    let pair = |z: f64| [C::new(-z * w0, w0 * (1.0 - z * z).sqrt()), C::new(-z * w0, -w0 * (1.0 - z * z).sqrt())];
    // Phase + 180°.
    let above = |z1: f64, w: f64| {
        let second = |z: f64| (2.0 * z * w0 * w).atan2(w0 * w0 - w * w);
        core::f64::consts::FRAC_PI_2 - w.atan() + second(z1) - second(z2)
    };
    let lowest = |z1: f64| (0..=400_000).map(|i| above(z1, 7.0 + 0.6 * f64::from(i) / 4.0e5)).fold(f64::INFINITY, f64::min);
    let (mut deep, mut shallow) = (0.005, z2);
    assert!(lowest(deep) < 0.0 && lowest(shallow) > 0.0);
    for _ in 0..40 {
        let mid = 0.5 * (deep + shallow);
        if lowest(mid) < 0.0 { deep = mid } else { shallow = mid }
    }
    for (rel, want) in [(-1.0e-3, 2), (-1.0e-5, 2), (-1.0e-7, 2), (1.0e-7, 0), (1.0e-3, 0)] {
        let z1 = deep * (1.0 + rel);
        let l = LoopTf::try_new(5.0, pair(z1).to_vec(), [vec![re(0.0), re(-1.0)], pair(z2).to_vec()].concat(), 0.0).unwrap();
        let got = l.try_margins(&GridOptions::default()).unwrap().phase_crossovers;
        println!("C111 phase dip, zeta1 {rel:+.0e} from touching: crossings {:?}", got.iter().map(|c| c.omega).collect::<Vec<_>>());
        assert_eq!(got.len(), want, "zeta1 = {z1}");
        assert!(got.iter().all(|c| above(z1, c.omega).abs() < 1e-12));
    }
}

/// 3. Closed-loop poles very close to imaginary-axis poles are counted.
#[test]
fn c111_review2_closed_loop_poles_next_to_axis_poles() {
    for (gain, want) in [(-1.0e-5, 2), (1.0e-5, 0), (-1.0e-8, 2), (1.0e-8, 0), (-1.0e-12, 2)] {
        // K s/(s² + 100): closed loop s² + K s + 100, unstable for K < 0.
        let l = LoopTf::try_new(gain, vec![re(0.0)], vec![C::new(0.0, 10.0), C::new(0.0, -10.0)], 0.0).unwrap();
        assert_eq!(l.try_nyquist().unwrap().closed_loop_rhp_poles, want, "K = {gain}");
    }
    // Too close to tell the pole from its neighbour in f64: an error, not 0.
    let l = LoopTf::try_new(-1.0e-17, vec![re(0.0)], vec![C::new(0.0, 10.0), C::new(0.0, -10.0)], 0.0).unwrap();
    assert!(l.try_nyquist().is_err());
}

/// 4. Several undamped pole pairs end with the roots or with an error.
#[test]
fn c111_review2_polynomials_with_undamped_pairs_end() {
    for den in [vec![1.0, 0.0, 7.0, 0.0, 10.0], vec![1.0, 0.0, 10.0, 0.0, 31.0, 0.0, 30.0]] {
        match LoopTf::try_from_polynomials(&[1.0], &den, 0.0) {
            Ok(l) => {
                for p in &l.poles {
                    let v = den.iter().fold(C::new(0.0, 0.0), |a, c| a * p + c);
                    assert!(v.norm() < 1e-9, "{p} is no root of {den:?}");
                }
                println!("C111 {den:?}: {:?}", l.poles);
            }
            Err(e) => {
                println!("C111 {den:?}: {e:?}");
                assert!(matches!(e, InputError::NonFiniteResult(_)));
            }
        }
    }
}
