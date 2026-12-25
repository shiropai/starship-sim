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
use starship_core::env::wind::{classical_amplitude, classical_gust, try_turbulence_at, ClassicalGust, DrydenGenerator, Era5Level, TurbulenceRow};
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
    let speeds = heights.iter().map(|h| classical_gust(&g, amplitude, base, thickness, *h)).collect();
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
