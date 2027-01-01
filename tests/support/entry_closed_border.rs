// Batch 5 of C136 flown again with the repaired border of the tables, for comparison only
// (ruling 153, section 5): the verdicts of batch 5 stay those of the program before.
#![allow(dead_code)]

use super::entry_c50::{val, windward_sweep, yaml};
use super::entry_closed_batch::{after_ruling_127, Listed};
use super::entry_closed_cases::{tallied, Case, ClosedWorld, Record};
use starship_core::gnc::closed::flight::{Measured, Seen, Watch};
use serde_json::{json, Value};
use starship_core::gnc::entry3d::ellipsoid_height;
use starship_core::gnc::entry_body::BACK_ABOVE;
use starship_core::gnc::entry_range::EntryAir;
use starship_core::thermo::stagnation::try_tauber_swept_cylinder;

/// The borders that a flight which met one is flown with, the usual one in the middle.
pub const BORDERS: [f64; 3] = [5.025, BACK_ABOVE, 5.10];
/// The flight of batch 6 that the program before the repair never ended.
const STUCK: (&str, usize) = ("new: no fix from 81.4 to 21.3 km", 192);

/// Every flight of batch 5 and the one that never ended.
pub fn flights(w: &ClosedWorld) -> Vec<Listed> {
    let [judged, reported] = after_ruling_127(w);
    let stuck = reported.into_iter().filter(|x| (x.0.as_str(), x.1.number) == STUCK);
    judged.into_iter().chain(stuck).collect()
}

/// A record, and the largest heat flux [W/m²] on the windward line of the barrel (TP-2914,
/// as for C50) at the real angle of attack.
struct Heated<'a> {
    record: Record<'a>,
    air: &'a dyn EntryAir,
    radius: f64,
    wall: f64,
    most: f64,
}

impl Watch for Heated<'_> {
    fn measured(&mut self, m: &Measured) {
        self.record.measured(m);
    }
    fn seen(&mut self, s: &Seen) {
        self.record.seen(s);
        let density = self.air.try_air(ellipsoid_height(&s.state.r)).unwrap().density;
        let sweep = windward_sweep(s.angles.alpha.angle + s.error.alpha);
        let heat = try_tauber_swept_cylinder(density, s.state.v.norm(), self.radius, sweep, 0.0, self.wall).unwrap();
        self.most = self.most.max(heat);
    }
}

/// Where a flight with this border ends, and its largest heat flux and acceleration.
pub fn ends(w: &ClosedWorld, c: &Case, back_above: f64) -> Value {
    let c = &Case { back_above, ..c.clone() };
    let d = yaml("entry.yaml");
    let of = |k: &str| val(&d, "vehicle", k);
    let mut seen = Heated { record: Record::new(w, c), air: &w.entries.truth, radius: 0.5 * of("model_diameter"), wall: of("wall_enthalpy"), most: 0.0 };
    match w.try_fly(c, &mut seen) {
        Ok(a) => {
            let (end, along) = (w.arrival(&a), seen.record.json());
            json!({
                "back_above": back_above, "end_position_m": end["end_position_m"], "distance_m": end["distance_m"], "allowed_m": end["allowed_m"],
                "peak_barrel_heat_flux_W_m2": seen.most, "peak_aerodynamic_acceleration_m_s2": along["peak_aerodynamic_acceleration_m_s2"],
            })
        }
        Err(e) => json!({ "back_above": back_above, "error": format!("{e:?}") }),
    }
}

/// The row of batch 5, and what the border met: how often the table below was in use at
/// Mach 5 or more, in the flight or in a prediction, and the most parts of a step. Only
/// where it was, the flight with every one of `BORDERS`.
pub fn row(w: &ClosedWorld, c: &Case) -> Value {
    let (mut row, tally) = tallied(|| w.row_judged(c));
    let (met, parts) = (tally.risen(), tally.most_parts());
    let others = if met == 0 { Value::Null } else { BORDERS.iter().map(|b| ends(w, c, *b)).collect() };
    row["border"] = json!({ "below_at_mach_5_or_more": met, "most_parts_of_a_step": parts, "other_borders": others });
    row
}
