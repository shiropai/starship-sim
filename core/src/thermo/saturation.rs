//! C134 part 1 (Duet D-114): saturation properties from ancillary equations:
//! vapor pressure, saturated liquid and vapor densities, and the latent heat
//! from the Clausius–Clapeyron equation with the real volume change.
//!
//! Equation forms (θ = 1 − T/T_c), as published with the NIST reference
//! equations of state (Setzmann & Wagner 1991 for methane, eqs. 3.2, 3.4,
//! 3.5; Stewart, Jacobsen & Wagner 1991 for oxygen, eqs. 7, 8, 10):
//!   vapor pressure      ln(p_s/p_c) = (T_c/T) Σ n_i θ^{e_i}
//!   density, log form   ln(ρ/ρ_c)   = Σ n_i θ^{e_i}
//!   density, 1+ form    ρ/ρ_c       = 1 + Σ n_i θ^{e_i}
//! Latent heat (Clapeyron, exact for a pure substance):
//!   L = T (1/ρ'' − 1/ρ') dp_s/dT,
//! with dp_s/dT from the analytic derivative of the vapor-pressure equation,
//! not from the ideal-gas approximation v'' ≈ RT/p.
//!
//! Coefficients are inputs: the caller reads them from
//! data/reference/c134/saturation/ancillary.yaml. A temperature outside
//! [T_min, T_c) is an error.

use crate::check::{finite, positive, InputError};
use crate::math::{exp, ln, pow};

/// One term n θ^e.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    pub n: f64,
    pub e: f64,
}

/// Form of a density equation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DensityForm {
    /// ln(ρ/ρ_c) = Σ n θ^e.
    Log,
    /// ρ/ρ_c = 1 + Σ n θ^e.
    OnePlus,
}

/// Ancillary equations of one fluid.
#[derive(Clone, Debug, PartialEq)]
pub struct Ancillary {
    /// Critical temperature [K].
    pub tc: f64,
    /// Critical pressure [Pa].
    pub pc: f64,
    /// Critical density [kg/m³].
    pub rhoc: f64,
    /// Lowest temperature of validity (the triple point) [K].
    pub t_min: f64,
    pub vapor_pressure: Vec<Term>,
    pub liquid: (DensityForm, Vec<Term>),
    pub vapor: (DensityForm, Vec<Term>),
}

fn check_terms(name: &'static str, t: &[Term]) -> Result<(), InputError> {
    if t.is_empty() {
        return Err(InputError::OutOfDomain(name));
    }
    for x in t {
        finite(name, x.n)?;
        positive(name, x.e)?;
    }
    Ok(())
}

/// Σ n θ^e and its θ-derivative Σ n e θ^(e−1).
fn sum(t: &[Term], th: f64) -> (f64, f64) {
    t.iter().fold((0.0, 0.0), |(s, d), x| (s + x.n * pow(th, x.e), d + x.n * x.e * pow(th, x.e - 1.0)))
}

impl Ancillary {
    /// Checked set: positive constants, T_min < T_c, finite coefficients and
    /// positive exponents.
    pub fn try_new(tc: f64, pc: f64, rhoc: f64, t_min: f64, vapor_pressure: Vec<Term>, liquid: (DensityForm, Vec<Term>), vapor: (DensityForm, Vec<Term>)) -> Result<Self, InputError> {
        for (n, v) in [("tc", tc), ("pc", pc), ("rhoc", rhoc), ("t_min", t_min)] {
            positive(n, v)?;
        }
        if !(t_min < tc) {
            return Err(InputError::OutOfDomain("t_min must be below tc"));
        }
        check_terms("vapor pressure terms", &vapor_pressure)?;
        check_terms("liquid density terms", &liquid.1)?;
        check_terms("vapor density terms", &vapor.1)?;
        Ok(Self { tc, pc, rhoc, t_min, vapor_pressure, liquid, vapor })
    }

    fn theta(&self, t: f64) -> Result<f64, InputError> {
        finite("temperature", t)?;
        if !(t >= self.t_min && t < self.tc) {
            return Err(InputError::OutOfDomain("temperature outside [t_min, tc)"));
        }
        Ok(1.0 - t / self.tc)
    }

    /// Vapor pressure p_s(T) [Pa].
    pub fn try_pressure(&self, t: f64) -> Result<f64, InputError> {
        let th = self.theta(t)?;
        let p = self.pc * exp(self.tc / t * sum(&self.vapor_pressure, th).0);
        finite("vapor pressure", p).map_err(|_| InputError::NonFiniteResult("vapor pressure"))?;
        Ok(p)
    }

    /// dp_s/dT [Pa/K], analytic: with f = (T_c/T) S(θ), θ = 1 − T/T_c,
    /// df/dT = −(T_c/T²) S − (1/T) S′(θ), and dp/dT = p df/dT.
    pub fn try_dpdt(&self, t: f64) -> Result<f64, InputError> {
        let th = self.theta(t)?;
        let (s, ds) = sum(&self.vapor_pressure, th);
        let p = self.pc * exp(self.tc / t * s);
        let d = p * (-self.tc / (t * t) * s - ds / t);
        finite("dp/dT", d).map_err(|_| InputError::NonFiniteResult("dp/dT"))?;
        Ok(d)
    }

    fn density(&self, eq: &(DensityForm, Vec<Term>), t: f64) -> Result<f64, InputError> {
        let th = self.theta(t)?;
        let s = sum(&eq.1, th).0;
        let r = match eq.0 {
            DensityForm::Log => self.rhoc * exp(s),
            DensityForm::OnePlus => self.rhoc * (1.0 + s),
        };
        finite("density", r).map_err(|_| InputError::NonFiniteResult("density"))?;
        positive("density", r)?;
        Ok(r)
    }

    /// Saturated liquid density ρ'(T) [kg/m³].
    pub fn try_liquid_density(&self, t: f64) -> Result<f64, InputError> {
        self.density(&self.liquid, t)
    }

    /// Saturated vapor density ρ''(T) [kg/m³].
    pub fn try_vapor_density(&self, t: f64) -> Result<f64, InputError> {
        self.density(&self.vapor, t)
    }

    /// Latent heat L = T (1/ρ'' − 1/ρ') dp_s/dT [J/kg] (Clapeyron with the
    /// real specific volumes).
    pub fn try_latent_heat(&self, t: f64) -> Result<f64, InputError> {
        let dv = 1.0 / self.try_vapor_density(t)? - 1.0 / self.try_liquid_density(t)?;
        if !(dv > 0.0) {
            return Err(InputError::NonFiniteResult("vapor not less dense than liquid"));
        }
        let l = t * dv * self.try_dpdt(t)?;
        finite("latent heat", l).map_err(|_| InputError::NonFiniteResult("latent heat"))?;
        Ok(l)
    }

    /// Saturation temperature at pressure `p` [K], by bisection on
    /// ln p_s(T) over [T_min, T_c); error outside [p_s(T_min), p_c).
    pub fn try_temperature(&self, p: f64) -> Result<f64, InputError> {
        positive("pressure", p)?;
        let p_lo = self.try_pressure(self.t_min)?;
        if !(p >= p_lo && p < self.pc) {
            return Err(InputError::OutOfDomain("pressure outside the saturation range"));
        }
        let target = ln(p);
        let (mut lo, mut hi) = (self.t_min, self.tc);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if mid <= lo || mid >= hi {
                break;
            }
            if ln(self.try_pressure(mid)?) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok(0.5 * (lo + hi))
    }
}
