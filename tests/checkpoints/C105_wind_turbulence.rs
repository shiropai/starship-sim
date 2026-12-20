//! C105 part 2 (Duet D-18): mean wind from the IGRA statistics, Dryden
//! turbulence, wind dispersion of the truth atmosphere.
//! Pass: the TM-2008-215633 Table 2-70/2-71 transcriptions, the Dryden and von
//! Kármán spectra, the Dryden series (statistics and determinism) and the mean
//! wind profile from the IGRA statistics each meet the threshold fixed below.
//!
//! Sources:
//! * NASA/TM—2008–215633, "Terrestrial Environment (Climatic) Criteria
//!   Guidelines for Use in Aerospace Vehicle Development, 2008 Revision",
//!   D. L. Johnson (ed.), NASA MSFC, December 2008, NTRS 20090022159,
//!   https://ntrs.nasa.gov/citations/20090022159. Printed report pages,
//!   PDF pages in brackets: eqs. 2.89–2.92 (von Kármán) §2.3.12 p. 2-99 –
//!   2-100; eqs. 2.105–2.108 p. 2-107 [171]; eqs. 2.109–2.112 p. 2-108 [172];
//!   eq. 2.121 (isotropy) p. 2-110 [174]; Table 2-70 p. 2-116 [180];
//!   Table 2-71 p. 2-117 [181].
//! * data/atmosphere/starbase/igra_usm00072250_stats.json (D-09), flag
//!   「未解釋的系統差」 (docs/duet-review/D-09-review-2.md).
//!
//! Every threshold is fixed below with its reason, before the run.

use starship_core::env::dispersion::{dispersed_wind, try_dispersed_wind, WindDispersion};
use starship_core::env::us1976::R0;
use starship_core::env::wind::*;
use std::f64::consts::PI;

// ---- Table transcriptions ----------------------------------------------------

/// TM-2008-215633 Table 2-70, p. 2-116 (boundary layer, severe turbulence):
/// height [m]; σ1 σ2 σ3 [m/s] (u, v, w); L1 L2 L3 [m]. The table prints two
/// values at 304.8 m and 762 m (a step); they are two rows here, lower first.
const T2_70: &[(f64, [f64; 3], [f64; 3])] = &[
    (10.0, [2.31, 1.67, 1.15], [21.0, 11.0, 5.0]),
    (20.0, [2.58, 1.98, 1.46], [33.0, 19.0, 11.0]),
    (30.0, [2.75, 2.20, 1.71], [43.0, 28.0, 17.0]),
    (40.0, [2.88, 2.36, 1.89], [52.0, 35.0, 23.0]),
    (50.0, [2.98, 2.49, 2.05], [61.0, 42.0, 29.0]),
    (60.0, [3.07, 2.61, 2.19], [68.0, 49.0, 35.0]),
    (70.0, [3.15, 2.71, 2.32], [75.0, 56.0, 41.0]),
    (80.0, [3.22, 2.81, 2.43], [82.0, 63.0, 47.0]),
    (90.0, [3.28, 2.89, 2.54], [89.0, 69.0, 53.0]),
    (100.0, [3.33, 2.97, 2.64], [95.0, 75.0, 59.0]),
    (200.0, [3.72, 3.53, 3.38], [149.0, 134.0, 123.0]),
    (304.8, [3.95, 3.95, 3.95], [196.0, 190.0, 192.0]),
    (304.8, [4.37, 4.37, 4.39], [300.0, 300.0, 300.0]),
    (400.0, [4.39, 4.39, 4.39], [300.0, 300.0, 300.0]),
    (500.0, [4.39, 4.39, 4.39], [300.0, 300.0, 300.0]),
    (600.0, [4.39, 4.39, 4.39], [300.0, 300.0, 300.0]),
    (700.0, [4.39, 4.39, 4.39], [300.0, 300.0, 300.0]),
    (762.0, [4.39, 4.39, 4.39], [300.0, 300.0, 300.0]),
    (762.0, [5.70, 5.70, 5.70], [533.0, 533.0, 533.0]),
    (800.0, [5.70, 5.70, 5.70], [533.0, 533.0, 533.0]),
    (900.0, [5.70, 5.70, 5.70], [533.0, 533.0, 533.0]),
    (1000.0, [5.70, 5.70, 4.67], [832.0, 832.0, 624.0]),
];

/// TM-2008-215633 Table 2-71, p. 2-117: altitude [km]; light σh σw P;
/// moderate σh σw P; severe σh σw P; Lh Lw [km]. σ in m/s.
const T2_71: &[[f64; 12]] = &[
    [1.0, 0.17, 0.14, 0.7760, 1.65, 1.36, 0.1990, 5.70, 4.67, 0.0250, 0.832, 0.624],
    [2.0, 0.17, 0.14, 0.8910, 1.65, 1.43, 0.9790, 5.80, 4.75, 0.0111, 0.902, 0.831],
    [4.0, 0.20, 0.17, 0.9199, 2.04, 1.68, 0.0738, 6.24, 5.13, 0.0063, 1.040, 0.972],
    [6.0, 0.21, 0.17, 0.9294, 2.13, 1.69, 0.0650, 7.16, 5.69, 0.0056, 1.040, 1.010],
    [8.0, 0.22, 0.17, 0.9247, 2.15, 1.69, 0.0704, 7.59, 5.98, 0.0049, 1.040, 0.980],
    [10.0, 0.22, 0.17, 0.9280, 2.23, 1.73, 0.0677, 7.72, 6.00, 0.0043, 1.230, 1.100],
    [12.0, 0.25, 0.18, 0.9464, 2.47, 1.79, 0.0502, 7.89, 5.71, 0.0034, 1.800, 1.540],
    [14.0, 0.26, 0.19, 0.9605, 2.62, 1.91, 0.0368, 6.93, 5.05, 0.0027, 2.820, 2.120],
    [18.0, 0.24, 0.21, 0.9639, 2.44, 2.10, 0.0337, 5.00, 4.31, 0.0024, 3.400, 2.600],
    [20.0, 0.22, 0.21, 0.9703, 2.21, 2.07, 0.0277, 4.07, 3.81, 0.0020, 5.000, 3.340],
    [25.0, 0.23, 0.20, 0.9804, 2.26, 1.99, 0.0180, 3.85, 3.38, 0.0016, 8.640, 4.410],
    [30.0, 0.27, 0.21, 0.9839, 2.71, 2.09, 0.0146, 4.34, 3.34, 0.0015, 12.000, 6.560],
    [35.0, 0.37, 0.24, 0.9797, 3.73, 2.39, 0.0185, 5.60, 3.59, 0.0018, 28.600, 8.880],
    [40.0, 0.46, 0.26, 0.9726, 4.59, 2.58, 0.0249, 6.89, 3.87, 0.0025, 35.400, 8.330],
    [45.0, 0.53, 0.29, 0.9650, 5.26, 2.87, 0.0318, 7.89, 4.30, 0.0032, 42.600, 6.200],
    [50.0, 0.62, 0.33, 0.9575, 6.22, 3.25, 0.0386, 9.33, 4.88, 0.0039, 50.100, 5.200],
    [55.0, 0.73, 0.42, 0.9500, 7.27, 4.21, 0.0455, 10.90, 6.31, 0.0045, 57.900, 5.300],
    [60.0, 0.87, 0.44, 0.9250, 8.70, 4.40, 0.0682, 13.06, 6.60, 0.0068, 66.000, 6.000],
    [65.0, 1.01, 0.44, 0.9000, 10.10, 4.42, 0.0917, 15.10, 6.63, 0.0083, 74.400, 6.800],
    [70.0, 1.13, 0.41, 0.8250, 11.30, 4.05, 0.1620, 16.90, 6.00, 0.0130, 83.200, 7.500],
    [75.0, 1.59, 0.50, 0.7500, 15.90, 5.04, 0.2336, 23.80, 7.50, 0.0164, 92.300, 8.200],
    [80.0, 1.92, 0.63, 0.6750, 19.20, 6.30, 0.3066, 28.70, 9.50, 0.0184, 102.000, 9.000],
    [85.0, 2.26, 0.83, 0.6000, 22.60, 8.30, 0.3810, 33.80, 12.40, 0.0190, 111.000, 9.700],
    [90.0, 2.73, 1.03, 0.4000, 27.30, 10.30, 0.5769, 40.90, 15.40, 0.0231, 121.000, 10.400],
    [95.0, 3.32, 1.18, 0.2000, 33.20, 11.80, 0.7767, 49.80, 17.70, 0.0233, 132.000, 11.200],
    [100.0, 3.56, 1.14, 0.0, 35.60, 11.40, 0.9804, 53.30, 17.10, 0.0196, 153.000, 12.700],
    [120.0, 4.23, 1.07, 0.0, 42.30, 10.70, 0.9901, 63.40, 16.00, 0.0099, 200.000, 15.800],
    [140.0, 4.43, 1.08, 0.0, 44.30, 10.80, 0.9901, 66.40, 16.10, 0.0099, 232.000, 17.600],
    [160.0, 4.82, 1.17, 0.0, 48.20, 11.70, 0.9901, 72.20, 17.60, 0.0099, 270.000, 20.000],
    [180.0, 4.89, 1.18, 0.0, 48.90, 11.80, 0.9901, 73.30, 17.80, 0.0099, 300.000, 22.200],
    [200.0, 4.95, 1.20, 0.0, 49.50, 12.00, 0.9901, 74.20, 18.10, 0.0099, 300.000, 24.300],
];

#[derive(Clone, Copy)]
enum Intensity {
    Light = 0,
    Moderate = 1,
    Severe = 2,
}

/// Table 2-71 rows for one intensity, in metres: u and v take σh and Lh,
/// w takes σw and Lw.
fn rows_2_71(i: Intensity) -> Vec<TurbulenceRow> {
    let c = 1 + 3 * i as usize;
    T2_71
        .iter()
        .map(|r| TurbulenceRow {
            height_m: r[0] * 1000.0,
            sigma: [r[c], r[c], r[c + 1]],
            scale: [r[10] * 1000.0, r[10] * 1000.0, r[11] * 1000.0],
        })
        .collect()
}

fn rows_2_70() -> Vec<TurbulenceRow> {
    T2_70.iter().map(|&(h, s, l)| TurbulenceRow { height_m: h, sigma: s, scale: l }).collect()
}

/// Severe profile 10 m – 200 km: Table 2-70, then Table 2-71 (severe) above
/// 1 km. The 1 km row is printed in both tables (checked equal below).
fn severe_profile() -> Vec<TurbulenceRow> {
    let mut v = rows_2_70();
    v.extend(rows_2_71(Intensity::Severe).into_iter().skip(1));
    v
}

#[test]
fn c105_wind_tables() {
    // (a) Isotropy, eq. 2.121: σu²/Lu = σv²/Lv = σw²/Lw. The tabulated
    // values are rounded (σ to 0.01 m/s, L to 1 m), so each ratio carries a
    // relative rounding bound 2·0.005/σ + 0.5/L; two ratios must agree within
    // the sum of their bounds. Applied to the rows below 304.8 m, which the
    // TM derives from the power laws with the isotropy condition (eqs. 2.115
    // – 2.122), and to the rows from 400 m to 900 m, where the table prints
    // equal σ and L for the three components. Not applied to the two
    // 304.8 m rows or the 1000 m row: at 304.8 m the table prints σ = 3.95
    // m/s for all three components below the step while L differs, and
    // 4.37 / 4.37 / 4.39 m/s above it with equal L (worst pairs 3.0 and 1.1
    // rounding bounds apart; the second was found on the first run, see the
    // PR); the 1000 m row comes from Table 2-71, not built with eq. 2.121.
    let rows = rows_2_70();
    let mut checked = 0;
    for (k, r) in rows.iter().enumerate() {
        if k == 11 || k == 12 || r.height_m >= 1000.0 {
            continue;
        }
        let q: Vec<f64> = (0..3).map(|i| r.sigma[i].powi(2) / r.scale[i]).collect();
        let b: Vec<f64> = (0..3).map(|i| 2.0 * 0.005 / r.sigma[i] + 0.5 / r.scale[i]).collect();
        let qmax = q.iter().cloned().fold(0.0, f64::max);
        for i in 0..3 {
            for j in i + 1..3 {
                assert!((q[i] - q[j]).abs() <= (b[i] + b[j]) * qmax, "isotropy at {} m: {q:?}", r.height_m);
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 19);

    // (b) Table 2-71: light + moderate + severe probabilities sum to 1 to
    // print rounding (4 decimals, three terms: ≤ 1.5e-4). The 2 km row
    // prints moderate P = .9790 (sum 1.8811); with .0979 it sums to 1.0000,
    // so the source has a misprint【推導】. P is not used by the generator.
    for r in T2_71 {
        let s = r[3] + r[6] + r[9];
        if r[0] == 2.0 {
            assert!((s - 1.8811).abs() < 1e-12);
            assert!((r[3] + 0.0979 + r[9] - 1.0).abs() <= 1.5e-4);
        } else {
            assert!((s - 1.0).abs() <= 1.5e-4, "P sum at {} km = {s}", r[0]);
        }
    }

    // (c) The 1 km row is the same in both tables (severe).
    let a = rows_2_70().last().copied().unwrap();
    let b = rows_2_71(Intensity::Severe)[0];
    assert_eq!(a, b);

    // (d) Interpolation: exact at rows, right-continuous at steps, linear
    // between rows, None outside; σ and L ≥ 0 everywhere on a fine grid.
    let prof = severe_profile();
    for r in &prof {
        let t = turbulence_at(&prof, r.height_m).unwrap();
        let expect = prof.iter().rev().find(|x| x.height_m == r.height_m).unwrap();
        assert_eq!(t.sigma, expect.sigma);
        assert_eq!(t.scale, expect.scale);
    }
    let below = turbulence_at(&prof, 304.8 - 1e-9).unwrap();
    assert!((below.sigma[0] - 3.95).abs() < 1e-8 && (below.scale[0] - 196.0).abs() < 1e-6);
    let mid = turbulence_at(&prof, 150.0).unwrap();
    assert!((mid.sigma[1] - 0.5 * (2.97 + 3.53)).abs() < 1e-12);
    assert!((mid.scale[2] - 0.5 * (59.0 + 123.0)).abs() < 1e-12);
    assert!(turbulence_at(&prof, 9.99).is_none());
    assert!(turbulence_at(&prof, 200_000.1).is_none());
    assert!(turbulence_at(&prof, f64::NAN).is_none());
    let mut z = 10.0;
    while z <= 200_000.0 {
        let t = try_turbulence_at(&prof, z).unwrap();
        assert!(t.sigma.iter().all(|s| *s >= 0.0) && t.scale.iter().all(|l| *l > 0.0));
        z *= 1.01;
    }
    // Light and moderate rows exist only from 1 km (Table 2-71); below 1 km
    // the TM tabulates severe only (Table 2-70): 【找不到】, no extrapolation.
    for i in [Intensity::Light, Intensity::Moderate] {
        assert!(turbulence_at(&rows_2_71(i), 500.0).is_none());
    }
    // Checked entry points reject bad tables.
    let mut bad = prof.clone();
    bad.swap(3, 4);
    assert!(try_turbulence_at(&bad, 100.0).is_err());
    let mut bad = prof.clone();
    bad[2].scale[0] = 0.0;
    assert!(try_turbulence_at(&bad, 100.0).is_err());
    let mut bad = prof.clone();
    bad.insert(12, bad[12]);
    assert!(try_turbulence_at(&bad, 100.0).is_err(), "three rows at one height");
    assert!(try_turbulence_at(&prof, f64::INFINITY).is_err());
    assert!(try_turbulence_at(&[], 100.0).is_err());
}

// ---- Spectra -------------------------------------------------------------------

/// ∫₀^∞ f(ω) dω with ω = (V/L) eᵗ, trapezoid in t ∈ [−40, 60], step h.
/// All four spectra are smooth in t and decay at both ends at least as
/// e^{−(2/3)t} (t → ∞) and eᵗ (t → −∞); the truncated tails are < 1e-17
/// relative and the trapezoid rule converges exponentially for such
/// integrands.
fn integrate_h(f: impl Fn(f64) -> f64, a: f64, h: f64) -> f64 {
    let n = (100.0 / h).round() as usize;
    let mut s = 0.0;
    for k in 0..=n {
        let t = -40.0 + h * k as f64;
        let w = a * t.exp();
        let wt = if k == 0 || k == n { 0.5 } else { 1.0 };
        s += wt * f(w) * w;
    }
    s * h
}

fn integrate(f: impl Fn(f64) -> f64, a: f64) -> f64 {
    integrate_h(f, a, 0.01)
}

#[test]
fn c105_wind_spectra() {
    let (sigma, l, v) = (2.97, 75.0, 120.0);
    let a = v / l;
    // eq. 2.90 (and its Dryden analogue): the one-sided spectrum integrates
    // to σ². Dryden: closed form, tolerance 1e-9 relative (quadrature).
    // von Kármán: the TM rounds the constant to 1.339; the exact value
    // Γ(1/3)/(√π Γ(5/6)) = 1.33898 changes the integral by 1.5e-5 relative,
    // so the tolerance is 1e-4.
    let s2 = sigma * sigma;
    let du = integrate(|w| dryden_longitudinal_psd(sigma, l, v, w), a);
    let dw = integrate(|w| dryden_lateral_psd(sigma, l, v, w), a);
    let ku = integrate(|w| von_karman_longitudinal_psd(sigma, l, v, w), a);
    let kw = integrate(|w| von_karman_lateral_psd(sigma, l, v, w), a);
    assert!((du / s2 - 1.0).abs() < 1e-9, "Dryden u {du}");
    assert!((dw / s2 - 1.0).abs() < 1e-9, "Dryden w {dw}");
    assert!((ku / s2 - 1.0).abs() < 1e-4, "von Kármán u {ku}");
    assert!((kw / s2 - 1.0).abs() < 1e-4, "von Kármán w {kw}");
    // Convergence: halving the step (0.02 → 0.01) changes no integral by
    // more than 1e-12 relative.
    let kw2 = integrate_h(|w| von_karman_lateral_psd(sigma, l, v, w), a, 0.02);
    let dw2 = integrate_h(|w| dryden_lateral_psd(sigma, l, v, w), a, 0.02);
    assert!((kw2 / kw - 1.0).abs() < 1e-12 && (dw2 / dw - 1.0).abs() < 1e-12);
    println!("C105 wind spectra: ∫Φ/σ² Dryden {:.12} {:.12}, von Kármán {:.8} {:.8}", du / s2, dw / s2, ku / s2, kw / s2);

    // Closed forms of eqs. 2.107 and 2.108 at a few points (independent
    // arithmetic, x = Lω/V).
    for x in [0.0, 0.1, 1.0, 3.0, 30.0] {
        let w = x * a;
        let u = s2 * 2.0 * l / (PI * v) / (1.0 + x * x);
        let lat = s2 * l / (PI * v) * (1.0 + 3.0 * x * x) / (1.0 + x * x).powi(2);
        assert!((dryden_longitudinal_psd(sigma, l, v, w) / u - 1.0).abs() < 1e-14);
        assert!((dryden_lateral_psd(sigma, l, v, w) / lat - 1.0).abs() < 1e-14);
    }
    // TM p. 2-107: as ΩL → 0 the Dryden and von Kármán forms agree; at large
    // ΩL Dryden falls as (ΩL)⁻² and von Kármán as (ΩL)⁻⁵ᐟ³. At x = 1e-3 the
    // two differ by O(x²) ≈ 1e-6 (tolerance 1e-5); the log slope over
    // x ∈ [1e3, 1e4] is within 0.01 of the asymptote (next term O(x⁻²)).
    let x0 = 1e-3 * a;
    assert!((von_karman_longitudinal_psd(sigma, l, v, x0) / dryden_longitudinal_psd(sigma, l, v, x0) - 1.0).abs() < 1e-5);
    assert!((von_karman_lateral_psd(sigma, l, v, x0) / dryden_lateral_psd(sigma, l, v, x0) - 1.0).abs() < 1e-5);
    let slope = |f: &dyn Fn(f64) -> f64| (f(1e4 * a).ln() - f(1e3 * a).ln()) / 10f64.ln();
    let p: [(&dyn Fn(f64) -> f64, f64); 4] = [
        (&|w| dryden_longitudinal_psd(sigma, l, v, w), -2.0),
        (&|w| dryden_lateral_psd(sigma, l, v, w), -2.0),
        (&|w| von_karman_longitudinal_psd(sigma, l, v, w), -5.0 / 3.0),
        (&|w| von_karman_lateral_psd(sigma, l, v, w), -5.0 / 3.0),
    ];
    for (f, s) in p {
        assert!((slope(f) - s).abs() < 0.01);
    }
}

// ---- Generated series ----------------------------------------------------------

/// In-place radix-2 FFT (Cooley–Tukey), n a power of two.
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * c - im[b] * s;
                let ti = re[b] * s + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Welch estimate of the one-sided PSD in ω [(m/s)²/(rad/s)]: Hann window,
/// segments of `n` samples, 50 % overlap. Returns (ω_k, Φ_k) for 0 < k < n/2.
fn welch(x: &[f64], dt: f64, n: usize) -> Vec<(f64, f64)> {
    let w: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos()).collect();
    let u: f64 = w.iter().map(|a| a * a).sum();
    let mut acc = vec![0.0; n / 2];
    let mut segs = 0;
    let mut start = 0;
    while start + n <= x.len() {
        let mut re: Vec<f64> = (0..n).map(|i| x[start + i] * w[i]).collect();
        let mut im = vec![0.0; n];
        fft(&mut re, &mut im);
        for k in 1..n / 2 {
            acc[k] += re[k] * re[k] + im[k] * im[k];
        }
        segs += 1;
        start += n / 2;
    }
    // Two-sided P(f) = dt |X|²/Σw²; one-sided ×2; per rad/s ÷2π.
    (1..n / 2)
        .map(|k| (2.0 * PI * k as f64 / (n as f64 * dt), acc[k] / segs as f64 * dt / u * 2.0 / (2.0 * PI)))
        .collect()
}

/// Band check: in 8 logarithmic bands over [0.3a, 5a] the mean Welch value
/// and the mean model value over the same bins must agree within ±10 %.
/// Statistics: ~2400 half-overlapped segments give ≤ 3 % per bin and less
/// per band; Hann leakage with Δω = 0.077 rad/s against spectral width
/// a ≥ 1 rad/s is < 1 %; aliasing at 5a with ω_Nyquist = 314 rad/s is
/// < 1e-3. The ±10 % band is fixed from these, before the run.
fn band_ok(est: &[(f64, f64)], a: f64, model: impl Fn(f64) -> f64) -> Result<f64, String> {
    let (lo, hi) = ((0.3 * a).ln(), (5.0 * a).ln());
    let mut worst: f64 = 0.0;
    for b in 0..8 {
        let (b0, b1) = (lo + (hi - lo) * b as f64 / 8.0, lo + (hi - lo) * (b + 1) as f64 / 8.0);
        let (mut s, mut m, mut c) = (0.0, 0.0, 0);
        for &(w, p) in est {
            if w.ln() >= b0 && w.ln() < b1 {
                s += p;
                m += model(w);
                c += 1;
            }
        }
        if c == 0 {
            return Err(format!("empty band {b}"));
        }
        let r = s / m;
        worst = worst.max((r - 1.0).abs());
        if (r - 1.0).abs() > 0.10 {
            return Err(format!("band {b} [{:.3}, {:.3}] rad/s: estimate/model = {r:.3}", b0.exp(), b1.exp()));
        }
    }
    Ok(worst)
}

fn autocorr(x: &[f64], lag: usize) -> f64 {
    let n = x.len() - lag;
    (0..n).map(|i| x[i] * x[i + lag]).sum::<f64>() / n as f64
}

#[test]
fn c105_wind_dryden_series() {
    // Table 2-70 at 100 m, severe: σ = (3.33, 2.97, 2.64) m/s, L = (95, 75,
    // 59) m; airspeed 100 m/s; Δt = 0.01 s; 1e7 steps (1e5 s).
    let p = rows_2_70()[9];
    let (v, dt, steps) = (100.0, 0.01, 10_000_000usize);
    let mut g = DrydenGenerator::new(0xD18);
    let mut s: [Vec<f64>; 3] = [Vec::with_capacity(steps), Vec::with_capacity(steps), Vec::with_capacity(steps)];
    for _ in 0..steps {
        let x = g.try_step(&p, v, dt).unwrap();
        for k in 0..3 {
            s[k].push(x[k]);
        }
    }
    for k in 0..3 {
        let a = v / p.scale[k];
        let sig2 = p.sigma[k].powi(2);
        // Variance: the estimate's relative standard deviation for these
        // correlation times is √(1/(aT)) ≤ 0.3 %; tolerance ±3 %.
        let var = autocorr(&s[k], 0);
        assert!((var / sig2 - 1.0).abs() < 0.03, "component {k}: variance {var} vs {sig2}");
        // Autocorrelation (inverse transforms of eqs. 2.107 / 2.108):
        // u: e^{−aτ}; v, w: e^{−aτ}(1 − aτ/2). Normalised, ±0.03.
        for tau in [0.25, 0.5, 1.0, 2.0] {
            let lag = (tau / dt) as usize;
            let r = autocorr(&s[k], lag) / sig2;
            let at = a * tau;
            let model = if k == 0 { (-at).exp() } else { (-at).exp() * (1.0 - at / 2.0) };
            assert!((r - model).abs() < 0.03, "component {k} τ {tau}: {r} vs {model}");
        }
        // Spectrum against eq. 2.107 (u) or 2.108 (v, w).
        let est = welch(&s[k], dt, 8192);
        let res = if k == 0 {
            band_ok(&est, a, |w| dryden_longitudinal_psd(p.sigma[k], p.scale[k], v, w))
        } else {
            band_ok(&est, a, |w| dryden_lateral_psd(p.sigma[k], p.scale[k], v, w))
        };
        let worst = res.unwrap();
        println!("C105 wind Dryden component {k}: variance/σ² = {:.4}, worst band |Φ̂/Φ − 1| = {worst:.4}", var / sig2);
        // Counterexample: the same series fails the other component's
        // spectrum (a first-order filter is not the lateral form, and the
        // reverse).
        let wrong = if k == 0 {
            band_ok(&est, a, |w| dryden_lateral_psd(p.sigma[k], p.scale[k], v, w))
        } else {
            band_ok(&est, a, |w| dryden_longitudinal_psd(p.sigma[k], p.scale[k], v, w))
        };
        println!("  counterexample (other component's spectrum): {:?}", wrong);
        assert!(wrong.is_err(), "component {k} also passes the wrong spectrum");
    }

    // Exact discretisation keeps σ² at a coarse step (aΔt = 0.5); an
    // Euler–Maruyama step of the same process does not: its stationary
    // variance is 1/(1 − aΔt/2) = 4/3 of σ², outside the ±3 % band.
    let a = v / p.scale[0];
    let dtc = 0.5 / a;
    let mut g = DrydenGenerator::new(7);
    let mut rng = starship_core::determinism::SplitMix64(7);
    let (mut sx, mut se, mut xe) = (0.0, 0.0, 0.0);
    let n = 400_000;
    for _ in 0..n {
        let x = g.step(&p, v, dtc)[0] / p.sigma[0];
        sx += x * x;
        xe += -a * xe * dtc + (2.0 * a * dtc).sqrt() * rng.gaussian();
        se += xe * xe;
    }
    println!("C105 wind coarse step aΔt = 0.5: exact {:.4}, Euler {:.4} (σ² = 1)", sx / n as f64, se / n as f64);
    assert!((sx / n as f64 - 1.0).abs() < 0.03, "exact coarse step variance {}", sx / n as f64);
    assert!((se / n as f64 - 1.0).abs() > 0.03, "Euler step passes the variance check");
}

#[test]
fn c105_wind_dryden_determinism() {
    // Same seed → bit-identical gusts along a climb through the severe
    // profile (10 m to 80 km in 400 s) with changing σ, L and airspeed;
    // another seed differs. The
    // FNV-1a hash of the first 20 000 gust triples is pinned so that a later
    // change to the generator or to the PRNG shows up (math::exp, ln, cos
    // are the crate's portable implementations; sqrt is IEEE-exact).
    let prof = severe_profile();
    let run = |seed: u64| {
        let mut g = DrydenGenerator::new(seed);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut out = Vec::new();
        for k in 0..20_000 {
            let t = k as f64 * 0.02;
            let z = 10.0 + 0.5 * t * t;
            let v = 5.0 + 20.0 * t;
            let p = try_turbulence_at(&prof, z).unwrap();
            let x = g.try_step(&p, v, 0.02).unwrap();
            for c in x {
                for b in c.to_bits().to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x0100_0000_01b3);
                }
            }
            out.push(x);
        }
        (h, out)
    };
    let (h1, a) = run(42);
    let (h2, b) = run(42);
    let (h3, _) = run(43);
    assert!(a.iter().zip(&b).all(|(x, y)| x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits())));
    assert_eq!(h1, h2);
    assert_ne!(h1, h3);
    println!("C105 wind determinism hash (seed 42): {h1:#018x}");
    assert_eq!(h1, PINNED_HASH, "generator output changed");

    // V = 0 freezes the field (a = 0): the gust does not change.
    let p = prof[9];
    let mut g = DrydenGenerator::new(1);
    let g0 = g.gust(&p);
    let g1 = g.try_step(&p, 0.0, 0.1).unwrap();
    assert_eq!(g0, g1);
    // Checked step rejects bad input.
    assert!(g.try_step(&p, -1.0, 0.1).is_err());
    assert!(g.try_step(&p, 10.0, 0.0).is_err());
    assert!(g.try_step(&p, f64::NAN, 0.1).is_err());
}

const PINNED_HASH: u64 = 0x3a2f_cae5_bc4b_635c;

// ---- Mean wind from the IGRA statistics --------------------------------------

fn igra() -> serde_json::Value {
    let path = format!("{}/../data/atmosphere/starbase/igra_usm00072250_stats.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Levels from one statistics block ("all_months", or by_month[m]).
fn levels(stats: &serde_json::Value, month: Option<usize>) -> Vec<WindLevel> {
    stats["levels"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| {
            let b = match month {
                None => &l["all_months"],
                Some(m) => &l["by_month"][m],
            };
            let f = |k: &str, s: &str| b[k][s].as_f64();
            Some(WindLevel { gph_m: f("gph", "mean")?, u_mean: f("u", "mean")?, v_mean: f("v", "mean")?, u_sd: f("u", "sd")?, v_sd: f("v", "sd")? })
        })
        .collect()
}

/// Geometric height of geopotential height H (US1976, r0 = 6 356 766 m).
fn geometric(h: f64) -> f64 {
    R0 * h / (R0 - h)
}

#[test]
fn c105_wind_mean_profile() {
    let st = igra();
    let lv = levels(&st, None);
    assert_eq!(lv.len(), 19, "surface + 18 pressure levels (1000 – 5 hPa) with wind statistics");
    assert!(IGRA_FLAG.contains("未解釋的系統差"));
    // Recomputed from the stored statistics: at each level's height the
    // profile returns the stored mean and sd (round trip geometric ↔
    // geopotential: tolerance 1e-9 m/s); halfway in geopotential height it
    // returns the average of the two levels (1e-9).
    for l in &lv {
        let m = try_mean_wind(&lv, geometric(l.gph_m)).unwrap();
        for (a, b) in [(m.u, l.u_mean), (m.v, l.v_mean), (m.u_sd, l.u_sd), (m.v_sd, l.v_sd)] {
            assert!((a - b).abs() < 1e-9, "level {} m': {a} vs {b}", l.gph_m);
        }
        assert_eq!(m.flag, IGRA_FLAG);
    }
    for w in lv.windows(2) {
        let m = mean_wind(&lv, geometric(0.5 * (w[0].gph_m + w[1].gph_m))).unwrap();
        assert!((m.u - 0.5 * (w[0].u_mean + w[1].u_mean)).abs() < 1e-9);
        assert!((m.v - 0.5 * (w[0].v_mean + w[1].v_mean)).abs() < 1e-9);
    }
    // Counterexample: reading the geopotential heights as geometric heights
    // misses the stored values at the upper levels (z − H ≈ 175 m at 35.6
    // km), by more than the tolerance above.
    let top = lv.last().unwrap();
    let naive = mean_wind(&lv, top.gph_m).unwrap();
    assert!((naive.u - top.u_mean).abs() > 1e-6);
    // Outside the levels there is no data.
    assert!(mean_wind(&lv, geometric(lv[0].gph_m) - 1.0).is_none());
    assert!(mean_wind(&lv, geometric(top.gph_m) + 1.0).is_none());
    assert!(try_mean_wind(&lv, 50_000.0).is_err());
    // Monthly blocks build too (January).
    let jan = levels(&st, Some(0));
    assert!(try_mean_wind(&jan, 10_000.0).is_ok());

    // Dispersion (truth atmosphere only): u + k_u σ_u, v + k_v σ_v.
    let d = WindDispersion { k_u: 1.0, k_v: -2.0 };
    for l in &lv[..lv.len() - 1] {
        let m = try_dispersed_wind(&lv, &d, geometric(l.gph_m)).unwrap();
        assert!((m.u - (l.u_mean + l.u_sd)).abs() < 1e-9);
        assert!((m.v - (l.v_mean - 2.0 * l.v_sd)).abs() < 1e-9);
        assert_eq!(m.flag, IGRA_FLAG);
    }
    let z = 12_000.0;
    assert_eq!(dispersed_wind(&lv, &WindDispersion::default(), z), mean_wind(&lv, z));
    assert!(try_dispersed_wind(&lv, &WindDispersion { k_u: f64::NAN, k_v: 0.0 }, z).is_err());

    // Checked entry points reject bad levels.
    let mut bad = lv.clone();
    bad.swap(2, 3);
    assert!(try_mean_wind(&bad, 1000.0).is_err());
    let mut bad = lv.clone();
    bad[4].u_sd = -1.0;
    assert!(try_mean_wind(&bad, 1000.0).is_err());
    let mut bad = lv.clone();
    bad[4].v_mean = f64::NAN;
    assert!(try_mean_wind(&bad, 1000.0).is_err());
    assert!(try_mean_wind(&[], 1000.0).is_err());
    println!("C105 wind: mean profile {} levels, {:.0}–{:.0} m geometric, flag {}", lv.len(), geometric(lv[0].gph_m), geometric(top.gph_m), IGRA_FLAG);
}
