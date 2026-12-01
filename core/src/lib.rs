//! Starship mission simulator core.
//!
//! All physics runs at a fixed step (spec §2.2: 1 ms). Time acceleration only
//! changes how many steps run per rendered frame, never `dt`, so a given seed
//! and initial state always reproduce the same trajectory.

use wasm_bindgen::prelude::*;

pub mod physics;
pub mod env;
pub mod gnc;
pub mod fluid;
pub mod aero;
pub mod bench;
pub mod determinism;
pub mod math;
pub mod raptor;
pub mod sensors;
pub mod thermo;
pub mod tower;
pub mod vehicle;

/// Fixed physics step in seconds (spec §2.2, design parameter).
pub const PHYSICS_DT: f64 = 1.0e-3;

/// Snapshot layout version. Bump whenever the field order changes.
pub const SNAPSHOT_VERSION: u32 = 1;

/// Number of f64 fields in a snapshot (grows as modules are added).
pub const SNAPSHOT_LEN: usize = 3;

/// Top-level simulation handle exported to the Web Worker.
#[wasm_bindgen]
pub struct Sim {
    t: f64,
    steps: u64,
}

#[wasm_bindgen]
impl Sim {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Sim {
        Sim { t: 0.0, steps: 0 }
    }

    /// Advance `n` fixed physics steps of `PHYSICS_DT`.
    pub fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.steps += 1;
            // Time is derived from the integer step count to avoid
            // accumulating floating-point error over long missions.
            self.t = self.steps as f64 * PHYSICS_DT;
        }
    }

    /// Simulation time in seconds.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// Fill `out` with the current snapshot (see `SNAPSHOT_LEN`).
    /// Layout v1: [version, t, steps].
    pub fn snapshot_into(&self, out: &mut [f64]) {
        let fields = [SNAPSHOT_VERSION as f64, self.t, self.steps as f64];
        let n = out.len().min(fields.len());
        out[..n].copy_from_slice(&fields[..n]);
    }

    pub fn snapshot_len() -> usize {
        SNAPSHOT_LEN
    }
}

impl Default for Sim {
    fn default() -> Self {
        Self::new()
    }
}
