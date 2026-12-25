// The tables of C107 part 2d as `StackAero`, one combination of ends at a time
// (docs/findings/C111_ascent_control_method.md, sections 2 and 5.2).
#![allow(dead_code)]

use serde_json::Value;
use starship_core::aero::stack::{FlapPair, StackAero, StackSegment};
use starship_core::aero::table::CoeffTable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Low,
    High,
}

impl End {
    pub const BOTH: [End; 2] = [End::Low, End::High];

    fn key(self) -> &'static str {
        if self == End::Low { "low" } else { "high" }
    }

    /// The outer one of several values at this end.
    fn outer(self, xs: impl Iterator<Item = f64>) -> f64 {
        xs.reduce(if self == End::Low { f64::min } else { f64::max }).unwrap()
    }
}

/// One combination. Station: `High` is the foremost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ends {
    pub force: End,
    pub station: End,
    pub crossflow: End,
    pub flaps: End,
    /// 90, 45 or 0 deg.
    pub flap_angle: u32,
    /// The aft flaps in the full downwash of the forward ones.
    pub downwash: bool,
    /// Past 90 deg: the slender-body term at the tail, or gone (ruling 102).
    pub tail: bool,
}

impl Ends {
    /// Every combination with the slender-body term gone past 90 deg; `tail`
    /// makes a difference only for flights that pass 90 deg.
    pub fn all() -> Vec<Ends> {
        let mut out = Vec::new();
        for force in End::BOTH {
            for station in End::BOTH {
                for crossflow in End::BOTH {
                    for flaps in End::BOTH {
                        for flap_angle in [90, 45, 0] {
                            for downwash in [false, true] {
                                out.push(Ends { force, station, crossflow, flaps, flap_angle, downwash, tail: false });
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

pub struct Tables {
    table: Value,
    low_speed: Value,
}

fn json(path: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// Keys of an object that are numbers, ascending, with their text.
fn axis(v: &Value) -> Vec<(f64, String)> {
    let mut out: Vec<(f64, String)> = v.as_object().unwrap().keys().map(|k| (k.parse().unwrap(), k.clone())).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn numbers(a: &[(f64, String)]) -> Vec<f64> {
    a.iter().map(|x| x.0).collect()
}

const NOSES: [&str; 2] = ["one", "two"];
const ROOTS: [&str; 2] = ["filled", "gap"];

impl Tables {
    pub fn load() -> Self {
        Self { table: json("data/reference/c107/ascent/starship_table.json"), low_speed: json("data/reference/c111/low_speed.json") }
    }

    pub fn stack(&self, ends: &Ends) -> StackAero {
        StackAero { main: self.main(ends), slow: self.slow(ends), wide: self.wide(ends), slow_below: axis(&self.table["body"])[0].0 }
    }

    fn station(&self, which: &str) -> f64 {
        number(&self.table["flap stations"][which]["foremost"])
    }

    fn main(&self, ends: &Ends) -> StackSegment {
        let body = &self.table["body"];
        let (machs, angles) = (axis(body), axis(&body["0.3"]));
        let grid = |f: &dyn Fn(&str, &str) -> f64| CoeffTable::new(vec![numbers(&machs), numbers(&angles)], machs.iter().flat_map(|m| angles.iter().map(move |a| (m, a))).map(|(m, a)| f(&m.1, &a.1)).collect());
        let limit = |m: &str, a: &str, key: &str, end: End| end.outer(NOSES.iter().map(|n| number(&body[m][a][*n][ends.crossflow.key()][key][end as usize])));
        // at 0 deg the table holds the slope; the force is 0
        let coefficient = |m: &str, a: &str| if a == "0" { 0.0 } else { limit(m, a, "C_N limits", ends.force) };
        let flap = |which: &str, plane: &str, m: &str, a: &str| {
            let entry = &self.table["flaps"][which][ends.flap_angle.to_string().as_str()][plane][m][a];
            if a == "0" { 0.0 } else { ends.flaps.outer(ROOTS.iter().map(|r| number(&entry[*r]["C_N limits"][ends.flaps as usize]))) }
        };
        let aft = |plane: &str, m: &str, a: &str| {
            let (forward, aft) = (flap("forward", plane, m, a), flap("aft", plane, m, a));
            if ends.downwash { forward.max(aft) - forward } else { aft }
        };
        StackSegment {
            body: grid(&coefficient),
            body_station: grid(&|m, a| limit(m, a, "station limits", ends.station)),
            flaps: vec![
                FlapPair { pitch: grid(&|m, a| flap("forward", "pitch", m, a)), yaw: grid(&|m, a| flap("forward", "yaw", m, a)), station: self.station("forward") },
                FlapPair { pitch: grid(&|m, a| aft("pitch", m, a)), yaw: grid(&|m, a| aft("yaw", m, a)), station: self.station("aft") },
            ],
        }
    }

    /// A stored grid (rows of Mach number) over these axes.
    fn grid(axes: &[Vec<f64>], rows: &Value) -> CoeffTable {
        CoeffTable::new(axes.to_vec(), rows.as_array().unwrap().iter().flat_map(|r| r.as_array().unwrap()).map(number).collect())
    }

    /// Body tables of one stored part: force and station at the wanted ends.
    fn low_body(axes: &[Vec<f64>], part: &Value, ends: &Ends) -> (CoeffTable, CoeffTable) {
        let force = if ends.force == End::Low { "C_N least" } else { "C_N most" };
        let station = if ends.station == End::Low { "station rearmost" } else { "station foremost" };
        let part = &part[ends.crossflow.key()];
        (Self::grid(axes, &part[force]), Self::grid(axes, &part[station]))
    }

    /// Both pairs from the largest forces, or none at the low end.
    fn low_flaps(&self, axes: &[Vec<f64>], ends: &Ends, most: impl Fn(&str, &str) -> Value) -> Vec<FlapPair> {
        let table = |which: &str, plane: &str| {
            let mut t = Self::grid(axes, &most(which, plane));
            if which == "aft" && ends.downwash {
                let forward = Self::grid(axes, &most("forward", plane));
                t.values = t.values.iter().zip(&forward.values).map(|(a, f)| f.max(*a) - f).collect();
            }
            if ends.flaps == End::Low { CoeffTable::new(axes.to_vec(), vec![0.0; t.values.len()]) } else { t }
        };
        ["forward", "aft"].map(|w| FlapPair { pitch: table(w, "pitch"), yaw: table(w, "yaw"), station: self.station(w) }).into()
    }

    fn slow(&self, ends: &Ends) -> StackSegment {
        let slow = &self.low_speed["slow"];
        let axes = [list(&slow["mach"]), list(&slow["angle deg"])];
        let (body, body_station) = Self::low_body(&axes, &slow["body"][if ends.tail { "at the tail" } else { "gone" }], ends);
        StackSegment { body, body_station, flaps: self.low_flaps(&axes, ends, |which, _| slow["flaps most"][which].clone()) }
    }

    fn wide(&self, ends: &Ends) -> StackSegment {
        let wide = &self.low_speed["wide"];
        let (mach, open) = (list(&wide["mach"]), ends.flap_angle.to_string());
        let (body, body_station) = Self::low_body(&[mach.clone(), list(&wide["angle deg"])], &wide["body"], ends);
        let flaps = self.low_flaps(&[mach, list(&wide["flap angle of attack deg"])], ends, |which, plane| wide["flaps most"][which][open.as_str()][plane].clone());
        StackSegment { body, body_station, flaps }
    }
}

fn list(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(number).collect()
}
