// The search for the gains of C111 over everything there is to look at, in shares
// (method, section 3; ruling 128, sections 3 and 5): a few looks at every cell, whole
// sweeps for the cells with the highest bounds, and the check of the chosen one.
// Needs the modules `ascent_gains` and `ascent_sampled` in the test that uses it.
#![allow(dead_code)]

use super::ascent_gains::{Bound, Cell, Look, PASSES};
use super::ascent_sampled::holds;
use starship_core::check::InputError;
use starship_core::gnc::margins::Margin;
use starship_core::determinism::SplitMix64;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The looks of one member at (moment, angle).
pub type Open<'a> = Box<dyn FnMut(usize, usize) -> Result<Vec<Look>, InputError> + 'a>;

/// Everything there is to look at: members, each with its moments and angles, and at
/// each of these `LOOKS` looks: both planes, each with both actuators in turn.
pub trait Source: Sync {
    fn total(&self) -> usize;
    /// The model of the flight computer itself (condition 1).
    fn is_nominal(&self, member: usize) -> bool;
    /// Time [s] of every moment, and whether twice the distance keeps it.
    fn times(&self, member: usize) -> Vec<(f64, bool)>;
    fn angles(&self, member: usize) -> usize;
    fn try_open(&self, member: usize) -> Result<Open<'_>, InputError>;
}

pub const LOOKS: usize = 4;
const MOST_ANGLES: usize = 8;
const MOST_MOMENTS: usize = 1024;

/// Where a look is: one number for a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub member: usize,
    pub moment: usize,
    pub angle: usize,
    pub look: usize,
}

impl Place {
    pub fn number(self) -> usize {
        assert!(self.moment < MOST_MOMENTS && self.angle < MOST_ANGLES && self.look < LOOKS);
        ((self.member * MOST_MOMENTS + self.moment) * MOST_ANGLES + self.angle) * LOOKS + self.look
    }
    pub fn of(n: usize) -> Self {
        let (rest, look) = (n / LOOKS, n % LOOKS);
        let (rest, angle) = (rest / MOST_ANGLES, rest % MOST_ANGLES);
        Self { member: rest / MOST_MOMENTS, moment: rest % MOST_MOMENTS, angle, look }
    }
}

pub fn try_look_at(source: &dyn Source, n: usize) -> Result<Look, InputError> {
    let p = Place::of(n);
    try_four(&mut source.try_open(p.member)?, p.moment, p.angle).map(|x| x[p.look])
}

fn try_four(open: &mut Open, moment: usize, angle: usize) -> Result<Vec<Look>, InputError> {
    let looks = open(moment, angle)?;
    if looks.len() == LOOKS { Ok(looks) } else { Err(InputError::OutOfDomain("number of looks")) }
}

/// `each` for every member on `threads` threads; the first error ends it.
pub fn try_across<T: Send>(members: &[usize], threads: usize, each: impl Fn(usize) -> Result<T, InputError> + Sync) -> Result<Vec<T>, InputError> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(members.len())));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| while let Some(m) = members.get(next.fetch_add(1, Ordering::Relaxed)) {
                let got = each(*m);
                if got.is_err() {
                    next.store(members.len(), Ordering::Relaxed);
                }
                out.lock().unwrap().push((*m, got));
            });
        }
    });
    let mut all = out.into_inner().unwrap();
    // the same order whatever the threads did
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

pub fn share_of(total: usize, share: usize, shares: usize) -> Vec<usize> {
    assert!(share < shares, "share {share} of {shares}");
    (share..total).step_by(shares).collect()
}

/// One member in so many is looked at for the first bounds, at so many places; the
/// nominal ones always, at more. These numbers change the time and nothing else.
const SPARSE: usize = 4;
const PLACES: usize = 4;
const NOMINAL_PLACES: usize = 20;

/// First bounds of every cell from a few places. A cell that has failed is left.
pub fn try_few(source: &dyn Source, cells: &[Cell], members: &[usize], seed: u64, threads: usize) -> Result<Vec<Bound>, InputError> {
    let each = |member: usize| -> Result<Vec<Bound>, InputError> {
        let mut random = SplitMix64(seed ^ member as u64);
        let mut below = |n: usize| (random.next_u64() % n as u64) as usize;
        let mut bounds: Vec<Bound> = cells.iter().map(|c| Bound::unknown(*c)).collect();
        let nominal = source.is_nominal(member);
        if !nominal && below(SPARSE) != 0 {
            return Ok(bounds);
        }
        let (moments, angles, mut open) = (source.times(member).len(), source.angles(member), source.try_open(member)?);
        for _ in 0..if nominal { NOMINAL_PLACES } else { PLACES } {
            let (moment, angle) = (below(moments), below(angles));
            for (look, l) in try_four(&mut open, moment, angle)?.iter().enumerate() {
                let n = Place { member, moment, angle, look }.number();
                for b in bounds.iter_mut().filter(|b| b.score >= PASSES) {
                    *b = b.try_with(n, l.try_judge(&b.cell)?.score)?;
                }
            }
        }
        Ok(bounds)
    };
    Ok(together(cells, &try_across(members, threads, each)?, false))
}

/// Every look of `members` at every one of `cells`.
pub fn try_whole(source: &dyn Source, cells: &[Cell], members: &[usize], threads: usize) -> Result<Vec<Bound>, InputError> {
    let each = |member: usize| -> Result<Vec<Bound>, InputError> {
        let mut bounds: Vec<Bound> = cells.iter().map(|c| Bound::unknown(*c)).collect();
        let mut open = source.try_open(member)?;
        for (moment, angle) in places(source, member) {
            for (look, l) in try_four(&mut open, moment, angle)?.iter().enumerate() {
                let n = Place { member, moment, angle, look }.number();
                for b in &mut bounds {
                    *b = b.try_with(n, l.try_judge(&b.cell)?.score)?;
                }
            }
        }
        Ok(bounds)
    };
    Ok(together(cells, &try_across(members, threads, each)?, true))
}

fn places(source: &dyn Source, member: usize) -> impl Iterator<Item = (usize, usize)> {
    let (moments, angles) = (source.times(member).len(), source.angles(member));
    (0..moments).flat_map(move |m| (0..angles).map(move |a| (m, a)))
}

fn together(cells: &[Cell], parts: &[Vec<Bound>], whole: bool) -> Vec<Bound> {
    cells.iter().enumerate().map(|(i, c)| {
        let all = parts.iter().map(|p| p[i]).fold(Bound::unknown(*c), |a, b| {
            let least = if (b.score, b.look) < (a.score, a.look) { b } else { a };
            Bound { seen: a.seen + b.seen, ..least }
        });
        Bound { whole, ..all }
    }).collect()
}

/// A smallest value and where it is.
pub type Least = (f64, usize);
pub const NOTHING: Least = (f64::INFINITY, usize::MAX);

fn lower(a: Least, b: Least) -> Least {
    if b < a { b } else { a }
}

/// Smallest margins: gain at low and high frequency [dB], phase [deg].
pub type Three = [Least; 3];

/// What the chosen gains give at every moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub looks: usize,
    /// Score below 1, and sampled model that does not hold: how many, and the first.
    pub failed: (usize, usize),
    pub not_held: (usize, usize),
    /// [nominal, dispersed][all moments, twice as far apart]
    pub margins: [[Three; 2]; 2],
    /// Combinations (a member with one of the actuators) with a slow drift in either
    /// plane at any place, and the looks; the fastest [1/s], negative so that it is a
    /// `Least`.
    pub drifting: (usize, usize),
    /// "Drift just held" (ruling 130, section 7): turned back by the air, no unstable
    /// root, and nearer to a drift than the gain margin asked for; combinations and
    /// looks, and the smallest distance [dB].
    pub just_held: (usize, usize),
    pub to_drift: Least,
    pub fastest: Least,
    /// Gain crossovers that belong to the drift (ruling 131): combinations with one,
    /// how many there are, the smallest phase [deg] and the highest frequency [rad/s],
    /// negative.
    pub slow: (usize, usize),
    pub slow_phase: Least,
    pub slow_highest: Least,
    /// Attitude without a gain crossover: no delay to try, counted in `failed` too.
    pub no_crossover: (usize, usize),
    /// Largest sum of the growth over one ascent at the first angle: its negative
    /// logarithm, growing motion only.
    pub growth: Least,
}

impl Checked {
    pub const NOTHING: Self = Self { looks: 0, failed: (0, usize::MAX), not_held: (0, usize::MAX), margins: [[[NOTHING; 3]; 2]; 2], drifting: (0, 0), just_held: (0, 0), to_drift: NOTHING, fastest: NOTHING, slow: (0, 0), slow_phase: NOTHING, slow_highest: NOTHING, no_crossover: (0, usize::MAX), growth: NOTHING };

    pub fn and(&self, o: &Self) -> Self {
        let count = |a: (usize, usize), b: (usize, usize)| (a.0 + b.0, a.1.min(b.1));
        Self {
            looks: self.looks + o.looks,
            failed: count(self.failed, o.failed),
            not_held: count(self.not_held, o.not_held),
            margins: std::array::from_fn(|i| std::array::from_fn(|j| std::array::from_fn(|k| lower(self.margins[i][j][k], o.margins[i][j][k])))),
            drifting: (self.drifting.0 + o.drifting.0, self.drifting.1 + o.drifting.1),
            just_held: (self.just_held.0 + o.just_held.0, self.just_held.1 + o.just_held.1),
            to_drift: lower(self.to_drift, o.to_drift),
            fastest: lower(self.fastest, o.fastest),
            slow: (self.slow.0 + o.slow.0, self.slow.1 + o.slow.1),
            slow_phase: lower(self.slow_phase, o.slow_phase),
            slow_highest: lower(self.slow_highest, o.slow_highest),
            no_crossover: count(self.no_crossover, o.no_crossover),
            growth: lower(self.growth, o.growth),
        }
    }

    /// Ruling 128, section 3 (2): with half the distance of the moments the smallest
    /// margins may move by 0.1 dB and 0.5 deg; otherwise everything needs the finer ones.
    pub fn needs_finer(&self) -> bool {
        self.margins.iter().any(|[fine, coarse]| (0..3).any(|k| {
            // both without a limit is no change
            fine[k].0 != coarse[k].0 && !(coarse[k].0 - fine[k].0 <= if k == 2 { 0.5 } else { 0.1 })
        }))
    }
}

fn number(m: Margin) -> f64 {
    if let Margin::Value(v) = m { v } else { f64::INFINITY }
}

/// Every look of `members` with the gains of `cell`: margins, and the plane sampled at
/// 50 Hz with the gains times and divided by the factor that is asked for.
pub fn try_check(source: &dyn Source, cell: &Cell, members: &[usize], threads: usize) -> Result<Checked, InputError> {
    let each = |member: usize| -> Result<Checked, InputError> {
        let (times, nominal, mut open) = (source.times(member), usize::from(!source.is_nominal(member)), source.try_open(member)?);
        let mut out = Checked::NOTHING;
        // sum of the growth, and the last moment, for each look at the first angle
        let mut grown = [(0.0f64, 0.0f64); LOOKS];
        let mut drifts = [[false; LOOKS / 2]; 3];
        for (moment, angle) in places(source, member) {
            for (look, l) in try_four(&mut open, moment, angle)?.iter().enumerate() {
                let n = Place { member, moment, angle, look }.number();
                let j = l.try_judge(cell)?;
                let factor = 10f64.powf(l.required.gain_db / 20.0);
                let held = holds(&l.plane, &l.actuator, &l.try_gains(cell)?, &[1.0 / factor, 1.0, factor]);
                // turned back by the air: the smaller of the whole plane and of the attitude alone
                let all = [Some(j.whole), j.path.map(|p| p.attitude)];
                let three: Three = std::array::from_fn(|k| (all.iter().flatten().map(|m| number([m.low_frequency_db, m.high_frequency_db, m.phase_deg][k])).fold(f64::INFINITY, f64::min), n));
                let mut margins = [[[NOTHING; 3]; 2]; 2];
                margins[nominal] = [three, if times[moment].1 { three } else { [NOTHING; 3] }];
                let drift = j.path.and_then(|p| p.root);
                let root = drift.unwrap_or(0.0);
                let to_drift = j.path.filter(|p| p.root.is_none()).map_or(f64::INFINITY, |p| number(p.to_drift_db));
                let just_held = to_drift < l.required.gain_db;
                drifts[0][look % 2] |= drift.is_some();
                drifts[1][look % 2] |= just_held;
                let slow = j.path.map(|p| p.slow).filter(|s| s.count > 0);
                drifts[2][look % 2] |= slow.is_some();
                let mut growth = NOTHING;
                if angle == 0 {
                    let (sum, last) = grown[look];
                    let step = if moment == 0 { times[0].0 } else { times[moment].0 - times[moment - 1].0 };
                    grown[look] = (sum + 0.5 * (last + root) * step, root);
                    growth = (-grown[look].0, n);
                }
                let one = |bad: bool| if bad { (1, n) } else { (0, usize::MAX) };
                out = out.and(&Checked { looks: 1, failed: one(!(j.score >= PASSES)), not_held: one(!held), margins, drifting: (0, usize::from(drift.is_some())), just_held: (0, usize::from(just_held)), to_drift: if just_held { (to_drift, n) } else { NOTHING }, fastest: if drift.is_some() { (-root, n) } else { NOTHING },
                    slow: (0, slow.map_or(0, |s| s.count)), slow_phase: slow.map_or(NOTHING, |s| (number(s.phase_deg), n)), slow_highest: slow.map_or(NOTHING, |s| (-s.highest, n)), no_crossover: one(j.no_crossover), growth });
            }
        }
        [out.drifting.0, out.just_held.0, out.slow.0] = drifts.map(|d| d.iter().filter(|d| **d).count());
        Ok(out)
    };
    Ok(try_across(members, threads, each)?.iter().fold(Checked::NOTHING, |a, b| a.and(b)))
}
