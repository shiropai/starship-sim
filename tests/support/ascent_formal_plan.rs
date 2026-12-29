// The formal plan of C111: 18,432 base cases (method, section 5.2:
// the 9,216 of ruling 103, each with both ends of the engines' inertia). It
// cannot start before the gains are chosen by the rule of section 3 with the
// margins of D-116 and the whole program is reviewed.
#![allow(dead_code)]

use super::ascent_cases::{Case, Inputs, MassCase};
use super::ascent_outcome::Limits;
use super::ascent_rows::Plan;
use super::ascent_turns::{try_turns, DAY};
use super::ascent_wind::{Airs, Wind};
use super::booster_stage::{azimuth, ground_height, hold, masses, pad2, ship_dry_range};
use super::stack_aero::Ends;
use serde_json::{json, Value};
use starship_core::mission::attitude_flight::{GustShape, Law, MassProperties, Reference, Setup};
use starship_core::mission::programme::ThrottleLaw;

/// The day of stage 1, whose air carries the envelopes, and the others; never a
/// held-out one.
const DAYS: [u32; 5] = [DAY, 9, 10, 12, 14];
/// The mass table with 41 levels, made by tools/c111_stack_mass.py; not stored.
const FINE_MASS: &str = "C111_FINE_MASS";
/// Dry mass of the Ship that has to reach the orbit [kg] (method, section 5,
/// condition 4) 【類比】.
const SHIP_DRY: f64 = 126_000.0;
/// The gains; None until they are chosen.
const CHOSEN: Option<Law> = None;

/// Every base case, in the order of the file: even numbers without the reaction
/// of the engines, odd ones with it, so that two shares are the two ends.
pub fn base_cases() -> Vec<Case> {
    let mut out = Vec::new();
    for ends in Ends::all() {
        for mass in MassCase::ALL {
            for bits in 0..64u32 {
                let bit = |k: u32| (bits >> k) & 1 == 1;
                out.push(Case {
                    ends,
                    mass,
                    driven: bit(5),
                    fast_actuator: bit(1),
                    heavy_swing: bit(0),
                    throttle: if bit(2) { ThrottleLaw::Full } else { hold() },
                    ship_dry: ship_dry_range()[usize::from(bit(3))],
                    offset_sign: if bit(4) { -1.0 } else { 1.0 },
                });
            }
        }
    }
    out
}

pub struct Formal {
    inputs: Inputs,
    cases: Vec<Case>,
    law: Law,
    airs: Airs,
    /// Turn for (full thrust, heavy Ship).
    turns: [[Reference; 2]; 2],
}

impl Formal {
    pub fn try_load() -> Result<Self, &'static str> {
        let law = CHOSEN.ok_or("no gains are chosen yet (D-116, review of the program)")?;
        let (inputs, cases) = (Inputs::load(), base_cases());
        let turns = try_turns(&inputs, &cases[0])?;
        Ok(Self { inputs, cases, law, airs: Airs::load(DAY, &DAYS, azimuth(&pad2())), turns })
    }
}

impl Plan for Formal {
    fn name(&self) -> &'static str {
        "formal"
    }
    fn count(&self) -> usize {
        self.cases.len()
    }
    fn describe(&self, base: usize) -> Value {
        let (c, e) = (&self.cases[base], &self.cases[base].ends);
        json!({
            "force": format!("{:?}", e.force), "station": format!("{:?}", e.station), "crossflow": format!("{:?}", e.crossflow), "flaps": format!("{:?}", e.flaps),
            "flap_angle": e.flap_angle, "downwash": e.downwash, "tail": e.tail, "driven": c.driven, "fast_actuator": c.fast_actuator,
            "heavy_swing": c.heavy_swing, "geometrically_impossible": c.heavy_swing && c.mass == MassCase::HighLeast,
            "full_thrust": matches!(c.throttle, ThrottleLaw::Full), "mass": format!("{:?}", c.mass), "ship_dry_kg": c.ship_dry, "offset_sign": c.offset_sign,
        })
    }
    fn setup(&self, base: usize, wind: Wind, towards: f64, gusts: Vec<GustShape>, tail: bool) -> Setup {
        let plain = &self.cases[base];
        let c = &Case { ends: Ends { tail, ..plain.ends }, ..*plain };
        let turn = self.turns[usize::from(matches!(c.throttle, ThrottleLaw::Full))][usize::from(c.ship_dry != ship_dry_range()[0])];
        self.inputs.setup(c, self.airs.of(wind).clone(), towards, gusts, turn, self.law)
    }
    fn airs(&self) -> &Airs {
        &self.airs
    }
    fn fine_mass(&self, base: usize) -> MassProperties {
        let path = std::env::var(FINE_MASS).unwrap_or_else(|_| panic!("{FINE_MASS} is not set"));
        Inputs::load().with_mass(&path).mass(self.cases[base].mass)
    }
    fn propellant(&self, _: usize) -> f64 {
        masses(None).booster_propellant
    }
    fn limits(&self, s: &Setup) -> Limits {
        Limits { deflection: s.truth.gimbal.actuator.angle_limit, period: s.law.period, tower_top: ground_height() + s.programme.tower_clear_height }
    }
    fn ship(&self) -> [f64; 2] {
        [SHIP_DRY, masses(None).ship_propellant]
    }
}
