//! C132 part 1 (Duet D-25), review 2 section 3: the LI-900 conductivity of
//! NASA RP-1289 (p. 15-3, PDF p. 183, through the thickness, in air) against
//! the steady-state effective conductivity measured by Daryabeigi, Knutson &
//! Cunnington 2011 (NTRS 20110002877, Fig. 11, PDF p. 9; through the
//! thickness, in nitrogen), an independent source.
//!
//! The plan (points, cold-side temperature, stated uncertainty, density,
//! direction, gas and formula) was committed before any value was read:
//! data/reference/c132/li900_keff_plan.yaml. The points were read from the
//! vector paths of the PDF by data/reference/c132/digitize_daryabeigi2011_fig11.py.
//!
//! Model value: kbar = (1/(T_H − T_B)) ∫_{T_B}^{T_H} k_RP(T, p) dT (eq. (2) of
//! the paper), integrated in closed form over the piecewise-linear table
//! (exact), cross-checked here against a midpoint sum. T_B = 333.6 K for
//! every point (only the average is given), rerun at 333.6 ± 8.5 K.
//! Ratio r = kbar / k_e is listed for every point; none is left out. There is
//! no pass threshold on r (review 2: report only; the table is not changed
//! because of the result). What is asserted: the points match the plan's test
//! matrix, the reading uncertainty is small against each point's own
//! uncertainty, and the integration is right.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::tps::{Conductivity, ConductivityTable};

type Y = serde_yaml::Value;

const K_BTU: f64 = 1.730734666; // W/(m K) per Btu_IT/(ft h R)
const TORR_PER_ATM: f64 = 760.0;

fn yaml(name: &str) -> Y {
    let path = format!("{}/../data/reference/c132/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn nums(v: &Y) -> Vec<f64> {
    v.as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

/// RP-1289 LI-900 k(T, p) in its printed units (T in R, k in Btu/(ft h R), p in atm).
fn li900() -> ConductivityTable {
    let m = &yaml("rp1289_materials.yaml")["materials"]["li900"]["k"];
    let rows = m["rows"].as_sequence().unwrap().iter().map(nums).collect();
    ConductivityTable { t: nums(&m["t_r"]), p: nums(&m["p_atm"]), k: rows }
}

/// ∫ k dT over [a, b] (R) at pressure p, exact for the table (linear in T
/// between rows at any fixed p, constant beyond the ends).
fn integral(tab: &ConductivityTable, a: f64, b: f64, p: f64) -> f64 {
    let mut knots: Vec<f64> = tab.t.iter().copied().filter(|&t| t > a && t < b).collect();
    knots.insert(0, a);
    knots.push(b);
    knots.windows(2).map(|w| 0.5 * (w[1] - w[0]) * (tab.eval(w[0], p) + tab.eval(w[1], p))).sum()
}

fn mean_k_si(tab: &ConductivityTable, tb_k: f64, th_k: f64, p_atm: f64) -> f64 {
    let (a, b) = (tb_k * 1.8, th_k * 1.8);
    integral(tab, a, b, p_atm) / (b - a) * K_BTU
}

#[test]
fn c132_li900_conductivity_against_measured() {
    let plan = yaml("li900_keff_plan.yaml");
    let data = yaml("li900_keff_daryabeigi2011.yaml");
    assert_eq!(plan["source"]["pdf_sha256"], data["source"]["pdf_sha256"]);
    let tab = li900();
    let tb = plan["points"]["cold_side"]["value_k"].as_f64().unwrap();
    let dtb = plan["points"]["cold_side"]["spread_k"].as_f64().unwrap();
    let pressures = nums(&plan["points"]["pressures_torr"]);
    let all = nums(&plan["points"]["hot_side_nominal_k"]["all_pressures"]);
    let only = nums(&plan["points"]["hot_side_nominal_k"]["only_0_001_torr"]);
    let pts = data["points"].as_sequence().unwrap();
    // Every point of the plan's matrix is there, and nothing else.
    for &p in &pressures {
        let mut nominal = all.clone();
        if p == 0.001 {
            nominal.extend(&only);
        }
        let mine: Vec<f64> = pts.iter().filter(|q| q["p_torr"].as_f64() == Some(p)).map(|q| q["t_h_k"].as_f64().unwrap()).collect();
        assert_eq!(mine.len(), nominal.len(), "{p} torr");
        for th in &mine {
            assert!(nominal.iter().any(|n| (n - th).abs() < 20.0), "{p} torr: T_H {th} K is not a nominal set point");
        }
    }
    assert_eq!(pts.len(), 19);
    println!("C132 LI-900: RP-1289 (air, 144 kg/m3) against Daryabeigi et al. 2011 Fig. 11 (nitrogen, 141 kg/m3); T_B = {tb} K, rerun at ±{dtb} K");
    println!("   p (torr)   T_H (K)   k_e meas    kbar RP-1289   r = RP/meas   (T_B −/+)        point unc.");
    let (mut outside, mut lo, mut hi) = (0, f64::INFINITY, 0.0f64);
    for q in pts {
        let (p, th, ke) = (q["p_torr"].as_f64().unwrap(), q["t_h_k"].as_f64().unwrap(), q["k_e"].as_f64().unwrap());
        let (bar, read) = (q["bar_half"].as_f64().unwrap(), q["reading_bound"].as_f64().unwrap());
        // The reading is much finer than the measurement.
        assert!(read < 0.2 * bar, "{p} torr {th} K: reading {read} against bar {bar}");
        let r = mean_k_si(&tab, tb, th, p / TORR_PER_ATM) / ke;
        let (r_lo, r_hi) = (mean_k_si(&tab, tb + dtb, th, p / TORR_PER_ATM) / ke, mean_k_si(&tab, tb - dtb, th, p / TORR_PER_ATM) / ke);
        let u = (bar * bar + read * read).sqrt() / ke;
        let out = (r - 1.0).abs() > u;
        outside += out as usize;
        lo = lo.min(r);
        hi = hi.max(r);
        println!("   {p:>8}   {th:>7.1}   {ke:.5}    {:.5}        {r:.3}        ({r_lo:.3}/{r_hi:.3})   ±{:.1} %{}", r * ke, 100.0 * u, if out { "  outside" } else { "" });
        assert!(r.is_finite() && r > 0.0);
    }
    println!("C132 LI-900: r from {lo:.3} to {hi:.3}; {outside} of 19 points differ by more than their own uncertainty (report only: both sources are carried as the two ends of a range for C138; the table is not changed)");
    println!("C132 LI-900: 0.001 torr is below the table's 0.0001 atm column, which is used there (RP-1289's 0 atm column equals it)");
}

#[test]
fn c132_li900_integral_is_exact() {
    // The closed-form integral against a fine midpoint sum, at a pressure
    // between columns and over a range that crosses many rows.
    let tab = li900();
    for (a, b, p) in [(600.0, 2450.0, 0.0132), (600.0, 960.0, 1.3e-6), (650.0, 2000.0, 0.5)] {
        let exact = integral(&tab, a, b, p);
        let n = 200_000;
        let h = (b - a) / n as f64;
        let mid: f64 = (0..n).map(|i| tab.eval(a + (i as f64 + 0.5) * h, p)).sum::<f64>() * h;
        println!("C132 LI-900: ∫k dT over [{a}, {b}] R at {p} atm: closed form {exact:.9}, midpoint sum {mid:.9}");
        assert!((exact / mid - 1.0).abs() < 1e-8);
    }
}
