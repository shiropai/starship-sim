//! C108 part 2 — stagnation-point radiative heating from NASA TM-102652
//! (Sutton & Hartung 1990, NTRS 19900014359) Tables 1–10 (spec §16.9 C108,
//! Duet D-28). Module: core/src/thermo/radiation.rs; transcription:
//! data/reference/c108/tm102652_tables.csv (capture record and method:
//! data/reference/c108/tm102652_capture.md).
//!
//! Pass (fixed before running):
//!  1. Structure: 10 tables at the printed densities (headers of Tables 1–10,
//!     PDF pp. 6–15), each with 8 nose radii 0.05…10 m and the printed
//!     velocity lists (Tables 1: 8.0–12; 2–3: 8.0–14; 4: 9–16; 5–10: 9–18
//!     km/s); 624 rows; each table on its own PDF page.
//!  2. Spot cells, read again from the 200 dpi page images (not from the CSV),
//!     including cells where the scan's OCR layer is wrong (Table 2 V 11.0
//!     Rn 0.50; Table 6 V 14 Rn 2.3, V 12 Rn 10, V 16 Rn 10, V 18 Rn 0.05) and
//!     the as-printed short formats of Table 10 (".1245", "28.4"), parse to
//!     the printed values.
//!  3. Node reproduction: at every one of the 624 table nodes
//!     `try_tm102652` returns the printed Qr and δ (relative 1e-12) in SI.
//!     Between nodes, at a node density and node velocity, the value at the
//!     geometric mean of two adjacent radii is the geometric mean of the two
//!     printed Qr (the stated ln–ln scheme), computed here from the rows
//!     directly.
//!  4. Physics screens on the printed nodes: Qr strictly increases with V in
//!     every table and nose radius; Qr increases with Rn in every table and
//!     velocity except the one as-printed cell Table 1 V 12, where Rn 10 m
//!     (1.171E+03) is below Rn 5 m (1.215E+03); that exception is checked to
//!     still be there, so a transcription change is caught.
//!  5. No extrapolation (「超出關聯式範圍」): Err(OutOfDomain(..)) for
//!     V = 7.5 km/s at every table density and between them; V = 8.5 km/s at
//!     and below the Table 4 density (Tables 4–10 start at 9 km/s); V above
//!     the top of the bracketing tables; Rn 0.049 and 10.01 m; ρ above
//!     Table 1 and below Table 10; ρ ≤ 0, Rn ≤ 0. NaN/∞ → NotFinite.
//!  6. Flight comparison, FIRE II (Cauchon, NASA TM X-1402, July 1967,
//!     NTRS 19720063676): at t = 1642.65 s the report infers the radiative
//!     heating for λ < 4.0 µm as "about 540 W/cm²" = 5.40 MW/m² (report
//!     p. 31). Flight conditions from Table I (report p. 48): t 1642.0 s
//!     V 10.71 km/s ρ∞/ρ0 0.5074E-3; t 1643.0 s V 10.48 km/s ρ∞/ρ0
//!     0.6624E-3; ρ0 = 1.178 kg/m³ (symbols, p. 5); linear in t for V and
//!     ln ρ 【推導】. Nose radius: beryllium layer 2, r_n 0.805 m (Fig. 1,
//!     p. 52; the second data period 1642.47–1648.18 s is layer 2).
//!     Tolerance: the report's maximum deviation of the stagnation total
//!     radiometer in the second data period, +53 % / −38 % (Appendix B,
//!     p. 40) → Q_TM / 5.40 MW/m² ∈ [0.62, 1.53]. 【推導】: that band is
//!     for the measured λ > 0.2 µm part; the 540 W/cm² adds an inferred VUV
//!     part (p. 30–31), so the band is applied to a total it does not fully
//!     cover. The ±23 % RSS (p. 40) and the shock standoff against
//!     Cauchon's δ_ne 3.92 cm at 1643 s (Table I, p. 49) are printed only.
//!
//! Numbers in this file are values printed in the cited reports or test
//! inputs, not new physical claims.

use starship_core::gnc::InputError;
use starship_core::thermo::radiation::{tm102652_rows, try_tm102652, Tm102652Row};

const DENS: [(u32, u32, f64); 10] = [
    (1, 30, 1.8410E-2),
    (2, 36, 7.2579E-3),
    (3, 42, 2.9948E-3),
    (4, 48, 1.3167E-3),
    (5, 54, 6.3137E-4),
    (6, 60, 3.0592E-4),
    (7, 66, 1.4713E-4),
    (8, 72, 6.6593E-5),
    (9, 78, 2.5239E-5),
    (10, 84, 9.6940E-6),
];
const RNS: [f64; 8] = [0.05, 0.10, 0.23, 0.50, 1.00, 2.30, 5.00, 10.00];

fn vlist(table: u32) -> Vec<f64> {
    match table {
        1 => vec![8.0, 8.5, 9.0, 9.5, 10.0, 11.0, 12.0],
        2 | 3 => vec![8.0, 8.5, 9.0, 9.5, 10.0, 11.0, 12.0, 14.0],
        4 => vec![9.0, 9.5, 10.0, 11.0, 12.0, 14.0, 16.0],
        _ => vec![9.0, 9.5, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0],
    }
}

fn row(t: u32, v: f64, rn: f64) -> Tm102652Row {
    *tm102652_rows()
        .iter()
        .find(|r| r.table == t && r.v_km_s == v && r.rn_m == rn)
        .unwrap_or_else(|| panic!("no row T{t} V{v} Rn{rn}"))
}

fn rel(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs()
}

#[test]
fn c108r_1_structure() {
    let rows = tm102652_rows();
    assert_eq!(rows.len(), 624);
    for (t, alt, rho) in DENS {
        let rs: Vec<&Tm102652Row> = rows.iter().filter(|r| r.table == t).collect();
        let vs = vlist(t);
        assert_eq!(rs.len(), vs.len() * RNS.len(), "table {t} rows");
        for r in &rs {
            assert_eq!(r.alt_km, alt, "table {t} altitude");
            assert_eq!(r.rho, rho, "table {t} density");
            assert_eq!(r.pdf_page, t + 5, "table {t} page");
        }
        for &v in &vs {
            for &rn in &RNS {
                assert_eq!(rs.iter().filter(|r| r.v_km_s == v && r.rn_m == rn).count(), 1, "T{t} V{v} Rn{rn}");
            }
        }
    }
}

#[test]
fn c108r_2_spot_cells() {
    // (table, V, Rn, Qr MW/m², δ cm) as printed, read from the page images.
    let cells: [(u32, f64, f64, f64, f64); 9] = [
        (1, 8.0, 0.05, 1.332, 2.655E-01),
        (1, 12.0, 5.00, 1.215E+03, 2.230E+01),
        (1, 12.0, 10.00, 1.171E+03, 4.360E+01),
        (2, 11.0, 0.50, 1.188E+02, 2.575),
        (6, 14.0, 2.30, 2.969E+01, 8.694),
        (6, 12.0, 10.00, 1.701E+01, 4.010E+01),
        (6, 16.0, 10.00, 7.830E+01, 2.830E+01),
        (6, 18.0, 0.05, 2.924E+01, 2.130E-01),
        (10, 18.0, 10.00, 2.649, 28.4),
    ];
    for (t, v, rn, q, d) in cells {
        let r = row(t, v, rn);
        assert_eq!((r.qr_mw_m2, r.delta_cm), (q, d), "T{t} V{v} Rn{rn}");
    }
    let r = row(10, 18.0, 0.05);
    assert_eq!((r.qr_mw_m2, r.delta_cm), (0.1245, 0.201));
}

#[test]
fn c108r_3_nodes_and_scheme() {
    let mut worst = 0.0_f64;
    for r in tm102652_rows() {
        let out = try_tm102652(r.rho, r.v_km_s * 1.0e3, r.rn_m).unwrap();
        let eq = rel(out.q_w_m2, r.qr_mw_m2 * 1.0e6);
        let ed = rel(out.standoff_m, r.delta_cm * 1.0e-2);
        worst = worst.max(eq).max(ed);
        assert!(eq < 1e-12 && ed < 1e-12, "node T{} V{} Rn{}: q {} vs {}, δ {} vs {}", r.table, r.v_km_s, r.rn_m, out.q_w_m2, r.qr_mw_m2, out.standoff_m, r.delta_cm);
    }
    println!("C108r-3: worst node relative error {worst:.2e}");
    for (t, _, rho) in DENS {
        for &v in &vlist(t) {
            for w in RNS.windows(2) {
                let (a, b) = (row(t, v, w[0]), row(t, v, w[1]));
                let out = try_tm102652(rho, v * 1.0e3, (w[0] * w[1]).sqrt()).unwrap();
                let want = (a.qr_mw_m2 * b.qr_mw_m2).sqrt() * 1.0e6;
                assert!(rel(out.q_w_m2, want) < 1e-10, "T{t} V{v} Rn {}–{}: {} vs {}", w[0], w[1], out.q_w_m2, want);
            }
        }
    }
}

#[test]
fn c108r_4_physics_screens() {
    for (t, _, _) in DENS {
        let vs = vlist(t);
        for &rn in &RNS {
            for w in vs.windows(2) {
                assert!(row(t, w[1], rn).qr_mw_m2 > row(t, w[0], rn).qr_mw_m2, "Qr not rising with V: T{t} Rn{rn} V {}→{}", w[0], w[1]);
            }
        }
        for &v in &vs {
            for w in RNS.windows(2) {
                let up = row(t, v, w[1]).qr_mw_m2 > row(t, v, w[0]).qr_mw_m2;
                if (t, v, w[0]) == (1, 12.0, 5.00) {
                    assert!(!up, "as-printed exception T1 V12 Rn5→10 has changed");
                } else {
                    assert!(up, "Qr not rising with Rn: T{t} V{v} Rn {}→{}", w[0], w[1]);
                }
            }
        }
    }
}

#[test]
fn c108r_5_no_extrapolation() {
    let ood = |rho: f64, v_kms: f64, rn: f64| try_tm102652(rho, v_kms * 1.0e3, rn).err();
    let between: Vec<f64> = DENS.windows(2).map(|w| (w[0].2 * w[1].2).sqrt()).collect();
    for rho in DENS.iter().map(|d| d.2).chain(between.iter().copied()) {
        assert_eq!(ood(rho, 7.5, 1.0), Some(InputError::OutOfDomain("v")), "7.5 km/s at ρ {rho}");
        assert_eq!(ood(rho, 18.5, 1.0), Some(InputError::OutOfDomain("v")), "18.5 km/s at ρ {rho}");
        assert_eq!(ood(rho, 10.0, 0.049), Some(InputError::OutOfDomain("r_n")));
        assert_eq!(ood(rho, 10.0, 10.01), Some(InputError::OutOfDomain("r_n")));
        assert!(try_tm102652(rho, 10.0e3, 1.0).is_ok(), "10 km/s at ρ {rho}");
    }
    // 8.5 km/s: Tables 1–3 have it, Tables 4–10 do not.
    for (t, _, rho) in DENS {
        let r = try_tm102652(rho, 8.5e3, 1.0);
        if t <= 3 {
            assert!(r.is_ok(), "8.5 km/s at table {t}");
        } else {
            assert_eq!(r.err(), Some(InputError::OutOfDomain("v")), "8.5 km/s at table {t}");
        }
    }
    assert_eq!(ood(between[2], 8.5, 1.0), Some(InputError::OutOfDomain("v")), "8.5 km/s between Tables 3 and 4");
    // Top of range: Table 1 ends at 12, Tables 2–3 at 14, Table 4 at 16.
    assert_eq!(ood(between[0], 13.0, 1.0), Some(InputError::OutOfDomain("v")));
    assert!(try_tm102652(DENS[1].2, 13.0e3, 1.0).is_ok());
    assert_eq!(ood(between[3], 17.0, 1.0), Some(InputError::OutOfDomain("v")));
    assert!(try_tm102652(DENS[4].2, 17.0e3, 1.0).is_ok());
    assert_eq!(ood(1.9e-2, 10.0, 1.0), Some(InputError::OutOfDomain("rho")));
    assert_eq!(ood(9.6e-6, 10.0, 1.0), Some(InputError::OutOfDomain("rho")));
    assert_eq!(ood(0.0, 10.0, 1.0), Some(InputError::OutOfDomain("rho")));
    assert_eq!(ood(-1e-3, 10.0, 1.0), Some(InputError::OutOfDomain("rho")));
    assert_eq!(ood(1e-3, 10.0, 0.0), Some(InputError::OutOfDomain("r_n")));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(try_tm102652(bad, 1.0e4, 1.0).err(), Some(InputError::NotFinite("rho")));
        assert_eq!(try_tm102652(1e-3, bad, 1.0).err(), Some(InputError::NotFinite("v")));
        assert_eq!(try_tm102652(1e-3, 1.0e4, bad).err(), Some(InputError::NotFinite("r_n")));
    }
}

#[test]
fn c108r_6_fire_ii_flight() {
    let rho0: f64 = 1.178; // kg/m³, TM X-1402 symbols p. 5
    let (t1, v1, r1): (f64, f64, f64) = (1642.0, 10.71, 0.5074E-3); // Table I p. 48
    let (t2, v2, r2): (f64, f64, f64) = (1643.0, 10.48, 0.6624E-3);
    let t = 1642.65; // report p. 31
    let f = (t - t1) / (t2 - t1);
    let v = v1 + f * (v2 - v1);
    let rho = rho0 * (r1.ln() + f * (r2.ln() - r1.ln())).exp();
    let rn = 0.805; // Fig. 1 p. 52, beryllium layer 2
    let out = try_tm102652(rho, v * 1.0e3, rn).unwrap();
    let flight = 5.40e6; // 540 W/cm², report p. 31
    let ratio = out.q_w_m2 / flight;
    let end1 = try_tm102652(rho0 * r1, v1 * 1.0e3, rn).unwrap();
    let end2 = try_tm102652(rho0 * r2, v2 * 1.0e3, rn).unwrap();
    println!(
        "C108r-6 FIRE II t {t} s: V {v:.4} km/s ρ {rho:.4e} kg/m³ Rn {rn} m → Q_TM {:.3} MW/m² vs flight 5.40 MW/m², ratio {ratio:.3} (band [0.62, 1.53]; RSS ±23 % band [0.77, 1.23] printed only); δ {:.2} cm vs δ_ne 3.92 cm at 1643 s; endpoints 1642.0 s {:.3} MW/m², 1643.0 s {:.3} MW/m²",
        out.q_w_m2 / 1.0e6,
        out.standoff_m * 1.0e2,
        end1.q_w_m2 / 1.0e6,
        end2.q_w_m2 / 1.0e6
    );
    assert!((0.62..=1.53).contains(&ratio), "FIRE II ratio {ratio} outside [0.62, 1.53]");
}
