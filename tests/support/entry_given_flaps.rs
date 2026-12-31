// The Ship's body with four flaps, each with the largest C_N of its cell in the
// inferred table below Mach 1.46 (aft) and 1.96 (forward): ruling 125, section 2.
// Nothing is added above those Mach numbers, or below 60 deg where there is no table.
#![allow(dead_code)]

use super::entry_given::json;
use serde_json::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::gnc::entry3d::Aero3;
use starship_core::gnc::entry_body::RangedBody;
use starship_core::gnc::entry_range::{AirState, EntryAir, EntryBody, Leg};

/// Which end of C_N the four flaps have. The lower one may not fly: with the
/// body it makes a drag below 0 (ruling 125); it is here to be refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Lower,
    Upper,
}

/// C_N of one aft and one forward flap against Mach number and angle [deg].
pub struct FlapForce {
    tables: [CoeffTable; 2],
}

fn axis<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<(f64, &'a String)> {
    let mut out: Vec<_> = keys.map(|k| (k.parse::<f64>().unwrap(), k)).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn one(flap: &Value, end: End) -> CoeffTable {
    // over the gap (open or filled) and the flap angle
    let settings: Vec<&Value> = flap.as_object().unwrap().values().flat_map(|gap| gap.as_object().unwrap().values()).collect();
    assert_eq!(settings.len(), 8, "two kinds of gap, four flap angles");
    let first = settings[0].as_object().unwrap();
    let machs = axis(first.keys());
    let alphas = axis(first.values().next().unwrap().as_object().unwrap().keys());
    let cell = |m: &String, a: &String| {
        let ends = settings.iter().map(|s| s[m][a]["C_N"][usize::from(end == End::Upper)].as_f64().unwrap());
        if end == End::Upper { ends.fold(f64::MIN, f64::max) } else { ends.fold(f64::MAX, f64::min) }
    };
    let values = machs.iter().flat_map(|(_, m)| alphas.iter().map(move |(_, a)| (*m, *a))).map(|(m, a)| cell(m, a)).collect();
    CoeffTable::new(vec![machs.iter().map(|x| x.0).collect(), alphas.iter().map(|x| x.0).collect()], values)
}

impl FlapForce {
    pub fn load(end: End) -> Self {
        let d = json("reference/c107/belly/starship_inferred.json");
        assert_eq!(d["supervisor_confirmed_range"], "ruling-2026-12-28-125-c107-low-speed-ranges-c136-use.md");
        assert!(d["note"].as_str().unwrap().starts_with("One flap. C_N, C_Y: on 63.6 m2"));
        Self { tables: ["aft", "forward"].map(|w| one(&d["flaps"][w], end)) }
    }

    /// C_N of the four flaps together, on the area of the body's table.
    pub fn try_four(&self, mach: f64, alpha: f64) -> Result<f64, InputError> {
        self.tables.iter().try_fold(0.0, |sum, t| {
            let (machs, alphas) = (&t.axes[0], &t.axes[1]);
            if mach >= machs[machs.len() - 1] || alpha < alphas[0] {
                return Ok(sum);
            }
            Ok(sum + 2.0 * t.eval(&[mach, alpha]).ok_or(InputError::OutOfDomain("flap table"))?)
        })
    }
}

/// Lowest Mach number of the body's table below Mach 5.
pub const BODY_FROM: f64 = 0.2;

/// The air as the body's table is asked with flaps: below Mach 0.2, where the fall
/// with flaps can go and the table ends, the row of Mach 0.2 at the true Reynolds
/// number. There compressibility changes a force by about Mach², 4 % at the most
/// 【推導】; nothing was measured below Mach 0.4 in any case.
pub fn held(at: &AirState, speed: f64) -> AirState {
    // a hair above the first row, so that rounding cannot fall below it
    AirState { speed_of_sound: at.speed_of_sound.min(speed / BODY_FROM * (1.0 - 1e-12)), ..*at }
}

pub struct Flapped<'a> {
    pub body: RangedBody,
    pub flaps: Option<&'a FlapForce>,
}

impl Flapped<'_> {
    /// C_N of the flaps in this state, 0 without any.
    pub fn try_added(&self, leg: Leg, speed: f64, at: &AirState) -> Result<f64, InputError> {
        match self.flaps {
            Some(f) if !leg.above => f.try_four(speed / at.speed_of_sound, self.body.attitude(leg).alpha),
            _ => Ok(0.0),
        }
    }
}

impl EntryBody for Flapped<'_> {
    fn try_aero(&self, leg: Leg, h: f64, speed: f64, at: &AirState, air: &dyn EntryAir) -> Result<Aero3, InputError> {
        let slow = if self.flaps.is_some() { held(at, speed) } else { *at };
        let plain = self.body.try_aero(leg, h, speed, &slow, air)?;
        let added = self.try_added(leg, speed, at)?;
        if added == 0.0 {
            return Ok(plain);
        }
        let (s, c) = self.body.attitude(leg).alpha.to_radians().sin_cos();
        let sum = Aero3 { cl: plain.cl + added * c, cd: plain.cd + added * s, ..plain };
        // a body without power cannot gain energy from the air (ruling 125, 2.4)
        if sum.cd < 0.0 {
            return Err(InputError::OutOfDomain("drag of body and flaps below 0"));
        }
        Ok(sum)
    }

    fn leg_after(&self, leg: Leg, mach: f64) -> Leg {
        self.body.leg_after(leg, mach)
    }
}
