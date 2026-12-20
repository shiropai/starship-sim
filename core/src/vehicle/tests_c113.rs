// C113 part 9 (Duet D-69): crate-internal tests for vehicle::staging.
//
// The first item carries #[cfg(test)] on purpose: the C73 literal audit
// (tests/checkpoints/C73_first_principle.test.ts) reads only the text before
// the first "#[cfg(test)]" of a file, and this file is only compiled for
// tests (it is included from mod.rs with `#[cfg(test)] mod tests_c113;`).
//
// What is checked, each with a counterexample that the same check rejects:
// * parallel-axis theorem against a closed form: two coaxial solid
//   cylinders that together make one cylinder, with I_axial = m R²/2 and
//   I_transverse = m (R²/4 + h²/12) for a solid cylinder about its centre
//   (【推導】 by direct integration: ∫(y²+z²)dm over the disc gives m R²/2,
//   ∫x²dm over the length gives m h²/12, ∫y²dm gives m R²/4), and a point
//   mass off all axes; the point-cloud test below checks the same theorem
//   by a second, independent route;
// * the inertia tensor of the stack after assembly (and of each separated
//   part): symmetric, positive semi-definite, and the principal moments obey
//   the triangle inequality I_a + I_b ≥ I_c (supervisor review of D-11,
//   minor item);
// * separation conserves linear and angular momentum exactly (the module's
//   own claim), which needs v_i = v + ω × (R c_i).
//
// Inputs are geometry test cases (lengths, masses, rates), not vehicle data.
#[cfg(test)]
use super::staging::*;
use crate::physics::BodyState;
use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};

/// Tolerance for sums of a few products of O(scale) numbers.
fn tol(scale: f64) -> f64 {
    64.0 * f64::EPSILON * scale
}

fn part(mass: f64, com: Vector3<f64>, inertia: Matrix3<f64>) -> Part {
    Part { mass, com, inertia, engines: vec![], running: vec![] }
}

/// Solid cylinder about its own centre, axis along body x.
fn cylinder(m: f64, r: f64, h: f64) -> Matrix3<f64> {
    let ax = m * r * r / 2.0;
    let tr = m * (r * r / 4.0 + h * h / 12.0);
    Matrix3::from_diagonal(&Vector3::new(ax, tr, tr))
}

fn max_abs(m: &Matrix3<f64>) -> f64 {
    m.iter().fold(0.0f64, |a, x| a.max(x.abs()))
}

fn is_symmetric(i: &Matrix3<f64>) -> bool {
    (i - i.transpose()).iter().all(|x| x.abs() <= tol(max_abs(i)))
}

fn principal(i: &Matrix3<f64>) -> Vector3<f64> {
    let s = (i + i.transpose()) * 0.5;
    s.symmetric_eigen().eigenvalues
}

fn is_psd(i: &Matrix3<f64>) -> bool {
    principal(i).iter().all(|&e| e >= -tol(max_abs(i)))
}

fn triangle(i: &Matrix3<f64>) -> bool {
    let e = principal(i);
    let t = tol(max_abs(i));
    e[0] + e[1] >= e[2] - t && e[1] + e[2] >= e[0] - t && e[2] + e[0] >= e[1] - t
}

fn inertia_ok(i: &Matrix3<f64>) -> bool {
    is_symmetric(i) && is_psd(i) && triangle(i)
}

/// The same theorem with the parallel-axis term left out (counterexample).
fn naive_sum(parts: &[Part]) -> Matrix3<f64> {
    parts.iter().fold(Matrix3::zeros(), |a, p| a + p.inertia)
}

/// Two coaxial cylinders, R = 2 m, lengths 3 m and 5 m, 1 kg per metre,
/// spanning x = −4…−1 and −1…4: centres at −2.5 and +1.5, common CoM at 0.
fn split_cylinder() -> Vec<Part> {
    let r = 2.0;
    vec![
        part(3.0, Vector3::new(-2.5, 0.0, 0.0), cylinder(3.0, r, 3.0)),
        part(5.0, Vector3::new(1.5, 0.0, 0.0), cylinder(5.0, r, 5.0)),
    ]
}

#[test]
fn parallel_axis_two_cylinders_make_one() {
    let got = stack_inertia(&split_cylinder());
    let want = cylinder(8.0, 2.0, 8.0);
    let err = max_abs(&(got - want));
    assert!(err <= tol(max_abs(&want)), "stack {got} vs one cylinder {want}, err {err:e}");
    // Counterexample: without the m(|d|²E − d dᵀ) term the transverse moments
    // come out low by Σ m d² = 3·2.5² + 5·1.5² = 30 kg·m².
    let bad = naive_sum(&split_cylinder());
    assert!((want[(1, 1)] - bad[(1, 1)] - 30.0).abs() <= tol(want[(1, 1)]));
    assert!(max_abs(&(bad - want)) > tol(max_abs(&want)));
}

#[test]
fn parallel_axis_point_mass_off_all_axes() {
    // m = 2 kg at d = (1, 3, 4) m: I = m(|d|²E − d dᵀ), |d|² = 26.
    let parts = [part(2.0, Vector3::new(1.0, 3.0, 4.0), Matrix3::zeros())];
    let got = stack_inertia(&parts);
    let want = Matrix3::new(50.0, -6.0, -8.0, -6.0, 34.0, -24.0, -8.0, -24.0, 20.0);
    assert!(max_abs(&(got - want)) <= tol(50.0), "{got}");
    // Counterexample: the sign of the product terms flipped (+m d dᵀ).
    let flipped = 2.0 * (Matrix3::identity() * 26.0 + Vector3::new(1.0, 3.0, 4.0) * Vector3::new(1.0, 3.0, 4.0).transpose());
    assert!(max_abs(&(flipped - want)) > tol(50.0));
}

/// Inertia of a cloud of point masses about their own mass centre: a
/// physically valid tensor built from first principles, not from staging.rs.
fn cloud(points: &[(f64, Vector3<f64>)]) -> (f64, Vector3<f64>, Matrix3<f64>) {
    let m: f64 = points.iter().map(|p| p.0).sum();
    let c = points.iter().fold(Vector3::zeros(), |a, p| a + p.1 * p.0) / m;
    let mut i = Matrix3::zeros();
    for (mi, x) in points {
        let d = x - c;
        i += *mi * (Matrix3::identity() * d.dot(&d) - d * d.transpose());
    }
    (m, c, i)
}

/// Deterministic pseudo-random numbers in [−1, 1) (64-bit LCG, Knuth MMIX).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
}

/// Parts made of random point clouds, re-centred so that Σ m_i c_i = 0.
fn random_parts(seed: u64, n_parts: usize) -> Vec<Part> {
    let mut g = Lcg(seed);
    let mut raw = Vec::new();
    for _ in 0..n_parts {
        let pts: Vec<(f64, Vector3<f64>)> = (0..7)
            .map(|_| (1.5 + g.next(), Vector3::new(10.0 * g.next(), 3.0 * g.next(), 3.0 * g.next())))
            .collect();
        raw.push(cloud(&pts));
    }
    let mt: f64 = raw.iter().map(|p| p.0).sum();
    let cm = raw.iter().fold(Vector3::zeros(), |a, p| a + p.1 * p.0) / mt;
    raw.into_iter().map(|(m, c, i)| part(m, c - cm, i)).collect()
}

#[test]
fn stack_and_part_inertias_are_symmetric_psd_and_obey_triangle() {
    for seed in 1..=20u64 {
        let parts = random_parts(seed, 2 + (seed % 3) as usize);
        for p in &parts {
            assert!(inertia_ok(&p.inertia), "seed {seed}: part {}", p.inertia);
        }
        let i = stack_inertia(&parts);
        assert!(inertia_ok(&i), "seed {seed}: stack {i}");
        // The stack must also equal the inertia of all points taken as one cloud
        // about the common CoM (independent route).
        let mut g = Lcg(seed);
        let mut all = Vec::new();
        for _ in 0..parts.len() {
            for _ in 0..7 {
                all.push((1.5 + g.next(), Vector3::new(10.0 * g.next(), 3.0 * g.next(), 3.0 * g.next())));
            }
        }
        let (_, _, whole) = cloud(&all);
        assert!(max_abs(&(i - whole)) <= 1e3 * tol(max_abs(&whole)), "seed {seed}: {i} vs {whole}");
    }
}

#[test]
fn counterexamples_inertia_property_checks() {
    // Not symmetric.
    let asym = Matrix3::new(2.0, 0.5, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0);
    assert!(!is_symmetric(&asym) && !inertia_ok(&asym));
    // Symmetric, but a negative principal moment.
    let neg = Matrix3::from_diagonal(&Vector3::new(1.0, 1.0, -1.0));
    assert!(is_symmetric(&neg) && !is_psd(&neg) && !inertia_ok(&neg));
    // Symmetric and positive definite, but 1 + 1 < 3: no mass distribution
    // has these principal moments.
    let tri = Matrix3::from_diagonal(&Vector3::new(1.0, 1.0, 3.0));
    assert!(is_symmetric(&tri) && is_psd(&tri) && !triangle(&tri) && !inertia_ok(&tri));
    // A thin rod (I_axial = 0, so 0 + 1 = 1: the equality case) is a real
    // body: the checks must not reject the boundary.
    let rod = Matrix3::from_diagonal(&Vector3::new(0.0, 1.0, 1.0));
    assert!(inertia_ok(&rod));
}

fn momentum(states: &[BodyState], inertias: &[Matrix3<f64>]) -> (Vector3<f64>, Vector3<f64>) {
    let mut p = Vector3::zeros();
    let mut l = Vector3::zeros();
    for (s, i) in states.iter().zip(inertias) {
        let rot = UnitQuaternion::from_quaternion(s.q).to_rotation_matrix().into_inner();
        p += s.v * s.m;
        l += s.r.cross(&(s.v * s.m)) + rot * i * s.w;
    }
    (p, l)
}

fn stack_state(parts: &[Part]) -> BodyState {
    BodyState {
        // Near the origin, so that r × m v does not swamp the rotational part.
        r: Vector3::new(12.0, -3.0, 5.0),
        v: Vector3::new(150.0, 1450.0, -20.0),
        q: Quaternion::new(0.9, 0.1, -0.3, 0.2),
        w: Vector3::new(0.02, -0.05, 0.11),
        m: parts.iter().map(|p| p.mass).sum(),
    }
}

#[test]
fn separation_conserves_linear_and_angular_momentum() {
    for seed in 1..=10u64 {
        let parts = random_parts(100 + seed, 2);
        let stack = stack_state(&parts);
        let before = momentum(&[stack.clone()], &[stack_inertia(&parts)]);
        let after_states = separate(&stack, &parts);
        let inert: Vec<_> = parts.iter().map(|p| p.inertia).collect();
        let after = momentum(&after_states, &inert);
        let dp = (after.0 - before.0).norm();
        let dl = (after.1 - before.1).norm();
        assert!(dp <= tol(before.0.norm()) * 4.0, "seed {seed}: Δp {dp:e}");
        assert!(dl <= 1e-12 * before.1.norm(), "seed {seed}: ΔL {dl:e} of {:e}", before.1.norm());
        // Each part keeps the stack attitude and body rate.
        for s in &after_states {
            assert_eq!((s.q, s.w), (stack.q, stack.w));
        }
    }
}

#[test]
fn counterexample_separation_without_rotation_term_loses_angular_momentum() {
    let parts = random_parts(7, 2);
    let stack = stack_state(&parts);
    let before = momentum(&[stack.clone()], &[stack_inertia(&parts)]);
    let rot = UnitQuaternion::from_quaternion(stack.q);
    // Wrong: positions offset, velocities all equal to the stack's.
    let wrong: Vec<BodyState> = parts
        .iter()
        .map(|p| BodyState { r: stack.r + rot * p.com, v: stack.v, q: stack.q, w: stack.w, m: p.mass })
        .collect();
    let inert: Vec<_> = parts.iter().map(|p| p.inertia).collect();
    let after = momentum(&wrong, &inert);
    // Linear momentum still balances (Σ m c = 0), angular does not.
    assert!((after.0 - before.0).norm() <= tol(before.0.norm()) * 4.0);
    assert!((after.1 - before.1).norm() > 1e-6 * before.1.norm());
}

#[test]
fn checked_versions_agree_and_reject() {
    let parts = split_cylinder();
    assert_eq!(try_stack_inertia(&parts).unwrap(), stack_inertia(&parts));
    let stack = stack_state(&parts);
    let a = try_separate(&stack, &parts).unwrap();
    let b = separate(&stack, &parts);
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((x.r, x.v, x.q, x.w, x.m), (y.r, y.v, y.q, y.w, y.m));
    }
    assert!(try_stack_inertia(&[]).is_err());
    let mut bad = split_cylinder();
    bad[0].inertia[(2, 2)] = -1.0;
    assert!(try_stack_inertia(&bad).is_err());
    assert_eq!(try_hot_staging_running(13, 3).unwrap(), vec![0, 1, 2]);
    assert!(try_hot_staging_running(3, 4).is_err());
}
