//! Raptor engine self-test generator (spec §13.5, C45).
//!
//! Generates test campaigns from the engine configuration itself — throttle
//! sweep, sea-level→vacuum back-pressure sweep, mixture-ratio sweep,
//! quasi-static start / shutdown ramps and one full-power-level point (Pc
//! above rated, supervisor ruling 3) — runs each case through the L1
//! network and checks the invariants every physical operating point must
//! satisfy: mass conservation at every node, turbine power = pump power on
//! both shafts, thrust rising with throttle and falling with back pressure.
//!
//! The start/shutdown ramps are sequences of steady L1 points (quasi-static);
//! transient start-up dynamics belong to the engine bench (C37).

use super::l1::{solve, solve_off_design, L1Error, L1Params, TurbineDesign};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sweep {
    Throttle,
    BackPressure,
    MixtureRatio,
    StartRamp,
    ShutdownRamp,
    /// Sea level, nominal O/F, chamber pressure `full_power_level` × rated:
    /// the fixed-geometry turbines must still balance (supervisor ruling 3,
    /// analog of the SSME full power level).
    FullPowerLevel,
}

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub sweep: Sweep,
    pub throttle: f64,
    pub p_amb: f64,
    pub mixture_ratio: f64,
}

/// Campaign settings (all design values, see vehicle.yaml raptor.raptor3.selftest).
#[derive(Clone, Copy, Debug)]
pub struct Campaign {
    pub throttle_min: f64,
    pub throttle_steps: usize,
    pub p_amb_sea_level: f64,
    pub back_pressure_steps: usize,
    pub of_min: f64,
    pub of_max: f64,
    pub of_steps: usize,
    pub ramp_steps: usize,
    /// Chamber pressure of the full-power-level point / rated (> 1).
    pub full_power_level: f64,
}

fn lin(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| a + (b - a) * i as f64 / (n - 1) as f64)
}

/// Deterministic list of cases for `base` (whose mixture ratio is nominal).
pub fn generate(c: &Campaign, nominal_of: f64) -> Vec<Case> {
    let mut v = Vec::new();
    for tau in lin(c.throttle_min, 1.0, c.throttle_steps) {
        v.push(Case { sweep: Sweep::Throttle, throttle: tau, p_amb: c.p_amb_sea_level, mixture_ratio: nominal_of });
    }
    for pa in lin(0.0, c.p_amb_sea_level, c.back_pressure_steps) {
        v.push(Case { sweep: Sweep::BackPressure, throttle: 1.0, p_amb: pa, mixture_ratio: nominal_of });
    }
    for of in lin(c.of_min, c.of_max, c.of_steps) {
        v.push(Case { sweep: Sweep::MixtureRatio, throttle: 1.0, p_amb: c.p_amb_sea_level, mixture_ratio: of });
    }
    for tau in lin(c.throttle_min, 1.0, c.ramp_steps) {
        v.push(Case { sweep: Sweep::StartRamp, throttle: tau, p_amb: c.p_amb_sea_level, mixture_ratio: nominal_of });
    }
    for tau in lin(1.0, c.throttle_min, c.ramp_steps) {
        v.push(Case { sweep: Sweep::ShutdownRamp, throttle: tau, p_amb: c.p_amb_sea_level, mixture_ratio: nominal_of });
    }
    v.push(Case { sweep: Sweep::FullPowerLevel, throttle: c.full_power_level, p_amb: c.p_amb_sea_level, mixture_ratio: nominal_of });
    v
}

#[derive(Clone, Debug)]
pub struct CaseResult {
    pub case: Case,
    pub thrust: f64,
    /// Largest relative mass-balance residual over all nodes.
    pub mass_residual: f64,
    /// Relative turbine − pump power mismatch, LOX and CH4 shafts.
    pub power_residual: [f64; 2],
    /// Turbine-inlet temperatures [K] and preburner mixture ratios of the
    /// balanced point (MA-002: solved per operating point).
    pub t_opb: f64,
    pub t_fpb: f64,
    pub opb_mixture_ratio: f64,
    pub fpb_mixture_ratio: f64,
    /// Preburner-pressure loop gain; > 1 marks the high-pressure branch,
    /// whose physical stability is open (supervisor ruling 6 F-4).
    pub loop_gain: f64,
    pub p_opb: f64,
    pub p_fpb: f64,
}

#[derive(Debug)]
pub enum SelfTestError {
    Solve(Case, L1Error),
    MassBalance(Case, f64),
    PowerBalance(Case, [f64; 2]),
    NotMonotonic(Sweep, usize),
}

/// Run every case and check the invariants. Tolerances from spec §13.5:
/// mass 1e−9, power 0.1 %.
pub fn run(base: &L1Params, cases: &[Case]) -> Result<Vec<CaseResult>, SelfTestError> {
    run_inner(base, None, cases)
}

/// As [`run`], with fixed turbine geometry (MA-002): each case is an
/// off-design solve from `design`, preburner mixture ratios found per case.
pub fn run_design(base: &L1Params, design: &TurbineDesign, cases: &[Case]) -> Result<Vec<CaseResult>, SelfTestError> {
    run_inner(base, Some(design), cases)
}

fn run_inner(base: &L1Params, design: Option<&TurbineDesign>, cases: &[Case]) -> Result<Vec<CaseResult>, SelfTestError> {
    let mut out = Vec::with_capacity(cases.len());
    for &c in cases {
        let mut p = base.clone();
        p.chamber_pressure = c.throttle * base.chamber_pressure;
        p.mixture_ratio = c.mixture_ratio;
        let (s, ro, rf) = match design {
            None => (solve(&p, c.p_amb).map_err(|e| SelfTestError::Solve(c, e))?, p.opb_mixture_ratio, p.fpb_mixture_ratio),
            Some(d) => solve_off_design(&p, c.p_amb, d).map_err(|e| SelfTestError::Solve(c, e))?,
        };
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
        let mass_residual = [
            rel(s.mdot_ox + s.mdot_fuel, s.mdot_total),
            rel(s.opb_ox + s.fpb_ox, s.mdot_ox),
            rel(s.opb_fuel + s.fpb_fuel + s.mdot_film, s.mdot_fuel),
            rel(s.mdot_ox / s.mdot_fuel, c.mixture_ratio),
        ]
        .into_iter()
        .fold(0.0, f64::max);
        let power_residual = [rel(s.power_turbine_ox, s.power_pump_ox), rel(s.power_turbine_fuel, s.power_pump_fuel)];
        if mass_residual >= 1e-9 {
            return Err(SelfTestError::MassBalance(c, mass_residual));
        }
        if power_residual[0] >= 1e-3 || power_residual[1] >= 1e-3 {
            return Err(SelfTestError::PowerBalance(c, power_residual));
        }
        out.push(CaseResult { case: c, thrust: s.thrust, mass_residual, power_residual, t_opb: s.t_opb, t_fpb: s.t_fpb, opb_mixture_ratio: ro, fpb_mixture_ratio: rf, loop_gain: s.loop_gain, p_opb: s.p_opb, p_fpb: s.p_fpb });
    }
    // Monotonicity: thrust rises with throttle (throttle sweep, start ramp),
    // falls along the shutdown ramp and with rising back pressure.
    for (sweep, increasing) in [(Sweep::Throttle, true), (Sweep::StartRamp, true), (Sweep::ShutdownRamp, false), (Sweep::BackPressure, false)] {
        let f: Vec<f64> = out.iter().filter(|r| r.case.sweep == sweep).map(|r| r.thrust).collect();
        for (i, w) in f.windows(2).enumerate() {
            if (w[1] > w[0]) != increasing {
                return Err(SelfTestError::NotMonotonic(sweep, i + 1));
            }
        }
    }
    Ok(out)
}
