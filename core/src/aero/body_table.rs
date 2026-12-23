//! Stored Newtonian coefficients of the Ship's body without flaps (C107 part
//! 2a; supervisor rulings 49 and 53; docs/findings/C107_body_table.md).
//!
//! The body is one of revolution, so one axis is enough: the angle between the
//! flow and the body axis. Angle of attack and sideslip only turn the plane in
//! which the normal force acts. Values are for Cp_max = 1; the caller
//! multiplies by Cp_max of the flight state. Outside the table is an error.
//!
//! Axes: +x along the body from the nose to the base, the flow has v̂·x̂ ≥ 0.

use super::table::CoeffTable;
use crate::check::{finite_all, finite_result, non_negative, nonzero, positive, InputError};
use crate::math::atan2;
use crate::thermo::attachment_line::AirProperties;
use nalgebra::Vector3;

/// CA along +x, CN along the lateral flow direction, Cm nose away from the
/// flow about the fixed station of the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients {
    pub ca: f64,
    pub cn: f64,
    pub cm: f64,
}

pub struct BodyTable {
    columns: [CoeffTable; 3],
    area: f64,
    length: f64,
}

impl BodyTable {
    /// `angles` [rad] must rise; `area` [m²] and `length` [m] are the reference
    /// values of the coefficients.
    pub fn try_new(angles: &[f64], rows: &[Coefficients], area: f64, length: f64) -> Result<Self, InputError> {
        positive("reference area", area)?;
        positive("reference length", length)?;
        finite_all("table angle", angles)?;
        finite_all("table value", rows.iter().flat_map(|r| [&r.ca, &r.cn, &r.cm]))?;
        if angles.len() < 2 || angles.len() != rows.len() || angles.windows(2).any(|w| w[1] <= w[0]) {
            return Err(InputError::OutOfDomain("table angle"));
        }
        let column = |f: fn(&Coefficients) -> f64| CoeffTable::new(vec![angles.to_vec()], rows.iter().map(f).collect());
        Ok(Self { columns: [column(|r| r.ca), column(|r| r.cn), column(|r| r.cm)], area, length })
    }

    /// Coefficients at the angle [rad] between flow and body axis.
    pub fn try_at(&self, angle: f64) -> Result<Coefficients, InputError> {
        finite_all("flow angle", [&angle])?;
        let [ca, cn, cm] = self.columns.each_ref().map(|t| t.eval(&[angle]).ok_or(InputError::OutOfDomain("flow angle")));
        Ok(Coefficients { ca: ca?, cn: cn?, cm: cm? })
    }

    /// Force / (q Cp_max) [m²] and moment / (q Cp_max) [m³] about the fixed
    /// station for any flow direction `v` (not necessarily of unit length).
    pub fn try_loads(&self, v: &Vector3<f64>) -> Result<(Vector3<f64>, Vector3<f64>), InputError> {
        nonzero("flow direction", v)?;
        let across = Vector3::new(0.0, v.y, v.z);
        let c = self.try_at(atan2(across.norm(), v.x))?;
        // straight along the axis there is no lateral direction and CN = Cm = 0
        let e = if across.norm() > 0.0 { across.normalize() } else { across };
        let force = Vector3::new(c.ca, 0.0, 0.0) + c.cn * e;
        Ok((force * self.area, e.cross(&Vector3::x()) * (c.cm * self.area * self.length)))
    }
}

const SHOCK_STEPS: usize = 100;
const SHOCK_TOLERANCE: f64 = 1e-12;

/// Cp at the stagnation point behind a normal shock in real gas. `enthalpy`
/// [J/kg], `density` and `pressure` belong to the free stream.
///
/// Mass, momentum and energy across the shock give ε = ρ∞/ρ₂; from there to
/// rest the density is held constant, so Cp_max = 2(1 − ε) + ε = 2 − ε
/// 【推導】. The density rise left out is worth ε M₂²/4 (γ = 1.4: 0.3 %).
pub fn try_real_gas_cp_max(air: &dyn AirProperties, density: f64, pressure: f64, enthalpy: f64, speed: f64) -> Result<f64, InputError> {
    positive("density", density)?;
    positive("pressure", pressure)?;
    non_negative("enthalpy", enthalpy)?;
    positive("speed", speed)?;
    let mut ratio = 0.5;
    for _ in 0..SHOCK_STEPS {
        let p = pressure + density * speed * speed * (1.0 - ratio);
        let h = enthalpy + 0.5 * speed * speed * (1.0 - ratio * ratio);
        let next = density / air.density(air.temperature(h, p)?, p)?;
        finite_result("shock density ratio", [&next])?;
        if next >= 1.0 {
            return Err(InputError::OutOfDomain("speed"));
        }
        if (next - ratio).abs() < SHOCK_TOLERANCE {
            return Ok(2.0 - next);
        }
        ratio = next;
    }
    Err(InputError::NonFiniteResult("shock density ratio"))
}
