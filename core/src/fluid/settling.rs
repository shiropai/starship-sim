//! Low-gravity propellant settling decision (spec §3.9 C).
//!
//! Bond number Bo = Δρ a L² / σ compares body forces (acceleration a along the
//! tank axis) with surface tension. Above a threshold the liquid is treated as
//! settled at the outlet; below it the free surface is capillary-dominated and
//! the engine must not be lit without a settling burn. The threshold and the
//! hysteresis band are design parameters (spec §13.3 C22): they are passed in,
//! not hard-coded, and no fluid property values live in this file.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settling {
    Settled,
    Unsettled,
}

/// Bond number for density difference `drho` [kg/m³], acceleration `a`
/// [m/s²] (towards the outlet, ≥ 0), length scale `l` [m], surface tension `sigma` [N/m].
pub fn bond_number(drho: f64, a: f64, l: f64, sigma: f64) -> f64 {
    drho * a.max(0.0) * l * l / sigma
}

/// Settling state machine with hysteresis: switches to Settled above
/// `threshold * (1 + band)` and back to Unsettled below `threshold * (1 − band)`.
#[derive(Clone, Copy, Debug)]
pub struct SettlingMonitor {
    pub threshold: f64,
    pub band: f64,
    pub state: Settling,
}

impl SettlingMonitor {
    pub fn new(threshold: f64, band: f64, initial: Settling) -> Self {
        assert!(threshold > 0.0 && (0.0..1.0).contains(&band));
        Self { threshold, band, state: initial }
    }

    pub fn update(&mut self, bo: f64) -> Settling {
        let hi = self.threshold * (1.0 + self.band);
        let lo = self.threshold * (1.0 - self.band);
        self.state = match self.state {
            Settling::Unsettled if bo > hi => Settling::Settled,
            Settling::Settled if bo < lo => Settling::Unsettled,
            s => s,
        };
        self.state
    }
}
