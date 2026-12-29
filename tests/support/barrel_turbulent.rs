// Turbulent heating of the barrel along one C50 flight, and the verdict of
// rulings 42 and 43. The text of the rule is in C50_barrel_turbulent.rs.

use super::entry_c50::Ship;
use starship_core::env::us1976::try_at_geometric;
use starship_core::thermo::attachment_line::*;

/// Peak heat fluxes [W/m²] in the order of `COLUMNS`.
pub type Peaks = [f64; 14];
pub const COLUMNS: [&str; 14] = [
    "laminar",
    "smooth_wall_reference",
    "smooth_edge_reference",
    "disturbed_wall_reference",
    "disturbed_edge_reference",
    "all_turbulent_wall_reference",
    "all_turbulent_edge_reference",
    "cold_wall_laminar",
    "cold_wall_smooth_wall_reference",
    "cold_wall_smooth_edge_reference",
    "cold_wall_disturbed_wall_reference",
    "cold_wall_disturbed_edge_reference",
    "cold_wall_all_turbulent_wall_reference",
    "cold_wall_all_turbulent_edge_reference",
];
const ONSETS: [f64; 3] = [ONSET_SMOOTH, ONSET_DISTURBED, 0.0];
const REFERENCES: [Reference; 2] = [Reference::Wall, Reference::Edge];
/// Range searched for the wall temperature [K]; no solution in it is an error.
const WALLS: (f64, f64) = (200.0, 4000.0);
const COLD_WALL: f64 = 298.15;
/// Perfect air at rest, only for the free-stream enthalpy (< 1.4 % of the flow's).
const CP: f64 = 1004.7;
const GAS_CONSTANT: f64 = 287.053;
/// Top of the US1976 layers; above it the temperature there is used, which
/// matters only for the free-stream enthalpy.
const TOP: f64 = 86_000.0;

/// One flight state, all columns.
#[derive(Clone, Copy)]
pub struct State {
    pub height: f64,
    pub heat: Peaks,
    pub line: WindwardLine,
}

pub fn heating(air: &EquilibriumAir, ship: &Ship, eps: f64, height: f64, rho: f64, speed: f64) -> State {
    let t_inf = try_at_geometric(height.min(TOP)).unwrap().temperature;
    let p_inf = rho * GAS_CONSTANT * t_inf;
    let normal = speed * ship.sweep.cos();
    // Newtonian pressure on the windward line, TP-2914 eq. (39b).
    let stream = Stream { speed, sweep: ship.sweep, h_inf: CP * t_inf, p_inf, p_s: p_inf + rho * normal * normal, radius: ship.barrel_radius };
    let line = try_windward_line(air, &stream, rho, eps, WALLS).unwrap_or_else(|e| panic!("{height} m, {speed} m/s, {rho} kg/m³: {e:?}"));
    let cold_laminar = ship.barrel_heat(rho, speed);
    let mut heat = [0.0; 14];
    (heat[0], heat[7]) = (line.laminar.flux, cold_laminar);
    for (i, onset) in ONSETS.into_iter().enumerate() {
        for (j, reference) in REFERENCES.into_iter().enumerate() {
            let cold = try_turbulent_flux(air, &line.edge, COLD_WALL, reference).unwrap();
            heat[1 + 2 * i + j] = line.try_flux(onset, reference).unwrap();
            heat[8 + 2 * i + j] = if line.r_star >= onset { cold_laminar.max(cold) } else { cold_laminar };
        }
    }
    State { height, heat, line }
}

pub fn larger(a: Peaks, b: &Peaks) -> Peaks {
    std::array::from_fn(|k| a[k].max(b[k]))
}

/// Upper edge: disturbed onset, the larger reference state.
pub fn upper(p: &Peaks) -> f64 {
    p[3].max(p[4])
}
/// Lower edge: smooth onset, the smaller reference state.
pub fn lower(p: &Peaks) -> f64 {
    p[1].min(p[2])
}
#[path = "error_range.rs"]
mod error_range;
pub use error_range::{is_above, is_above_own_band, is_below, is_below_own_band};

/// One combination: the undisturbed flight on both bank sides, and the draws.
pub struct Judged {
    pub undisturbed: [Peaks; 2],
    pub draws: Vec<Peaks>,
}

impl Judged {
    pub fn upper_all_below(&self, limit: f64) -> bool {
        self.upper_all(|q| is_below(q, limit))
    }
    pub fn lower_undisturbed_above(&self, limit: f64) -> bool {
        self.lower_undisturbed(|q| is_above(q, limit))
    }
    /// The upper edge of every flight, undisturbed or drawn, satisfies `test`.
    pub fn upper_all(&self, test: impl Fn(f64) -> bool) -> bool {
        self.undisturbed.iter().chain(&self.draws).all(|p| test(upper(p)))
    }
    /// The lower edge of both undisturbed flights satisfies `test`.
    pub fn lower_undisturbed(&self, test: impl Fn(f64) -> bool) -> bool {
        self.undisturbed.iter().all(|p| test(lower(p)))
    }
}

pub const NOT_EXCEEDED: &str = "barrel not above the limit; UNVERIFIED: the turbulent formula is extrapolated";
pub const NOT_PASSED: &str = "barrel not passed";
pub const UNDECIDED: &str = "the data cannot decide";

pub fn verdict(all: &[Judged], limit: f64) -> &'static str {
    if all.iter().all(|c| c.upper_all_below(limit)) {
        NOT_EXCEEDED
    } else if all.iter().all(|c| c.lower_undisturbed_above(limit)) {
        NOT_PASSED
    } else {
        UNDECIDED
    }
}
