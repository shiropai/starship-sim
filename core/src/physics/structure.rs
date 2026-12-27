//! C106 (D-27): structure-side terms for the variable-mass 6DOF body.
//!
//! - [`try_composite`]: mass, mass centre and central inertia of a vehicle made
//!   of parts whose masses and positions change (tanks draining), with exact
//!   time derivatives, including the moving mass centre (parallel-axis theorem
//!   differentiated term by term). The result feeds
//!   [`crate::physics::rigid_body::VaryingInertia`] (−İω term).
//! - [`GimballedEngine`]: reaction of a gimballed engine's own inertia on the
//!   vehicle when the engine is swung ("tail-wags-dog").
//! - [`BendingMode`]: one free-free bending mode in generalized coordinates and
//!   the rigid-plus-elastic angle a body-mounted sensor sees.
//! - [`pogo_report`]: pogo is not modelled; it only reports why.
//!
//! No Starship V3 modal, engine-inertia or pogo value is public (record
//! `starship_v3_structural_dynamics` in data/reference/c106/sources.yaml is
//! unverified with no number). Every vehicle number here is an argument;
//! C106 tests use the Saturn V AS-503 and Saturn IB records of
//! data/reference/c106/ as analogs. Not wired into `Sim::step` (C138).

use nalgebra::{Matrix3, Vector3};

use crate::check::InputError;

fn finite(name: &'static str, xs: &[f64]) -> Result<(), InputError> {
    if xs.iter().fold(true, |a, x| a & x.is_finite()) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

fn finite_result(name: &'static str, xs: &[f64]) -> Result<(), InputError> {
    if xs.iter().fold(true, |a, x| a & x.is_finite()) { Ok(()) } else { Err(InputError::NonFiniteResult(name)) }
}

fn v3(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

// ---------------------------------------------------------------------------
// Time-varying mass centre and inertia.

/// One part of a vehicle (a tank's propellant, a dry structure) at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassPart {
    /// Mass [kg] (≥ 0; an empty tank has 0).
    pub m: f64,
    /// Mass rate [kg/s] (negative while draining).
    pub mdot: f64,
    /// Mass centre of the part, body axes, from any fixed body point [m].
    pub cm: Vector3<f64>,
    /// Rate of `cm` in the body frame [m/s] (e.g. a liquid surface going down).
    pub cm_dot: Vector3<f64>,
    /// Inertia of the part about its own mass centre, body axes [kg·m²].
    pub inertia: Matrix3<f64>,
    /// Rate of `inertia` in the body frame [kg·m²/s].
    pub inertia_dot: Matrix3<f64>,
}

/// Whole-vehicle mass properties and their rates (body frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompositeMass {
    pub m: f64,
    pub mdot: f64,
    /// Mass centre, same origin as the parts' `cm` [m].
    pub cm: Vector3<f64>,
    /// Rate of the mass centre in the body frame [m/s].
    pub cm_dot: Vector3<f64>,
    /// Inertia about the instantaneous mass centre [kg·m²].
    pub inertia: Matrix3<f64>,
    /// Body-frame rate of `inertia` (ᴮdI/dt of Eke eq. 4.1) [kg·m²/s].
    pub inertia_dot: Matrix3<f64>,
}

/// |d|² E − d dᵀ: inertia of a unit point mass at offset d (parallel-axis term).
fn shift(d: &Vector3<f64>) -> Matrix3<f64> {
    Matrix3::identity() * d.norm_squared() - d * d.transpose()
}

/// Mass properties of the parts taken together (C106).
///
/// m = Σ mᵢ, c = Σ mᵢ cᵢ / m, ċ = (Σ ṁᵢ cᵢ + mᵢ ċᵢ − ṁ c) / m,
/// I = Σ [Iᵢ + mᵢ S(dᵢ)], dᵢ = cᵢ − c, S(d) = |d|² E − d dᵀ (parallel axis),
/// İ = Σ [İᵢ + ṁᵢ S(dᵢ) + mᵢ (2 dᵢ·ḋᵢ E − ḋᵢ dᵢᵀ − dᵢ ḋᵢᵀ)], ḋᵢ = ċᵢ − ċ.
/// Total mass must be > 0; every part mass ≥ 0.
pub fn try_composite(parts: &[MassPart]) -> Result<CompositeMass, InputError> {
    if parts.is_empty() {
        return Err(InputError::OutOfDomain("parts: empty"));
    }
    let (mut m, mut mdot) = (0.0, 0.0);
    let (mut mc, mut mc_dot) = (Vector3::zeros(), Vector3::zeros());
    for p in parts {
        finite("part", &[p.m, p.mdot])?;
        finite("part.cm", &v3(&p.cm))?;
        finite("part.cm_dot", &v3(&p.cm_dot))?;
        finite("part.inertia", p.inertia.as_slice())?;
        finite("part.inertia_dot", p.inertia_dot.as_slice())?;
        if !(p.m >= 0.0) {
            return Err(InputError::OutOfDomain("part.m < 0"));
        }
        m += p.m;
        mdot += p.mdot;
        mc += p.cm * p.m;
        mc_dot += p.cm * p.mdot + p.cm_dot * p.m;
    }
    if !(m > 0.0) {
        return Err(InputError::OutOfDomain("total mass ≤ 0"));
    }
    let cm = mc / m;
    let cm_dot = (mc_dot - cm * mdot) / m;
    let e = Matrix3::identity();
    let (mut inertia, mut inertia_dot) = (Matrix3::zeros(), Matrix3::zeros());
    for p in parts {
        let d = p.cm - cm;
        let dd = p.cm_dot - cm_dot;
        inertia += p.inertia + shift(&d) * p.m;
        let ds = e * (2.0 * d.dot(&dd)) - dd * d.transpose() - d * dd.transpose();
        inertia_dot += p.inertia_dot + shift(&d) * p.mdot + ds * p.m;
    }
    let out = CompositeMass { m, mdot, cm, cm_dot, inertia, inertia_dot };
    finite_result("composite", &[out.m, out.mdot])?;
    finite_result("composite.cm", &[cm.x, cm.y, cm.z, cm_dot.x, cm_dot.y, cm_dot.z])?;
    finite_result("composite.inertia", inertia.as_slice())?;
    finite_result("composite.inertia_dot", inertia_dot.as_slice())?;
    Ok(out)
}

// ---------------------------------------------------------------------------
// Gimballed-engine inertia (TVC "tail-wags-dog").
//
// Source: A. L. Greensite, "Analysis and Design of Space Vehicle Flight
// Control Systems, Vol. I: Short Period Dynamics", NASA CR-820 (General
// Dynamics Convair GD/C-DDE65-055), 1967, NTRS 19670020656, §3.3.4,
// eqs. (102)-(109), printed pp. 28-30: the engine inertia force on the vehicle
// has the gimbal-acceleration term M_R ℓ_R δ̈ (eq. 103) and the torque about
// the vehicle c.g. has (I_R + M_R ℓ_R ℓ_c) δ̈ (eqs. 106, 109), I_R being the
// engine inertia about the swivel point = I_o + M_R ℓ_R² (symbol list p. vii),
// ℓ_R the engine c.g. to swivel distance, ℓ_c the vehicle c.g. to swivel
// distance. Below we write the same rigid-body reaction in vector form for an
// engine of any orientation; C106 checks that its in-plane coefficient is
// Greensite's. NASA SP-8036 (1970, NTRS 19700030458) p. 15 describes the
// phase reversal of the lateral force above the "tail-wags-dog" frequency.
// The vehicle-motion coupling terms of eqs. (106)/(109) (θ̈, ẇ, bending q̈)
// are not here: they need the vehicle state and belong to the integration
// (C138), and the engine mass is already part of the vehicle mass properties.

/// A gimballed engine as a rigid body hinged at its gimbal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GimballedEngine {
    /// Engine mass M_R [kg] (≥ 0).
    pub mass: f64,
    /// Engine inertia about its own c.g. (I_o), body axes [kg·m²].
    pub inertia_cg: Matrix3<f64>,
    /// Gimbal point relative to the vehicle mass centre, body axes [m].
    pub gimbal: Vector3<f64>,
    /// Engine c.g. relative to the gimbal point, body axes [m] (|·| = ℓ_R).
    pub gimbal_to_cg: Vector3<f64>,
}

impl GimballedEngine {
    fn check(&self, delta_ddot: &Vector3<f64>) -> Result<(), InputError> {
        finite("engine.mass", &[self.mass])?;
        finite("engine.inertia_cg", self.inertia_cg.as_slice())?;
        finite("engine.gimbal", &v3(&self.gimbal))?;
        finite("engine.gimbal_to_cg", &v3(&self.gimbal_to_cg))?;
        finite("delta_ddot", &v3(delta_ddot))?;
        if !(self.mass >= 0.0) {
            return Err(InputError::OutOfDomain("engine.mass < 0"));
        }
        Ok(())
    }

    /// Force on the vehicle from the engine's own inertia when it is swung
    /// with angular acceleration `delta_ddot` relative to the vehicle (body
    /// axes): −M_R (δ̈ × ρ), ρ = gimbal → engine c.g. (Greensite eq. 103 term
    /// M_R ℓ_R δ̈). Small gimbal rates: the δ̇² centripetal term is left out.
    pub fn try_reaction_force(&self, delta_ddot: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
        self.check(delta_ddot)?;
        let f = -(delta_ddot.cross(&self.gimbal_to_cg)) * self.mass;
        finite_result("reaction_force", &v3(&f))?;
        Ok(f)
    }

    /// Torque about the vehicle mass centre from swinging the engine:
    /// −[I_o δ̈ + M_R r_e × (δ̈ × ρ)], r_e = gimbal + ρ. In the plane of
    /// swing its magnitude is (I_o + M_R ℓ_R² + M_R ℓ_R ℓ_c) δ̈ =
    /// (I_R + M_R ℓ_R ℓ_c) δ̈ (Greensite eqs. 106, 109).
    pub fn try_reaction_torque(&self, delta_ddot: &Vector3<f64>) -> Result<Vector3<f64>, InputError> {
        self.check(delta_ddot)?;
        let r_e = self.gimbal + self.gimbal_to_cg;
        let t = -(self.inertia_cg * delta_ddot + r_e.cross(&delta_ddot.cross(&self.gimbal_to_cg)) * self.mass);
        finite_result("reaction_torque", &v3(&t))?;
        Ok(t)
    }
}

/// Swing frequency above which the engine inertia force outweighs the thrust's
/// lateral component (SP-8036 p. 15): for δ = δ₀ sin Ωt the lateral force is
/// (T − M_R ℓ_R Ω²) δ, zero at Ω = √(T / (M_R ℓ_R)) [rad/s]. 【推導】 from
/// Greensite eq. (103) (inertia term M_R ℓ_R δ̈) and the thrust component T δ.
pub fn try_tail_wags_dog_frequency(thrust: f64, engine_mass: f64, cg_to_gimbal: f64) -> Result<f64, InputError> {
    finite("tail_wags_dog", &[thrust, engine_mass, cg_to_gimbal])?;
    if !(thrust > 0.0) || !(engine_mass > 0.0) || !(cg_to_gimbal > 0.0) {
        return Err(InputError::OutOfDomain("tail_wags_dog: thrust, mass and arm must be > 0"));
    }
    let w = (thrust / (engine_mass * cg_to_gimbal)).sqrt();
    finite_result("tail_wags_dog", &[w])?;
    Ok(w)
}

// ---------------------------------------------------------------------------
// First bending mode.
//
// Source: Greensite, NASA CR-820 (above), §3.2, eqs. (58)-(61), printed p. 14:
// ξ(ℓ,t) = Σ q⁽ⁱ⁾(t) φ⁽ⁱ⁾(ℓ); q̈ + 2ζωq̇ + ω²q = Q/M; Q = ∫ f φ dℓ;
// M = ∫ m φ² dℓ; and §3.4 eqs. (147), (150), printed p. 39: a rate or
// position gyro at station ℓ_G sees θ + Σ σ⁽ⁱ⁾(ℓ_G) q⁽ⁱ⁾ (σ = negative slope
// of the mode shape, symbol list). Modal gain = deflection at the gimbal ×
// slope at the gyro / generalized mass (NASA SP-8036 printed p. 32, its ref. 1 appendix B
// eq. B-7). Frequency, damping, mode shape and generalized mass of Starship
// are not public: they are arguments (C106 uses Saturn V AS-503 and the
// SP-8055 / Saturn IB damping as analogs).

/// One bending mode with fixed frequency, damping and generalized mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BendingMode {
    /// Natural frequency ω [rad/s] (> 0).
    pub omega: f64,
    /// Damping ratio ζ (≥ 0).
    pub zeta: f64,
    /// Generalized mass M = ∫ m φ² dℓ [kg] (> 0) for the chosen normalisation of φ.
    pub gen_mass: f64,
}

impl BendingMode {
    /// Checked mode.
    pub fn try_new(omega: f64, zeta: f64, gen_mass: f64) -> Result<Self, InputError> {
        finite("bending_mode", &[omega, zeta, gen_mass])?;
        if !(omega > 0.0) || !(zeta >= 0.0) || !(gen_mass > 0.0) {
            return Err(InputError::OutOfDomain("bending_mode: ω > 0, ζ ≥ 0, M > 0"));
        }
        Ok(Self { omega, zeta, gen_mass })
    }

    /// q̈ = Q/M − 2ζω q̇ − ω² q (Greensite eq. 59).
    pub fn try_accel(&self, q: f64, qdot: f64, gen_force: f64) -> Result<f64, InputError> {
        finite("bending_state", &[q, qdot, gen_force])?;
        let a = gen_force / self.gen_mass - 2.0 * self.zeta * self.omega * qdot - self.omega * self.omega * q;
        finite_result("bending_accel", &[a])?;
        Ok(a)
    }
}

/// Generalized force of point loads, Q = Σ Fₖ φ(ℓₖ) (Greensite eq. 60 with
/// f a sum of point forces): pairs of (force normal to the axis [N], mode
/// deflection at its station).
pub fn try_generalized_force(loads: &[(f64, f64)]) -> Result<f64, InputError> {
    let mut q = 0.0;
    for &(f, phi) in loads {
        finite("generalized_force", &[f, phi])?;
        q += f * phi;
    }
    finite_result("generalized_force", &[q])?;
    Ok(q)
}

/// Angle a body-mounted gyro sees: θ + σ(ℓ_G) q (Greensite eqs. 147, 150);
/// pass rates (θ̇, q̇) for a rate gyro's input.
pub fn try_sensed_angle(rigid: f64, sigma_at_sensor: f64, q: f64) -> Result<f64, InputError> {
    finite("sensed_angle", &[rigid, sigma_at_sensor, q])?;
    let a = rigid + sigma_at_sensor * q;
    finite_result("sensed_angle", &[a])?;
    Ok(a)
}

/// Modal gain φ(ℓ_gimbal) σ(ℓ_gyro) / M (SP-8036 printed p. 32).
pub fn try_modal_gain(phi_gimbal: f64, sigma_gyro: f64, gen_mass: f64) -> Result<f64, InputError> {
    finite("modal_gain", &[phi_gimbal, sigma_gyro, gen_mass])?;
    if !(gen_mass > 0.0) {
        return Err(InputError::OutOfDomain("modal_gain: M > 0"));
    }
    let g = phi_gimbal * sigma_gyro / gen_mass;
    finite_result("modal_gain", &[g])?;
    Ok(g)
}

// ---------------------------------------------------------------------------
// Pogo: report only (Duet.md D-27: 「POGO（沒有數據只報告）」).

/// Why pogo is not modelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PogoReport {
    /// Always false: there is no model and no number.
    pub modelled: bool,
    /// One sentence on why.
    pub reason: &'static str,
    /// What a model would need, none of it public for Starship V3 / Raptor 3.
    pub missing: &'static [&'static str],
    /// Where the analog record and the search log are.
    pub record: &'static str,
}

/// Pogo status (C106): not modelled, with the missing inputs.
pub fn pogo_report() -> PogoReport {
    PogoReport {
        modelled: false,
        reason: "NASA SP-8055 (1970, printed p. 5) builds a pogo model from the vehicle's longitudinal modes, the feed-line propellant modes with pump cavitation, and the engine frequency response, and says structural damping and pump-cavitation compliance come only from tests; none of these is public for Starship V3 or Raptor 3, so no model is built.",
        missing: &[
            "longitudinal structural modes (frequency, damping, shape at the engines and tanks) over the burn",
            "oscillation modes of the propellant column in the LOX and CH4 feed lines, including pump-induced cavitation",
            "frequency response of the engine (pump discharge system and combustion chamber) of Raptor 3",
            "pump-cavitation compliance and pump dynamic gain from pump-flow tests",
        ],
        record: "data/reference/c106/sources.yaml: starship_v3_structural_dynamics (unverified, search log) and the SP-8055 / Space Shuttle pogo analog records",
    }
}
