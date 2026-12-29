//! Starship mission simulator core.
//!
//! All physics runs at a fixed step (spec §2.2: 1 ms). Time acceleration only
//! changes how many steps run per rendered frame, never `dt`, so a given seed
//! and initial state always reproduce the same trajectory.

use check::InputError;
use mission::booster::{BoosterFlight, Phase, ATTITUDE_FLAG};
use mission::sample::Sample;
use mission::ship::{Drag, ShipFlight, THRUST_FLAG};
use wasm_bindgen::prelude::*;

pub mod physics;
pub mod env;
pub mod gnc;
pub mod fluid;
pub mod aero;
pub mod bench;
pub mod check;
pub mod determinism;
pub mod effects;
pub mod math;
pub mod mission;
pub mod raptor;
pub mod sensors;
pub mod thermo;
pub mod tower;
pub mod vehicle;

/// Fixed physics step in seconds (spec §2.2, design parameter).
pub const PHYSICS_DT: f64 = 1.0e-3;

/// Snapshot layout version. Bump whenever the field order changes.
pub const SNAPSHOT_VERSION: u32 = 4;

/// Number of f64 fields in a snapshot (grows as modules are added).
pub const SNAPSHOT_LEN: usize = 24;

/// Vehicle configuration (spec §16.7, C83): 0 = V2 / Block 2 (internal,
/// calibration only), 1 = V3 / Block 3 (default; the page shows V3 only). Matches `configs` in data/vehicle.yaml.
pub const CONFIG_BLOCK2: u8 = 0;
pub const CONFIG_V3: u8 = 1;

/// Top-level simulation handle exported to the Web Worker.
#[wasm_bindgen]
pub struct Sim {
    t: f64,
    steps: u64,
    config: u8,
    /// Booster stage from T−60 s to hot staging (C112); None until loaded.
    flight: Option<BoosterFlight>,
    /// The Ship from hot staging to engine cutoff (C138); None before it.
    ship: Option<ShipFlight>,
}

impl Sim {
    /// Put the V3 booster flight on the pad (C112). The Ship's dry mass [kg] is
    /// not public: without one this is an error, never a default.
    pub fn try_load_ascent(&mut self, ship_dry: Option<f64>, hold: bool) -> Result<(), InputError> {
        if self.config != CONFIG_V3 {
            return Err(InputError::OutOfDomain("config: the ascent is V3 only"));
        }
        self.flight = Some(mission::v3::try_booster_flight(ship_dry, hold, PHYSICS_DT)?);
        self.ship = None;
        self.steps = 0;
        self.t = 0.0;
        Ok(())
    }

    /// Advance `n` fixed physics steps of `PHYSICS_DT`. A loaded flight moves
    /// with every step: the booster stage to hot staging, then the Ship to
    /// engine cutoff, where it stops. The booster is not flown after separation.
    pub fn try_step(&mut self, n: u32) -> Result<(), InputError> {
        for _ in 0..n {
            self.try_step_flight()?;
            self.steps += 1;
            // Time is derived from the integer step count to avoid
            // accumulating floating-point error over long missions.
            self.t = self.steps as f64 * PHYSICS_DT;
        }
        Ok(())
    }

    fn try_step_flight(&mut self) -> Result<(), InputError> {
        let Some(booster) = &mut self.flight else { return Ok(()) };
        if booster.phase != Phase::HotStaging {
            return booster.try_step();
        }
        if self.ship.is_none() {
            self.ship = Some(booster.try_ship_flight(mission::v3::GUIDANCE_CYCLE, Drag::None, PHYSICS_DT)?);
        }
        self.ship.as_mut().map_or(Ok(()), ShipFlight::try_step)
    }

    pub fn ship(&self) -> Option<&ShipFlight> {
        self.ship.as_ref()
    }

    pub fn flight(&self) -> Option<&BoosterFlight> {
        self.flight.as_ref()
    }

    /// `snapshot_into` for native callers.
    pub fn try_snapshot_into(&self, out: &mut [f64]) -> Result<(), InputError> {
        let head = [SNAPSHOT_VERSION as f64, self.t, self.steps as f64, self.config as f64];
        for (o, x) in out.iter_mut().zip(head.into_iter().chain(self.flight_fields()?)) {
            *o = x;
        }
        Ok(())
    }

    /// Snapshot fields of the flight (see `snapshot_into`).
    fn flight_fields(&self) -> Result<[f64; SNAPSHOT_LEN - 4], InputError> {
        let Some(f) = &self.flight else {
            let mut none = [f64::NAN; SNAPSHOT_LEN - 4];
            none[0] = 0.0;
            return Ok(none);
        };
        let (code, s, r, v, propellant): (u8, Sample, _, _, f64) = match &self.ship {
            Some(ship) => (ship.phase.code(), ship.try_sample()?, ship.state.r, ship.state.v, ship.propellant()),
            None => (f.phase.code(), f.try_sample()?, f.state.r, f.state.v, f.propellant()),
        };
        Ok([
            f64::from(code), s.t, r.x, r.y, r.z, v.x, v.y, v.z, s.mass, propellant, s.height, s.ground_speed, s.flight_path,
            s.pitch, s.alpha, s.mach, s.dynamic_pressure, s.throttle, f64::from(s.engines), s.thrust,
        ])
    }
}

fn js(e: InputError) -> JsError {
    JsError::new(&format!("{e:?}"))
}

#[wasm_bindgen]
impl Sim {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Sim {
        Sim { t: 0.0, steps: 0, config: CONFIG_V3, flight: None, ship: None }
    }

    /// `try_step` for the page; a failed step is thrown.
    pub fn step(&mut self, n: u32) -> Result<(), JsError> {
        self.try_step(n).map_err(js)
    }

    /// `try_load_ascent` for the page.
    pub fn load_ascent(&mut self, ship_dry_kg: Option<f64>, hold: bool) -> Result<(), JsError> {
        self.try_load_ascent(ship_dry_kg, hold).map_err(js)
    }

    /// Lower and upper end of the possible Ship dry mass [kg] for one throttle
    /// scenario of `load_ascent`; not estimates.
    pub fn ship_dry_mass_range(hold: bool) -> Vec<f64> {
        mission::v3::ship_dry_mass_range(hold).to_vec()
    }

    /// Dry mass of DLR's V2 Ship model [kg]: analog, not an estimate of V3.
    pub fn ship_dry_mass_analog() -> f64 {
        mission::v3::ANALOG_SHIP_DRY_MASS
    }

    /// What the page must say next to the flight's numbers.
    pub fn ascent_flags() -> String {
        format!("{ATTITUDE_FLAG}；{THRUST_FLAG}；{}", mission::v3::INPUT_FLAGS)
    }

    /// Simulation time in seconds.
    /// Select the vehicle configuration (C83). Unknown ids are rejected.
    pub fn set_config(&mut self, id: u8) -> bool {
        if id == CONFIG_BLOCK2 || id == CONFIG_V3 {
            self.config = id;
            self.flight = None;
            self.ship = None;
            true
        } else {
            false
        }
    }

    pub fn config(&self) -> u8 {
        self.config
    }

    pub fn time(&self) -> f64 {
        self.t
    }

    /// Fill `out` with the current snapshot (see `SNAPSHOT_LEN`). Layout v4:
    /// version, t, steps, config, then the flight: phase (0 = none loaded, the
    /// rest NaN), mission time [s], position and velocity in ECI [m, m/s],
    /// mass, propellant [kg] of the booster until hot staging and then of the
    /// Ship, height above the geoid [m],
    /// Earth-relative speed [m/s], flight-path angle, commanded pitch, angle of
    /// attack [rad], Mach number, dynamic pressure [Pa], throttle, running
    /// engines, thrust [N].
    pub fn snapshot_into(&self, out: &mut [f64]) -> Result<(), JsError> {
        self.try_snapshot_into(out).map_err(js)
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
pub mod nozzle_flow;
pub mod acoustics;
pub mod time;
pub mod orbit;
pub mod stats;
pub mod faults;

#[cfg(test)] mod math_tests_c113;
#[cfg(test)] mod c76_zero_sweep_tests;
#[cfg(test)] mod c113_env_tower_tests;
#[cfg(test)] mod c113_stagnation_tests;
#[cfg(test)] mod c113_thermo_sensor_vehicle_tests;
