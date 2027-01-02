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

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::dispersion::{dispersed_wind, try_dispersed_wind, WindDispersion};
use unwrapped::wind::*;
use std::f64::consts::PI;

// ---- Table transcriptions ----------------------------------------------------
//
// Tables 2-70, 2-71, 2-62 and 2-63 of TM-2008-215633 are transcribed in
// data/reference/tm2008_table2_70_71.yaml with their pages (moved out of this
// file by Duet D-85, docs/duet-review/D-18-review-1.md).

const TABLES: &str = include_str!("../../data/reference/tm2008_table2_70_71.yaml");

fn tables() -> serde_yaml::Value {
    serde_yaml::from_str(TABLES).expect("tm2008_table2_70_71.yaml parses")
}

fn rows_of(key: &str) -> Vec<Vec<f64>> {
    let t = tables();
    t[key]["rows"]
        .as_sequence()
        .unwrap_or_else(|| panic!("{key}.rows"))
        .iter()
        .map(|r| r.as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect())
        .collect()
}

/// TM-2008-215633 Table 2-70, p. 2-116 (boundary layer, severe turbulence):
/// height [m]; σ1 σ2 σ3 [m/s] (u, v, w); L1 L2 L3 [m]. The table prints two
/// values at 304.8 m and 762 m (a step); they are two rows, lower first.
fn t2_70() -> Vec<(f64, [f64; 3], [f64; 3])> {
    rows_of("table_2_70").iter().map(|r| (r[0], [r[1], r[2], r[3]], [r[4], r[5], r[6]])).collect()
}

/// TM-2008-215633 Table 2-71, p. 2-117: altitude [km]; light σh σw P;
/// moderate σh σw P; severe σh σw P; Lh Lw [km]. σ in m/s.
fn t2_71() -> Vec<[f64; 12]> {
    rows_of("table_2_71").iter().map(|r| <[f64; 12]>::try_from(r.as_slice()).unwrap()).collect()
}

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
    t2_71()
        .iter()
        .map(|r| TurbulenceRow {
            height_m: r[0] * 1000.0,
            sigma: [r[c], r[c], r[c + 1]],
            scale: [r[10] * 1000.0, r[10] * 1000.0, r[11] * 1000.0],
        })
        .collect()
}

fn rows_2_70() -> Vec<TurbulenceRow> {
    t2_70().into_iter().map(|(h, s, l)| TurbulenceRow { height_m: h, sigma: s, scale: l }).collect()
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
    // 304.8 m rows or the 1000 m row. The reason is the altitude coverage
    // of the TM tables themselves (D-85 review 1 ruling 1): Table 2-70
    // prints two rows at 304.8 m (and two at 762 m), a step in the table,
    // and Table 2-71 starts at 1 km. (MIL-F-8785C is cited for the
    // low-altitude model edge but not yet read, so no boundary is taken from
    // it: data/reference/mil_f_8785c.yaml.)
    // Table 2-70 steps at 304.8 m: σ = 3.95 m/s on all three
    // components below it with unequal L (the low-altitude form), and
    // 4.37 / 4.37 / 4.39 m/s above it, so neither row is built with eq.
    // 2.121 and isotropy is not a property the table claims there. The
    // 1000 m row comes from Table 2-71, not built with eq. 2.121.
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
    for r in &t2_71() {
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

/// Geodetic latitude of Starbase [rad] (data/vehicle.yaml), as in the atmosphere
/// model's site.
fn lat() -> f64 {
    let v: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    v["launch_site"]["starbase_latitude"]["value"].as_f64().unwrap().to_radians()
}

/// Height of geopotential height `h` with the gravity of the site (D-112;
/// checked in C105_geopotential_height.rs).
fn geometric(h: f64) -> f64 {
    unwrapped::geometric_height(h, lat())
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
        let m = try_mean_wind(&lv, geometric(l.gph_m), lat()).unwrap();
        for (a, b) in [(m.u, l.u_mean), (m.v, l.v_mean), (m.u_sd, l.u_sd), (m.v_sd, l.v_sd)] {
            assert!((a - b).abs() < 1e-9, "level {} m': {a} vs {b}", l.gph_m);
        }
        assert_eq!(m.flag, IGRA_FLAG);
    }
    for w in lv.windows(2) {
        let m = mean_wind(&lv, geometric(0.5 * (w[0].gph_m + w[1].gph_m)), lat()).unwrap();
        assert!((m.u - 0.5 * (w[0].u_mean + w[1].u_mean)).abs() < 1e-9);
        assert!((m.v - 0.5 * (w[0].v_mean + w[1].v_mean)).abs() < 1e-9);
    }
    // Counterexample: reading the geopotential heights as geometric heights
    // misses the stored values at the upper levels (z − H ≈ 175 m at 35.6
    // km), by more than the tolerance above.
    let top = lv.last().unwrap();
    let naive = mean_wind(&lv, top.gph_m, lat()).unwrap();
    assert!((naive.u - top.u_mean).abs() > 1e-6);
    // Outside the levels there is no data.
    assert!(mean_wind(&lv, geometric(lv[0].gph_m) - 1.0, lat()).is_none());
    assert!(mean_wind(&lv, geometric(top.gph_m) + 1.0, lat()).is_none());
    assert!(try_mean_wind(&lv, 50_000.0, lat()).is_err());
    // Monthly blocks build too (January).
    let jan = levels(&st, Some(0));
    assert!(try_mean_wind(&jan, 10_000.0, lat()).is_ok());

    // Dispersion (truth atmosphere only): u + k_u σ_u, v + k_v σ_v.
    let d = WindDispersion { k_u: 1.0, k_v: -2.0 };
    for l in &lv[..lv.len() - 1] {
        let m = try_dispersed_wind(&lv, &d, geometric(l.gph_m), lat()).unwrap();
        assert!((m.u - (l.u_mean + l.u_sd)).abs() < 1e-9);
        assert!((m.v - (l.v_mean - 2.0 * l.v_sd)).abs() < 1e-9);
        assert_eq!(m.flag, IGRA_FLAG);
    }
    let z = 12_000.0;
    assert_eq!(dispersed_wind(&lv, &WindDispersion::default(), z, lat()), mean_wind(&lv, z, lat()));
    assert!(try_dispersed_wind(&lv, &WindDispersion { k_u: f64::NAN, k_v: 0.0 }, z, lat()).is_err());

    // Checked entry points reject bad levels.
    let mut bad = lv.clone();
    bad.swap(2, 3);
    assert!(try_mean_wind(&bad, 1000.0, lat()).is_err());
    let mut bad = lv.clone();
    bad[4].u_sd = -1.0;
    assert!(try_mean_wind(&bad, 1000.0, lat()).is_err());
    let mut bad = lv.clone();
    bad[4].v_mean = f64::NAN;
    assert!(try_mean_wind(&bad, 1000.0, lat()).is_err());
    assert!(try_mean_wind(&[], 1000.0, lat()).is_err());
    println!("C105 wind: mean profile {} levels, {:.0}–{:.0} m geometric, flag {}", lv.len(), geometric(lv[0].gph_m), geometric(top.gph_m), IGRA_FLAG);
}

// ---- Vertical-flight model (Duet D-85, TM §2.3.15) ----------------------------

fn vf() -> serde_yaml::Value {
    tables()["vertical_flight"].clone()
}

fn classical_constants() -> ClassicalGust {
    let c = &vf()["classical"];
    let a = &c["amplitude"];
    ClassicalGust {
        edge_m: c["edge_m"]["value"].as_f64().unwrap(),
        amplitude_low: a["low_ms"].as_f64().unwrap(),
        amplitude_high: a["high_ms"].as_f64().unwrap(),
        hb_low_m: a["hb_low_m"].as_f64().unwrap(),
        hb_high_m: a["hb_high_m"].as_f64().unwrap(),
    }
}

#[test]
fn c105_flight_regime() {
    // §2.3.15 (p. 2-118): ≤ 30° from the local vertical → vertical-flight
    // model; ≤ 30° from the local horizontal → horizontal-flight model; in
    // between, both. Descending paths count from the downward vertical.
    let lim = vf()["regime_limit_deg"]["value"].as_f64().unwrap().to_radians();
    assert!((lim - PI / 6.0).abs() < 1e-15);
    // Exact 60°/120°/150° sit on the boundary only up to f64 rounding of
    // to_radians(), so the cases step 0.1° inside; 30° itself is exact.
    let deg = |d: f64| d.to_radians();
    let cases = [
        (0.0, FlightRegime::Vertical),
        (29.9, FlightRegime::Vertical),
        (30.0, FlightRegime::Vertical),
        (30.1, FlightRegime::Both),
        (45.0, FlightRegime::Both),
        (59.9, FlightRegime::Both),
        (60.1, FlightRegime::Horizontal),
        (90.0, FlightRegime::Horizontal),
        (119.9, FlightRegime::Horizontal),
        (135.0, FlightRegime::Both),
        (150.1, FlightRegime::Vertical),
        (180.0, FlightRegime::Vertical),
    ];
    for (d, want) in cases {
        assert_eq!(try_flight_regime(deg(d), lim).unwrap(), want, "{d}°");
    }
    // Counterexample: a version that forgets descending flight (only
    // θ ≤ 30° is vertical) is caught at 150° and 180°.
    let bad = |t: f64| if t <= lim { FlightRegime::Vertical } else if (PI / 2.0 - t).abs() <= lim { FlightRegime::Horizontal } else { FlightRegime::Both };
    assert!(cases.iter().any(|&(d, w)| bad(deg(d)) != w));
    // Domain.
    assert!(try_flight_regime(-0.1, lim).is_err());
    assert!(try_flight_regime(PI + 0.1, lim).is_err());
    assert!(try_flight_regime(f64::NAN, lim).is_err());
    assert!(try_flight_regime(0.0, 0.0).is_err());
    assert!(try_flight_regime(0.0, PI / 4.0).is_err());
}

#[test]
fn c105_classical_nasa_gust() {
    let g = classical_constants();
    // Eq. 2.74 written out independently: A = 6 below 300 m, 3/700 (Hb − 300)
    // + 6 between, 9 above 1,000 m (p. 2-77).
    let eq274 = |hb: f64| if hb < 300.0 { 6.0 } else if hb <= 1000.0 { 3.0 / 700.0 * (hb - 300.0) + 6.0 } else { 9.0 };
    for hb in [0.0, 150.0, 299.9, 300.0, 450.0, 650.0, 999.9, 1000.0, 1000.1, 5000.0] {
        assert!((classical_amplitude(&g, hb) - eq274(hb)).abs() < 1e-12, "Hb = {hb}");
    }
    // Eq. 2.73 shape: 0 at the base and the top, A/2 half-way up each edge,
    // A on the plateau, continuous at the four joints.
    let (a, hb) = (classical_amplitude(&g, 1200.0), 1200.0);
    let lam = vf()["classical"]["lambda_m"]["max"].as_f64().unwrap();
    let f = |h: f64| try_classical_gust(&g, a, hb, lam, h).unwrap();
    assert_eq!(f(hb - 1.0), 0.0);
    assert!(f(hb).abs() < 1e-12 && f(hb + lam).abs() < 1e-12);
    assert!((f(hb + 15.0) - a / 2.0).abs() < 1e-12);
    assert!((f(hb + lam - 15.0) - a / 2.0).abs() < 1e-12);
    for h in [hb + 30.0, hb + 100.0, hb + lam - 30.0] {
        assert!((f(h) - a).abs() < 1e-12, "plateau at {h}");
    }
    for j in [hb + 30.0, hb + lam - 30.0] {
        assert!((f(j - 1e-9) - f(j + 1e-9)).abs() < 1e-6, "joint at {j}");
    }
    // Counterexample: an edge built over 2·30 m (the Air Force 1-cos rise of
    // §2.3.7.1 is slower) is not the classical gust: wrong at Hb + 30 m.
    let slow = |h: f64| a / 2.0 * (1.0 - (PI / 60.0 * (h - hb)).cos());
    assert!((slow(hb + 30.0) - f(hb + 30.0)).abs() > 1.0);
    // The shortest gust (λ = 60 m) has no plateau; λ < 2·edge is refused.
    let lmin = vf()["classical"]["lambda_m"]["min"].as_f64().unwrap();
    assert!((try_classical_gust(&g, a, hb, lmin, hb + 30.0).unwrap() - a).abs() < 1e-12);
    assert!(try_classical_gust(&g, a, hb, lmin - 1.0, hb).is_err());
    assert!(try_classical_gust(&g, -1.0, hb, lam, hb).is_err());
    assert!(try_classical_gust(&g, a, hb, lam, f64::NAN).is_err());
}

#[test]
fn c105_nasa1997_gust_against_table_2_63() {
    // Table 2-63 (p. 2-81) is the TM's own evaluation of eq. 2.82 (p. 2-80)
    // with σh and Lh of Table 2-62 (p. 2-79); both tables are independent of
    // this code. Threshold fixed before the run: every printed cell within its
    // print rounding (0.005 m/s) of the code's value, for the k that
    // reproduces the table.
    let t = tables();
    let t62: Vec<Vec<f64>> = rows_of("table_2_62");
    let dms: Vec<f64> = t["table_2_63"]["dm_m"].as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    let k_printed = vf()["nasa1997"]["k"]["value"].as_f64().unwrap();
    let mut cells = 0;
    let (mut rmin, mut rmax, mut worst27) = (f64::MAX, 0.0f64, 0.0f64);
    for row in t["table_2_63"]["rows"].as_sequence().unwrap() {
        let alt = row["alt_km"].as_f64().unwrap();
        let p = t62.iter().find(|r| r[0] == alt).expect("Table 2-62 row");
        let (sigma, scale) = (p[1], p[3] * 1000.0);
        for (dm, vm) in dms.iter().zip(row["vm"].as_sequence().unwrap()) {
            let vm = vm.as_f64().unwrap();
            let printed = try_nasa1997_magnitude(k_printed, sigma, scale, *dm).unwrap();
            let r = vm / printed;
            rmin = rmin.min(r);
            rmax = rmax.max(r);
            worst27 = worst27.max((vm - nasa1997_magnitude(2.7, sigma, scale, *dm)).abs());
            cells += 1;
        }
    }
    assert_eq!(cells, 90);
    // The table matches k = 2.7 to print rounding【推導】, not the k = 2.8
    // printed in assumption (1): every cell is 0.962 – 0.966 of the k = 2.8
    // value (2.7/2.8 = 0.964). Kept as a record of fact. D-85 review 1
    // ruling 2: the nominal k is the printed 2.8 (not chosen as the larger
    // gust). Review D-85-2 / G-19: the original authors' CR-1998-208859 §6.2
    // p. 86 also prints 2.8, so the 2.7 of the table is a presumed (推定)
    // tabulation slip; the flag says presumed, not verified.
    assert_eq!(k_printed, 2.8);
    assert_eq!(vf()["nasa1997"]["flag"].as_str(), Some("主值 k = 2.8；Table 2-63 的 2.7 為推定製表誤代（未見官方勘誤）"));
    assert!(NASA1997_K_FLAG.starts_with("主值 k = 2.8；Table 2-63 的 2.7 為推定製表誤代（未見官方勘誤）"));
    assert!(NASA1997_K_FLAG.contains("推定") && !NASA1997_K_FLAG.contains("已核對"));
    println!("C105 NASA 1997 gust: Table 2-63 / eq. 2.82 (k = {k_printed}) = {rmin:.4} – {rmax:.4}; max |table − eq. 2.82 (k = 2.7)| = {worst27:.4} m/s");
    assert!(worst27 <= 0.005 + 1e-9, "Table 2-63 vs eq. 2.82 with k = 2.7: {worst27}");
    assert!(rmin > 0.96 && rmax < 0.967);
    // Counterexample: eq. 2.82 without the square root (the fractional
    // variance instead of the fractional standard deviation) misses the table
    // by far more than rounding.
    let no_sqrt = |s: f64, l: f64, dm: f64| 2.7 * s * (1.0 - 2.0 / PI * (l / (PI * dm)).atan());
    let p = &t62[0];
    assert!((no_sqrt(p[1], p[3] * 1000.0, 30.0) - 4.12).abs() > 1.0);
    // Eq. 2.77: the 1-cos gust peaks at Vm at d = dm and is zero at both ends.
    let vm = 9.0;
    assert!((one_minus_cos_gust(vm, 60.0, 60.0) - vm).abs() < 1e-12);
    assert!(one_minus_cos_gust(vm, 60.0, 0.0).abs() < 1e-12 && one_minus_cos_gust(vm, 60.0, 120.0).abs() < 1e-12);
    assert_eq!(one_minus_cos_gust(vm, 60.0, 120.1), 0.0);
    // Domain.
    assert!(try_nasa1997_magnitude(2.8, 5.7, 832.0, 0.0).is_err());
    assert!(try_nasa1997_magnitude(2.8, 5.7, -1.0, 30.0).is_err());
    assert!(try_nasa1997_magnitude(f64::NAN, 5.7, 832.0, 30.0).is_err());
}

// ---- Mean wind above the IGRA top from ERA5 (Duet D-85) -----------------------

/// SHA-256 (FIPS 180-4), written out so the test can check the ERA5 files
/// against manifest.yaml without a new dependency. Checked below against the
/// FIPS 180-4 example "abc".
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for c in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([c[4 * i], c[4 * i + 1], c[4 * i + 2], c[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// An ERA5 extract CSV, checked against the SHA-256 in manifest.yaml.
fn era5_csv(name: &str) -> String {
    let dir = format!("{}/../data/reference/era5", env!("CARGO_MANIFEST_DIR"));
    let man: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(format!("{dir}/manifest.yaml")).unwrap()).unwrap();
    let want = man["outputs"][name].as_str().unwrap_or_else(|| panic!("manifest has no sha256 of {name}"));
    let bytes = std::fs::read(format!("{dir}/{name}")).unwrap();
    assert_eq!(sha256_hex(&bytes), want, "{name} does not match manifest.yaml");
    String::from_utf8(bytes).unwrap()
}

/// Minutes since 2000-01-01T00:00Z of "YYYY-MM-DDTHH:MMZ".
fn minutes(t: &str) -> i64 {
    let n = |a: usize, b: usize| t[a..b].parse::<i64>().unwrap();
    let (y, mo, d) = (n(0, 4), n(5, 7), n(8, 10));
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mut days = (2000..y).map(|y| if leap(y) { 366 } else { 365 }).sum::<i64>() + cum[(mo - 1) as usize] + d - 1;
    if mo > 2 && leap(y) {
        days += 1;
    }
    days * 1440 + n(11, 13) * 60 + n(14, 16)
}

/// Flight `f`: (liftoff, [(valid time, levels sorted by height)] × 2).
fn era5_flight(csv: &str, f: u32) -> (String, Vec<(String, Vec<Era5Level>)>) {
    let mut liftoff = String::new();
    let mut by_time: Vec<(String, Vec<Era5Level>)> = Vec::new();
    for line in csv.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        if c[0].parse::<u32>().unwrap() != f {
            continue;
        }
        liftoff = c[1].to_string();
        let l = Era5Level { zh_m: c[4].parse().unwrap(), u: c[6].parse().unwrap(), v: c[7].parse().unwrap() };
        match by_time.iter_mut().find(|(t, _)| t == c[2]) {
            Some((_, v)) => v.push(l),
            None => by_time.push((c[2].to_string(), vec![l])),
        }
    }
    for (_, v) in by_time.iter_mut() {
        v.sort_by(|a, b| a.zh_m.partial_cmp(&b.zh_m).unwrap());
    }
    by_time.sort_by_key(|(t, _)| minutes(t));
    (liftoff, by_time)
}

#[test]
fn c105_flight_day_mean_wind_from_era5() {
    // D-85 review 1 ruling 3 and supervisor round 7 follow-up 2: a flight's
    // mean wind is the flight-day ERA5 profile over the whole column; the
    // IGRA climatology is not joined to it (kept for statistics and Monte
    // Carlo). Independent check: the stored ERA5 levels come back at their
    // own heights, and the time blend is recomputed by hand.
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let csv = era5_csv("flight_day_profiles.csv");
    let lv = levels(&igra(), None);
    let igra_top = lv.last().unwrap().gph_m;
    let mut report = Vec::new();
    for f in 7..=14u32 {
        let (liftoff, an) = era5_flight(&csv, f);
        assert_eq!(an.len(), 2, "Flight {f}: two bracketing analyses");
        assert_eq!(an[0].1.len(), 37, "Flight {f}: 37 pressure levels");
        let (t0, t1, tl) = (minutes(&an[0].0), minutes(&an[1].0), minutes(&liftoff));
        assert!(t0 <= tl && tl <= t1 && t1 - t0 == 60, "Flight {f}: analyses bracket liftoff");
        let w = (tl - t0) as f64 / 60.0;
        let prof = era5_time_blend(&an[0].1, &an[1].1, w);
        let flag = if f >= 12 { ERA5T_FLAG } else { ERA5_FLAG };
        let (bottom, era_top) = (prof[0].zh_m, prof.last().unwrap().zh_m);
        // Every ERA5 level's wind comes back at its own height (1e-9 m/s),
        // with the ERA5 flag, below and above the IGRA top alike. (The
        // bottom level is checked 1 mm above it and the top level 1 mm below
        // it: the geometric ↔ geopotential round trip can land a hair
        // outside, where the held value or the zero applies.)
        for l in prof.iter().filter(|l| l.zh_m < era_top) {
            let h = if l.zh_m == bottom { l.zh_m + 1e-3 } else { l.zh_m };
            let m = try_flight_day_mean_wind(&prof, flag, geometric(h), lat()).unwrap();
            let tol = if l.zh_m == bottom { 1e-3 } else { 1e-9 };
            assert!((m.u - l.u).abs() < tol && (m.v - l.v).abs() < tol, "Flight {f} at {} m'", l.zh_m);
            assert_eq!(m.flag, flag);
        }
        let lt = prof.last().unwrap();
        let m = flight_day_mean_wind(&prof, flag, geometric(era_top) - 1e-3, lat()).unwrap();
        assert!((m.u - lt.u).abs() < 1e-3 && (m.v - lt.v).abs() < 1e-3 && m.flag == flag, "Flight {f} at the ERA5 top");
        // Time blend recomputed by hand at the bottom and top levels.
        for k in [0, 36] {
            let (a, b) = (an[0].1[k], an[1].1[k]);
            assert!((prof[k].u - (a.u * (1.0 - w) + b.u * w)).abs() < 1e-12 && (prof[k].v - (a.v * (1.0 - w) + b.v * w)).abs() < 1e-12);
        }
        // Below the lowest level: that level's wind, flagged 【推導】.
        let m = flight_day_mean_wind(&prof, flag, 0.0, lat()).unwrap();
        assert!(bottom > 0.0, "Flight {f}: 1000 hPa above the ground");
        assert_eq!((m.u, m.v, m.flag), (prof[0].u, prof[0].v, BELOW_ERA5_FLAG));
        // Above the top level given: zero with its flag (listed for C35). The
        // model levels above 1 hPa are joined in C105_flight_environment.rs.
        let m = flight_day_mean_wind(&prof, flag, geometric(era_top) + 1.0, lat()).unwrap();
        assert_eq!((m.u, m.v, m.flag), (0.0, 0.0, NO_DATA_FLAG));
        // Not the IGRA climatology: at the IGRA top the flight-day wind is the
        // ERA5 value, whatever the climatological mean is (reported).
        let z = geometric(igra_top);
        let fd = flight_day_mean_wind(&prof, flag, z, lat()).unwrap();
        let clim = mean_wind(&lv, z, lat()).unwrap();
        assert_eq!(fd.flag, flag);
        report.push(format!("F{f} ERA5 − IGRA mean at {igra_top:.0} m': Δu {:+.1} Δv {:+.1}; 1000 hPa at {bottom:.0} m'; 1 hPa at {era_top:.0} m'", fd.u - clim.u, fd.v - clim.v));
    }
    // Counterexamples. (1) The rejected join (IGRA climatology below its top,
    // ERA5 above) gives the climatological mean, not the flight-day wind, at
    // low altitude: it would fail the level check above.
    let (liftoff, an) = era5_flight(&csv, 7);
    let w = (minutes(&liftoff) - minutes(&an[0].0)) as f64 / 60.0;
    let prof = era5_time_blend(&an[0].1, &an[1].1, w);
    let joined = |z: f64| mean_wind(&lv, z, lat()).unwrap_or_else(|| flight_day_mean_wind(&prof, ERA5_FLAG, z, lat()).unwrap());
    let l = prof[5];
    assert!((joined(geometric(l.zh_m)).u - l.u).abs() > 1e-6, "the join should differ from the flight-day wind");
    // (2) Reading ERA5 geopotential heights as geometric heights misses the
    // stored wind at the upper levels (z − H ≈ 350 m at 47 km).
    let l = an[0].1[an[0].1.len() - 2];
    let naive = flight_day_mean_wind(&an[0].1, ERA5_FLAG, l.zh_m, lat()).unwrap();
    assert!((naive.u - l.u).abs() > 1e-6);
    // Flight 15: no liftoff time in the manifest, so no ERA5 flight-day
    // profile in the extract; it is flagged (its flight-day wind would come
    // from the radiosonde of the day, not in this PR).
    assert!(!csv.lines().skip(1).any(|r| r.starts_with("15,")));
    assert!(flight_day_mean_wind(&[], NO_LIFTOFF_FLAG, 1000.0, lat()).is_none());
    assert!(NO_LIFTOFF_FLAG.contains("無升空時刻") && ERA5T_FLAG.contains("ERA5T 初步"));
    assert!(ERA5_FLAG.contains("Contains modified Copernicus Climate Change Service information"));
    assert!(BELOW_ERA5_FLAG.contains("【推導】") && NO_DATA_FLAG.contains("模式層頂以上沒有資料"));
    // Domain.
    assert!(try_flight_day_mean_wind(&[], ERA5_FLAG, 1000.0, lat()).is_err());
    let mut bad = an[0].1.clone();
    bad.swap(3, 4);
    assert!(try_flight_day_mean_wind(&bad, ERA5_FLAG, 40_000.0, lat()).is_err());
    let mut nan = an[0].1.clone();
    nan[2].u = f64::NAN;
    assert!(try_flight_day_mean_wind(&nan, ERA5_FLAG, 40_000.0, lat()).is_err());
    assert!(try_flight_day_mean_wind(&an[0].1, ERA5_FLAG, f64::NAN, lat()).is_err());
    for r in &report {
        println!("C105 flight-day wind: {r}");
    }
}

/// One analysis hour of flight_day_surface.csv.
struct SurfaceHour {
    valid: String,
    zsfc_m: f64,
    t2m: f64,
    sp: f64,
    u10: f64,
    v10: f64,
}

fn era5_surface(csv: &str, f: u32) -> Vec<SurfaceHour> {
    assert_eq!(csv.lines().next().unwrap(), "flight,liftoff_utc,valid_time_utc,zsfc_m,t2m_K,sp_Pa,u10_ms,v10_ms");
    csv.lines()
        .skip(1)
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|c| c[0].parse::<u32>().unwrap() == f)
        .map(|c| {
            let x = |i: usize| c[i].parse::<f64>().unwrap();
            SurfaceHour { valid: c[2].to_string(), zsfc_m: x(3), t2m: x(4), sp: x(5), u10: x(6), v10: x(7) }
        })
        .collect()
}

#[test]
fn c105_flight_day_wind_reaches_10_m() {
    // C98 ERA5 wiring: the flight-day 10 m wind is the lowest point of the
    // profile, so the wind is interpolated from 10 m to 1000 hPa and held
    // only below 10 m.
    // Pass: for Flights 7-14 the surface hours are the profile hours; the
    // height of 1000 hPa above the model surface agrees with the hypsometric
    // equation from sp and t2m within 2 % + 1 m; the wind at 10 m is the
    // stored 10 m wind and half-way to 1000 hPa the mean of the two (1e-9
    // m/s, ERA5 flag); below 10 m it is the 10 m wind with BELOW_ERA5_FLAG;
    // at and above 1000 hPa nothing changes.
    const R_DRY: f64 = 287.05; // J/(kg K), dry air; humidity is inside the tolerance
    const G0: f64 = 9.80665;
    let (pcsv, scsv) = (era5_csv("flight_day_profiles.csv"), era5_csv("flight_day_surface.csv"));
    for f in 7..=14u32 {
        let (_, an) = era5_flight(&pcsv, f);
        let sfc = era5_surface(&scsv, f);
        assert_eq!(sfc.len(), 2, "Flight {f}");
        let flag = if f >= 12 { ERA5T_FLAG } else { ERA5_FLAG };
        for ((valid, prof), s) in an.iter().zip(&sfc) {
            assert_eq!(valid, &s.valid, "Flight {f}: same analysis hour");
            let depth = prof[0].zh_m - s.zsfc_m;
            let hyps = R_DRY * s.t2m / G0 * (s.sp / 1.0e5).ln();
            assert!((depth - hyps).abs() < 0.02 * depth + 1.0, "Flight {f} {valid}: 1000 hPa {depth:.1} m above the surface, hypsometric {hyps:.1} m");

            let low = surface_wind_level(s.zsfc_m, s.u10, s.v10);
            let full = try_with_surface_wind(low, prof).unwrap();
            assert_eq!(full.len(), 38);
            let at = |h: f64| try_flight_day_mean_wind(&full, flag, geometric(h), lat()).unwrap();
            let m = at(s.zsfc_m + 10.0 + 1e-6);
            assert!((m.u - s.u10).abs() < 1e-6 && (m.v - s.v10).abs() < 1e-6 && m.flag == flag, "Flight {f} at 10 m");
            let m = at(0.5 * (low.zh_m + prof[0].zh_m));
            assert!((m.u - 0.5 * (s.u10 + prof[0].u)).abs() < 1e-9 && (m.v - 0.5 * (s.v10 + prof[0].v)).abs() < 1e-9 && m.flag == flag);
            let m = at(s.zsfc_m);
            assert_eq!((m.u, m.v, m.flag), (s.u10, s.v10, BELOW_ERA5_FLAG));
            for l in &prof[1..36] {
                assert_eq!(at(l.zh_m), try_flight_day_mean_wind(prof, flag, geometric(l.zh_m), lat()).unwrap());
            }
            // Counterexample: without the 10 m point the 1000 hPa wind is
            // held to the ground, which is stronger than the 10 m wind.
            let held = flight_day_mean_wind(prof, flag, geometric(low.zh_m), lat()).unwrap();
            let (vh, v10) = (held.u.hypot(held.v), s.u10.hypot(s.v10));
            assert!(held.flag == BELOW_ERA5_FLAG && vh - v10 > 0.1, "Flight {f}: held {vh:.2} m/s, 10 m {v10:.2} m/s");
            println!("C105 10 m wind: F{f} {valid} 10 m {v10:.2} m/s, 1000 hPa {vh:.2} m/s at {depth:.0} m above the surface");
        }
    }
    // Domain: a surface point at or above the lowest level, or not finite.
    let (_, an) = era5_flight(&pcsv, 7);
    let prof = &an[0].1;
    assert!(try_with_surface_wind(surface_wind_level(prof[0].zh_m, 1.0, 1.0), prof).is_err());
    assert!(try_with_surface_wind(surface_wind_level(f64::NAN, 1.0, 1.0), prof).is_err());
    assert!(try_with_surface_wind(surface_wind_level(2.0, f64::NAN, 1.0), prof).is_err());
    assert!(try_with_surface_wind(surface_wind_level(2.0, 1.0, 1.0), &[]).is_err());
}
