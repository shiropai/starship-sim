// Winds of C111 (docs/findings/C111_ascent_control_method.md, section 5.1):
// the monthly envelope of the Brownsville soundings and the discrete gust of
// TM-2008-215633. Percentiles say how often a launch would be possible, not how
// safe it is. Gust only, without the 99 % wind shear: weaker than the
// combination the TM recommends.
#![allow(dead_code)]

use super::booster_stage::{parts, read};
use nalgebra::Vector3;
use starship_core::aero::table::CoeffTable;
use starship_core::env::flight::FlightEnvironment;
use starship_core::env::wind::{classical_amplitude, try_classical_gust, try_turbulence_at, ClassicalGust, DrydenGenerator, Era5Level, TurbulenceRow};
use starship_core::mission::attitude_flight::GustShape;

pub const ENVELOPE_FLAG: &str = "monthly maximum of the wind-speed percentile, USM00072250; unexplained systematic difference to NCEI";

/// One pressure level of the envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct EnvelopeLevel {
    pub name: String,
    /// Mean geopotential height over all months [m].
    pub zh_m: f64,
    pub speed: f64,
    /// Month (1 to 12) of the largest value, months with data, and the least
    /// number of soundings in a month.
    pub month: usize,
    pub months: usize,
    pub least_count: u64,
}

/// At every level the largest monthly value of `percentile` ("p95", "p99").
pub fn envelope(percentile: &str) -> Vec<EnvelopeLevel> {
    let stats: serde_json::Value = serde_json::from_str(&read("data/atmosphere/starbase/igra_usm00072250_stats.json")).unwrap();
    let mut out: Vec<EnvelopeLevel> = stats["levels"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|level| {
            let speeds: Vec<(usize, f64, u64)> = level["by_month"].as_array().unwrap().iter().enumerate().filter_map(|(i, m)| Some((i + 1, m["speed"]["percentiles"][percentile].as_f64()?, m["speed"]["n"].as_u64()?))).collect();
            let most = speeds.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
            Some(EnvelopeLevel {
                name: level["level"].as_str().unwrap().into(),
                zh_m: level["all_months"]["gph"]["mean"].as_f64()?,
                speed: most.1,
                month: most.0,
                months: speeds.len(),
                least_count: speeds.iter().map(|s| s.2).min()?,
            })
        })
        .collect();
    out.sort_by(|a, b| a.zh_m.total_cmp(&b.zh_m));
    out
}

/// Above the soundings the top speed is kept: a level far above the ascent.
const ABOVE_EVERYTHING: f64 = 200_000.0;

/// The air of a flight with the envelope blowing towards `towards` [rad from
/// north, east positive] at every height.
pub fn envelope_environment(flight: u32, percentile: &str, towards: f64) -> FlightEnvironment {
    let p = parts(flight);
    let levels = envelope(percentile);
    let wind = |zh_m: f64, speed: f64| Era5Level { zh_m, u: speed * towards.sin(), v: speed * towards.cos() };
    let mut winds: Vec<Era5Level> = levels.iter().map(|l| wind(l.zh_m, l.speed)).collect();
    winds.push(wind(ABOVE_EVERYTHING, levels.last().unwrap().speed));
    FlightEnvironment::try_new(p.atmosphere, p.profile, winds, ENVELOPE_FLAG, p.undulation_m).unwrap()
}

/// The air of a flight without any wind.
pub fn still_environment(flight: u32) -> FlightEnvironment {
    let p = parts(flight);
    let none = [0.0, ABOVE_EVERYTHING].map(|zh_m| Era5Level { zh_m, u: 0.0, v: 0.0 }).to_vec();
    FlightEnvironment::try_new(p.atmosphere, p.profile, none, "no wind (reference of the control)", p.undulation_m).unwrap()
}

pub fn classical() -> ClassicalGust {
    let doc: serde_yaml::Value = serde_yaml::from_str(&read("data/reference/tm2008_table2_70_71.yaml")).unwrap();
    let c = &doc["vertical_flight"]["classical"];
    let a = &c["amplitude"];
    let f = |v: &serde_yaml::Value| v.as_f64().unwrap();
    ClassicalGust { edge_m: f(&c["edge_m"]["value"]), amplitude_low: f(&a["low_ms"]), amplitude_high: f(&a["high_ms"]), hb_low_m: f(&a["hb_low_m"]), hb_high_m: f(&a["hb_high_m"]) }
}

/// Bases of the gust above the ground [m] and its two thicknesses [m].
pub fn gust_bases() -> Vec<f64> {
    [0.0, 300.0].into_iter().chain((1..=20).map(|k| 1000.0 * f64::from(k))).collect()
}
pub const THICKNESSES: [f64; 2] = [60.0, 300.0];
/// Points along each edge of the gust in the table the flight reads.
const EDGE_POINTS: usize = 30;

/// The gust at `base` above ground that lies `ground` above the geoid [m],
/// blowing towards `towards` [rad from north, east positive].
pub fn gust(base: f64, thickness: f64, ground: f64, towards: f64) -> GustShape {
    let g = classical();
    let amplitude = classical_amplitude(&g, base);
    let edge = |from: f64| (0..=EDGE_POINTS).map(move |i| from + g.edge_m * i as f64 / EDGE_POINTS as f64);
    let mut heights: Vec<f64> = edge(base).chain(edge(base + thickness - g.edge_m)).collect();
    heights.dedup();
    let speeds = heights.iter().map(|h| try_classical_gust(&g, amplitude, base, thickness, *h).unwrap()).collect();
    GustShape { speed: CoeffTable::new(vec![heights.iter().map(|h| h + ground).collect()], speeds), direction: Vector3::new(towards.sin(), towards.cos(), 0.0) }
}

/// Severe turbulence of TM-2008-215633: Table 2-70 up to 1 km, Table 2-71
/// above (its 1 km row is the same). Columns: height; σ and L of the two
/// horizontal components and of the vertical one.
pub fn severe() -> Vec<TurbulenceRow> {
    let doc: serde_yaml::Value = serde_yaml::from_str(&read("data/reference/tm2008_table2_70_71.yaml")).unwrap();
    let rows = |key: &str| -> Vec<Vec<f64>> { doc[key]["rows"].as_sequence().unwrap().iter().map(|r| r.as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()).collect() };
    let low = rows("table_2_70").into_iter().map(|r| TurbulenceRow { height_m: r[0], sigma: [r[1], r[2], r[3]], scale: [r[4], r[5], r[6]] });
    let high = rows("table_2_71").into_iter().skip(1).map(|r| TurbulenceRow { height_m: 1e3 * r[0], sigma: [r[7], r[7], r[8]], scale: [1e3 * r[10], 1e3 * r[10], 1e3 * r[11]] });
    low.chain(high).collect()
}

/// Spacing of the turbulence in height [m] and the height it reaches [m].
pub const TURBULENCE_STEP: f64 = 5.0;
const TURBULENCE_TOP: f64 = 80_000.0;

/// Severe Dryden turbulence as a frozen field that depends on the height only
/// 【推導】: the vehicle meets it by climbing, so on a slanting path the changes
/// come faster than over the true distance. East, north and up component.
pub fn turbulence(seed: u64, ground: f64) -> Vec<GustShape> {
    let rows = severe();
    let lowest = rows[0].height_m;
    let mut generator = DrydenGenerator::new(seed);
    let heights: Vec<f64> = (0..=(TURBULENCE_TOP / TURBULENCE_STEP) as usize).map(|i| i as f64 * TURBULENCE_STEP).collect();
    let speeds: Vec<[f64; 3]> = heights.iter().map(|h| generator.try_step(&try_turbulence_at(&rows, h.max(lowest)).unwrap(), 1.0, TURBULENCE_STEP).unwrap()).collect();
    let axis: Vec<f64> = heights.iter().map(|h| h + ground).collect();
    [Vector3::x(), Vector3::y(), Vector3::z()].into_iter().enumerate().map(|(k, direction)| GustShape { speed: CoeffTable::new(vec![axis.clone()], speeds.iter().map(|s| s[k]).collect()), direction }).collect()
}

/// Direction [rad from north, east positive] the wind of `env` blows to at
/// `height` above the ground [m].
pub fn blows_towards(env: &FlightEnvironment, height: f64) -> f64 {
    let wind = env.try_at(height + super::booster_stage::ground_height()).unwrap().wind;
    wind.u.atan2(wind.v)
}

/// The winds of section 5.1. Sides: 0 along the launch azimuth, 1 against it, 2
/// to its left, 3 to its right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    /// W0.
    None,
    /// W1: the day of a flight.
    Day(u32),
    /// W2: 95 % envelope towards a side.
    Side(usize),
    /// W3: 99 % envelope, reported only.
    Strong(usize),
    /// W4: severe turbulence (seed) on the wind of W2 in place of the gust,
    /// reported only.
    Rough(usize, u64),
}

pub const SIDES: [&str; 4] = ["along", "against", "left", "right"];

/// W1 and W2 of stage 2; the day of Flight 7 belongs to stage 1. None of the
/// days is a held-out flight.
pub fn stage_two_winds() -> Vec<Wind> {
    [9, 10, 12, 14].map(Wind::Day).into_iter().chain((0..SIDES.len()).map(Wind::Side)).collect()
}

impl Wind {
    pub fn label(self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Wind::None => json!({ "wind": "W0" }),
            Wind::Day(flight) => json!({ "wind": "W1", "day": flight }),
            Wind::Side(s) => json!({ "wind": "W2", "side": SIDES[s] }),
            Wind::Strong(s) => json!({ "wind": "W3", "side": SIDES[s] }),
            Wind::Rough(s, seed) => json!({ "wind": "W4", "side": SIDES[s], "seed": seed }),
        }
    }

    /// The wind of a row written with [`Wind::label`].
    pub fn read(row: &serde_json::Value) -> Option<Self> {
        let side = || SIDES.iter().position(|s| row["side"] == *s);
        match row["wind"].as_str()? {
            "W0" => Some(Wind::None),
            "W1" => Some(Wind::Day(u32::try_from(row["day"].as_u64()?).ok()?)),
            "W2" => Some(Wind::Side(side()?)),
            "W3" => Some(Wind::Strong(side()?)),
            "W4" => Some(Wind::Rough(side()?, row["seed"].as_u64()?)),
            _ => None,
        }
    }
}

/// The air of every wind, on the atmosphere of one flight where the wind is not
/// that of a day.
pub struct Airs {
    along: f64,
    still: FlightEnvironment,
    days: Vec<(u32, FlightEnvironment)>,
    /// 95 % and 99 % envelope towards every side.
    sides: [Vec<FlightEnvironment>; 2],
}

impl Airs {
    /// The same with the winds of the days as they were before ruling 151: 0 above 1 hPa.
    pub fn to_1_hpa(self) -> Self {
        Self { days: self.days.iter().map(|(d, _)| (*d, super::booster_stage::environment_to_1_hpa(*d).0)).collect(), ..self }
    }

    /// `along`: launch azimuth [rad from north, east positive].
    pub fn load(flight: u32, days: &[u32], along: f64) -> Self {
        let towards = |percentile: &str| (0..SIDES.len()).map(|s| envelope_environment(flight, percentile, along + Self::turned(s))).collect();
        Self { along, still: still_environment(flight), days: days.iter().map(|d| (*d, super::booster_stage::environment(*d))).collect(), sides: [towards("p95"), towards("p99")] }
    }

    fn turned(side: usize) -> f64 {
        use core::f64::consts::{FRAC_PI_2, PI};
        [0.0, PI, -FRAC_PI_2, FRAC_PI_2][side]
    }

    pub fn of(&self, wind: Wind) -> &FlightEnvironment {
        match wind {
            Wind::None => &self.still,
            Wind::Day(flight) => &self.days.iter().find(|d| d.0 == flight).unwrap_or_else(|| panic!("the day of flight {flight} is not loaded")).1,
            Wind::Side(s) | Wind::Rough(s, _) => &self.sides[0][s],
            Wind::Strong(s) => &self.sides[1][s],
        }
    }

    /// Direction the wind blows to at `height` above the ground [m]; without
    /// wind the launch azimuth.
    pub fn towards(&self, wind: Wind, height: f64) -> f64 {
        match wind {
            Wind::None => self.along,
            Wind::Day(_) => blows_towards(self.of(wind), height),
            Wind::Side(s) | Wind::Strong(s) | Wind::Rough(s, _) => self.along + Self::turned(s),
        }
    }
}
