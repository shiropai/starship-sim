// A small plan on the made-up stack: checks the program, says NOTHING about
// Starship.
#![allow(dead_code)]

use super::ascent_outcome::Limits;
use super::ascent_rows::Plan;
use super::ascent_wind::{Airs, Wind};
use super::booster_stage::{azimuth, ground_height, pad2, LIFTOFF_JD};
use super::made_up_stack::{aero, constant, setup, FULL, SLOPE, STATION, TURN};
use nalgebra::Vector2;
use serde_json::{json, Value};
use starship_core::aero::table::CoeffTable;
use starship_core::mission::ascent::Ascent;
use starship_core::mission::attitude_flight::{GustShape, Law, MassProperties, Setup};

/// The slow parts are read once.
pub struct MadeUp {
    airs: Airs,
    plain: Setup,
}

/// Slopes against that of the made-up stack; both signs of an offset each.
const SCALES: [f64; 5] = [0.0, 1.0, 5.0, 20.0, 40.0];

impl MadeUp {
    pub fn load() -> Self {
        Self { airs: Airs::load(7, &[7, 9, 10, 12, 14], azimuth(&pad2())), plain: setup(SLOPE, TURN) }
    }
    /// The same with another control frequency [rad/s].
    pub fn with_omega(self, omega: f64) -> Self {
        let law = Law { omega, ..self.plain.law };
        Self { plain: Setup { law, ..self.plain }, ..self }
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
        s.ascent = Ascent::new(self.airs.of(wind).clone(), s.ascent.stage.clone(), LIFTOFF_JD);
        s
    }
    fn airs(&self) -> &Airs {
        &self.airs
    }
    /// The made-up table is a straight line: a point more changes nothing.
    fn fine_mass(&self, _: usize) -> MassProperties {
        let halved = |t: &CoeffTable| {
            let axis: Vec<f64> = t.axes[0].windows(2).flat_map(|w| [w[0], 0.5 * (w[0] + w[1])]).chain(t.axes[0].last().copied()).collect();
            CoeffTable::new(vec![axis.clone()], axis.iter().map(|x| t.eval(&[*x]).unwrap()).collect())
        };
        let m = &self.plain.truth.mass;
        MassProperties { centre: halved(&m.centre), across: halved(&m.across), along: halved(&m.along), offset: halved(&m.offset) }
    }
    fn propellant(&self, _: usize) -> f64 {
        FULL
    }
    fn limits(&self, s: &Setup) -> Limits {
        Limits { rate: s.truth.gimbal.actuator.rate_limit, deflection: s.truth.gimbal.actuator.angle_limit, period: s.law.period, tower_top: ground_height() + s.programme.tower_clear_height }
    }
    fn ship(&self) -> [f64; 2] {
        [1.0e5, 1.6e6]
    }
}
