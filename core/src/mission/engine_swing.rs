//! C111, supervisor ruling 109 section 2c: what the swinging engines' own inertia
//! does to the vehicle ("tail wags dog"). Greensite, NASA CR-820, eqs. (103),
//! (106), (109); the vector form is `physics::structure::GimballedEngine`.
//!
//! Per engine and per rad/s² of deflection, on the vehicle: a force m ℓ across
//! the axis and a moment I_o + m ℓ² + m ℓ ℓ_c, both the way the thrust pushes
//! with a deflection of the same sign. With δ = δ₀ sin Ωt the force is
//! (T − m ℓ Ω²) δ, so it turns round above √(T / (m ℓ)) (SP-8036).
//!
//! The flight and the linear margins must both take their numbers from
//! `push` and `turn`: a linear engine moment is M_δ δ + n · turn · δ''.
//!
//! Left out: terms in δ'² and the cosine of the deflection (1.7 % at 10.5 deg);
//! what the motion of the vehicle does to the engines (Greensite's θ'' and
//! ẇ terms: the actuator is taken as stiff); the thrust on the centre of mass
//! that the engines move off the axis (about 0.1 % of the moment of the thrust).

use crate::check::{non_negative, InputError};

/// One engine as a rigid body hinged at its pivot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineSwing {
    /// Mass that swings [kg].
    pub mass: f64,
    /// Distance from the pivot down to its centre of mass [m]; 0 and no inertia:
    /// the engines swing without any reaction.
    pub distance: f64,
    /// Moment of inertia about its own centre of mass, across the axis [kg m²].
    pub inertia: f64,
}

impl EngineSwing {
    pub fn check(&self) -> Result<(), InputError> {
        non_negative("engine mass", self.mass)?;
        non_negative("engine distance", self.distance)?;
        non_negative("engine inertia", self.inertia)
    }

    /// Force across the axis per rad/s² of one engine [N s²/rad].
    pub fn push(&self) -> f64 {
        self.mass * self.distance
    }

    /// Moment about a centre of mass `arm` [m] above the pivot per rad/s² of one
    /// engine [N m s²/rad].
    pub fn turn(&self, arm: f64) -> f64 {
        self.inertia + self.push() * (self.distance + arm)
    }
}
