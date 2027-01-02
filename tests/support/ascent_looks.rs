// Everything the linear margins of C111 are taken at (method, section 5.2; rulings
// 99, 109 and 128, section 3): every combination of ends, both corners of centre of
// mass, inertia and pivot, on its own path without wind, at every moment, at 0 deg
// and on both sides of the table's nodes at 5 and 10 deg, in both planes.
// Needs the modules `ascent_cases`, `ascent_gains`, `ascent_sampled`,
// `ascent_screen`, `ascent_sweep`, `ascent_turns`, `ascent_wind`, `booster_stage`,
// `made_up_stack` and `stack_aero` in the test that uses it.
#![allow(dead_code)]

use super::ascent_cases::{Case, Inputs, MassCase};
use super::ascent_gains::Look;
use super::ascent_sweep::{Open, Source};
use super::ascent_screen::{try_path, Point};
use super::ascent_turns::{try_turns, ANY_LAW, DAY};
use super::ascent_wind::still_environment;
use super::booster_stage::{azimuth, hold, masses, pad2, ship_dry_range};
use super::stack_aero::Ends;
use nalgebra::{UnitQuaternion, Vector3};
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::AscentPlane;
use starship_core::gnc::ascent_margins::{Requirement, DISPERSED, UNDISPERSED};
use starship_core::gnc::attitude::Plant;
use starship_core::mission::attitude_flight::{AttitudeFlight, Reference, Setup};
use starship_core::mission::booster::Phase;
use starship_core::mission::programme::ThrottleLaw;

/// Angles of attack [deg]: 0, and either side of the nodes at 5 and 10, where the
/// slope of the table jumps.
pub const ANGLES: [f64; 5] = [0.0, 4.9, 5.1, 9.9, 10.1];
/// Below this Mach number the tables of `slow` are read.
const TABLES_CHANGE: f64 = 0.3;
/// Angles beyond 10 deg are looked at up to this Mach number only (ruling 153, section 4):
/// there the tables reach 20 deg, and no flight with gusts has gone past 10 deg above it.
pub const STEEP_BELOW: f64 = 0.4;
/// Step of the path [s]; moments are taken at whole steps.
const PATH_STEP: f64 = 0.1;

/// One moment of the ascent; `after` the cutoff, with the engines that still burn.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub point: Point,
    pub mach: f64,
    pub after: bool,
    /// Also there with moments twice as far apart.
    pub coarse: bool,
}

/// Every `every` [s] from there on, the first point behind every node of the table
/// (`nodes`, Mach), both sides of the change of tables and of the first throttling,
/// the largest dynamic pressure, and both sides of the cutoff.
pub fn try_moments(setup: &Setup, propellant: f64, nodes: &[f64], every: f64) -> Result<Vec<Moment>, InputError> {
    let path = try_path(setup, propellant, PATH_STEP)?;
    let mut probe = AttitudeFlight::try_new(setup.clone(), propellant)?;
    let mut machs = Vec::with_capacity(path.len());
    let mut pressures = Vec::with_capacity(path.len());
    let mut throttles = Vec::with_capacity(path.len());
    for p in &path {
        let c = probe.try_static(p.t, &p.state, &p.axis, Vec::new())?.ok_or(InputError::OutOfDomain("outside the tables"))?;
        machs.push(c.mach);
        pressures.push(c.dynamic_pressure);
        throttles.push(probe.try_throttle(p.t, &p.state)?);
    }
    let last = path.len().checked_sub(1).ok_or(InputError::OutOfDomain("no path"))?;
    let steps = (every / PATH_STEP).round() as usize;
    let regular: Vec<usize> = (0..=last).filter(|i| (i + 1) % steps == 0).collect();
    let mut at = Vec::new();
    at.extend(nodes.iter().filter_map(|m| machs.iter().position(|x| x >= m)));
    let jumps = [machs.iter().position(|x| *x >= TABLES_CHANGE), throttles.iter().position(|x| *x < throttles[0])];
    at.extend(jumps.into_iter().flatten().flat_map(|i| [i.saturating_sub(1), i]));
    at.extend((0..=last).max_by(|a, b| pressures[*a].total_cmp(&pressures[*b])));
    at.push(last);
    let special = at.clone();
    at.extend(&regular);
    at.sort_unstable();
    at.dedup();
    let seen = |i: usize, after: bool| Moment { point: path[i], mach: machs[i], after, coarse: special.contains(&i) || (i + 1) % (2 * steps) == 0 };
    Ok(at.into_iter().map(|i| seen(i, false)).chain([seen(last, true)]).collect())
}

fn believed(p: &AscentPlane) -> Plant {
    Plant { inertia: p.inertia, aero_moment: p.aero_moment, control_moment: p.control_moment }
}

/// Both planes of `flight` at `m`, the nose `angle` [deg] away from the path in the
/// plane `towards` (0 pitch, 1 yaw); None outside the tables.
pub fn try_planes_at(flight: &mut AttitudeFlight, m: &Moment, angle: f64, towards: usize) -> Result<Option<[AscentPlane; 2]>, InputError> {
    let p = &m.point;
    if flight.try_static(p.t, &p.state, &p.axis, Vec::new())?.is_none() {
        return Ok(None);
    }
    if angle != 0.0 {
        let side = UnitQuaternion::from_quaternion(flight.state.q) * Vector3::ith(towards + 1, 1.0);
        let a = angle.to_radians();
        if flight.try_static(p.t, &p.state, &(p.axis * a.cos() + side * a.sin()).normalize(), Vec::new())?.is_none() {
            return Ok(None);
        }
    }
    if m.after {
        flight.phase = Phase::AfterCutoff { since: p.t };
    }
    flight.try_planes()
}

/// Every Mach number at which one of the tables of the body has a row.
fn mach_nodes(s: &Setup) -> Vec<f64> {
    let aero = &s.truth.aero;
    let mut out: Vec<f64> = [&aero.main, &aero.slow, &aero.wide].iter().flat_map(|x| x.body.axes[0].clone()).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// All combinations of the formal plan for the linear margins, without the actuator.
pub struct Combinations {
    inputs: Inputs,
    ends: Vec<Ends>,
    /// Turn, propellant and moments for (full thrust, heavy Ship).
    paths: [[(Reference, Vec<Moment>); 2]; 2],
    propellant: f64,
    /// Angles of attack [deg].
    angles: Vec<f64>,
}

/// One of them: numbers of the ends, then bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combination {
    pub ends: usize,
    pub bits: u32,
}

/// Bits: heavy swing, full thrust, heavy Ship, negative offset, driven, high centre,
/// most inertia, high pivot, offsets and angle in the yaw plane.
const BITS: u32 = 9;

impl Combination {
    fn bit(&self, k: u32) -> bool {
        (self.bits >> k) & 1 == 1
    }
    /// 0 pitch, 1 yaw: where the angle of attack and the offsets lie.
    pub fn plane(&self) -> usize {
        usize::from(self.bit(8))
    }
}

/// Bits of the four paths: thrust and Ship.
const NOMINAL: [u32; 4] = [0, 2, 4, 6];

impl Combinations {
    fn member(&self, i: usize) -> Combination {
        if self.is_nominal(i) { Combination { ends: 0, bits: NOMINAL[i - self.count()] } } else { self.at(i) }
    }

    /// `every` [s]: distance of the moments; `steep` [deg]: angles beyond 10 deg that a
    /// flight in time has reached. With them only they are looked at, and only up to
    /// `STEEP_BELOW`; without them `ANGLES` on the whole path.
    pub fn try_load(every: f64, steep: &[f64]) -> Result<Self, &'static str> {
        let (inputs, ends) = (Inputs::load(), Ends::all());
        let propellant = masses(None).booster_propellant;
        let first = Case { ends: ends[0], driven: false, fast_actuator: false, heavy_swing: false, throttle: hold(), mass: MassCase::LowLeast, ship_dry: ship_dry_range()[0], offset_sign: 1.0 };
        let turns = try_turns(&inputs, &first)?;
        let mut paths = turns.map(|t| t.map(|reference| (reference, Vec::new())));
        for (i, full) in [false, true].into_iter().enumerate() {
            for (j, ship_dry) in ship_dry_range().into_iter().enumerate() {
                let case = Case { throttle: if full { ThrottleLaw::Full } else { hold() }, ship_dry, ..first };
                let setup = inputs.setup(&case, still_environment(DAY), azimuth(&pad2()), Vec::new(), turns[i][j], ANY_LAW);
                paths[i][j].1 = try_moments(&setup, propellant, &mach_nodes(&setup), every).map_err(|_| "no moments")?;
                if !steep.is_empty() {
                    paths[i][j].1.retain(|m| m.mach <= STEEP_BELOW);
                }
            }
        }
        let angles = if steep.is_empty() { ANGLES.to_vec() } else { steep.to_vec() };
        Ok(Self { inputs, ends, paths, propellant, angles })
    }

    pub fn count(&self) -> usize {
        self.ends.len() << BITS
    }

    pub fn at(&self, i: usize) -> Combination {
        Combination { ends: i >> BITS, bits: (i & ((1 << BITS) - 1)) as u32 }
    }

    pub fn moments(&self, c: &Combination) -> &[Moment] {
        &self.paths[usize::from(c.bit(1))][usize::from(c.bit(2))].1
    }

    pub fn setup(&self, c: &Combination) -> Setup {
        let case = Case {
            ends: self.ends[c.ends],
            heavy_swing: c.bit(0),
            throttle: if c.bit(1) { ThrottleLaw::Full } else { hold() },
            ship_dry: ship_dry_range()[usize::from(c.bit(2))],
            offset_sign: if c.bit(3) { -1.0 } else { 1.0 },
            driven: c.bit(4),
            fast_actuator: false,
            mass: MassCase::LowLeast,
        };
        let turn = self.paths[usize::from(c.bit(1))][usize::from(c.bit(2))].0;
        // a quarter turn of the wind puts the offsets in the yaw plane
        let towards = azimuth(&pad2()) + if c.bit(8) { std::f64::consts::FRAC_PI_2 } else { 0.0 };
        let mut s = self.inputs.setup(&case, still_environment(DAY), towards, Vec::new(), turn, ANY_LAW);
        let corner = self.inputs.mass_corner(c.bit(5), c.bit(6));
        (s.truth.mass.centre, s.truth.mass.across) = (corner.centre, corner.across);
        s.truth.gimbal.pivot = self.inputs.pivot(c.bit(7));
        s
    }

    pub fn flight(&self, c: &Combination) -> Result<AttitudeFlight, InputError> {
        AttitudeFlight::try_new(self.setup(c), self.propellant)
    }

    /// Condition 2 at one moment and angle: both planes with both actuators.
    fn try_dispersed(&self, flight: &mut AttitudeFlight, c: &Combination, m: &Moment, angle: f64) -> Result<Vec<Look>, InputError> {
        let planes = try_planes_at(flight, m, angle, c.plane())?.ok_or(InputError::OutOfDomain("outside the tables"))?;
        let nominal = flight.try_nominal_planes()?;
        Ok(self.with_actuators(&planes, &nominal, DISPERSED))
    }

    /// Condition 1: the nominal model of the flight computer.
    fn try_nominal(&self, flight: &mut AttitudeFlight, m: &Moment) -> Result<Vec<Look>, InputError> {
        try_planes_at(flight, m, 0.0, 0)?.ok_or(InputError::OutOfDomain("outside the tables"))?;
        let nominal = flight.try_nominal_planes()?;
        Ok(self.with_actuators(&nominal, &nominal, UNDISPERSED))
    }

    fn with_actuators(&self, planes: &[AscentPlane; 2], nominal: &[AscentPlane; 2], required: Requirement) -> Vec<Look> {
        (0..2).flat_map(|k| [false, true].map(|fast| Look { plane: planes[k], believed: believed(&nominal[k]), actuator: self.inputs.actuator(fast), period: ANY_LAW.period, required })).collect()
    }
}

/// The combinations first, then the nominal model on the four paths.
impl Source for Combinations {
    fn total(&self) -> usize {
        self.count() + NOMINAL.len()
    }
    fn is_nominal(&self, i: usize) -> bool {
        i >= self.count()
    }
    fn times(&self, i: usize) -> Vec<(f64, bool)> {
        self.moments(&self.member(i)).iter().map(|m| (m.point.t, m.coarse)).collect()
    }
    fn angles(&self, i: usize) -> usize {
        if self.is_nominal(i) { 1 } else { self.angles.len() }
    }
    fn try_open(&self, i: usize) -> Result<Open<'_>, InputError> {
        let c = self.member(i);
        let mut flight = self.flight(&c)?;
        Ok(Box::new(move |moment, angle| {
            let m = &self.moments(&c)[moment];
            if self.is_nominal(i) { self.try_nominal(&mut flight, m) } else { self.try_dispersed(&mut flight, &c, m, self.angles[angle]) }
        }))
    }
}
