// Laminar heating of the nose stagnation point along one C50 flight, and the
// verdict of rulings 44 to 46. The rule is written out in
// C50_nose_stagnation.rs.

use starship_core::env::us1976::try_at_geometric;
use starship_core::thermo::attachment_line::{try_equilibrium_wall, AirProperties, EquilibriumAir};
use starship_core::thermo::nose_stagnation::try_stagnation_flux;
use starship_core::thermo::stagnation::ATM;

/// Peak heat fluxes [W/m²] in the order of `COLUMNS`.
pub type Peaks = [f64; 3];
pub const COLUMNS: [&str; 3] = ["lower", "lower_without_a_shape_family", "stagnation_point_upper_report_only"];
/// Range of Sutton–Graves, NASA TR R-376: enthalpy [J/kg] and pressure [Pa].
const ENTHALPIES: (f64, f64) = (2.3e6, 116.2e6);
const PRESSURES: (f64, f64) = (0.001 * ATM, 100.0 * ATM);
const COLDEST: f64 = 200.0;
const HOTTEST: f64 = 4000.0;
const CP: f64 = 1004.7;
const GAS_CONSTANT: f64 = 287.053;
const TOP: f64 = 86_000.0;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub height: f64,
    pub speed: f64,
    pub pressure: f64,
    pub enthalpy: f64,
    pub heat: Peaks,
    /// Wall temperature of each column [K].
    pub wall: Peaks,
    /// Inside the published range of the formula.
    pub in_range: bool,
}

/// `curvatures` are 1/R_eq [1/m] in the order of `COLUMNS`.
///
/// Outside the range of the formula the wall is taken at 200 K, which bounds
/// the formula's own value from above; such a state must not set a peak.
pub fn heating(air: &EquilibriumAir, curvatures: &Peaks, eps: f64, height: f64, rho: f64, speed: f64) -> State {
    let t_inf = try_at_geometric(height.min(TOP)).unwrap().temperature;
    let pressure = rho * GAS_CONSTANT * t_inf + rho * speed * speed;
    let enthalpy = CP * t_inf + 0.5 * speed * speed;
    let within = |x: f64, r: (f64, f64)| x >= r.0 && x <= r.1;
    let in_range = within(enthalpy, ENTHALPIES) && within(pressure, PRESSURES);
    let solved = curvatures.map(|k| {
        let flux = |t: f64| try_stagnation_flux(pressure, (k, k), enthalpy, air.enthalpy(t, pressure)?.min(enthalpy));
        if !in_range {
            return (flux(COLDEST).unwrap(), COLDEST);
        }
        let w = try_equilibrium_wall(eps, (COLDEST, HOTTEST), &flux).unwrap_or_else(|e| panic!("{height} m, {speed} m/s, {rho} kg/m³: {e:?}"));
        (w.flux, w.temperature)
    });
    State { height, speed, pressure, enthalpy, heat: solved.map(|s| s.0), wall: solved.map(|s| s.1), in_range }
}

pub fn larger(a: Peaks, b: &Peaks) -> Peaks {
    std::array::from_fn(|k| a[k].max(b[k]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Above,
    InBetween,
}

impl Class {
    pub fn text(self) -> &'static str {
        match self {
            Class::Above => "above",
            Class::InBetween => "in between",
        }
    }
}

#[path = "error_range.rs"]
mod error_range;
use error_range::is_above;

/// Above only when both lower edges are, in the undisturbed flight on both
/// bank sides. There is no "below" (ruling 46).
pub fn nose_class(undisturbed: &[Peaks; 2], limit: f64) -> Class {
    let above = |k: usize| undisturbed.iter().all(|p| is_above(p[k], limit));
    if above(0) && above(1) { Class::Above } else { Class::InBetween }
}

/// Nose and barrel together: above if either is.
pub fn combined(nose: Class, barrel_above: bool) -> Class {
    if nose == Class::Above || barrel_above { Class::Above } else { Class::InBetween }
}

pub const NOT_PASSED: &str = "not passed";
pub const UNDECIDED: &str = "the data cannot decide";

pub fn verdict(classes: &[Class]) -> &'static str {
    if !classes.is_empty() && classes.iter().all(|c| *c == Class::Above) { NOT_PASSED } else { UNDECIDED }
}
