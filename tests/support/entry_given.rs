// Air and bodies of C136 part 1 from the stored tables (docs/findings/
// C136_entry_given_angle_method.md, sections 2 and 3).
#![allow(dead_code)]

use super::entry_c50::{val, yaml};
use serde_json::Value;
use starship_core::aero::belly_range::{BellyRange, Row};
use starship_core::aero::table::CoeffTable;
use starship_core::check::InputError;
use starship_core::env::dispersion::Faired;
use starship_core::env::us1976;
use starship_core::gnc::entry_any_angle::{Band, ShipTables};
use starship_core::gnc::entry_body::{Attitude, RangedBody};
use starship_core::gnc::entry_range::{AirState, EntryAir};
use starship_core::gnc::closed::air::{try_cp_max_of, TabledAir};
use starship_core::thermo::attachment_line::{AirRow, EquilibriumAir};

pub fn json(path: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{}/../data/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}

/// The air of the core with the function it was made from.
pub struct Air {
    table: TabledAir,
    gas: EquilibriumAir,
    at: Box<dyn Fn(f64) -> Faired + Sync + Send>,
}

pub fn equilibrium_air_rows() -> Vec<AirRow> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reference/c76/equilibrium_air.csv")).unwrap();
    let number = |l: &str| l.split(',').map(|x| x.trim().parse::<f64>().ok()).collect::<Option<Vec<_>>>();
    text.lines().filter_map(number).map(|r| AirRow { temperature: r[0], log10_pressure: r[1], enthalpy: r[2], log10_density_over_pressure: r[3], log10_viscosity: r[4] }).collect()
}

impl Air {
    pub fn new(at: impl Fn(f64) -> Faired + Sync + Send + 'static) -> Self {
        let gas = EquilibriumAir::try_new(&equilibrium_air_rows()).unwrap();
        let table = TabledAir::try_new(&gas, &|h| Ok(at(h))).unwrap();
        Self { table, gas, at: Box::new(at) }
    }

    /// Mean free path [m].
    pub fn free_path(&self, h: f64) -> f64 {
        let a = (self.at)(h);
        us1976::try_mean_free_path(a.temperature, a.density * us1976::R_STAR * a.temperature / us1976::m0()).unwrap()
    }

    pub fn cp_directly(&self, h: f64, speed: f64) -> Result<f64, InputError> {
        try_cp_max_of(&self.gas, &(self.at)(h), speed)
    }
}

impl EntryAir for Air {
    fn try_air(&self, h: f64) -> Result<AirState, InputError> {
        self.table.try_air(h)
    }

    fn try_cp_max(&self, h: f64, speed: f64) -> Result<f64, InputError> {
        self.table.try_cp_max(h, speed)
    }
}

/// Everything read once.
pub struct Stores {
    pub belly: BellyRange,
    fast: Value,
    axial: CoeffTable,
    pub belly_area: f64,
    pub diameter: f64,
}

/// Printed base pressure of an SRB with its skirt (W, Mach 2.74), report only.
pub const BASE_PRESSURE: f64 = 0.223;

/// One case of section 3, wind-tunnel ends and angles only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Angles {
    pub first: f64,
    pub belly: f64,
    /// Mach number below which the belly angle is flown.
    pub belly_below: f64,
}

/// The ten programmes of the angle of attack.
pub fn programmes() -> Vec<Angles> {
    let pairs = [(64.0, 5.0), (64.0, 1.2), (28.0, 5.0), (38.0, 5.0), (38.0, 1.2)];
    pairs.into_iter().flat_map(|(first, belly_below)| [62.5, 90.0].map(|belly| Angles { first, belly, belly_below })).collect()
}

impl Stores {
    pub fn load() -> Self {
        let d = json("reference/c107/belly/body/starship_range.json");
        let number = |r: &Value, i: usize| r[i].as_f64().unwrap();
        let rows = |k: &str| d["table"][k].as_array().unwrap().clone();
        let first = rows("below 2e5");
        let mut machs: Vec<f64> = first.iter().map(|r| number(r, 0)).collect();
        machs.dedup();
        let alphas: Vec<f64> = first.iter().map(|r| number(r, 1)).take_while({
            let mut last = f64::MIN;
            move |a| { let rising = *a > last; last = *a; rising }
        }).collect();
        let tables = ["below 2e5", "2e5 to 2e6", "above 2e6"].map(|k| rows(k).iter().map(|r| -> Row { std::array::from_fn(|i| number(r, i + 2)) }).collect());
        // the file gives its area in words: C_N on 63.6 m2, the 9 m circle
        assert!(d["units"].as_str().unwrap().starts_with("C_N on 63.6 m2"));
        let diameter = val(&yaml("vehicle.yaml"), "ship", "diameter");
        let caf = yaml("reference/aero/saturn_v_forebody_caf.yaml");
        let column = |k: &str| caf["rows"].as_sequence().unwrap().iter().map(|r| r[k].as_f64().unwrap()).collect::<Vec<_>>();
        Self {
            belly: BellyRange::try_new(machs, alphas, tables).unwrap(),
            fast: json("models/ship_body_newtonian.json"),
            axial: CoeffTable::new(vec![column("mach")], column("caf")),
            belly_area: std::f64::consts::PI * diameter * diameter / 4.0,
            diameter,
        }
    }

    /// C_N and C_A of part 2a at `alpha` [deg] for C_p,max = 1, at the chosen ends.
    pub fn fast(&self, alpha: f64, upper: [bool; 2]) -> [f64; 2] {
        let angles: Vec<f64> = self.fast["angle_deg"].as_array().unwrap().iter().map(|a| a.as_f64().unwrap()).collect();
        // calculated ÷ measured (ruling 53), from the file; on a border both rows
        let bands: Vec<_> = self.fast["model_error"]["rows"].as_array().unwrap().iter().filter(|r| r["from_deg"].as_f64().unwrap() <= alpha && alpha <= r["to_deg"].as_f64().unwrap()).collect();
        assert!(!bands.is_empty(), "{alpha} deg: no error of part 2a");
        std::array::from_fn(|k| {
            let values = self.fast[["CN", "CA"][k]]["value"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            let plain = CoeffTable::new(vec![angles.clone()], values).eval(&[alpha]).unwrap();
            let error = |row: &Value, end: usize| row[["CN", "CA"][k]][end].as_f64().unwrap();
            // the smallest ratio calculated ÷ measured gives the largest force
            let ratio = if upper[k] { bands.iter().map(|b| error(b, 0)).fold(f64::MAX, f64::min) } else { bands.iter().map(|b| error(b, 1)).fold(f64::MIN, f64::max) };
            plain / ratio
        })
    }

    /// Centre of pressure of part 2a [m above the engine end]: nearest and
    /// farthest, over the noses and the shift of ruling 53.
    pub fn fast_centre(&self, alpha: f64) -> [f64; 2] {
        let angles: Vec<f64> = self.fast["angle_deg"].as_array().unwrap().iter().map(|a| a.as_f64().unwrap()).collect();
        let length = self.fast["reference_length_m"].as_f64().unwrap();
        let read = |k: &str, nose: &str| CoeffTable::new(vec![angles.clone()], self.fast[k][nose].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()).eval(&[alpha]).unwrap();
        let mut out = [f64::INFINITY, f64::NEG_INFINITY];
        for row in self.fast["model_error"]["rows"].as_array().unwrap() {
            let n = |k: &str| row[k].as_f64().unwrap();
            if alpha < n("from_deg") || alpha > n("to_deg") {
                continue;
            }
            for nose in ["value", "highest_nose", "lowest_nose"] {
                for shift in row["centre_of_pressure"].as_array().unwrap() {
                    // calculated less measured, from the nose: the measured one lies higher by it
                    let c = (read("Cm", nose) / read("CN", nose) + shift.as_f64().unwrap()) * length;
                    out = [out[0].min(c), out[1].max(c)];
                }
            }
        }
        assert!(out[0] < out[1], "{alpha} deg: no error of the centre");
        out
    }

    /// The same tables for any angle and any place between the ends.
    pub fn ship_tables(&self) -> ShipTables {
        let angles: Vec<f64> = self.fast["angle_deg"].as_array().unwrap().iter().map(|a| a.as_f64().unwrap()).collect();
        let table = |k: &str| CoeffTable::new(vec![angles.clone()], self.fast[k]["value"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect());
        let bands = self.fast["model_error"]["rows"].as_array().unwrap().iter().map(|r| {
            let n = |k: &str| r[k].as_f64().unwrap();
            Band { from: n("from_deg"), to: n("to_deg"), ratio: ["CN", "CA"].map(|k| [0, 1].map(|i| r[k][i].as_f64().unwrap())) }
        });
        ShipTables {
            fast: [table("CN"), table("CA")],
            bands: bands.collect(),
            belly: self.belly.clone(),
            axial_at_zero: self.axial.clone(),
            areas: [self.fast["reference_area_m2"].as_f64().unwrap(), self.belly_area],
            diameter: self.diameter,
        }
    }

    pub fn body(&self, mass: f64, a: &Angles, upper: [bool; 2], base_pressure: f64) -> RangedBody {
        let attitude = |alpha: f64| Attitude { alpha, fast: self.fast(alpha, upper), slow: self.belly.try_slice(alpha).ok() };
        RangedBody {
            mass,
            diameter: self.diameter,
            areas: [self.fast["reference_area_m2"].as_f64().unwrap(), self.belly_area],
            attitudes: [attitude(a.first), attitude(a.belly)],
            belly_below: a.belly_below,
            upper,
            axial_at_zero: self.axial.clone(),
            base_pressure,
        }
    }
}
