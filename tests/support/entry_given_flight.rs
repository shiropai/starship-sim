// One guided entry of C136 part 1 (method, sections 4 and 5).
#![allow(dead_code)]

use super::entry_c50::{ENV, GUIDANCE_PERIOD, STEPS_PER_PERIOD};
use starship_core::check::InputError;
use starship_core::gnc::entry3d::{ellipsoid_height, track_length, State3};
use starship_core::gnc::entry_range::{Corridor, Course, EntryAir, EntryBody, Leg, Reversals};

/// Largest ratio K of the plan of reversals (example of the paper) 【本專案自訂】.
pub const MOST_RATIO: f64 = 4.0;
/// Longest flight [guidance periods].
const LONGEST: u32 = 5_000;

/// Which lateral logic flies: the last two are broken on purpose (check 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lateral {
    Smith,
    NeverReverse,
    WrongWay,
}

/// First: looked at every 2 s only (first round, check 3 not passed). Second:
/// method, section 11 (rulings 105 and 106).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    First,
    Second,
}

pub struct Mission<'a> {
    pub onboard: Course<'a>,
    pub truth: Course<'a>,
    pub start: State3,
    pub leg: Leg,
    /// Range to the flip [m].
    pub target: f64,
    pub corridor: Corridor,
    pub side: f64,
    pub lateral: Lateral,
    pub version: Version,
    pub steps: u32,
}

/// What is told after every step.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub t: f64,
    pub state: State3,
    pub leg: Leg,
    pub sigma: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Reversal {
    pub t: f64,
    pub sigma: f64,
    pub dynamic_pressure: f64,
}

#[derive(Clone, Debug)]
pub struct Arrival {
    pub state: State3,
    pub t: f64,
    /// Flown range less the target [m], and crossrange at the flip [m].
    pub range_error: f64,
    pub crossrange: f64,
    /// Allowed crossrange χ_f, and the same from the horizontal speed [m].
    pub allowed: f64,
    pub allowed_horizontal: f64,
    /// Range of the first prediction at 0 and 90 deg, nearer first [m].
    pub reach: [f64; 2],
    /// The same in the air that is flown through (ruling 104).
    pub reach_truth: [f64; 2],
    pub planned: u32,
    pub reversals: Vec<Reversal>,
    /// Cycles in which both ends of the bank gave ranges closer than χ_f.
    pub without_lift: u32,
    /// Second version: plans made anew, and cycles that kept the last bank.
    pub replanned: u32,
    pub held: u32,
}

fn horizontal(s: &State3) -> f64 {
    let up = s.r.normalize();
    (s.v - up * s.v.dot(&up)).norm()
}

/// The guidance between two cycles.
#[derive(Clone, Copy)]
struct Memory {
    side: f64,
    plan: Reversals,
    /// Size of the last bank [rad]; None before the first cycle.
    bank: Option<f64>,
    without_lift: u32,
    replanned: u32,
    held: u32,
}

/// Bank of the coming 2 s: `before` until `turn` [s], if there is one, then the
/// same to the other side.
#[derive(Debug, Clone, Copy)]
pub struct Order {
    pub before: f64,
    pub turn: Option<f64>,
}

/// Where in a piece the reversal falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    No,
    AtStart,
    /// Exactly at the end of the 2 s: the next cycle flies the other bank.
    AtEnd,
}

/// Piece of the coming 2 s with one bank: length [s], end [s from the start].
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub length: f64,
    pub end: f64,
    pub sigma: f64,
    pub turn: Turn,
}

/// The coming 2 s in `steps` steps, one of them cut where the bank reverses.
pub fn pieces(steps: u32, t0: f64, order: Order) -> Vec<Piece> {
    let dt = GUIDANCE_PERIOD / f64::from(steps);
    let turn = order.turn.unwrap_or(f64::INFINITY);
    (0..steps).flat_map(|k| {
        let (from, to) = (f64::from(k) * dt, f64::from(k + 1) * dt);
        let whole = |sigma: f64, turn: Turn| vec![Piece { length: dt, end: t0 + to, sigma, turn }];
        if turn <= from {
            whole(-order.before, if turn == from { Turn::AtStart } else { Turn::No })
        } else if turn >= to {
            whole(order.before, if k + 1 == steps && order.turn.is_some() { Turn::AtEnd } else { Turn::No })
        } else {
            vec![Piece { length: turn - from, end: t0 + turn, sigma: order.before, turn: Turn::No }, Piece { length: to - turn, end: t0 + to, sigma: -order.before, turn: Turn::AtStart }]
        }
    }).collect()
}

impl Mission<'_> {
    fn try_end(&self, s: &State3, leg: Leg, sigma: f64) -> Result<f64, InputError> {
        self.onboard.try_predict(s, leg, sigma, 1.0).map(|p| self.corridor.crossrange(&p.state.r))
    }

    fn try_order(&self, s: &State3, leg: Leg, left: f64, m: Memory) -> Result<(Order, Memory), InputError> {
        let command = self.onboard.try_bank(s, leg, m.side, left)?;
        let flat = command.reach[1] - command.reach[0] < m.plan.allowed;
        let kept_bank = m.bank.filter(|_| flat && self.version == Version::Second);
        let bank = kept_bank.unwrap_or(command.sigma.abs());
        let m = Memory { bank: Some(bank), without_lift: m.without_lift + u32::from(flat), held: m.held + u32::from(kept_bank.is_some()), ..m };
        let sigma = m.side * bank;
        let (turn, m) = match self.version {
            Version::First => self.try_first(s, leg, sigma, m)?,
            Version::Second => self.try_second(s, leg, sigma, m)?,
        };
        Ok((Order { before: sigma, turn }, m))
    }

    fn try_first(&self, s: &State3, leg: Leg, sigma: f64, m: Memory) -> Result<(Option<f64>, Memory), InputError> {
        if m.plan.left == 0 {
            return Ok((None, m));
        }
        let (kept, mirrored) = (self.try_end(s, leg, sigma)?, self.try_end(s, leg, -sigma)?);
        let (now, plan) = if self.lateral == Lateral::WrongWay {
            let now = m.plan.ratio(kept).is_some_and(|k| kept.abs() < k * mirrored.abs());
            (now, Reversals { left: m.plan.left - u32::from(now), ..m.plan })
        } else {
            m.plan.decide(kept, mirrored)
        };
        Ok((now.then_some(0.0), Memory { plan, side: if now { -m.side } else { m.side }, ..m }))
    }

    fn try_second(&self, s: &State3, leg: Leg, sigma: f64, m: Memory) -> Result<(Option<f64>, Memory), InputError> {
        if self.lateral == Lateral::NeverReverse {
            return Ok((None, m));
        }
        let kept = self.try_end(s, leg, sigma)?;
        let Some(plan) = m.plan.try_plan_for(kept, MOST_RATIO)? else { return Ok((None, m)) };
        let m = Memory { plan, replanned: m.replanned + u32::from(m.plan.left == 0), ..m };
        let mirrored = |time: f64| {
            let (s, leg) = self.onboard.try_after(s, leg, sigma, time)?;
            self.try_end(&s, leg, -sigma)
        };
        let turn = if self.lateral == Lateral::WrongWay {
            // the two crossranges change places; `kept` does not move with time
            plan.try_moment(mirrored(0.0)?, GUIDANCE_PERIOD, &|_| Ok(kept))?
        } else {
            plan.try_moment(kept, GUIDANCE_PERIOD, &mirrored)?
        };
        if turn.is_none() {
            return Ok((None, m));
        }
        Ok((turn, Memory { side: -m.side, plan: Reversals { left: plan.left - 1, ..plan }, ..m }))
    }
}

pub fn try_fly(m: &Mission, watch: &mut dyn FnMut(&Seen)) -> Result<Arrival, InputError> {
    let (mut s, mut leg, mut h) = (m.start, m.leg, ellipsoid_height(&m.start.r));
    let first = m.onboard.try_bank(&s, leg, m.side, m.target)?;
    let [upright, sideways] = [0.0, m.side * core::f64::consts::FRAC_PI_2].map(|b| m.truth.try_predict(&s, leg, b, 1.0).map(|p| p.range));
    let (upright, sideways) = (upright?, sideways?);
    let reach_truth = [upright.min(sideways), upright.max(sideways)];
    let flip = m.onboard.try_predict(&s, leg, first.sigma, 1.0)?;
    let (allowed, allowed_horizontal) = (flip.state.v.norm() * GUIDANCE_PERIOD, horizontal(&flip.state) * GUIDANCE_PERIOD);
    let plan = Reversals::try_new(m.corridor.crossrange(&flip.state.r), allowed, MOST_RATIO)?;
    let plan = if m.lateral == Lateral::NeverReverse { Reversals { left: 0, ..plan } } else { plan };
    let mut memory = Memory { side: m.side, plan, bank: None, without_lift: 0, replanned: 0, held: 0 };
    let (mut range, mut reversals) = (0.0, Vec::new());
    for cycle in 0..LONGEST {
        let t0 = f64::from(cycle) * GUIDANCE_PERIOD;
        let (order, next) = m.try_order(&s, leg, m.target - range, memory)?;
        memory = next;
        let reversal = |s: &State3, h: f64| -> Result<Reversal, InputError> {
            let density = m.truth.air.try_air(h)?.density;
            Ok(Reversal { t: t0 + order.turn.unwrap_or(0.0), sigma: -order.before, dynamic_pressure: 0.5 * density * s.v.norm_squared() })
        };
        for Piece { length, end: t, sigma, turn } in pieces(m.steps, t0, order) {
            if turn == Turn::AtStart {
                reversals.push(reversal(&s, h)?);
            }
            let (n, then) = m.truth.try_step(&s, leg, sigma, length)?;
            let (h_next, part) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
            if h_next <= m.truth.h_flip {
                let f = ((h - m.truth.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                let t = t - (1.0 - f) * length;
                watch(&Seen { t, state, leg, sigma });
                return Ok(Arrival { state, t, range_error: range + f * part - m.target, crossrange: m.corridor.crossrange(&state.r), allowed, allowed_horizontal, reach: first.reach, reach_truth, planned: plan.left, reversals, without_lift: memory.without_lift, replanned: memory.replanned, held: memory.held });
            }
            watch(&Seen { t, state: n, leg: then, sigma });
            (s, leg, h) = (n, then, h_next);
            range += part;
            if turn == Turn::AtEnd {
                reversals.push(reversal(&s, h)?);
            }
        }
    }
    Err(InputError::NonFiniteResult("the entry does not end"))
}

/// A course with the Earth of C50.
pub fn course<'a>(body: &'a dyn EntryBody, air: &'a dyn EntryAir, h_flip: f64) -> Course<'a> {
    Course { body, air, env: ENV, h_flip }
}

pub const STEPS: u32 = STEPS_PER_PERIOD;
