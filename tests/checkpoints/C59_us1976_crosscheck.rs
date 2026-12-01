//! C59 — Independent cross-check of the hand-transcribed US1976 table (spec §15.4).
//! Pass: an independent computation — numerical integration of the
//! hydrostatic equation dP/dH = −g₀′M₀P/(R*T) through the Table 4 temperature
//! profile, written here without using core::env::us1976 — agrees with every
//! transcribed Table I row (data/reference/us1976_table1.yaml) within 1e−4
//! relative in T, P and ρ, and with the closed-form implementation at every
//! layer boundary within 1e−4. A transcription slip in one digit would fail.

use starship_core::env::us1976::at_geometric;

// Report Table 2 / Table 3 / Table 4 values, re-typed here on purpose so the
// check does not share code with the implementation under test.
const R_STAR: f64 = 8.31432e3;
const G0P: f64 = 9.80665;
const R0: f64 = 6.356766e6;
const T0: f64 = 288.15;
const P0: f64 = 1.013250e5;
const M0: f64 = 28.9644; // report value (Table 3 composition gives 28.96442)
const HB: [f64; 8] = [0.0, 11e3, 20e3, 32e3, 47e3, 51e3, 71e3, 84.852e3];
const LB: [f64; 7] = [-6.5e-3, 0.0, 1.0e-3, 2.8e-3, 0.0, -2.8e-3, -2.0e-3];

fn temp(h: f64) -> f64 {
    let mut t = T0;
    for b in 0..7 {
        let top = HB[b + 1];
        if h <= top || b == 6 {
            return t + LB[b] * (h - HB[b]);
        }
        t += LB[b] * (top - HB[b]);
    }
    unreachable!()
}

/// ln P at geopotential height `h` by RK4 on d(lnP)/dH = −g₀′M₀/(R*T(H)),
/// stepping layer by layer so no step straddles a kink.
fn ln_p(h: f64) -> f64 {
    let k = G0P * M0 / R_STAR;
    let f = |x: f64| -k / temp(x);
    let mut lp = P0.ln();
    let mut x = 0.0;
    for b in 0..7 {
        let end = HB[b + 1].min(h);
        if end <= x {
            break;
        }
        let n = 2000;
        let dh = (end - x) / n as f64;
        for _ in 0..n {
            let k1 = f(x);
            let k2 = f(x + 0.5 * dh);
            let k4 = f(x + dh);
            lp += dh / 6.0 * (k1 + 4.0 * k2 + k4);
            x += dh;
        }
        x = end;
    }
    lp
}

fn independent(z: f64) -> (f64, f64, f64) {
    let h = R0 * z / (R0 + z);
    let t = temp(h);
    let p = ln_p(h).exp();
    (t, p, p * M0 / (R_STAR * t))
}

fn rows() -> Vec<(f64, f64, f64, f64)> {
    let text = include_str!("../../data/reference/us1976_table1.yaml");
    text.lines()
        .filter(|l| l.trim_start().starts_with("- { z:"))
        .map(|line| {
            let get = |key: &str| -> f64 {
                let s = line.find(&format!("{key}:")).unwrap() + key.len() + 1;
                let rest = &line[s..];
                rest[..rest.find(',').unwrap()].trim().parse().unwrap()
            };
            (get("z"), get("t"), get("p_mb") * 100.0, get("rho"))
        })
        .collect()
}

#[test]
fn c59_transcribed_rows_match_independent_integration() {
    let mut worst = 0.0f64;
    for (z, t, p, rho) in rows() {
        let (ti, pi, ri) = independent(z);
        for (name, a, b) in [("T", ti, t), ("P", pi, p), ("rho", ri, rho)] {
            let rel = ((a - b) / b).abs();
            worst = worst.max(rel);
            assert!(rel <= 1e-4, "{name} at {z} m: integrated {a:.6e}, transcribed {b:.6e} ({rel:.2e})");
        }
    }
    println!("C59: transcribed rows vs independent integration: worst {worst:.2e}");
}

#[test]
fn c59_closed_form_matches_at_layer_boundaries() {
    let mut worst = 0.0f64;
    for &h in &HB[1..7] {
        let z = R0 * h / (R0 - h); // geometric altitude of the boundary
        let a = at_geometric(z).unwrap();
        let (t, p, r) = independent(z);
        for (x, y) in [(a.temperature, t), (a.pressure, p), (a.density, r)] {
            worst = worst.max(((x - y) / y).abs());
        }
    }
    println!("C59: closed form vs integration at 6 layer boundaries: worst {worst:.2e}");
    assert!(worst <= 1e-4);
}

#[test]
fn c59_detects_a_one_digit_transcription_slip() {
    // Changing one digit of a transcribed pressure (5.4048e2 → 5.4148e2 mb at 5 km) must fail.
    let (z, _, p, _) = rows().into_iter().find(|r| r.0 == 5000.0).unwrap();
    let (_, pi, _) = independent(z);
    let slipped = p + 100.0 * 0.01e2;
    assert!(((pi - slipped) / slipped).abs() > 1e-4);
}
