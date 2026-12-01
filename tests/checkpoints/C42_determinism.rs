//! C42 — Determinism (spec §13.3, §11.4).
//! Pass: the same seed run twice gives bit-identical telemetry (equal hash),
//! a different seed gives a different hash, and the native hash equals the
//! golden value in data/reference/determinism_hash.txt — which the browser
//! WASM build must also reproduce (C42_determinism.test.ts). Regenerate the
//! golden after an intended physics change with
//! UPDATE_DETERMINISM_GOLDEN=1 cargo test --release --test C42_determinism

use starship_core::determinism::determinism_hash;

const SEED: u64 = 20261201;
const STEPS: u32 = 20_000;

#[test]
fn c42_same_seed_same_telemetry() {
    let a = determinism_hash(SEED, STEPS);
    let b = determinism_hash(SEED, STEPS);
    let c = determinism_hash(SEED + 1, STEPS);
    println!("C42: hash(seed {SEED}) = {a:016x}, rerun {b:016x}, seed+1 {c:016x}");
    assert_eq!(a, b);
    assert_ne!(a, c);
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/determinism_hash.txt");
    let line = format!("{SEED} {STEPS} {a:016x}\n");
    if std::env::var("UPDATE_DETERMINISM_GOLDEN").is_ok() {
        std::fs::write(path, &line).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), line, "native hash differs from golden");
}
