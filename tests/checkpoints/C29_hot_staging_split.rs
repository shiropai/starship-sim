//! C29 — Hot staging: rigid-body split (spec §13.3).
//! Pass: at the separation instant total linear momentum and total angular
//! momentum (about the common CoM, incl. orbital terms) are conserved to
//! round-off; mass is conserved; the parts' inertias assemble back to the
//! stack inertia; the booster keeps exactly the sourced number of running
//! engines (5, vehicle.yaml super_heavy.hot_staging_engines_running, S1), all
//! of them from the gimballed inner group (13, S1), out of 33 (S1).
//! Masses, CoM offsets and inertias are test inputs (Block 3 dry masses are
//! not public).

use nalgebra::{Matrix3, Quaternion, Vector3};
use starship_core::physics::BodyState;
use starship_core::vehicle::staging::{hot_staging_running, separate, stack_inertia, Part};

fn sourced_count(doc: &serde_yaml::Value, key: &str) -> u32 {
    let n = &doc["super_heavy"][key];
    assert_eq!(n["status"].as_str(), Some("sourced"), "{key}");
    n["value"].as_f64().unwrap() as u32
}

#[test]
fn c29_split_conserves_momentum_and_engines() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    let doc: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    let total = sourced_count(&doc, "engine_count");
    let inner = sourced_count(&doc, "gimballed_engine_count");
    let keep = sourced_count(&doc, "hot_staging_engines_running");

    // Test inputs: two parts along body +x, masses chosen so the CoM is the origin.
    let (mb, ms) = (4.0e5, 1.2e6);
    let (xb, xs) = (-30.0 * ms / (mb + ms), 30.0 * mb / (mb + ms));
    let booster = Part {
        mass: mb,
        com: Vector3::new(xb, 0.0, 0.0),
        inertia: Matrix3::from_diagonal(&Vector3::new(4e6, 1.6e8, 1.6e8)),
        engines: (0..total).collect(),
        running: hot_staging_running(inner, keep),
    };
    let ship = Part {
        mass: ms,
        com: Vector3::new(xs, 0.0, 0.0),
        inertia: Matrix3::from_diagonal(&Vector3::new(1.2e7, 3.0e8, 3.0e8)),
        engines: (100..109).collect(),
        running: (100..103).collect(),
    };
    let parts = [booster.clone(), ship];
    let i_stack = stack_inertia(&parts);
    let mut stack = BodyState::new(Vector3::new(6.47e6, 1.2e5, 3.0e5), Vector3::new(1.5e3, 2.1e3, 0.8e3), mb + ms);
    stack.q = Quaternion::new(0.9, 0.1, -0.3, 0.2).normalize();
    stack.w = Vector3::new(0.01, -0.02, 0.015);

    let out = separate(&stack, &parts);
    let p_before = stack.m * stack.v;
    let p_after: Vector3<f64> = out.iter().map(|b| b.m * b.v).sum();
    let l = |b: &BodyState, i: &Matrix3<f64>| b.r.cross(&(b.m * b.v)) + b.attitude() * (i * b.w);
    let l_before = l(&stack, &i_stack);
    let l_after = l(&out[0], &parts[0].inertia) + l(&out[1], &parts[1].inertia);
    let dp = (p_after - p_before).norm() / p_before.norm();
    let dl = (l_after - l_before).norm() / l_before.norm();
    let com_after = (out[0].m * out[0].r + out[1].m * out[1].r) / (out[0].m + out[1].m);
    println!("C29: Δp/p {dp:.1e}, ΔL/L {dl:.1e}, CoM shift {:.1e} m; booster running {}/{} (inner {inner})", (com_after - stack.r).norm(), booster.running.len(), total);
    assert!(dp < 1e-12 && dl < 1e-12);
    assert!((out[0].m + out[1].m - stack.m).abs() < 1e-6);
    assert_eq!(booster.running.len() as u32, keep);
    assert!(booster.running.iter().all(|&e| e < inner), "running engines must be inner-group engines");
    assert_eq!(booster.engines.len() as u32, total);
}
