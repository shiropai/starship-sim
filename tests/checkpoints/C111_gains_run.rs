//! C111: the search for the gains in shares, step by step as on GitHub (method,
//! section 3; ruling 128, sections 3 and 5). What runs in the ordinary tests uses
//! made-up vehicles, or only counts what there is of Starship: NO margin of
//! Starship is computed there. The ignored step does, and is for the formal run.
//!
//! Pass (fixed before the first run):
//!  1. few places, then rounds in shares through the files, names the same cell, score
//!     and look as one loop over everything; 1 and 4 shares and 1 and 3 threads give
//!     the same bits;
//!  2. files of another program, a missing or a double share are refused;
//!  3. the check of the chosen cell: counts, smallest margins and growth are those of
//!     one loop; a cell that fails and a vehicle that the sampled model does not hold
//!     are found; margins that move by more than 0.1 dB or 0.5 deg ask for finer moments;
//!  4. the jobs of the workflow one after the other, with rounds to spare, give the same
//!     cell and a verdict; when no cell can pass the verdict says that nothing is chosen;
//!  5. Starship: 49,152 combinations and four nominal paths; every path has moments at
//!     most 2 s apart, at every Mach node of the tables it passes, on both sides of
//!     Mach 0.3, at the largest dynamic pressure and on both sides of the cutoff; the
//!     angle and the offset lie in the plane that is asked for; at every one of the
//!     96 ends the turning is damped, or driven, and never neither, so that no pole of the attitude alone lies on
//!     the imaginary axis, where the Nyquist count refuses;
//!  6. ruling 133: where the force of the body passes the centre of mass the offset
//!     changes its side, which is our choice of the worst; on both sides of that
//!     angle, for both signs, the slopes are those of the table with one side kept,
//!     within 1e-6. The first formal run (52640685314) gave every cell the score 0 at
//!     one such place;
//!  7. ruling 153, section 4: with angles beyond 10 deg only these are looked at, at every
//!     moment up to Mach 0.4 and at no other, and at 12.5, 14.9 and 19.9 deg every one of
//!     the 96 ends has a model there in both planes.
//! NOT covered: margins of Starship.

#[path = "../support/ascent_cases.rs"]
mod ascent_cases;
#[path = "../support/ascent_gain_files.rs"]
mod ascent_gain_files;
#[path = "../support/ascent_gains.rs"]
mod ascent_gains;
#[path = "../support/ascent_looks.rs"]
mod ascent_looks;
#[path = "../support/ascent_sampled.rs"]
mod ascent_sampled;
#[path = "../support/ascent_screen.rs"]
mod ascent_screen;
#[path = "../support/ascent_sweep.rs"]
mod ascent_sweep;
#[path = "../support/ascent_turns.rs"]
mod ascent_turns;
#[path = "../support/ascent_wind.rs"]
mod ascent_wind;
#[path = "../support/booster_stage.rs"]
mod booster_stage;
#[path = "../support/stack_aero.rs"]
mod stack_aero;

use ascent_gain_files::{checked_json, checked_of, choice_json, next_cells, renewed, text, try_joined, try_read, verdict_json};
use ascent_gains::{choose, grid, ranked, try_harden, Bound, Cell, Choice, Look};
use ascent_looks::{Combinations, ANGLES};
use ascent_sweep::{share_of, try_check, try_few, try_look_at, try_whole, Checked, Open, Place, Source, LOOKS};
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::gnc::ascent_linear::AscentPlane;
use starship_core::gnc::ascent_margins::{DISPERSED, UNDISPERSED};
use starship_core::gnc::attitude::{Actuator, Plant};

const SEED: u64 = 128;
/// Of the slow actuator, a tenth of which is the highest frequency [Hz].
const BANDWIDTH: f64 = 3.0;

/// Made-up vehicles: 40 members and a nominal one, 6 moments, 2 angles.
struct MadeUp {
    worst: f64,
}

impl Source for MadeUp {
    fn total(&self) -> usize {
        41
    }
    fn is_nominal(&self, member: usize) -> bool {
        member == 40
    }
    fn times(&self, _: usize) -> Vec<(f64, bool)> {
        (1..=6).map(|i| (10.0 * f64::from(i), i % 2 == 0)).collect()
    }
    fn angles(&self, member: usize) -> usize {
        if self.is_nominal(member) { 1 } else { 2 }
    }
    fn try_open(&self, member: usize) -> Result<Open<'_>, InputError> {
        Ok(Box::new(move |moment, angle| {
            let nominal = self.is_nominal(member);
            let part = |n: usize, of: usize| (member / n % of) as f64 / (of - 1) as f64;
            let believed = Plant { inertia: 4.0e9 - 3.0e8 * moment as f64, aero_moment: 1.5e8 * moment as f64, control_moment: 1.5e9 };
            Ok((0..LOOKS).map(|i| {
                let (inertia, air) = if nominal { (believed.inertia, believed.aero_moment) } else { (believed.inertia * (0.7 + 0.7 * part(1, 4)), believed.aero_moment * (1.0 - self.worst * part(4, 5)) + 5e7 * angle as f64) };
                // one in five drifts slowly: turned back by the air, |L(0)| well below 1
                let (air, normal_force) = if !nominal && member / 4 % 5 == 4 { (-1.4e8, 3.0e6) } else { (air, 9.0e6) };
                let plane = AscentPlane { mass: 4.0e6, inertia, airspeed: 100.0 + 200.0 * moment as f64, axial: 7.0e7, normal_force, aero_moment: air, rate_moment: -1.0e6 - 3.0e7 * part(20, 2), rate_force: 2.0e6, control_force: 3.0e7, control_moment: 1.5e9, swing_force: 6.5e4, swing_moment: 3.4e6 };
                let actuator = Actuator { frequency: [18.0, 25.0][i % 2], damping: 0.5, rate_limit: 1.0, angle_limit: 1.0 };
                Look { plane, actuator, period: ascent_sampled::PERIOD, believed, required: if nominal { UNDISPERSED } else { DISPERSED } }
            }).collect())
        }))
    }
}

fn head(step: &str, share: usize, shares: usize) -> Value {
    json!({ "step": step, "commit": "made up", "share": share, "shares": shares })
}

/// Rounds until it is settled, everything through files, `shares` at a time.
fn search(source: &dyn Source, cells: &[Cell], shares: usize, threads: usize) -> (Vec<Bound>, usize) {
    let through = |step: &str, make: &dyn Fn(&[usize]) -> Vec<Bound>| {
        let files: Vec<String> = (0..shares).map(|i| text(&head(step, i, shares), &make(&share_of(source.total(), i, shares)))).collect();
        try_joined(&files, &head(step, 0, shares)).unwrap()
    };
    let harden = |state: &[Bound]| try_harden(state, |n, c| Ok(try_look_at(source, n)?.try_judge(c)?.score)).unwrap();
    let mut state = harden(&through("few", &|m| try_few(source, cells, m, SEED, threads).unwrap()));
    let mut rounds = 0;
    loop {
        let next = next_cells(&state);
        if next.is_empty() {
            return (state, rounds);
        }
        state = harden(&renewed(&state, &through("whole", &|m| try_whole(source, &next, m, threads).unwrap())));
        state = try_read(&text(&head("state", 0, 1), &state)).unwrap().1;
        rounds += 1;
    }
}

/// One loop, no shares, no threads.
fn plainly(source: &dyn Source, c: &Cell) -> Bound {
    let mut b = Bound::unknown(*c);
    for member in 0..source.total() {
        for (moment, angle) in (0..source.times(member).len()).flat_map(|m| (0..source.angles(member)).map(move |a| (m, a))) {
            for look in 0..LOOKS {
                let n = Place { member, moment, angle, look }.number();
                b = b.try_with(n, try_look_at(source, n).unwrap().try_judge(c).unwrap().score).unwrap();
            }
        }
    }
    Bound { whole: true, ..b }
}

/// Every nineteenth cell: enough to choose from.
fn some_cells() -> Vec<Cell> {
    grid(BANDWIDTH).into_iter().step_by(19).collect()
}

#[test]
fn rounds_in_shares_name_what_one_loop_names() {
    let (source, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let full: Vec<Bound> = cells.iter().map(|c| plainly(&source, c)).collect();
    let best = ranked(&full)[0];
    let (one, rounds) = search(&source, &cells, 1, 1);
    println!("{} of {} cells pass, best {best:?}, {rounds} rounds", full.iter().filter(|b| b.score >= 1.0).count(), cells.len());
    assert!(matches!(choose(&full), Ok(Choice::Settled(_))) && full.iter().any(|b| b.score < 1.0));
    assert_eq!(choose(&one), Ok(Choice::Settled(best)));
    assert!(one.iter().zip(&full).all(|(a, f)| a.score >= f.score && (!a.whole || a == f)));
    for (shares, threads) in [(4, 1), (1, 3), (4, 3)] {
        assert_eq!(search(&source, &cells, shares, threads).0, one, "{shares} shares, {threads} threads");
    }
    assert_eq!(choice_json(&one)["settled"], true);
    // a vehicle far from what the flight computer believes
    let (wild, _) = search(&MadeUp { worst: 60.0 }, &cells, 2, 3);
    assert_eq!((choose(&wild), choice_json(&wild)["chosen"].clone()), (Ok(Choice::NonePasses), Value::Null));
}

#[test]
fn files_of_another_run_are_refused() {
    let (source, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let file = |step: &str, i: usize| text(&head(step, i, 2), &try_few(&source, &cells, &share_of(41, i, 2), SEED, 3).unwrap());
    let good = [file("few", 1), file("few", 0)];
    assert!(try_joined(&good, &head("few", 0, 2)).is_ok());
    for bad in [vec![good[0].clone()], vec![good[0].clone(), good[0].clone()], vec![good[0].clone(), file("whole", 0)], vec![good[0].clone(), String::new()], vec![good[0].clone(), good[1].replace("\"score_bits\":\"", "\"score_bits\":\"x")]] {
        assert!(try_joined(&bad, &head("few", 0, 2)).is_err());
    }
    let shorter = text(&head("few", 0, 2), &try_few(&source, &cells[1..], &share_of(41, 0, 2), SEED, 3).unwrap());
    assert!(try_joined(&[good[0].clone(), shorter], &head("few", 0, 2)).is_err());
    let p = Place { member: 49_155, moment: 1_023, angle: 7, look: 3 };
    assert_eq!(Place::of(p.number()), p);
}

#[test]
fn check_of_the_chosen_cell() {
    let (source, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let Ok(Choice::Settled(best)) = choose(&search(&source, &cells, 1, 3).0) else { panic!("nothing chosen") };
    let all = try_check(&source, &best.cell, &share_of(41, 0, 1), 3).unwrap();
    let parts = (0..3).map(|i| try_check(&source, &best.cell, &share_of(41, i, 3), 1).unwrap()).map(|c| checked_of(&checked_json(&c)).unwrap()).fold(Checked::NOTHING, |a, b| a.and(&b));
    assert_eq!(all, parts);
    assert_eq!((all.looks, all.failed.0), (40 * 6 * 2 * LOOKS + 6 * LOOKS, 0));
    // the smallest margin over its requirement is the score
    let least = [UNDISPERSED, DISPERSED].iter().zip(&all.margins).flat_map(|(r, m)| [m[0][0].0 / r.gain_db, m[0][1].0 / r.gain_db, m[0][2].0 / r.phase_deg]).fold(f64::INFINITY, f64::min);
    assert_eq!(least, best.score);
    // some of these are turned back by the air and drift; by hand for one of them
    assert!(all.drifting == (8 * 2, 8 * 2 * 6 * LOOKS) && all.growth.0 < 0.0);
    let p = Place::of(all.growth.1);
    let root = |moment: usize| try_look_at(&source, Place { moment, ..p }.number()).unwrap().try_judge(&best.cell).unwrap().path.and_then(|p| p.root).unwrap_or(0.0);
    // the crossovers that belong to the drift, where the largest is
    let slow = try_look_at(&source, all.slow_highest.1).unwrap().try_judge(&best.cell).unwrap().path.unwrap().slow;
    assert!(all.slow.0 == 8 * 2 && all.slow.1 >= all.drifting.1 && slow.highest == -all.slow_highest.0 && all.no_crossover.0 == 0);
    let by_hand: f64 = (0..=p.moment).map(|m| 10.0 * 0.5 * (root(m) + if m == 0 { 0.0 } else { root(m - 1) })).sum();
    assert!((by_hand + all.growth.0).abs() < 1e-12);
    println!("{}", verdict_json(&all));

    let failing = cells.iter().find(|c| plainly(&source, c).score < 1.0).unwrap();
    let bad = try_check(&source, failing, &share_of(41, 0, 1), 3).unwrap();
    assert!(bad.failed.0 > 0 && verdict_json(&bad)["verdict"] == "failed");
    let wild = try_check(&MadeUp { worst: 60.0 }, &best.cell, &share_of(41, 0, 1), 3).unwrap();
    assert!(wild.not_held.0 > 0 && verdict_json(&wild)["verdict"] == "failed");

    let mut moved = Checked { looks: 1, ..Checked::NOTHING };
    moved.margins[1] = [[(5.0, 1), (9.0, 1), (30.0, 1)], [(5.09, 1), (9.0, 1), (30.4, 1)]];
    assert!(!moved.needs_finer() && verdict_json(&moved)["verdict"] == "passed");
    for (k, far) in [(0, 5.11), (1, f64::INFINITY), (2, 30.6)] {
        let mut m = moved.clone();
        m.margins[1][1][k].0 = far;
        assert!(m.needs_finer() && verdict_json(&m)["verdict"] != "passed");
    }
}

/// Counts and places only. No margin is computed.
#[test]
fn everything_of_starship_is_listed() {
    let all = Combinations::try_load(2.0, &[]).unwrap();
    assert_eq!((all.count(), all.total()), (49_152, 49_156));
    let mut lengths = Vec::new();
    for bits in [0, 2, 4, 6] {
        let c = all.at(bits);
        let moments = all.moments(&c);
        lengths.push(moments.len());
        let (first, last) = (moments[0], moments[moments.len() - 1]);
        assert!(first.point.t < 2.01 && last.after && moments[moments.len() - 2].point.t == last.point.t && !moments[moments.len() - 2].after);
        assert!(moments.windows(2).all(|w| w[1].point.t - w[0].point.t < 2.01));
        assert!(moments.iter().filter(|m| m.coarse).count() < moments.len());
        // each node has a moment within one step of the path behind it
        let s = all.setup(&c);
        for m in s.truth.aero.main.body.axes[0].iter().filter(|m| (0.3..last.mach).contains(*m)) {
            assert!(moments.iter().any(|x| x.mach >= *m && x.mach < m + 0.02), "Mach {m}");
        }
        // both sides of the first throttling, and nothing to see at full thrust
        let (flight, first_throttle) = (all.flight(&c).unwrap(), all.flight(&c).unwrap().try_throttle(first.point.t, &first.point.state).unwrap());
        let burning: Vec<_> = moments.iter().filter(|m| !m.after).collect();
        let throttled = burning.iter().position(|m| flight.try_throttle(m.point.t, &m.point.state).unwrap() < first_throttle);
        assert_eq!(throttled.is_some(), bits & 2 == 0);
        assert!(throttled.is_none_or(|i| burning[i].point.t - burning[i - 1].point.t < 0.101 && burning[i].coarse && burning[i - 1].coarse));
        assert!(moments.iter().any(|x| x.mach < 0.3 && x.mach > 0.29) && moments.iter().any(|x| x.mach >= 0.3 && x.mach < 0.31));
    }
    println!("moments on the four paths: {lengths:?}; {} looks", (0..8).map(|b| all.moments(&all.at(b)).len()).sum::<usize>() * all.count() / 8 * ANGLES.len() * LOOKS);
    // the plane of the angle and of the offsets
    for member in [0usize, 256] {
        let c = all.at(member);
        let (s, k) = (all.setup(&c), c.plane());
        assert!(k == member / 256 && s.truth.aero_offset[k].abs() > 1e-3 && s.truth.aero_offset[1 - k].abs() < 1e-12);
        let mut f = all.flight(&c).unwrap();
        ascent_looks::try_planes_at(&mut f, &all.moments(&c)[20], 9.9, k).unwrap().unwrap();
        let alpha = f.try_cycle_step().unwrap().unwrap().alpha;
        assert!((alpha[k].abs() - 9.9).abs() < 0.05 && alpha[1 - k].abs() < 0.05, "{alpha:?}");
        assert_eq!(all.try_open(member).unwrap()(20, 3).unwrap().len(), LOOKS);
    }
    for (ends, driven) in (0..all.count() >> 9).flat_map(|e| [0usize, 16].map(|d| (e, d))) {
        let c = all.at(ends << 9 | driven);
        let mut f = all.flight(&c).unwrap();
        for m in all.moments(&c) {
            let planes = ascent_looks::try_planes_at(&mut f, m, 10.1, 0).unwrap().unwrap();
            // damped, or driven as the method asks for, but never in between
            assert!(planes.iter().all(|p| (p.rate_moment / p.inertia).abs() > 1e-6 && (driven > 0 || p.rate_moment < 0.0)), "{c:?} at {} s", m.point.t);
        }
    }
    // every corner of the masses and the pivot
    let corners: std::collections::BTreeSet<String> = (0..8).map(|i| all.setup(&all.at(i << 5))).map(|s| format!("{:?} {:?} {}", s.truth.mass.centre.values, s.truth.mass.across.values, s.truth.gimbal.pivot)).collect();
    assert_eq!(corners.len(), 8);
}

/// Places only. No margin is computed.
#[test]
fn steep_angles_are_looked_at_up_to_mach_0_4_only() {
    let steep = [12.5, 14.9, 19.9];
    let (whole, all) = (Combinations::try_load(1.0, &[]).unwrap(), Combinations::try_load(1.0, &steep).unwrap());
    assert_eq!((all.total(), all.angles(0), all.angles(all.count())), (whole.total(), steep.len(), 1));
    for bits in [0, 2, 4, 6] {
        let (c, times) = (all.at(bits), all.times(bits));
        let slow = whole.moments(&c).iter().filter(|m| m.mach <= 0.4).count();
        assert!(slow > 20 && slow == times.len() && slow < whole.moments(&c).len(), "{slow}");
        assert!(all.moments(&c).iter().all(|m| !m.after) && all.moments(&c)[slow - 1].mach > 0.38);
        println!("{slow} of {} moments, to {} s", whole.moments(&c).len(), times[slow - 1].0);
    }
    for member in (0..all.count() >> 9).flat_map(|e| [0usize, 256].map(|plane| e << 9 | plane)) {
        let (mut open, c) = (all.try_open(member).unwrap(), all.at(member));
        for (m, a) in (0..all.moments(&c).len()).flat_map(|m| (0..steep.len()).map(move |a| (m, a))) {
            assert_eq!(open(m, a).unwrap_or_else(|e| panic!("{c:?}, moment {m}, {} deg: {e:?}", steep[a])).len(), LOOKS);
        }
    }
}

/// Slopes only. No margin is computed.
#[test]
fn a_slope_keeps_one_side_of_the_offset() {
    let all = Combinations::try_load(2.0, &[]).unwrap();
    let (step, mut seen) = (0.01, 0);
    // both signs of the offset, in the yaw plane, of the place that stopped the run
    for member in [429usize, 429 ^ 8] {
        let c = all.at(member);
        let (s, k) = (all.setup(&c), c.plane());
        let mut f = all.flight(&c).unwrap();
        for m in all.moments(&c).iter().filter(|m| (2.6..3.0).contains(&m.mach)) {
            let table = &s.truth.aero.main;
            ascent_looks::try_planes_at(&mut f, m, 10.1, k).unwrap().unwrap();
            let centre = s.truth.mass.centre.try_eval(&[f.propellant()]).unwrap().unwrap();
            let ahead = |a: f64| table.body_station.try_eval(&[m.mach, a]).unwrap().unwrap() - centre;
            let (mut low, mut high) = (7.6, 12.4);
            if ahead(low) * ahead(high) > 0.0 {
                continue;
            }
            for _ in 0..60 {
                let middle = 0.5 * (low + high);
                if ahead(low) * ahead(middle) > 0.0 { low = middle } else { high = middle }
            }
            // not across a node of the table
            if (low - 10.0).abs() < 0.05 {
                continue;
            }
            for angle in [low - 0.5 * step, low + 0.5 * step] {
                let plane = ascent_looks::try_planes_at(&mut f, m, angle, k).unwrap().unwrap()[k];
                let cycle = f.try_cycle_step().unwrap().unwrap();
                let (scale, turned) = (cycle.dynamic_pressure * s.ascent.stage.reference_area, 2.0 * f64::to_radians(step));
                let read = |a: f64| {
                    let mut alpha = cycle.alpha;
                    alpha[k] += a;
                    s.truth.aero.try_eval(cycle.mach, &alpha, &Default::default()).unwrap().unwrap()
                };
                let (up, down) = (read(step), read(-step));
                let offset = s.truth.aero_offset[k] * ahead(angle).signum() * (ahead(angle + step) - ahead(angle - step));
                let force = scale * (up.force[k] - down.force[k]) / turned;
                let moment = scale * (up.about(centre)[k] - down.about(centre)[k] + offset) / turned;
                assert!((plane.normal_force / force - 1.0).abs() < 1e-6, "{plane:?} {force}");
                assert!((plane.aero_moment - moment).abs() < 1e-6 * plane.normal_force.abs() * 124.0, "{plane:?} {moment}");
                seen += 1;
            }
        }
    }
    assert!(seen >= 8, "{seen}");
}

/// `try_harden` with every place opened once: to open one of Starship takes a quarter
/// of a second, and there may be 208 places for 208 cells (ruling 132).
fn harden_once(source: &dyn Source, bounds: &[Bound]) -> Vec<Bound> {
    let opened = std::cell::RefCell::new(std::collections::BTreeMap::<usize, Look>::new());
    let look = |n: usize| -> Result<Look, InputError> {
        if let Some(l) = opened.borrow().get(&n) {
            return Ok(*l);
        }
        let l = try_look_at(source, n)?;
        opened.borrow_mut().insert(n, l);
        Ok(l)
    };
    try_harden(bounds, |n, c| Ok(look(n)?.try_judge(c)?.score)).unwrap()
}

/// Counts how often a member is opened.
struct Counted(MadeUp, std::sync::atomic::AtomicUsize);

impl Source for Counted {
    fn total(&self) -> usize {
        self.0.total()
    }
    fn is_nominal(&self, member: usize) -> bool {
        self.0.is_nominal(member)
    }
    fn times(&self, member: usize) -> Vec<(f64, bool)> {
        self.0.times(member)
    }
    fn angles(&self, member: usize) -> usize {
        self.0.angles(member)
    }
    fn try_open(&self, member: usize) -> Result<Open<'_>, InputError> {
        self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.0.try_open(member)
    }
}

#[test]
fn a_join_opens_every_place_once() {
    let (plain, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let few = try_few(&plain, &cells, &share_of(41, 0, 1), SEED, 3).unwrap();
    let hard: std::collections::BTreeSet<usize> = few.iter().map(|b| b.look).collect();
    let counted = Counted(MadeUp { worst: 1.2 }, Default::default());
    let once = harden_once(&counted, &few);
    assert_eq!(once, try_harden(&few, |n, c| Ok(try_look_at(&plain, n)?.try_judge(c)?.score)).unwrap());
    assert!(hard.len() > 1 && counted.1.into_inner() == hard.len());
}

/// What one step of the run is told; see `a_step_of_the_search`.
struct Order<'a> {
    step: &'a str,
    commit: &'a str,
    share: usize,
    shares: usize,
    every: usize,
    more_angles: &'a [f64],
    cells: &'a [Cell],
    /// The cell that was chosen before: `check` and `verdict` look at it alone and need
    /// no state (ruling 148, section 6).
    given: Option<Cell>,
    /// Files of the shares, for `join` and `verdict`, and the state before.
    files: Vec<String>,
    state: Option<String>,
}

impl Order<'_> {
    fn head(&self, step: &str, share: usize) -> Value {
        let head = json!({ "step": step, "commit": self.commit, "share": share, "shares": self.shares, "every_s": self.every, "seed": SEED, "more_angles_deg": self.more_angles });
        self.given.iter().fold(head, |mut h, c| {
            h["given"] = ascent_gain_files::cell_json(c);
            h
        })
    }

    fn state(&self) -> Vec<Bound> {
        let (h, bounds) = try_read(self.state.as_ref().expect("the state before")).unwrap();
        assert_eq!(h, self.head("state", 0));
        assert!(bounds.iter().map(|b| b.cell).eq(self.cells.iter().copied()), "other cells");
        bounds
    }

    /// The file of this step. `load`: everything there is to look at, by the distance
    /// of its moments [s].
    fn carry_out(&self, load: &dyn Fn(usize) -> Box<dyn Source>) -> String {
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let mine = |all: &dyn Source| share_of(all.total(), self.share, self.shares);
        match self.step {
            "few" => {
                let all = load(self.every);
                text(&self.head("few", self.share), &try_few(all.as_ref(), self.cells, &mine(all.as_ref()), SEED, threads).unwrap())
            }
            // nothing once it is settled
            "whole" => {
                let next = next_cells(&self.state());
                let found = if next.is_empty() { Vec::new() } else { let all = load(self.every); try_whole(all.as_ref(), &next, &mine(all.as_ref()), threads).unwrap() };
                text(&self.head("whole", self.share), &found)
            }
            // the first state from `few`, later ones from `whole` and the state before
            "join" => {
                let round = try_joined(&self.files, &self.head(if self.state.is_none() { "few" } else { "whole" }, 0)).unwrap();
                let before = if self.state.is_none() { round } else { renewed(&self.state(), &round) };
                let after = if next_cells(&before).is_empty() {
                    before
                } else {
                    harden_once(load(self.every).as_ref(), &before)
                };
                text(&self.head("state", 0), &after)
            }
            "check" => {
                let settled = || if let Ok(Choice::Settled(best)) = choose(&self.state()) { Some(best.cell) } else { None };
                let checked = self.given.or_else(settled).map_or(Checked::NOTHING, |cell| {
                    let all = load(1);
                    try_check(all.as_ref(), &cell, &mine(all.as_ref()), threads).unwrap()
                });
                format!("{}\n{}\n", self.head("check", self.share), checked_json(&checked))
            }
            "verdict" => format!("{}\n", self.verdict()),
            other => panic!("unknown step {other}"),
        }
    }

    fn verdict(&self) -> Value {
        let parts: Vec<Vec<Value>> = self.files.iter().map(|f| f.lines().map(|l| serde_json::from_str(l).unwrap()).collect()).collect();
        assert_eq!(parts.len(), self.shares);
        let all = (0..self.shares).map(|i| {
            let same: Vec<_> = parts.iter().filter(|p| p[0] == self.head("check", i)).collect();
            assert_eq!(same.len(), 1, "share {i}");
            checked_of(&same[0][1]).unwrap()
        }).fold(Checked::NOTHING, |a, b| a.and(&b));
        if let Some(cell) = &self.given {
            return json!({ "commit": self.commit, "every_s": 1, "more_angles_deg": self.more_angles, "given": ascent_gain_files::cell_json(cell), "check": verdict_json(&all) });
        }
        let state = self.state();
        json!({ "commit": self.commit, "every_s": self.every, "more_angles_deg": self.more_angles, "choice": choice_json(&state), "check": verdict_json(&all), "cells": ranked(&state).iter().map(ascent_gain_files::bound_json).collect::<Vec<_>>() })
    }
}

/// The jobs of .github/workflows/c111_gains.yml one after the other.
fn as_on_github(cells: &[Cell], worst: f64) -> Value {
    const SHARES: usize = 3;
    let load = |_: usize| -> Box<dyn Source> { Box::new(MadeUp { worst }) };
    let run = |step: &str, share: usize, files: Vec<String>, state: Option<String>| Order { step, commit: "made up", share, shares: SHARES, every: 2, more_angles: &[], cells, given: None, files, state }.carry_out(&load);
    let shares = |step: &str, state: &Option<String>| (0..SHARES).map(|i| run(step, i, Vec::new(), state.clone())).collect::<Vec<_>>();
    let mut state = Some(run("join", 0, shares("few", &None), None));
    for _ in 0..4 {
        state = Some(run("join", 0, shares("whole", &state), state.clone()));
    }
    serde_json::from_str(&run("verdict", 0, shares("check", &state), state)).unwrap()
}

#[test]
fn the_jobs_of_the_workflow_find_and_check_the_best_cell() {
    let (source, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let Ok(Choice::Settled(best)) = choose(&search(&source, &cells, 1, 3).0) else { panic!("nothing chosen") };
    // four rounds although fewer are enough: the later ones change nothing
    let v = as_on_github(&cells, 1.2);
    assert_eq!((&v["choice"]["chosen"], &v["check"]["verdict"]), (&ascent_gain_files::bound_json(&best), &json!("passed")));
    assert_eq!(v["cells"].as_array().unwrap().len(), cells.len());
    let none = as_on_github(&cells, 60.0);
    assert_eq!((&none["choice"]["settled"], &none["choice"]["chosen"], &none["check"]["verdict"]), (&json!(true), &Value::Null, &json!("nothing chosen")));
}

#[test]
fn a_cell_that_was_chosen_before_is_checked_alone() {
    let (source, cells) = (MadeUp { worst: 1.2 }, some_cells());
    let load = |_: usize| -> Box<dyn Source> { Box::new(MadeUp { worst: 1.2 }) };
    let verdict = |cell: Cell, mixed: Option<Cell>| {
        let run = |step: &str, share: usize, given: Cell, files: Vec<String>| Order { step, commit: "made up", share, shares: 2, every: 1, more_angles: &[], cells: &cells, given: Some(given), files, state: None }.carry_out(&load);
        let files = vec![run("check", 0, cell, Vec::new()), run("check", 1, mixed.unwrap_or(cell), Vec::new())];
        serde_json::from_str::<Value>(&run("verdict", 0, cell, files)).unwrap()
    };
    for (cell, passes) in cells.iter().map(|c| (*c, plainly(&source, c).score >= 1.0)) {
        let whole = try_check(&source, &cell, &share_of(41, 0, 1), 3).unwrap();
        let v = verdict(cell, None);
        assert_eq!((&v["check"], v["check"]["verdict"] == "passed"), (&verdict_json(&whole), passes && !whole.needs_finer()), "{cell:?}");
    }
    let other = std::panic::catch_unwind(|| verdict(cells[0], Some(cells[1])));
    assert!(other.is_err(), "shares of two cells were joined");
}

/// One step of the formal run. C111_STEP: few, whole, join, check or verdict;
/// C111_COMMIT, C111_SHARE, C111_SHARES, C111_EVERY [s], C111_IN (a directory),
/// C111_STATE, C111_OUT (`join` writes C111_OUT.choice too); C111_MORE_ANGLES
/// [deg], apart by commas, when a flight in time has gone past 10 deg: then only these, up
/// to Mach 0.4 (ruling 153, section 4); C111_GIVEN, frequency
/// [Hz] and damping of a cell of the grid, for `check` and `verdict` of it alone.
#[test]
#[ignore = "formal run: margins of Starship"]
fn a_step_of_the_search() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let number = |k: &str| env(k).parse::<usize>().unwrap_or_else(|_| panic!("{k} is not a number"));
    let (step, commit, every) = (env("C111_STEP"), env("C111_COMMIT"), number("C111_EVERY"));
    assert!(commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()), "C111_COMMIT: the whole hash");
    assert!(every == 1 || every == 2, "C111_EVERY is 1 or 2");
    let more_angles: Vec<f64> = std::env::var("C111_MORE_ANGLES").unwrap_or_default().split(',').filter(|a| !a.is_empty()).map(|a| a.parse().unwrap()).collect();
    assert!(more_angles.len() <= 3 && more_angles.iter().all(|a| (10.0..20.0).contains(a)), "C111_MORE_ANGLES: at most three from 10 to 20");
    let files = if ["join", "verdict"].contains(&step.as_str()) {
        let mut names: Vec<_> = std::fs::read_dir(env("C111_IN")).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "jsonl")).collect();
        names.sort();
        names.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect()
    } else {
        Vec::new()
    };
    let state = std::env::var("C111_STATE").ok().map(|p| std::fs::read_to_string(p).unwrap());
    let cells = grid(BANDWIDTH);
    let given = std::env::var("C111_GIVEN").ok().map(|g| *cells.iter().find(|c| format!("{},{}", c.hz, c.zeta) == g).expect("C111_GIVEN: no cell of the grid"));
    assert!(given.is_none() || ["check", "verdict"].contains(&step.as_str()), "C111_GIVEN is for check and verdict");
    let order = Order { step: &step, commit: &commit, share: number("C111_SHARE"), shares: number("C111_SHARES"), every, more_angles: &more_angles, cells: &cells, given, files, state };
    let load = |every: usize| -> Box<dyn Source> { Box::new(Combinations::try_load(every as f64, &more_angles).unwrap()) };
    let out = order.carry_out(&load);
    if step == "join" {
        std::fs::write(env("C111_OUT") + ".choice", choice_json(&try_read(&out).unwrap().1).to_string()).unwrap();
    }
    std::fs::write(env("C111_OUT"), out).unwrap();
}
