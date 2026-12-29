//! C16 — Coefficient-table interpolation (spec §13.3).
//! Pass: (1) at every node the table returns the stored source value exactly;
//! (2) the interpolant is continuous — no jump across any cell boundary
//! (approached from both sides) along any axis; (3) no extrapolation.
//! Until the SU2 coefficient tables exist (D/T4), the source values are the
//! modified-Newtonian panel coefficients of a test body (C14 code) on a
//! Mach × α × β grid — the check concerns the table, not the aerodynamics.
//! C129 (independent reference, spec §16.9): the node check above compares the
//! table with the function it was filled from. Independently of the code, a
//! multilinear interpolant reproduces every multilinear function exactly inside
//! the grid (each 1-D linear interpolation is exact on a function linear in
//! that coordinate, and a multilinear function is linear in each coordinate
//! with the others fixed; analytic property, [推導]). So a table filled from
//! f(M, α, β) = Σ c_S Π_{d∈S} x_d must return f at every interior point to
//! rounding (≤ 1e−12 relative, set before running). A deliberately broken
//! interpolator (weights of the two cell ends swapped) fed to the same check
//! must fail it.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{newton_force_over_q as force_over_q, sphere};
use nalgebra::Vector3;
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

/// Multilinear test function (coefficients are arbitrary test inputs).
fn multilinear(x: &[f64; 3]) -> f64 {
    let (m, a, b) = (x[0], x[1], x[2]);
    1.0 + 2.0 * m - 0.3 * a + 0.05 * b + 0.01 * m * a - 0.002 * a * b + 7e-4 * m * b + 1e-4 * m * a * b
}

fn multilinear_table() -> CoeffTable {
    let axes = vec![vec![5.0, 8.0, 12.0, 20.0], vec![0.0, 10.0, 30.0, 60.0, 90.0], vec![-10.0, 0.0, 10.0]];
    let mut v = Vec::new();
    for &m in &axes[0] {
        for &a in &axes[1] {
            for &b in &axes[2] {
                v.push(multilinear(&[m, a, b]));
            }
        }
    }
    CoeffTable::new(axes, v)
}

/// Worst relative error of `eval` against the multilinear function at 2000 interior points.
fn worst_vs_multilinear(eval: &dyn Fn(&[f64; 3]) -> f64) -> f64 {
    let mut s = 0x2545_f491_4f6c_dd1du64;
    let mut u = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut worst = 0.0f64;
    for _ in 0..2000 {
        let x = [5.0 + 15.0 * u(), 90.0 * u(), -10.0 + 20.0 * u()];
        let want = multilinear(&x);
        worst = worst.max(((eval(&x) - want) / want.abs().max(1.0)).abs());
    }
    worst
}

#[test]
fn c16_reproduces_a_multilinear_function_exactly() {
    let t = multilinear_table();
    let worst = worst_vs_multilinear(&|x| t.eval(x).unwrap());
    // Broken reference: in each cell the weights of the lower and upper ends are swapped.
    let broken = |x: &[f64; 3]| {
        let mut sum = 0.0;
        let mut lo = [0usize; 3];
        let mut w = [0.0f64; 3];
        for d in 0..3 {
            let a = &t.axes[d];
            let i = (0..a.len() - 1).rev().find(|&i| x[d] >= a[i]).unwrap().min(a.len() - 2);
            lo[d] = i;
            w[d] = (x[d] - a[i]) / (a[i + 1] - a[i]);
        }
        for c in 0..8 {
            let mut wt = 1.0;
            let mut idx = lo;
            for d in 0..3 {
                if c >> d & 1 == 1 {
                    idx[d] += 1;
                    wt *= 1.0 - w[d];
                } else {
                    wt *= w[d];
                }
            }
            sum += wt * t.values[(idx[0] * t.axes[1].len() + idx[1]) * t.axes[2].len() + idx[2]];
        }
        sum
    };
    let worst_broken = worst_vs_multilinear(&broken);
    println!("C16/C129: table vs exact multilinear function, worst rel {worst:.2e}; broken interpolator {worst_broken:.2e}");
    assert!(worst <= 1e-12, "table does not reproduce a multilinear function: {worst:e}");
    assert!(worst_broken > 1e-12, "the check would not catch swapped cell weights");
}

#[test]
fn c16_no_extrapolation() {
    let t = table();
    assert!(t.eval(&[4.9, 10.0, 0.0]).is_none());
    assert!(t.eval(&[10.0, 91.0, 0.0]).is_none());
    assert!(t.eval(&[10.0, 10.0, 10.1]).is_none());
}
