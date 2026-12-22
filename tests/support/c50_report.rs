// Files and text shared by the C50 heating reports.
#![allow(dead_code)]

use serde_json::Value;
use starship_core::thermo::attachment_line::{AirRow, EquilibriumAir};

pub fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

pub fn json_file(p: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root(p)).unwrap()).unwrap()
}

pub fn air_table() -> EquilibriumAir {
    let text = std::fs::read_to_string(root("data/reference/c76/equilibrium_air.csv")).unwrap();
    let rows: Vec<AirRow> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>())
        .map(|v| AirRow { temperature: v[0], log10_pressure: v[1], enthalpy: v[2], log10_density_over_pressure: v[3], log10_viscosity: v[4] })
        .collect();
    EquilibriumAir::try_new(&rows).unwrap()
}

/// Every stored array of numbers on one line.
pub fn text_of(doc: &Value) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in serde_json::to_string_pretty(doc).unwrap().lines() {
        let t = line.trim_start();
        let number = t.starts_with(|c: char| c.is_ascii_digit() || c == '-');
        if number {
            out.truncate(out.trim_end_matches('\n').len());
            out.push_str(if inside { " " } else { "" });
            out.push_str(t);
        } else if inside && t.starts_with(']') {
            out.truncate(out.trim_end_matches('\n').len());
            out.push_str(t);
        } else {
            out.push_str(line);
        }
        out.push('\n');
        inside = number;
    }
    out
}

/// REJUDGE_C50=1 writes the report again from its stored draws, for a change
/// of the rule or the text only: the flights flown again must still equal the
/// stored ones.
pub fn rejudge() -> bool {
    std::env::var("REJUDGE_C50").is_ok()
}
