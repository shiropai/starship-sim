//! Low-gravity propellant settling decision (spec §3.9 C).
//!
//! Bond number Bo = Δρ a L² / σ compares body forces (acceleration a along the
//! tank axis) with surface tension. Above a threshold the liquid is treated as
//! settled at the outlet; below it the free surface is capillary-dominated and
//! the engine must not be lit without a settling burn. The threshold and the
//! hysteresis band are design parameters (spec §13.3 C22): they are passed in,
//! not hard-coded, and no fluid property values live in this file.

use super::check::{self, InputError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settling {
    Settled,
    Unsettled,
}

/// Bond number for density difference `drho` [kg/m³], acceleration `a`
/// [m/s²] (towards the outlet, ≥ 0), length scale `l` [m], surface tension `sigma` [N/m].
pub(crate) fn bond_number(drho: f64, a: f64, l: f64, sigma: f64) -> f64 {
    drho * a.max(0.0) * l * l / sigma
}

/// Settling state machine with hysteresis: switches to Settled above
/// `threshold * (1 + band)` and back to Unsettled below `threshold * (1 − band)`.
#[derive(Clone, Copy, Debug)]
pub struct SettlingMonitor {
    pub threshold: f64,
    pub band: f64,
    pub state: Settling,
}

impl SettlingMonitor {
    pub(crate) fn new(threshold: f64, band: f64, initial: Settling) -> Self {
        assert!(threshold > 0.0 && (0.0..1.0).contains(&band));
        Self { threshold, band, state: initial }
    }

    pub(crate) fn update(&mut self, bo: f64) -> Settling {
        let hi = self.threshold * (1.0 + self.band);
        let lo = self.threshold * (1.0 - self.band);
        self.state = match self.state {
            Settling::Unsettled if bo > hi => Settling::Settled,
            Settling::Settled if bo < lo => Settling::Unsettled,
            s => s,
        };
        self.state
    }
}

/// Checked [`bond_number`] (C113): Δρ ≥ 0, L > 0, σ > 0, all finite (a < 0 is
/// clamped to 0 by design, as in the unchecked version).
pub fn try_bond_number(drho: f64, a: f64, l: f64, sigma: f64) -> Result<f64, InputError> {
    check::non_negative("drho", drho)?;
    check::finite("a", a)?;
    check::positive("l", l)?;
    check::positive("sigma", sigma)?;
    let bo = bond_number(drho, a, l, sigma);
    check::finite_result("bond_number", [bo].iter())?;
    Ok(bo)
}

impl SettlingMonitor {
    /// Checked [`SettlingMonitor::new`]: threshold > 0, 0 ≤ band < 1 (the
    /// unchecked version panics).
    pub fn try_new(threshold: f64, band: f64, initial: Settling) -> Result<Self, InputError> {
        check::positive("threshold", threshold)?;
        check::non_negative("band", band)?;
        if !(band < 1.0) {
            return Err(InputError::OutOfDomain("band"));
        }
        Ok(Self::new(threshold, band, initial))
    }

    /// Checked [`SettlingMonitor::update`]: a NaN, infinite or negative Bond
    /// number is an error and leaves the state as it was (the unchecked
    /// version silently keeps the state on NaN).
    pub fn try_update(&mut self, bo: f64) -> Result<Settling, InputError> {
        check::non_negative("bo", bo)?;
        Ok(self.update(bo))
    }
}

/// Liquid reorientation under a settling acceleration — NASA TN D-3789
/// (Salzman & Masica 1967, Lewis drop tower), radius-based Bond number
/// Bo = Δρ a R²/σ (C80).
pub mod reorientation {
    use super::check::{self, InputError};
    use crate::math::pow;

    /// Critical Bond number of eq. (2) (TN D-2267 value, also used by TN D-3789).
    pub const BO_CRIT: f64 = 0.84;
    /// Weber number below which no geyser forms (TN D-3789 fig. 9, "We < 4").
    pub const WE_GEYSER: f64 = 4.0;

    /// Ullage (interface) velocity, eq. (2): V0 = 0.48 (aR)^½ [1 − (0.84/Bo)^(Bo/4.7)]; 0 for Bo ≤ 0.84.
    pub(crate) fn ullage_velocity(a: f64, r: f64, bo: f64) -> f64 {
        if bo <= BO_CRIT {
            return 0.0;
        }
        0.48 * (a * r).sqrt() * (1.0 - pow(BO_CRIT / bo, bo / 4.7))
    }

    /// Leading-edge acceleration, eq. (1): a_L = 3.8 V0² / R.
    pub(crate) fn leading_edge_accel(v0: f64, r: f64) -> f64 {
        3.8 * v0 * v0 / r
    }

    /// Weber number of the leading edge at impingement, We = V_L² R / β with
    /// β = σ/ρ the specific surface tension (TN D-3789 symbol list), and
    /// V_L = (2 a_L x_L)^½, eq. (11).
    pub(crate) fn weber(a_l: f64, x_l: f64, r: f64, beta: f64) -> f64 {
        2.0 * a_l * x_l * r / beta
    }

    /// Time to reorient: leading edge travels x_L at constant acceleration a_L,
    /// then liquid of depth h collects at V_c = V0 (eq. 5, valid only without a
    /// geyser, We < 4). Returns None when Bo ≤ 0.84 (no reorientation) or a
    /// geyser forms (the paper gives no collection-rate model for We ≥ 4).
    pub(crate) fn settle_time(a: f64, r: f64, bo: f64, x_l: f64, h: f64, beta: f64) -> Option<f64> {
        let v0 = ullage_velocity(a, r, bo);
        if v0 <= 0.0 {
            return None;
        }
        let a_l = leading_edge_accel(v0, r);
        if weber(a_l, x_l, r, beta) >= WE_GEYSER {
            return None;
        }
        Some((2.0 * x_l / a_l).sqrt() + h / v0)
    }

    /// Settling verdict for one engine (re)ignition (code review 10 R10-2).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum BurnSettling {
        /// Reoriented within `time` [s] (TN D-3789 eqs. 1, 2, 5, 11; We < 4).
        Settled { time: f64 },
        /// Bo ≤ 0.84: the acceleration cannot reorient the liquid at all.
        NoReorientation,
        /// A geyser forms (We ≥ 4): TN D-3789 has no collection-rate relation
        /// for this regime, so the settling is NOT verified. Never treated as
        /// settled; the burn is listed in the mission report.
        Unverified { weber: f64 },
    }

    /// Classify one ignition (same inputs as [`settle_time`]).
    pub(crate) fn burn_settling(a: f64, r: f64, bo: f64, x_l: f64, h: f64, beta: f64) -> BurnSettling {
        let v0 = ullage_velocity(a, r, bo);
        if v0 <= 0.0 {
            return BurnSettling::NoReorientation;
        }
        let we = weber(leading_edge_accel(v0, r), x_l, r, beta);
        match settle_time(a, r, bo, x_l, h, beta) {
            Some(time) => BurnSettling::Settled { time },
            None => BurnSettling::Unverified { weber: we },
        }
    }

    /// Checked [`ullage_velocity`] (C113): a ≥ 0, R > 0, Bo ≥ 0.
    pub fn try_ullage_velocity(a: f64, r: f64, bo: f64) -> Result<f64, InputError> {
        check::non_negative("a", a)?;
        check::positive("r", r)?;
        check::non_negative("bo", bo)?;
        let v = ullage_velocity(a, r, bo);
        check::finite_result("ullage_velocity", [v].iter())?;
        Ok(v)
    }

    /// Checked [`leading_edge_accel`]: V0 ≥ 0, R > 0.
    pub fn try_leading_edge_accel(v0: f64, r: f64) -> Result<f64, InputError> {
        check::non_negative("v0", v0)?;
        check::positive("r", r)?;
        let a = leading_edge_accel(v0, r);
        check::finite_result("leading_edge_accel", [a].iter())?;
        Ok(a)
    }

    /// Checked [`weber`]: a_L, x_L ≥ 0, R > 0, β > 0.
    pub fn try_weber(a_l: f64, x_l: f64, r: f64, beta: f64) -> Result<f64, InputError> {
        check::non_negative("a_l", a_l)?;
        check::non_negative("x_l", x_l)?;
        check::positive("r", r)?;
        check::positive("beta", beta)?;
        let we = weber(a_l, x_l, r, beta);
        check::finite_result("weber", [we].iter())?;
        Ok(we)
    }

    fn check_burn(a: f64, r: f64, bo: f64, x_l: f64, h: f64, beta: f64) -> Result<(), InputError> {
        check::non_negative("a", a)?;
        check::positive("r", r)?;
        check::non_negative("bo", bo)?;
        check::non_negative("x_l", x_l)?;
        check::non_negative("h", h)?;
        check::positive("beta", beta)
    }

    /// Checked [`settle_time`]: `Err` for illegal arguments, `Ok(None)` for
    /// the two physical outcomes the unchecked version reports as None.
    pub fn try_settle_time(a: f64, r: f64, bo: f64, x_l: f64, h: f64, beta: f64) -> Result<Option<f64>, InputError> {
        check_burn(a, r, bo, x_l, h, beta)?;
        let t = settle_time(a, r, bo, x_l, h, beta);
        if let Some(t) = t {
            check::finite_result("settle_time", [t].iter())?;
        }
        Ok(t)
    }

    /// Checked [`burn_settling`].
    pub fn try_burn_settling(a: f64, r: f64, bo: f64, x_l: f64, h: f64, beta: f64) -> Result<BurnSettling, InputError> {
        check_burn(a, r, bo, x_l, h, beta)?;
        let v = burn_settling(a, r, bo, x_l, h, beta);
        match v {
            BurnSettling::Settled { time } => check::finite_result("burn_settling", [time].iter())?,
            BurnSettling::Unverified { weber } => check::finite_result("burn_settling", [weber].iter())?,
            BurnSettling::NoReorientation => {}
        }
        Ok(v)
    }

    /// Mission-level list of ignitions whose settling is not verified
    /// ("沉降未驗證", R10-2): only a `Settled` verdict clears a burn.
    #[derive(Clone, Debug, Default)]
    pub struct SettlingLog {
        pub unverified: Vec<(String, BurnSettling)>,
    }

    impl SettlingLog {
        /// Record the verdict of burn `label`; returns whether the burn may be
        /// treated as settled (only for `Settled`).
        pub fn record(&mut self, label: &str, v: BurnSettling) -> bool {
            match v {
                BurnSettling::Settled { .. } => true,
                other => {
                    self.unverified.push((label.to_string(), other));
                    false
                }
            }
        }
    }
}
