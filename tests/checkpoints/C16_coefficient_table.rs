//! C16 — Coefficient-table interpolation (spec §13.3).
//! Pass: (1) at every node the table returns the stored source value exactly;
//! (2) the interpolant is continuous — no jump across any cell boundary
//! (approached from both sides) along any axis; (3) no extrapolation.
//! Until the SU2 coefficient tables exist (D/T4), the source values are the
//! modified-Newtonian panel coefficients of a test body (C14 code) on a
//! Mach × α × β grid — the check concerns the table, not the aerodynamics.

use nalgebra::Vector3;
use starship_core::aero::newtonian::{force_over_q, sphere};
use starship_core::aero::table::CoeffTable;
#[path = "../support/gates.rs"]
mod gates;

fn source(mach: f64, alpha_deg: f64, beta_deg: f64) -> f64 {
    // Normal-force coefficient of an ellipsoid-like body (scaled sphere mesh), test geometry.
    let mut panels = sphere(1.0, 24, 48);
    for p in &mut panels {
        p.centroid.z *= 3.0;
        p.normal = Vector3::new(p.normal.x * 3.0, p.normal.y * 3.0, p.normal.z).normalize();
    }
    let (a, b) = (alpha_deg.to_radians(), beta_deg.to_radians());
    let v = Vector3::new(a.sin() * b.cos(), b.sin(), -a.cos() * b.cos()).normalize();
    force_over_q(&panels, &v, mach, 1.4).0.x / std::f64::consts::PI
}

fn table() -> CoeffTable {
    let m = vec![5.0, 8.0, 12.0, 20.0];
    let a = vec![0.0, 10.0, 30.0, 60.0, 90.0];
    let b = vec![-10.0, 0.0, 10.0];
    let mut v = Vec::new();
    for &mm in &m {
        for &aa in &a {
            for &bb in &b {
                v.push(source(mm, aa, bb));
            }
        }
    }
    CoeffTable::new(vec![m, a, b], v)
}

#[test]
fn c16_nodes_exact() {
    let t = table();
    let (m, a, b) = (t.axes[0].clone(), t.axes[1].clone(), t.axes[2].clone());
    for &mm in &m {
        for &aa in &a {
            for &bb in &b {
                assert_eq!(t.eval(&[mm, aa, bb]).unwrap(), source(mm, aa, bb), "node M {mm} α {aa} β {bb}");
            }
        }
    }
}

#[test]
fn c16_continuous_across_cells() {
    let t = table();
    let mut worst = 0.0f64;
    for d in 0..3 {
        for (k, &bp) in t.axes[d].iter().enumerate() {
            if k == 0 || k == t.axes[d].len() - 1 {
                continue;
            }
            for probe in [[6.1, 17.0, -3.0], [15.0, 45.0, 4.0], [9.0, 70.0, 7.5]] {
                let mut lo = probe;
                let mut hi = probe;
                lo[d] = bp - 1e-9;
                hi[d] = bp + 1e-9;
                let jump = (t.eval(&hi).unwrap() - t.eval(&lo).unwrap()).abs();
                worst = worst.max(jump);
            }
        }
    }
    println!("C16: largest change across a cell boundary over ±1e−9 = {worst:.2e}");
    gates::gate("C16.cell_boundary_jump", worst);
    assert!(worst < 1e-6);
}

#[test]
fn c16_no_extrapolation() {
    let t = table();
    assert!(t.eval(&[4.9, 10.0, 0.0]).is_none());
    assert!(t.eval(&[10.0, 91.0, 0.0]).is_none());
    assert!(t.eval(&[10.0, 10.0, 10.1]).is_none());
}
