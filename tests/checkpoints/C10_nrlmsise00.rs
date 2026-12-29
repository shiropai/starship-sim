//! C10 — NRLMSISE-00 (spec §13.3).
//! Pass: the Rust port reproduces the official test driver output
//! (data/reference/nrlmsise00/nrlmsise00_output.txt) for all 17 cases.
//! The file prints densities to 4 significant digits (cases 1–15 summary
//! tables) or 3 (cases 16–17), and temperatures to 0.01 K (summary) or
//! 4 significant digits; the port must agree within one unit of the last
//! printed digit (the Fortran runs in single precision, the port in double).
//!
//! One representational exception: where the official file prints 0 because
//! the REAL*4 Fortran underflowed (anomalous O at 100 km, ~3e-42 cm⁻³ in
//! double precision), the port must return a value below the smallest normal
//! REAL*4 number, 1.17549435e-38. This is the reference's number format, not a
//! looser tolerance: no REAL*4 computation can print anything but 0 there.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::nrlmsise00::{gtd7, Input, Output, Switches};

const OUT: &str = include_str!("../../data/reference/nrlmsise00/nrlmsise00_output.txt");

struct Case {
    iyd: i32,
    sec: f64,
    alt: f64,
    lat: f64,
    long: f64,
    lst: f64,
    f107a: f64,
    f107: f64,
    ap: f64,
}

/// Inputs exactly as in nrlmsise00_driver.for DATA statements.
fn driver_cases() -> Vec<Case> {
    let iday = [172, 81, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172];
    let ut = [29000., 29000., 75000., 29000., 29000., 29000., 29000., 29000., 29000., 29000., 29000., 29000., 29000., 29000., 29000.];
    let alt = [400., 400., 1000., 100., 400., 400., 400., 400., 400., 400., 0., 10., 30., 50., 70.];
    let lat = [60., 60., 60., 60., 0., 60., 60., 60., 60., 60., 60., 60., 60., 60., 60.];
    let long = [-70., -70., -70., -70., -70., 0., -70., -70., -70., -70., -70., -70., -70., -70., -70.];
    let lst = [16., 16., 16., 16., 16., 16., 4., 16., 16., 16., 16., 16., 16., 16., 16.];
    let f107a = [150., 150., 150., 150., 150., 150., 150., 70., 150., 150., 150., 150., 150., 150., 150.];
    let f107 = [150., 150., 150., 150., 150., 150., 150., 150., 180., 150., 150., 150., 150., 150., 150.];
    let ap = [4., 4., 4., 4., 4., 4., 4., 4., 4., 40., 4., 4., 4., 4., 4.];
    (0..15)
        .map(|i| Case { iyd: iday[i], sec: ut[i], alt: alt[i], lat: lat[i], long: long[i], lst: lst[i], f107a: f107a[i], f107: f107[i], ap: ap[i] })
        .collect()
}

fn run(c: &Case, ap: [f64; 7], sw: &Switches) -> Output {
    gtd7(&Input { iyd: c.iyd, sec: c.sec, alt: c.alt, glat: c.lat, glong: c.long, stl: c.lst, f107a: c.f107a, f107: c.f107, ap }, sw)
}

/// Parse the three summary tables: label → values for cases 1..=15.
fn summary() -> std::collections::HashMap<String, Vec<(f64, usize)>> {
    let mut map: std::collections::HashMap<String, Vec<(f64, usize)>> = Default::default();
    let labels = ["TINF", "TG", "HE", "O", "N2", "O2", "AR", "H", "N", "ANM O", "RHO"];
    for line in OUT.lines() {
        let l = line.trim_start();
        for lab in labels {
            if l.starts_with(lab) && l[lab.len()..].starts_with(' ') && !(lab == "O" && l.starts_with("O2")) && !(lab == "N" && l.starts_with("N2")) {
                let rest = &l[lab.len()..];
                for tok in rest.split_whitespace() {
                    // significant digits printed after the decimal point
                    let mant = tok.split(['E', 'e']).next().unwrap();
                    let decimals = mant.split('.').nth(1).map(|s| s.len()).unwrap_or(0);
                    map.entry(lab.to_string()).or_default().push((tok.parse().unwrap(), decimals));
                }
            }
        }
    }
    map
}

/// One unit of the last printed digit for a value printed as `v` with `decimals` digits.
const FLT_MIN: f64 = 1.175_494_35e-38;

/// Distance from the official value in units of its last printed digit.
fn err_units(sim: f64, refv: f64, decimals: usize, expo: bool) -> f64 {
    if refv == 0.0 {
        return if sim.abs() < FLT_MIN { 0.0 } else { f64::INFINITY };
    }
    (sim - refv).abs() / unit(refv, decimals, expo)
}

fn unit(v: f64, decimals: usize, exponent_form: bool) -> f64 {
    if exponent_form {
        if v == 0.0 {
            return 1e-300;
        }
        let e = v.abs().log10().floor();
        10f64.powf(e - decimals as f64)
    } else {
        10f64.powf(-(decimals as f64))
    }
}

#[test]
fn c10_cases_1_to_15_match_official_output() {
    let sw = Switches::default();
    let table = summary();
    let mut worst = 0.0f64;
    for (i, c) in driver_cases().iter().enumerate() {
        let o = run(c, [c.ap, 0., 0., 0., 0., 0., 0.], &sw);
        let checks: [(&str, f64, bool); 11] = [
            ("TINF", o.t[0], false),
            ("TG", o.t[1], false),
            ("HE", o.d[0], true),
            ("O", o.d[1], true),
            ("N2", o.d[2], true),
            ("O2", o.d[3], true),
            ("AR", o.d[4], true),
            ("H", o.d[6], true),
            ("N", o.d[7], true),
            ("ANM O", o.d[8], true),
            ("RHO", o.d[5], true),
        ];
        for (lab, sim, expo) in checks {
            let (refv, dec) = table[lab][i];
            let err = err_units(sim, refv, dec, expo);
            worst = worst.max(err);
            assert!(err <= 1.0, "case {} {lab}: sim {sim:.6e}, official {refv:e} (err {err:.2} last-digit units)", i + 1);
        }
    }
    println!("C10: cases 1–15, worst difference = {worst:.3} units of the last printed digit");
}

#[test]
fn c10_cases_16_17_ap_history_mode() {
    // Blocks 16 and 17 in the first section: 8 values, then D(9) T(1) T(2).
    let blocks: Vec<Vec<f64>> = OUT
        .split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .take(17)
        .map(|b| b.split_whitespace().filter_map(|t| t.parse::<f64>().ok()).collect())
        .collect();
    let mut sv = [1.0; 25];
    sv[8] = -1.0; // DATA SW/8*1.,-1.,16*1./
    let sw = Switches::try_from_sv(&sv).unwrap();
    let c = &driver_cases()[0];
    let aph = [100.0; 7];
    for (k, alt) in [(15usize, 400.0), (16, 100.0)] {
        let mut cc = Case { alt, ..*c };
        cc.alt = alt;
        let o = run(&cc, aph, &sw);
        let b = &blocks[k];
        let sim = [o.d[0], o.d[1], o.d[2], o.d[3], o.d[4], o.d[5], o.d[6], o.d[7], o.d[8], o.t[0], o.t[1]];
        for (j, (&s, &r)) in sim.iter().zip(b.iter()).enumerate() {
            let decimals = if j < 9 { 2 } else { 3 };
            let err = err_units(s, r, decimals, true);
            println!("C10 case {}: field {j}: sim {s:.4e} official {r:e} err {err:.2}", k + 1);
            assert!(err <= 1.0, "case {} field {j}: sim {s:e} official {r:e}", k + 1);
        }
    }
}

impl Clone for Case {
    fn clone(&self) -> Self {
        Case { ..*self }
    }
}
impl Copy for Case {}
