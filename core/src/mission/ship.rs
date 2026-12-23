//! C138, first part: the Ship from hot staging to engine cutoff (supervisor
//! ruling 29).
//!
//! Translation only. The thrust direction is the vacuum guidance's
//! (`gnc::ascent`, C49), solved again from the current state every guidance
//! cycle; between solutions the steering law and its frame are fixed and the
//! direction is worked out at the time of every Runge–Kutta stage. The
//! attitude is taken to follow it exactly, so this is not 6DOF. The guidance
//! knows a point-mass Earth and no air; the flight feels the EGM2008 zonals to
//! degree 4 and, if asked for, drag, and the repeated solution takes the
//! difference out. A solution that fails ends the flight: the previous one is
//! never flown on in its place.
//!
//! Full thrust throughout: the upper scenario, known not to match V2 flights.
//! Cutoff falls inside a step: the engines burn for the time to go and the
//! rest of the step is coasted.
//!
//! Left out: engine start and shutdown transients (C109), the separation
//! impulse, back pressure on the engines, normal force, attitude dynamics
//! (C106, C111) and the booster after separation (C135).

use crate::check::{finite, positive, InputError};
use crate::env::earth::{point_mass, zonal_perturbation};
use crate::env::flight::AirRelative;
use crate::gnc::ascent::{try_frame, try_initial_guess, try_solve_at_height, try_steer, try_target_plane_normal, State, Target, Vehicle};
use crate::mission::ascent::{Ascent, Calls};
use crate::mission::sample::{try_sample, try_up, Moment, Push, Sample};
use nalgebra::{Vector3, Vector4};

/// Text for README, page and reports.
pub const THRUST_FLAG: &str = "上限情境：Ship 全程全推力，已知和 V2 飛行不符";

/// Highest zonal degree of the gravity field (`earth::zonal_perturbation`).
const ZONAL_DEGREE: usize = 4;
/// Step of the coast to apogee [s].
const COAST_STEP: f64 = 1.0;
/// Longest coast searched for an apogee [s]: more than one low orbit.
const LONGEST_COAST: f64 = 10_000.0;

type Frame = (Vector3<f64>, Vector3<f64>, Vector3<f64>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipPhase {
    Burning,
    /// The target was reached and the engines are off.
    Cutoff,
    /// The propellant ran out before the target: the run failed.
    OutOfPropellant,
    /// The guidance found no way to the target: the run failed.
    NoSolution,
}

impl ShipPhase {
    /// Code in the simulator snapshot, after those of `booster::Phase`.
    pub fn code(&self) -> u8 {
        match self {
            ShipPhase::Burning => 7,
            ShipPhase::Cutoff => 8,
            ShipPhase::OutOfPropellant => 9,
            ShipPhase::NoSolution => 10,
        }
    }
}

/// Axial force of the air on the Ship; no source gives the Ship's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drag {
    /// The main case: left out.
    None,
    /// The stage's forebody curve (Saturn V, analog), without its base force.
    /// Above the curve's last Mach number the coefficient is 0, not
    /// extrapolated (`ShipFlight::beyond_curve`).
    StageCurve,
    /// One coefficient at every Mach number.
    Fixed(f64),
}

/// What the flight needs besides the state.
#[derive(Clone, Copy, Debug)]
pub struct ShipPlan {
    /// Target orbit. Its cutoff radius is a starting value, replaced at every
    /// solution by the one that gives `cutoff_height`.
    pub target: Target,
    /// Cutoff height above the WGS84 ellipsoid [m].
    pub cutoff_height: f64,
    /// All engines together, and how many they are.
    pub engines: Vehicle,
    pub engine_count: u32,
    /// Time between two solutions [s].
    pub cycle: f64,
    /// Integration step of the guidance prediction [s].
    pub prediction_step: f64,
    pub drag: Drag,
    /// False only to compare with the guidance's own point-mass Earth.
    pub zonals: bool,
}

/// One solution of the guidance: its steering law and when it was made.
#[derive(Clone, Copy, Debug)]
struct Solution {
    frame: Frame,
    law: Vector4<f64>,
    made_at: f64,
}

/// Largest values met during the burn.
#[derive(Clone, Copy, Debug, Default)]
pub struct Extremes {
    /// Thrust over mass [m/s²].
    pub acceleration: f64,
    /// Turning rate of the thrust direction between solutions [rad/s].
    pub turn_rate: f64,
    /// Turn of the thrust direction at a new solution [rad].
    pub turn_at_solution: f64,
}

#[derive(Clone, Debug)]
pub struct ShipFlight {
    /// Air, clock and call counters of this flight.
    ascent: Ascent,
    plan: ShipPlan,
    dry_mass: f64,
    solution: Option<Solution>,
    pub state: State,
    pub phase: ShipPhase,
    /// Mission time [s] and state when the engines stopped.
    pub engine_stop: Option<(f64, State)>,
    pub extremes: Extremes,
    /// Largest dynamic pressure [Pa] met above the drag curve's last Mach
    /// number, where its coefficient is taken as 0.
    pub beyond_curve: f64,
    start: f64,
    dt: f64,
    steps: u64,
}

impl ShipFlight {
    /// The Ship at hot staging, mission time `start` [s], stepping `dt` [s].
    /// `state.m` is dry mass plus propellant. The call counters of `ascent`
    /// start at zero.
    pub fn try_new(ascent: &Ascent, state: State, dry_mass: f64, plan: ShipPlan, start: f64, dt: f64) -> Result<Self, InputError> {
        finite("start", start)?;
        positive("dt", dt)?;
        positive("dry_mass", dry_mass)?;
        positive("cycle", plan.cycle)?;
        positive("prediction_step", plan.prediction_step)?;
        positive("propellant", state.m - dry_mass)?;
        if let Drag::Fixed(c) = plan.drag {
            positive("drag coefficient", c)?;
        }
        let ascent = Ascent::new(ascent.air.clone(), ascent.stage.clone(), ascent.liftoff_jd_ut1);
        let mut flight = Self {
            ascent, plan, dry_mass, solution: None, state, phase: ShipPhase::Burning, engine_stop: None,
            extremes: Extremes::default(), beyond_curve: 0.0, start, dt, steps: 0,
        };
        flight.try_solve_from(None)?;
        Ok(flight)
    }

    pub fn plan(&self) -> &ShipPlan {
        &self.plan
    }

    /// Mission time [s], from the step count.
    pub fn time(&self) -> f64 {
        self.start + self.steps as f64 * self.dt
    }

    pub fn finished(&self) -> bool {
        self.phase != ShipPhase::Burning
    }

    pub fn propellant(&self) -> f64 {
        self.state.m - self.dry_mass
    }

    pub fn calls(&self) -> Calls {
        self.ascent.calls.get()
    }

    /// Burn time still needed [s], None without a solution.
    pub fn time_to_go(&self) -> Option<f64> {
        self.solution.map(|s| s.law[3] - (self.time() - s.made_at))
    }

    /// Unit vector of the thrust now, None when the engines are off.
    pub fn try_thrust_direction(&self) -> Result<Option<Vector3<f64>>, InputError> {
        match (self.phase, &self.solution) {
            (ShipPhase::Burning, Some(s)) => try_steer(&s.frame, &s.law, self.time() - s.made_at).map(Some),
            _ => Ok(None),
        }
    }

    /// Advance one step; does nothing once finished.
    pub fn try_step(&mut self) -> Result<(), InputError> {
        let (false, Some(solution)) = (self.finished(), self.solution) else { return Ok(()) };
        let Vehicle { thrust, mdot } = self.plan.engines;
        let t = self.time();
        let to_go = (solution.law[3] - (t - solution.made_at)).max(0.0);
        let left = self.propellant() / mdot;
        let burn = self.dt.min(to_go).min(left);
        let mut state = self.state;
        if burn > 0.0 {
            state = self.try_move(t, &state, burn, Some(&solution))?;
            self.note_beyond_curve(t + burn, &state)?;
            let turn = try_steer(&solution.frame, &solution.law, t + burn - solution.made_at)? - try_steer(&solution.frame, &solution.law, t - solution.made_at)?;
            self.extremes.turn_rate = self.extremes.turn_rate.max(turn.norm() / burn);
            self.extremes.acceleration = self.extremes.acceleration.max(thrust / state.m);
        }
        if burn < self.dt {
            self.engine_stop = Some((t + burn, state));
            self.phase = if to_go <= left { ShipPhase::Cutoff } else { ShipPhase::OutOfPropellant };
            state = self.try_move(t + burn, &state, self.dt - burn, None)?;
        }
        self.state = state;
        self.steps += 1;
        self.try_update_guidance()
    }

    /// Solve again when a cycle has passed. Within the last cycle the last
    /// solution flies on to cutoff (as in C49): with no time left to steer,
    /// the equations become singular.
    fn try_update_guidance(&mut self) -> Result<(), InputError> {
        let (false, Some(last)) = (self.finished(), self.solution) else { return Ok(()) };
        let flown = self.time() - last.made_at;
        // Half a step of slack: the time is a rounded multiple of dt.
        if flown < self.plan.cycle - 0.5 * self.dt || last.law[3] - flown <= self.plan.cycle {
            return Ok(());
        }
        let before = try_steer(&last.frame, &last.law, flown)?;
        self.try_solve_from(Some(Vector4::new(last.law[0] + last.law[1] * flown, last.law[1], last.law[2], last.law[3] - flown)))?;
        if let Some(after) = self.try_thrust_direction()? {
            self.extremes.turn_at_solution = self.extremes.turn_at_solution.max((after - before).norm());
        }
        Ok(())
    }

    /// A new solution from the current state; none ends the flight.
    fn try_solve_from(&mut self, guess: Option<Vector4<f64>>) -> Result<(), InputError> {
        let ShipPlan { target, cutoff_height, engines, prediction_step, .. } = &self.plan;
        let s = &self.state;
        self.ascent.count(|c| c.ship_guidance += 1);
        let normal = try_target_plane_normal(&s.r, &s.v, target.inclination)?;
        let guess = match guess {
            Some(g) => g,
            None => try_initial_guess(s, &normal, target, engines)?,
        };
        let found = try_solve_at_height(s, &normal, target, *cutoff_height, engines, guess, *prediction_step)?;
        let frame = try_frame(s, &normal)?;
        self.solution = found.map(|(law, _)| Solution { frame, law, made_at: self.time() });
        match found {
            Some((_, target)) => self.plan.target = target,
            None => self.phase = ShipPhase::NoSolution,
        }
        Ok(())
    }

    fn try_air(&self, t: f64, s: &State) -> Result<AirRelative, InputError> {
        self.ascent.air.try_relative(&s.r, &s.v, self.ascent.try_era(t)?, &Vector3::zeros())
    }

    /// Axial force [N] of the air, along the airspeed when coasting.
    fn try_drag(&self, air: &AirRelative) -> Result<f64, InputError> {
        let curve = &self.ascent.stage.axial_coefficient;
        let coefficient = match self.plan.drag {
            Drag::None => 0.0,
            Drag::Fixed(c) => c,
            Drag::StageCurve => curve.try_eval(&[air.velocity_eci.norm() / air.at.speed_of_sound])?.unwrap_or(0.0),
        };
        Ok(coefficient * air.dynamic_pressure() * self.ascent.stage.reference_area)
    }

    fn note_beyond_curve(&mut self, t: f64, s: &State) -> Result<(), InputError> {
        if self.plan.drag != Drag::StageCurve {
            return Ok(());
        }
        let air = self.try_air(t, s)?;
        let machs = &self.ascent.stage.axial_coefficient.axes[0];
        if air.velocity_eci.norm() / air.at.speed_of_sound > machs[machs.len() - 1] {
            self.beyond_curve = self.beyond_curve.max(air.dynamic_pressure());
        }
        Ok(())
    }

    /// Acceleration [m/s²] at mission time `t`: every module is evaluated.
    fn try_acceleration(&self, t: f64, s: &State, push: Option<&Solution>) -> Result<Vector3<f64>, InputError> {
        positive("m", s.m)?;
        let air = self.try_air(t, s)?;
        let drag = self.try_drag(&air)?;
        let force = match push {
            Some(p) => (self.plan.engines.thrust - drag) * try_steer(&p.frame, &p.law, t - p.made_at)?,
            None => -drag * air.velocity_eci.normalize(),
        };
        let zonal = if self.plan.zonals { zonal_perturbation(&s.r, ZONAL_DEGREE)? } else { Vector3::zeros() };
        self.ascent.count(|c| {
            c.environment += 1;
            c.aerodynamics += 1;
            c.gravity += 1;
            c.engine += u64::from(push.is_some());
        });
        Ok(point_mass(&s.r)? + zonal + force / s.m)
    }

    /// One Runge–Kutta step of `h` seconds from `s` at mission time `t`,
    /// under the thrust of the solution `push`, or coasting without one.
    fn try_move(&self, t: f64, s: &State, h: f64, push: Option<&Solution>) -> Result<State, InputError> {
        let flow = if push.is_some() { self.plan.engines.mdot } else { 0.0 };
        let rate = |c: f64, s: &State| -> Result<(Vector3<f64>, Vector3<f64>), InputError> { Ok((s.v, self.try_acceleration(t + c, s, push)?)) };
        let ahead = |k: &(Vector3<f64>, Vector3<f64>), c: f64| State { r: s.r + c * k.0, v: s.v + c * k.1, m: s.m - c * flow };
        let k1 = rate(0.0, s)?;
        let k2 = rate(0.5 * h, &ahead(&k1, 0.5 * h))?;
        let k3 = rate(0.5 * h, &ahead(&k2, 0.5 * h))?;
        let k4 = rate(h, &ahead(&k3, h))?;
        Ok(State {
            r: s.r + h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0),
            v: s.v + h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1),
            m: s.m - h * flow,
        })
    }

    /// The flight at the current step; with the engines off the long axis
    /// counts as lying along the airspeed.
    pub fn try_sample(&self) -> Result<Sample, InputError> {
        let (t, s) = (self.time(), &self.state);
        let air = self.try_air(t, s)?;
        let moment = Moment { t, r: &s.r, v: &s.v, m: s.m };
        let thrusting = self.try_thrust_direction()?;
        let axis = thrusting.unwrap_or_else(|| air.velocity_eci.normalize());
        let (engines, thrust) = if thrusting.is_some() { (self.plan.engine_count, self.plan.engines.thrust) } else { (0, 0.0) };
        let pitch = crate::math::asin(axis.dot(&try_up(&self.ascent, &moment)?).clamp(-1.0, 1.0));
        try_sample(&self.ascent, &moment, &Push { axis, pitch, throttle: 1.0, engines, thrust, axial: self.try_drag(&air)? })
    }

    /// Coast from the engine stop to the first apogee under the same forces:
    /// mission time [s] and state there. None before the engines stop, or
    /// when no apogee comes within `LONGEST_COAST`.
    pub fn try_coast_to_apogee(&self) -> Result<Option<(f64, State)>, InputError> {
        let Some((stop, mut s)) = self.engine_stop else { return Ok(None) };
        let climb = |s: &State| s.r.dot(&s.v);
        let mut t = stop;
        while t - stop < LONGEST_COAST {
            let next = self.try_move(t, &s, COAST_STEP, None)?;
            if climb(&s) > 0.0 && climb(&next) <= 0.0 {
                // r·v is nearly linear over one step.
                let part = COAST_STEP * climb(&s) / (climb(&s) - climb(&next));
                return Ok(Some((t + part, self.try_move(t, &s, part, None)?)));
            }
            s = next;
            t += COAST_STEP;
        }
        Ok(None)
    }
}
