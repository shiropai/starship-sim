//! Laminar-to-turbulent boundary-layer transition criteria (C108 part 1,
//! Duet D-13). Not wired into the entry simulation: that is C76.
//!
//! Source: S. A. Berry and T. J. Horvath, "Discrete Roughness Transition for
//! Hypersonic Flight Vehicles", AIAA-2007-0307, NASA Langley Research Center
//! (NTRS 20070005149), https://ntrs.nasa.gov/citations/20070005149, read
//! 2026-12-11 (PDF SHA-256 42293f7b873746b471b8edb1a0b2085a8e36fe868f843cd02e27c3625638ba0d).
//!
//! * p. 9: "The final correlations adopted in time for the first RTF mission,
//!   STS-114, were: For protuberances: Reθ/Me x k/δ = 27. For cavities:
//!   Reθ/Me x L/δ = 900 based on damage length, Reθ/Me x D/δ = 100 based on
//!   damage depth." Fig. 9 (p. 9) labels C = 27 the "2-Sigma Baseline" and
//!   C = 33 the "Original Baseline"; p. 15: the constant 27 captures "with
//!   over 95 % confidence" the Mach 6 tunnel and 7 flight onset cases, and
//!   "an actual best fit to the flight data provides a curve coefficient of
//!   approximately 33, a 20 % shift".
//! * p. 3: the NASP-era smooth-wall criterion "Reθ = 150 Me" for natural
//!   transition on axisymmetric bodies, which "actually varies from 150 to
//!   300"; the paper says it "has been shown not to be universally
//!   applicable". It is offered here only as a named option.
//!
//! The correlations were built with edge properties from the LATCH
//! engineering code (p. 9); Reθ and Me passed in must come from a method
//! consistent with that, which is the caller's responsibility (the paper's
//! own warning, p. 8: "the critical importance of using a consistent
//! computational method").

use crate::gnc::check::{positive, non_negative};
use crate::gnc::InputError;

/// Protuberance correlation constant, (Reθ/Me)(k/δ) at onset (p. 9).
pub const BH_PROTUBERANCE: f64 = 27.0;
/// Cavity correlation constant on damage length, (Reθ/Me)(L/δ) (p. 9).
pub const BH_CAVITY_LENGTH: f64 = 900.0;
/// Cavity correlation constant on damage depth, (Reθ/Me)(D/δ) (p. 9).
pub const BH_CAVITY_DEPTH: f64 = 100.0;
/// NASP-era smooth-wall criterion, Reθ/Me at onset (p. 3; range 150–300).
pub const NASP_SMOOTH_WALL: f64 = 150.0;

/// The disturbance a Berry–Horvath correlation is written for; selects the
/// published constant and says what the size ratio is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disturbance {
    /// Protruding element, size ratio k/δ (height over boundary-layer thickness).
    Protuberance,
    /// Cavity, size ratio L/δ (damage length).
    CavityLength,
    /// Cavity, size ratio D/δ (damage depth).
    CavityDepth,
}

impl Disturbance {
    /// The published onset constant for this disturbance (p. 9).
    pub fn constant(self) -> f64 {
        match self {
            Disturbance::Protuberance => BH_PROTUBERANCE,
            Disturbance::CavityLength => BH_CAVITY_LENGTH,
            Disturbance::CavityDepth => BH_CAVITY_DEPTH,
        }
    }
}

/// Transition parameter Reθ/Me for a momentum-thickness Reynolds number
/// `re_theta` (≥ 0) and boundary-layer-edge Mach number `mach_e` (> 0).
pub fn try_transition_parameter(re_theta: f64, mach_e: f64) -> Result<f64, InputError> {
    non_negative("re_theta", re_theta)?;
    positive("mach_e", mach_e)?;
    Ok(re_theta / mach_e)
}

/// Berry–Horvath correlation value (Reθ/Me)(size/δ) for a disturbance of
/// size ratio `size_over_delta` (> 0; k/δ, L/δ or D/δ).
pub fn try_roughness_parameter(re_theta: f64, mach_e: f64, size_over_delta: f64) -> Result<f64, InputError> {
    let p = try_transition_parameter(re_theta, mach_e)?;
    positive("size_over_delta", size_over_delta)?;
    Ok(p * size_over_delta)
}

/// True when the disturbance trips the boundary layer: the correlation value
/// reaches the constant `c` (> 0; normally `Disturbance::constant`).
pub fn try_roughness_onset(re_theta: f64, mach_e: f64, size_over_delta: f64, c: f64) -> Result<bool, InputError> {
    positive("c", c)?;
    Ok(try_roughness_parameter(re_theta, mach_e, size_over_delta)? >= c)
}

/// Momentum-thickness Reynolds number at which a disturbance of size ratio
/// `size_over_delta` trips the boundary layer: Reθ = c Me / (size/δ).
pub fn try_critical_re_theta(mach_e: f64, size_over_delta: f64, c: f64) -> Result<f64, InputError> {
    positive("mach_e", mach_e)?;
    positive("size_over_delta", size_over_delta)?;
    positive("c", c)?;
    let r = c * mach_e / size_over_delta;
    if r.is_finite() { Ok(r) } else { Err(InputError::NonFiniteResult("critical re_theta")) }
}

/// Smooth-wall onset: Reθ/Me reaches `c` (> 0; `NASP_SMOOTH_WALL` = 150 is
/// the paper's lower value, the paper gives 150–300).
pub fn try_smooth_wall_onset(re_theta: f64, mach_e: f64, c: f64) -> Result<bool, InputError> {
    positive("c", c)?;
    Ok(try_transition_parameter(re_theta, mach_e)? >= c)
}
