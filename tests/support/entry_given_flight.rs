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
}

fn horizontal(s: &State3) -> f64 {
    let up = s.r.normalize();
    (s.v - up * s.v.dot(&up)).norm()
}

pub fn try_fly(m: &Mission, watch: &mut dyn FnMut(&Seen)) -> Result<Arrival, InputError> {
    let dt = GUIDANCE_PERIOD / f64::from(m.steps);
    let end = |s: &State3, leg: Leg, sigma: f64| m.onboard.try_predict(s, leg, sigma, 1.0);
    let (mut s, mut leg, mut h) = (m.start, m.leg, ellipsoid_height(&m.start.r));
    let first = m.onboard.try_bank(&s, leg, m.side, m.target)?;
    let [upright, sideways] = [0.0, m.side * core::f64::consts::FRAC_PI_2].map(|b| m.truth.try_predict(&s, leg, b, 1.0).map(|p| p.range));
    let (upright, sideways) = (upright?, sideways?);
    let reach_truth = [upright.min(sideways), upright.max(sideways)];
    let flip = end(&s, leg, first.sigma)?;
    let (allowed, allowed_horizontal) = (flip.state.v.norm() * GUIDANCE_PERIOD, horizontal(&flip.state) * GUIDANCE_PERIOD);
    let mut plan = Reversals::try_new(m.corridor.crossrange(&flip.state.r), allowed, MOST_RATIO)?;
    if m.lateral == Lateral::NeverReverse {
        plan.left = 0;
    }
    let planned = plan.left;
    let (mut side, mut range, mut reversals, mut without_lift) = (m.side, 0.0, Vec::new(), 0);
    for cycle in 0..LONGEST {
        let t0 = f64::from(cycle) * GUIDANCE_PERIOD;
        let command = m.onboard.try_bank(&s, leg, side, m.target - range)?;
        without_lift += u32::from(command.reach[1] - command.reach[0] < allowed);
        let mut sigma = command.sigma;
        if plan.left > 0 {
            let [kept, mirrored] = [sigma, -sigma].map(|b| end(&s, leg, b).map(|p| m.corridor.crossrange(&p.state.r)));
            let (kept, mirrored) = (kept?, mirrored?);
            let (now, next) = if m.lateral == Lateral::WrongWay {
                let now = plan.ratio(kept).is_some_and(|k| kept.abs() < k * mirrored.abs());
                (now, Reversals { left: plan.left - u32::from(now), ..plan })
            } else {
                plan.decide(kept, mirrored)
            };
            plan = next;
            if now {
                (side, sigma) = (-side, -sigma);
                let density = m.truth.air.try_air(h)?.density;
                reversals.push(Reversal { t: t0, sigma, dynamic_pressure: 0.5 * density * s.v.norm_squared() });
            }
        }
        for k in 0..m.steps {
            let (n, then) = m.truth.try_step(&s, leg, sigma, dt)?;
            let (h_next, part, t) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r), t0 + f64::from(k + 1) * dt);
            if h_next <= m.truth.h_flip {
                let f = ((h - m.truth.h_flip) / (h - h_next)).clamp(0.0, 1.0);
                let state = State3 { r: s.r + (n.r - s.r) * f, v: s.v + (n.v - s.v) * f };
                watch(&Seen { t: t - (1.0 - f) * dt, state, leg, sigma });
                return Ok(Arrival { state, t: t - (1.0 - f) * dt, range_error: range + f * part - m.target, crossrange: m.corridor.crossrange(&state.r), allowed, allowed_horizontal, reach: first.reach, reach_truth, planned, reversals, without_lift });
            }
            watch(&Seen { t, state: n, leg: then, sigma });
            (s, leg, h) = (n, then, h_next);
            range += part;
        }
    }
    Err(InputError::NonFiniteResult("the entry does not end"))
}

/// A course with the Earth of C50.
pub fn course<'a>(body: &'a dyn EntryBody, air: &'a dyn EntryAir, h_flip: f64) -> Course<'a> {
    Course { body, air, env: ENV, h_flip }
}

pub const STEPS: u32 = STEPS_PER_PERIOD;
