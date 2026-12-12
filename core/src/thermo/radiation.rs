//! Stagnation-point radiative heating of air (spec §3.9 B, C108 part 2, Duet D-28).
//!
//! Source: K. Sutton and L. C. Hartung, "Equilibrium Radiative Heating Tables
//! for Earth Entry", NASA TM-102652, May 1990, NTRS 19900014359. Tables 1–10
//! (PDF pages 6–15) give the stagnation-point radiative heat flux Qr [MW/m²]
//! and the shock standoff distance δ [cm] from the RIFSP code (a
//! radiation-coupled inviscid equilibrium stagnation-point solution, report
//! p. 1) for 10 free-stream densities (30–84 km), velocities 8–18 km/s and
//! nose radii 0.05–10 m.
//!
//! The 624 table rows are transcribed cell by cell in
//! `data/reference/c108/tm102652_tables.csv` (strings as printed; method and
//! the as-printed oddities in `tm102652_capture.md`) and embedded here with
//! `include_str!`, so the module carries no transcribed literal.
//!
//! Interpolation: the report says to interpolate in free-stream density,
//! not altitude (p. 2). This module interpolates ln Qr and ln δ linearly in
//! (ln ρ, V, ln Rn) between the bracketing table nodes 【推導】 (the report
//! gives no interpolation scheme; log–log in ρ and Rn follows the near
//! power-law trends of the tables; the leave-one-out error is reported in
//! the D-28 PR, not used as a pass criterion).
//!
//! No extrapolation: a point outside the tables returns
//! `Err(InputError::OutOfDomain(..))` (「超出關聯式範圍」). The velocity range
//! depends on density (Tables 1–3 start at 8.0 km/s, Tables 4–10 at 9 km/s;
//! Table 1 ends at 12, Tables 2–3 at 14, Table 4 at 16, Tables 5–10 at 18),
//! so the allowed V is the range common to both bracketing tables. A
//! Starship entry at ~7.5 km/s is therefore out of range at every density.
//!
//! Report limits carried with the result (p. 3): equilibrium flow only;
//! boundary-layer absorption neglected; grid resolution changes Qr by
//! 1–2 % (under 5 % at lower velocities and radii). Not wired into the
//! entry simulation (C108 ticking waits on C76).

use crate::gnc::check::{finite, InputError};
use crate::math::{exp, ln};
use std::sync::OnceLock;

/// MW/m² → W/m² (unit).
const W_PER_MW: f64 = 1.0e6;
/// km/s → m/s (unit).
const M_PER_KM: f64 = 1.0e3;
/// cm → m (unit).
const M_PER_CM: f64 = 1.0e-2;

/// The embedded transcription (see the module comment).
pub const TM102652_CSV: &str = include_str!("../../../data/reference/c108/tm102652_tables.csv");

/// One row of TM-102652 Tables 1–10, in the report's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tm102652Row {
    /// Table number 1–10.
    pub table: u32,
    /// PDF page of the table in the NTRS scan.
    pub pdf_page: u32,
    /// Table altitude label [km].
    pub alt_km: u32,
    /// Free-stream density of the table [kg/m³].
    pub rho: f64,
    /// Velocity [km/s].
    pub v_km_s: f64,
    /// Nose radius [m].
    pub rn_m: f64,
    /// Radiative heat flux [MW/m²].
    pub qr_mw_m2: f64,
    /// Shock standoff distance [cm].
    pub delta_cm: f64,
}

/// Radiative stagnation-point result in SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radiative {
    /// Radiative heat flux to the stagnation point [W/m²].
    pub q_w_m2: f64,
    /// Shock standoff distance [m].
    pub standoff_m: f64,
}

/// One density table: its density and rows sorted by (V, Rn).
struct Table {
    rho: f64,
    vs: Vec<f64>,
    rns: Vec<f64>,
    /// ln Qr and ln δ indexed [iv * rns.len() + irn].
    ln_q: Vec<f64>,
    ln_d: Vec<f64>,
}

fn parse_rows() -> Vec<Tm102652Row> {
    let mut rows = Vec::new();
    for line in TM102652_CSV.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("table,") {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        assert_eq!(f.len(), 8, "tm102652_tables.csv: bad row {line}");
        let n = |i: usize| -> f64 { f[i].parse::<f64>().unwrap_or_else(|_| panic!("tm102652_tables.csv: bad number {line}")) };
        let u = |i: usize| -> u32 { f[i].parse::<u32>().unwrap_or_else(|_| panic!("tm102652_tables.csv: bad integer {line}")) };
        rows.push(Tm102652Row {
            table: u(0),
            pdf_page: u(1),
            alt_km: u(2),
            rho: n(3),
            v_km_s: n(4),
            rn_m: n(5),
            qr_mw_m2: n(6),
            delta_cm: n(7),
        });
    }
    rows
}

/// All 624 transcribed rows, in file order (Table 1 first).
pub fn tm102652_rows() -> &'static [Tm102652Row] {
    static ROWS: OnceLock<Vec<Tm102652Row>> = OnceLock::new();
    ROWS.get_or_init(parse_rows)
}

fn sorted_unique(mut xs: Vec<f64>) -> Vec<f64> {
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs.dedup();
    xs
}

/// Tables ordered by increasing density (Table 10 first).
fn tables() -> &'static [Table] {
    static TABLES: OnceLock<Vec<Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let rows = tm102652_rows();
        let ids = sorted_unique(rows.iter().map(|r| r.table as f64).collect());
        let mut out: Vec<Table> = ids
            .iter()
            .map(|&id| {
                let rs: Vec<&Tm102652Row> = rows.iter().filter(|r| r.table as f64 == id).collect();
                let vs = sorted_unique(rs.iter().map(|r| r.v_km_s).collect());
                let rns = sorted_unique(rs.iter().map(|r| r.rn_m).collect());
                assert_eq!(rs.len(), vs.len() * rns.len(), "TM-102652 table {id}: grid not full");
                let mut ln_q = vec![f64::NAN; rs.len()];
                let mut ln_d = vec![f64::NAN; rs.len()];
                for r in &rs {
                    let iv = vs.iter().position(|&v| v == r.v_km_s).unwrap();
                    let ir = rns.iter().position(|&x| x == r.rn_m).unwrap();
                    ln_q[iv * rns.len() + ir] = ln(r.qr_mw_m2);
                    ln_d[iv * rns.len() + ir] = ln(r.delta_cm);
                }
                Table { rho: rs[0].rho, vs, rns, ln_q, ln_d }
            })
            .collect();
        out.sort_by(|a, b| a.rho.partial_cmp(&b.rho).unwrap());
        out
    })
}

/// Index i with xs[i] ≤ x ≤ xs[i+1] and the fraction of the way, or None.
fn bracket(xs: &[f64], x: f64) -> Option<(usize, f64)> {
    if xs.len() < 2 || x < xs[0] || x > xs[xs.len() - 1] {
        return None;
    }
    let i = xs.windows(2).position(|w| x <= w[1]).unwrap();
    Some((i, (x - xs[i]) / (xs[i + 1] - xs[i])))
}

/// Bilinear (V, ln Rn) value of ln Qr and ln δ in one table, or None if V
/// or Rn is outside this table.
fn in_table(t: &Table, v: f64, ln_rn: f64) -> Option<(f64, f64)> {
    let (iv, fv) = bracket(&t.vs, v)?;
    let ln_rns: Vec<f64> = t.rns.iter().map(|&x| ln(x)).collect();
    let (ir, fr) = bracket(&ln_rns, ln_rn)?;
    let n = t.rns.len();
    let lerp2 = |g: &[f64]| {
        let a = g[iv * n + ir] * (1.0 - fr) + g[iv * n + ir + 1] * fr;
        let b = g[(iv + 1) * n + ir] * (1.0 - fr) + g[(iv + 1) * n + ir + 1] * fr;
        a * (1.0 - fv) + b * fv
    };
    Some((lerp2(&t.ln_q), lerp2(&t.ln_d)))
}

/// Stagnation-point radiative heating from TM-102652 Tables 1–10 for
/// free-stream density `rho` [kg/m³], speed `v` [m/s] and nose radius
/// `r_n` [m]. Errors: `NotFinite` for NaN/∞ arguments; `OutOfDomain("rho")`,
/// `OutOfDomain("v")` or `OutOfDomain("r_n")` outside the tables
/// (「超出關聯式範圍」, no extrapolation).
pub fn try_tm102652(rho: f64, v: f64, r_n: f64) -> Result<Radiative, InputError> {
    finite("rho", rho)?;
    finite("v", v)?;
    finite("r_n", r_n)?;
    if !(rho > 0.0) {
        return Err(InputError::OutOfDomain("rho"));
    }
    if !(r_n > 0.0) {
        return Err(InputError::OutOfDomain("r_n"));
    }
    let ts = tables();
    let ln_rhos: Vec<f64> = ts.iter().map(|t| ln(t.rho)).collect();
    let (i, f) = bracket(&ln_rhos, ln(rho)).ok_or(InputError::OutOfDomain("rho"))?;
    let v_kms = v / M_PER_KM;
    let ln_rn = ln(r_n);
    let rn_ok = |t: &Table| r_n >= t.rns[0] && r_n <= t.rns[t.rns.len() - 1];
    let v_ok = |t: &Table| v_kms >= t.vs[0] && v_kms <= t.vs[t.vs.len() - 1];
    // A density exactly on a table uses that table alone; otherwise both
    // bracketing tables must cover (V, Rn).
    let used: Vec<(usize, f64)> = if f == 0.0 {
        vec![(i, 1.0)]
    } else if f == 1.0 {
        vec![(i + 1, 1.0)]
    } else {
        vec![(i, 1.0 - f), (i + 1, f)]
    };
    let (mut lq, mut ld) = (0.0, 0.0);
    for (k, w) in used {
        let t = &ts[k];
        if !rn_ok(t) {
            return Err(InputError::OutOfDomain("r_n"));
        }
        if !v_ok(t) {
            return Err(InputError::OutOfDomain("v"));
        }
        let (q, d) = in_table(t, v_kms, ln_rn).ok_or(InputError::OutOfDomain("v"))?;
        lq += w * q;
        ld += w * d;
    }
    let out = Radiative { q_w_m2: exp(lq) * W_PER_MW, standoff_m: exp(ld) * M_PER_CM };
    if out.q_w_m2.is_finite() && out.standoff_m.is_finite() {
        Ok(out)
    } else {
        Err(InputError::NonFiniteResult("tm102652"))
    }
}
