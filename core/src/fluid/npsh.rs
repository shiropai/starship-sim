//! C109 part 1 (Duet D-113): available NPSH at a pump inlet and the
//! cavitation check against a required NPSH table.
//!
//! Available NPSH, NASA SP-125 (D. K. Huzel, D. H. Huang, "Design of Liquid
//! Propellant Rocket Engines", 1971, NTRS 19710019929), eq. (6-8), printed
//! p. 192 (PDF p. 201): (NPSH)a is "the difference between the propellant
//! inlet total pressure head and the propellant vapor pressure",
//!   (NPSH)a = p_t/ρ + Z − Δp_f/ρ − p_v/ρ   (heads, English units),
//! with p_t the tank pressure, Z the propellant height above the pump inlet
//! "corrected in flight for vehicle acceleration and gravity effects", Δp_f the
//! friction loss of the suction duct and p_v the vapor pressure; the dynamic
//! head at the inlet "is considered a part of the available NPSH and thus is
//! not subtracted from the tank pressure" (Sample Calculation 6-3 note,
//! printed p. 193). In SI with the head in metres of liquid at standard
//! gravity g₀ (pressure/ρ in lbf·ft/lbm equals feet at g₀):
//!   NPSH_a = (p_ullage + ρ a h − Δp_loss − p_v) / (ρ g₀),
//! a the axial acceleration that holds the liquid down. The static pressure at
//! the inlet is that total minus ½ρV², so it equals p_v when NPSH_a equals the
//! velocity head V²/(2g₀) (NASA TN D-7451, Gross 1973, printed p. 13: "The
//! pump inlet static pressure is equal to the vapor pressure at an NPSH equal
//! to the velocity head").
//!
//! The vapor pressure is an argument (it does not depend on D-114). Required
//! NPSH comes from tables the caller loads (C109 uses the J-2 LOX pump of
//! TN D-7451 as an analog, data/reference/c109/); a lookup outside a table's
//! flow-coefficient range or at another temperature is an error, never an
//! extrapolation. Raptor 3's required NPSH is not public: no number here.

use crate::check::{finite, positive, InputError};
use crate::env::constants::G0;

/// Feed state at one pump inlet (SI).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FeedState {
    /// Ullage (tank) pressure [Pa] (> 0).
    pub p_ullage: f64,
    /// Liquid density [kg/m³] (> 0).
    pub rho: f64,
    /// Axial acceleration holding the liquid towards the outlet [m/s²]
    /// (gravity on the pad, thrust/mass in flight; may be ≤ 0 in coast,
    /// then the column gives no head or pulls it away).
    pub accel: f64,
    /// Liquid height above the pump inlet along that axis [m] (≥ 0).
    pub height: f64,
    /// Suction-duct friction and valve loss [Pa] (≥ 0).
    pub dp_loss: f64,
    /// Vapor pressure at the liquid temperature [Pa] (≥ 0).
    pub p_vapor: f64,
    /// Flow speed at the pump inlet [m/s] (≥ 0).
    pub velocity: f64,
}

impl FeedState {
    /// Every field finite and inside its domain (see the field docs).
    pub fn check(&self) -> Result<(), InputError> {
        positive("p_ullage", self.p_ullage)?;
        positive("rho", self.rho)?;
        finite("accel", self.accel)?;
        for (n, v) in [("height", self.height), ("dp_loss", self.dp_loss), ("p_vapor", self.p_vapor), ("velocity", self.velocity)] {
            finite(n, v)?;
            if v < 0.0 {
                return Err(InputError::OutOfDomain(n));
            }
        }
        Ok(())
    }

    /// Total pressure at the pump inlet: p_ullage + ρ a h − Δp_loss [Pa].
    fn total_pressure(&self) -> f64 {
        self.p_ullage + self.rho * self.accel * self.height - self.dp_loss
    }
}

/// Available NPSP = inlet total pressure − vapor pressure [Pa].
pub fn try_npsp_available(s: &FeedState) -> Result<f64, InputError> {
    s.check()?;
    let v = s.total_pressure() - s.p_vapor;
    finite("npsp", v).map_err(|_| InputError::NonFiniteResult("npsp"))?;
    Ok(v)
}

/// Available NPSH [m of liquid at g₀] (SP-125 eq. 6-8 in SI).
pub fn try_npsh_available(s: &FeedState) -> Result<f64, InputError> {
    let v = try_npsp_available(s)? / (s.rho * G0);
    finite("npsh", v).map_err(|_| InputError::NonFiniteResult("npsh"))?;
    Ok(v)
}

/// Static pressure at the pump inlet: total pressure − ½ρV² [Pa].
pub fn try_inlet_static_pressure(s: &FeedState) -> Result<f64, InputError> {
    s.check()?;
    let v = s.total_pressure() - 0.5 * s.rho * s.velocity * s.velocity;
    finite("inlet static pressure", v).map_err(|_| InputError::NonFiniteResult("inlet static pressure"))?;
    Ok(v)
}

/// True when the inlet static pressure is at or below the vapor pressure
/// (the liquid boils at the inlet; TN D-7451: two-phase flow at the inlet
/// once NPSH has fallen to the velocity head).
pub fn try_inlet_boils(s: &FeedState) -> Result<bool, InputError> {
    Ok(try_inlet_static_pressure(s)? <= s.p_vapor)
}

/// Required NPSH of one pump at one liquid temperature, tabulated against the
/// flow coefficient Q/N (as TN D-7451 Table 2 gives it).
#[derive(Clone, Debug, PartialEq)]
pub struct RequiredNpsh {
    /// Liquid temperature the table holds for [K].
    pub temperature: f64,
    /// (flow coefficient Q/N [m³/rev], required NPSH [m]) in increasing Q/N.
    pub points: Vec<(f64, f64)>,
}

impl RequiredNpsh {
    /// Checked table: at least one point, finite, Q/N strictly increasing,
    /// required NPSH ≥ 0, temperature > 0.
    pub fn try_new(temperature: f64, points: Vec<(f64, f64)>) -> Result<Self, InputError> {
        positive("temperature", temperature)?;
        if points.is_empty() {
            return Err(InputError::OutOfDomain("required NPSH table: no points"));
        }
        for (i, &(q, h)) in points.iter().enumerate() {
            finite("flow coefficient", q)?;
            finite("required NPSH", h)?;
            if h < 0.0 {
                return Err(InputError::OutOfDomain("required NPSH < 0"));
            }
            if i > 0 && !(q > points[i - 1].0) {
                return Err(InputError::OutOfDomain("flow coefficients not increasing"));
            }
        }
        Ok(Self { temperature, points })
    }

    /// Required NPSH at flow coefficient `q` and temperature `t`: linear
    /// between table points; an error outside the table's range or at a
    /// temperature other than the table's (no extrapolation).
    pub fn try_at(&self, q: f64, t: f64) -> Result<f64, InputError> {
        finite("flow coefficient", q)?;
        finite("temperature", t)?;
        if t != self.temperature {
            return Err(InputError::OutOfDomain("temperature outside the required-NPSH data"));
        }
        let (q0, qn) = (self.points[0].0, self.points[self.points.len() - 1].0);
        if q < q0 || q > qn {
            return Err(InputError::OutOfDomain("flow coefficient outside the required-NPSH data"));
        }
        for w in self.points.windows(2) {
            let ((a, ha), (b, hb)) = (w[0], w[1]);
            if q >= a && q <= b {
                return Ok(ha + (hb - ha) * (q - a) / (b - a));
            }
        }
        Ok(self.points[0].1)
    }
}

/// Margin NPSH_a − NPSH_required [m]; negative means the pump cavitates
/// beyond the table's head-loss criterion (SP-125 eq. 6-9: (NPSH)a > (NPSH)c).
pub fn try_npsh_margin(s: &FeedState, required: &RequiredNpsh, q: f64, t: f64) -> Result<f64, InputError> {
    let m = try_npsh_available(s)? - required.try_at(q, t)?;
    finite("npsh margin", m).map_err(|_| InputError::NonFiniteResult("npsh margin"))?;
    Ok(m)
}
