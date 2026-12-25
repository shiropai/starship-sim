// A small plan on the made-up stack: checks the program, says NOTHING about
// Starship.
#![allow(dead_code)]

use super::ascent_outcome::Limits;
use super::ascent_rows::{Plan, Wind};
use super::ascent_wind::{blows_towards, still_environment};
use super::booster_stage::{azimuth, environment, ground_height, pad2, LIFTOFF_JD};
use super::made_up_stack::{aero, constant, setup, FULL, SLOPE, STATION, TURN};
use nalgebra::Vector2;
use serde_json::{json, Value};
use starship_core::env::flight::FlightEnvironment;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{GustShape, Setup};

/// The slow parts are read once.
pub struct MadeUp {
    still: FlightEnvironment,
    day: FlightEnvironment,
    plain: Setup,
}

/// Slopes against that of the made-up stack; both signs of an offset each.
const SCALES: [f64; 5] = [0.0, 1.0, 5.0, 20.0, 40.0];

impl MadeUp {
    pub fn load() -> Self {
        Self { still: still_environment(7), day: environment(7), plain: setup(SLOPE, TURN) }
    }
    fn parts(base: usize) -> (f64, f64) {
        (SCALES[base / 2], if base % 2 == 0 { 1.0 } else { -1.0 })
    }
}

impl Plan for MadeUp {
    fn name(&self) -> &'static str {
        "made-up"
    }
    fn count(&self) -> usize {
        2 * SCALES.len()
    }
    fn describe(&self, base: usize) -> Value {
        let (scale, sign) = Self::parts(base);
        json!({ "slope": scale * SLOPE, "offset_sign": sign })
    }
    fn setup(&self, base: usize, wind: Wind, towards: f64, gusts: Vec<GustShape>, _: bool) -> Setup {
        let (scale, sign) = Self::parts(base);
        let slopes = |v: f64| [constant(v), constant(v)];
        let mut s = self.plain.clone();
        s.truth.aero = aero(scale * SLOPE, 180.0);
        (s.nominal.slope, s.nominal.slope_moment) = (slopes(scale * SLOPE), slopes(scale * SLOPE * STATION));
        let turn = towards - azimuth(&pad2());
        s.truth.misalignment = Vector2::new(turn.cos(), -turn.sin()) * (sign * 0.002);
        s.gusts = gusts;
        let env = if wind == Wind::Day { &self.day } else { &self.still };
        s.ascent = Ascent::new(env.clone(), s.ascent.stage.clone(), LIFTOFF_JD);
        s
    }
    fn towards(&self, height: f64) -> f64 {
        blows_towards(&self.day, height)
    }
    fn pitch_plane(&self) -> f64 {
        azimuth(&pad2())
    }
    fn propellant(&self, _: usize) -> f64 {
        FULL
    }
    fn limits(&self, s: &Setup) -> Limits {
        Limits { deflection: s.truth.gimbal.actuator.angle_limit, period: s.law.period, tower_top: ground_height() + s.programme.tower_clear_height }
    }
    fn ship(&self) -> [f64; 2] {
        [1.0e5, 1.6e6]
    }
}
