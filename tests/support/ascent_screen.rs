// Choice of the gusts a combination is flown in (C111 method, section 5.2,
// rulings 103 and 111): at the heights of every gust the static picture on the
// path without wind; the three gusts that ask for most deflection and the one that
// comes closest to the edge of the tables.
#![allow(dead_code)]

use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::mission::attitude_flight::{AttitudeFlight, GustShape, Setup};
use starship_core::mission::gravity_turn::try_follow;
use starship_core::physics::BodyState;

/// One point of the path without wind.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub t: f64,
    /// Height above the geoid [m].
    pub height: f64,
    pub state: BodyState,
    pub axis: Vector3<f64>,
}

/// Step [s] of an ideal path that is asked for in steps of `dt`: with limits on the
/// command that of the flight computer, for they act once in each of its periods, and a
/// longer step would lag behind by half of itself.
pub fn step_of(setup: &Setup, dt: f64) -> f64 {
    setup.command_limits.map_or(dt, |_| setup.law.period.min(dt))
}

/// The path of `setup` with an ideal attitude, a point every `dt` [s] and the last one.
pub fn try_path(setup: &Setup, propellant: f64, dt: f64) -> Result<Vec<Point>, InputError> {
    let mut path = Vec::new();
    let step = step_of(setup, dt);
    let (each, mut steps, mut last) = ((dt / step).round() as usize, 0, None);
    let probe = AttitudeFlight::try_new(setup.clone(), propellant)?;
    let mut failed = None;
    try_follow(setup, propellant, step, |t, state, axis| match probe.try_height(t, state) {
        Ok(height) => {
            steps += 1;
            last = Some(Point { t, height, state: *state, axis: *axis });
            path.extend(last.filter(|_| steps % each == 0));
        }
        Err(e) => failed = Some(e),
    })?;
    path.extend(last.filter(|_| steps % each != 0));
    failed.map_or(Ok(path), Err)
}

/// The point at `height`, linear between its neighbours; the first or last
/// point outside.
pub fn at_height(path: &[Point], height: f64) -> Point {
    let i = path.partition_point(|p| p.height < height);
    if i == 0 || i == path.len() {
        return path[i.min(path.len() - 1)];
    }
    let (a, b) = (&path[i - 1], &path[i]);
    let f = (height - a.height) / (b.height - a.height);
    let state = BodyState { r: a.state.r.lerp(&b.state.r, f), v: a.state.v.lerp(&b.state.v, f), m: a.state.m + f * (b.state.m - a.state.m), ..a.state };
    Point { t: a.t + f * (b.t - a.t), height, state, axis: a.axis.lerp(&b.axis, f).normalize() }
}

/// What one gust does at worst: deflection asked for over the limit, and angle of
/// attack over the largest of the tables. Outside the tables the first is not
/// known (0) and the second infinite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Severity {
    pub trim: f64,
    pub edge: f64,
}

/// Points looked at along the plateau of a gust.
const POINTS: usize = 3;

pub fn try_severity(flight: &mut AttitudeFlight, path: &[Point], limit: f64, widest: impl Fn(f64) -> Option<f64>, gust: &GustShape) -> Result<Severity, InputError> {
    let axis = &gust.speed.axes[0];
    let top = gust.speed.values.iter().copied().fold(0.0, f64::max);
    let full: Vec<f64> = axis.iter().zip(&gust.speed.values).filter(|(_, v)| **v >= top).map(|(h, _)| *h).collect();
    let (from, to) = (full[0], full[full.len() - 1]);
    (0..POINTS).try_fold(Severity { trim: 0.0, edge: 0.0 }, |worst, i| {
        let p = at_height(path, from + (to - from) * i as f64 / (POINTS - 1) as f64);
        let Some(c) = flight.try_static(p.t, &p.state, &p.axis, vec![gust.clone()])? else {
            return Ok(Severity { edge: f64::INFINITY, ..worst });
        };
        let edge = widest(c.mach).map_or(f64::INFINITY, |w| c.alpha.norm() / w);
        Ok(Severity { trim: worst.trim.max(c.trim.norm() / limit), edge: worst.edge.max(edge) })
    })
}

/// Gusts chosen by their most deflection, before the one at the edge.
pub const BY_TRIM: usize = 3;

/// (chosen, the next one by deflection that was not chosen), as indices. Equal
/// values keep the order of the list.
pub fn choose(all: &[Severity]) -> (Vec<usize>, Option<usize>) {
    let order = |key: fn(&Severity) -> f64| {
        let mut i: Vec<usize> = (0..all.len()).collect();
        i.sort_by(|a, b| key(&all[*b]).total_cmp(&key(&all[*a])));
        i
    };
    let by_trim = order(|s| s.trim);
    let first: Vec<usize> = by_trim.iter().copied().take(BY_TRIM).collect();
    let edge = order(|s| s.edge).into_iter().find(|i| !first.contains(i));
    let chosen: Vec<usize> = first.into_iter().chain(edge).collect();
    let next = by_trim.into_iter().find(|i| !chosen.contains(i));
    (chosen, next)
}
