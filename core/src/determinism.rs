//! Determinism scenario (spec §11.4, C42).
//!
//! A fixed composite run — 6DOF body in low orbit with J2 gravity,
//! NRLMSISE-00 drag, and random torque disturbances from a seeded PRNG —
//! whose telemetry is folded into a 64-bit FNV-1a hash. The same seed must
//! give the same hash on every run, in native code and in the browser WASM.

use crate::env::earth::{EGM2008_GM, WGS84_A};
use crate::env::gravity;
use crate::env::nrlmsise00::{gtd7, Input, Switches};
use crate::physics::{derivative, rk4_step, BodyState, Loads};
use nalgebra::{Matrix3, Vector3};
use wasm_bindgen::prelude::*;

/// SplitMix64: small, well-known, fully specified PRNG (no platform state).
#[derive(Clone, Copy, Debug)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Standard normal variate (Box–Muller, one of the pair).
    pub fn gaussian(&mut self) -> f64 {
        let u1 = 1.0 - (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        let u2 = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        (-2.0 * crate::math::ln(u1)).sqrt() * crate::math::cos(2.0 * core::f64::consts::PI * u2)
    }
    /// Uniform in [−1, 1).
    pub fn next_signed(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
}

fn fnv(hash: &mut u64, x: f64) {
    for b in x.to_bits().to_le_bytes() {
        *hash ^= b as u64;
        *hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

/// Run the scenario for `steps` 1 ms steps and return the telemetry hash.
/// All inputs are test values (design), not vehicle data.
#[wasm_bindgen]
pub fn determinism_hash(seed: u64, steps: u32) -> u64 {
    let mut rng = SplitMix64(seed);
    let inertia = Matrix3::from_diagonal(&Vector3::new(1.0e6, 1.2e6, 0.4e6));
    let inv = inertia.try_inverse().unwrap();
    let r0 = WGS84_A + 180_000.0;
    let mut s = BodyState::new(Vector3::new(r0, 0.0, 0.0), Vector3::new(0.0, (EGM2008_GM / r0).sqrt(), 0.0), 1.0e5);
    s.w = Vector3::new(0.01, -0.02, 0.005);
    let sw = Switches::default();
    let dt = 1e-3;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for i in 0..steps {
        let torque = Vector3::new(rng.next_signed(), rng.next_signed(), rng.next_signed()) * 50.0;
        let alt_km = (s.r.norm() - WGS84_A) / 1000.0;
        let atm = gtd7(
            &Input { iyd: 172, sec: 29000.0 + i as f64 * dt, alt: alt_km, glat: 0.0, glong: 0.0, stl: 12.0, f107a: 150.0, f107: 150.0, ap: [4.0; 7] },
            &sw,
        );
        let rho = atm.density_si();
        let v = s.v;
        let drag = -0.5 * rho * v.norm() * v * 2.2 * 10.0; // Cd·A test values
        s = rk4_step(i as f64 * dt, &s, dt, |_, x| {
            let loads = Loads { force_eci: drag, accel_eci: gravity::accel(&x.r), torque_body: torque, mdot: 0.0 };
            derivative(x, &inertia, &inv, &loads)
        });
        if i % 100 == 0 {
            for x in [s.r.x, s.r.y, s.r.z, s.v.x, s.v.y, s.v.z, s.q.w, s.q.i, s.q.j, s.q.k, s.w.x, s.w.y, s.w.z, rho] {
                fnv(&mut hash, x);
            }
        }
    }
    hash
}
