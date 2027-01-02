// The cases of the closed loop and what is written of each
// (C136_closed_loop_method.md, sections 1, 3, 5 and 8).
#![allow(dead_code)]

use super::entry_closed_room as room;
use super::entry_aero::height_rate;
use super::entry_c50::{yaml, ENV};
use super::entry_closed_judge::Judge;
use super::entry_closed_moment::{arrangements, carried, turning_moment, Arrangement};
use super::entry_closed_nav::unit;
use super::entry_closed_past::Past;
use super::entry_given::{json as file, Air, Angles, BASE_PRESSURE};
use super::entry_given_cases::{real_air, Entries, Reach};
use super::entry_given_moment::moment;
use nalgebra::Vector3;
use std::sync::OnceLock;
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::env::earth::WGS84_A;
use starship_core::gnc::closed::flight::{Arrival, Goal, Measured, Mission, OnGuidanceError, Seen, Watch};
use starship_core::gnc::closed::nav::{fastest, Navigation, Outage, Unit, ATTITUDE, ATTITUDE_REPORT_ONLY};
use starship_core::gnc::closed::orders::Lateral;
use starship_core::gnc::closed::reserve::{LateBodies, Left, Log, Reserve, GRID, WAIT};
use starship_core::gnc::closed::rules::{Draws, Drift, Last, Learning, Planning, Rules, Sensors, MOST_ROUNDS};
use starship_core::gnc::closed::trim::MOST;
use starship_core::gnc::closed::STEPS;
use starship_core::gnc::entry3d::{deriv, ellipsoid_height, State3};
use starship_core::gnc::entry_any_angle::{AnyAngle, Place, Shape, ShipTables, LAST_ANGLE};
use starship_core::gnc::entry_body::{Border, Tally, BACK_ABOVE};
use starship_core::gnc::entry_estimate::{Filter, Learned, Reader};
use starship_core::gnc::entry_free::Limited;
use starship_core::gnc::entry_range::{Corridor, Course, EntryAir};

/// The rules are not final: only development cases may fly (method, section 5).
pub const RULES_ARE_FINAL: bool = false;
const SEED: u64 = 1034;
/// Seeds of one block of cases.
const SEEDS: u64 = 10_000;
/// 0.1 g and 5 s of NTRS 20250010732, Table 3.
pub const FILTER: Filter = Filter { time_constant: 5.0, threshold: 0.980665 };
/// Angular accelerations [deg/s²]; the checks are judged at the last.
pub const LIMITS: [f64; 6] = [0.01, 0.03, 0.1, 0.3, 1.0, 3.0];
pub const JUDGED: f64 = 3.0;
pub const MIDDLE: Place = Place { above: [0.5; 2], below: [0.5; 2] };
/// κ outside this is listed.
const UNUSUAL: [f64; 2] = [0.3, 3.0];
const BANDS: [f64; 3] = [5.0, 1.2, 0.4];
const NAMES: [&str; 4] = ["Mach 5 and above", "Mach 1.2 to 5", "Mach 0.4 to 1.2", "below Mach 0.4"];
const AXES: [&str; 3] = ["roll", "pitch", "yaw"];

/// Opposite ends of the tables above and below Mach 5, C_N and C_A high or low each:
/// what is learned above is then wrong below (ruling 127, section 5 item 3).
pub fn opposite_truths() -> [Place; 4] {
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|above: [f64; 2]| Place { above, below: above.map(|x| 1.0 - x) })
}

/// Both of C_N and C_A wrong, only one, none: ends (0 or 1) or the middle.
pub fn truths() -> [Place; 9] {
    let both = |c: [f64; 2]| Place { above: c, below: c };
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [0.0, 0.5], [1.0, 0.5], [0.5, 0.0], [0.5, 1.0], [0.5, 0.5]].map(both)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errors {
    /// Of batch 1: the attitude drifts from the entry to the end, never corrected.
    All,
    NoAttitude,
    None,
    /// The filter of C137 (ruling 127); `loose`: the larger error at the entry.
    Filtered { loose: bool, outage: Outage },
}

/// What is judged since ruling 127, always "with GNSS below 81 km".
pub const FILTERED: Errors = Errors::Filtered { loose: false, outage: Outage::Eft1 };

#[derive(Clone, Debug)]
pub struct Case {
    pub number: usize,
    pub development: bool,
    pub mass: f64,
    pub angles: Angles,
    pub truth: Place,
    /// The coefficients the guidance starts from.
    pub onboard: Place,
    pub side: f64,
    pub limit: f64,
    pub errors: Errors,
    pub learning: Learning,
    pub lateral: Lateral,
    pub base_pressure: bool,
    pub steps: u32,
    pub fixed_drift: Option<Drift>,
    pub planning: Planning,
    pub rules: Rules,
    /// How the real place changes under Mach 5; `truth` is what stays or, above, holds.
    pub shape: Shape,
    pub density: Density,
    /// `BACK_ABOVE`, or another border to show what it changes (ruling 153, section 5).
    pub back_above: f64,
    /// `Stop` in every batch; `KeepLast` only to show what the simulator does.
    pub on_guidance_error: OnGuidanceError,
}

thread_local! {
    /// What the flights of this thread have met since it was cleared; a flight does not
    /// leave its thread.
    static TALLY: &'static Tally = Box::leak(Box::default());
}

/// Runs `fly` and counts what it met.
pub fn tallied<R>(fly: impl FnOnce() -> R) -> (R, &'static Tally) {
    let tally = TALLY.with(|t| *t);
    tally.clear();
    (fly(), tally)
}

/// The real air against that of the guidance: by the registered 1 σ at every height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density {
    Nominal,
    Less,
    More,
}

/// C_N at Mach 5, 1.2 and 0.4 (C136_place_method.md, section 3).
pub const PATTERNS: [[f64; 3]; 6] = [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]];

/// The six patterns of C_N, each with C_A the same and then the opposite; above Mach 5
/// the other end than at Mach 5.
pub fn by_mach() -> Vec<(Place, Shape)> {
    let with = |p: [f64; 3], same: bool| {
        let nodes = p.map(|x| [x, if same { x } else { 1.0 - x }]);
        (Place { above: nodes[0].map(|x| 1.0 - x), below: nodes[0] }, Shape::ByMach(nodes))
    };
    PATTERNS.iter().flat_map(|p| [true, false].map(|same| with(*p, same))).collect()
}

/// At the belly angle one of the four corners, at the first angle the opposite one
/// (ruling 146, section 2).
pub fn by_angle(a: &Angles) -> Vec<(Place, Shape)> {
    truths()[..4].iter().map(|t| (Place { above: t.below, below: t.below }, Shape::ByAngle([(a.first, t.below.map(|x| 1.0 - x)), (a.belly, t.below)]))).collect()
}

/// Every cycle until the plan settles (method, section 3.1; ruling 120).
pub const PLANNING: Planning = Planning::Together(MOST_ROUNDS);

pub struct ClosedWorld {
    pub entries: Entries,
    pub tables: ShipTables,
    pub sensors: Sensors,
    pub unit: Unit,
    pub arrangements: Vec<(f64, Vec<Arrangement>)>,
    /// Centre of pressure above Mach 5 at 0, 1, … 90 deg; None where there is none.
    centres: Vec<Option<[f64; 2]>>,
    /// The real air with less and with more density, made when first asked for.
    dense: [OnceLock<Air>; 2],
    /// The 400 cases of the check, each with its own arrangements.
    pub check: Vec<(Case, Vec<Arrangement>)>,
}

/// data/reference/c136/check_cases.json, drawn by tools/c136_check_cases.py.
fn check_cases() -> Vec<(Case, Vec<Arrangement>)> {
    let d = file("reference/c136/check_cases.json");
    let read = |v: &Value| {
        let n = |k: &str| v[k].as_f64().unwrap_or_else(|| panic!("{k}"));
        let pair = |k: &str| [0, 1].map(|i| v[k][i].as_f64().unwrap());
        let case = Case {
            number: v["number"].as_u64().unwrap() as usize, development: false, mass: n("entry_mass"),
            angles: Angles { first: n("alpha_first"), belly: n("alpha_belly"), belly_below: n("belly_below_mach") },
            truth: Place { above: pair("place_above"), below: pair("place_below") }, onboard: MIDDLE, side: n("side"), limit: JUDGED,
            errors: Errors::All, learning: Learning::On, lateral: Lateral::Smith, base_pressure: false, steps: STEPS, fixed_drift: None, planning: PLANNING, rules: Rules::Ruling127, shape: Shape::Fixed, density: Density::Nominal, back_above: BACK_ABOVE, on_guidance_error: OnGuidanceError::Stop,
        };
        (case, v["arrangements"].as_array().unwrap().iter().map(Arrangement::read).collect())
    };
    d["cases"].as_array().unwrap().iter().map(read).collect()
}

fn sensors() -> Sensors {
    let file = yaml("sensors.yaml");
    let all = file["sensors"].as_sequence().unwrap();
    let read = |id: &str, field: &str| all.iter().find(|s| s["id"].as_str() == Some(id)).unwrap()[field]["value"].as_f64().unwrap_or_else(|| panic!("{id}.{field}"));
    let (load, gyro) = ("ss_imu_accel_axial", "ss_imu_rate_roll");
    Sensors {
        position: read("ss_nav_altitude", "noise_sigma"),
        speed: read("ss_nav_speed", "noise_sigma"),
        load_bias: read(load, "bias_turn_on"),
        load_noise: read(load, "noise_sigma"),
        reader: Reader { quantum: read(load, "quantum"), full_scale: read(load, "range_max") },
        gyro_bias: read(gyro, "bias_turn_on"),
        // deg/√h to deg/√s
        gyro_walk: read(gyro, "arw") / 3600f64.sqrt(),
    }
}

impl ClosedWorld {
    pub fn load() -> Self {
        let entries = Entries::load();
        let tables = entries.stores.ship_tables();
        let from = tables.bands.iter().map(|b| b.from).fold(f64::INFINITY, f64::min);
        let centres = (0..=LAST_ANGLE as usize).map(|a| (a as f64 >= from).then(|| entries.stores.fast_centre(a as f64))).collect();
        Self { entries, tables, sensors: sensors(), unit: unit(), arrangements: arrangements(), centres, dense: Default::default(), check: check_cases() }
    }

    fn fast_centre(&self, alpha: f64) -> [f64; 2] {
        let whole = if alpha.fract() == 0.0 { self.centres.get(alpha as usize).copied().flatten() } else { None };
        whole.unwrap_or_else(|| self.entries.stores.fast_centre(alpha))
    }

    /// The ten different entry masses [kg] in the order of part 1.
    pub fn masses(&self) -> Vec<f64> {
        self.entries.masses.iter().fold(Vec::new(), |mut out, m| {
            if !out.contains(&m.entry) {
                out.push(m.entry);
            }
            out
        })
    }

    /// First row of the table of development flights: 9 truths, 10 masses, 10
    /// programmes, 2 sides, the first outermost.
    pub fn development(&self) -> Vec<Case> {
        self.cases_of(&truths(), 0)
    }

    /// 1,800 to 2,599: the same table for the four opposite truths.
    pub fn opposite(&self) -> Vec<Case> {
        self.cases_of(&opposite_truths(), 1_800)
    }

    /// 2,600 to 4,999: 12 places that change with the Mach number, 10 masses, 10
    /// programmes, 2 sides.
    pub fn changing_with_mach(&self) -> Vec<Case> {
        let plain = self.cases_of(&truths()[..1], 0);
        let all = by_mach().into_iter().flat_map(|(truth, shape)| plain.iter().map(move |c| Case { truth, shape, ..c.clone() }));
        all.enumerate().map(|(i, c)| Case { number: 2_600 + i, ..c }).collect()
    }

    /// 5,000 to 5,079: 4 places that change with the angle of attack, 10 masses, 2 sides,
    /// only 38 deg that turn to the belly of the product at Mach 1.2.
    pub fn changing_with_angle(&self) -> Vec<Case> {
        let mut out = Vec::new();
        for i in 0..4 {
            for c in self.cases_of(&truths()[..1], 0).iter().filter(|c| c.angles.first == 38.0 && c.angles.belly < 90.0 && c.angles.belly_below < 5.0) {
                let (truth, shape) = by_angle(&c.angles)[i];
                out.push(Case { number: 5_000 + out.len(), truth, shape, ..c.clone() });
            }
        }
        out
    }

    /// The air the real Ship flies in.
    fn real_air(&self, c: &Case) -> &Air {
        match c.density {
            Density::Nominal => &self.entries.truth,
            Density::Less => self.dense[0].get_or_init(|| real_air(-1.0)),
            Density::More => self.dense[1].get_or_init(|| real_air(1.0)),
        }
    }

    fn cases_of(&self, truths: &[Place], first: usize) -> Vec<Case> {
        let mut out = Vec::new();
        for truth in truths.iter().copied() {
            for mass in self.masses() {
                for angles in &self.entries.programmes {
                    for side in [1.0, -1.0] {
                        out.push(Case { number: first + out.len(), development: true, mass, angles: *angles, truth, onboard: MIDDLE, side, limit: JUDGED, errors: Errors::All, learning: Learning::On, lateral: Lateral::Smith, base_pressure: false, steps: STEPS, fixed_drift: None, planning: PLANNING, rules: Rules::Ruling127, shape: Shape::Fixed, density: Density::Nominal, back_above: BACK_ABOVE, on_guidance_error: OnGuidanceError::Stop });
                    }
                }
            }
        }
        out
    }

    pub fn body(&self, c: &Case, place: Place, learned: Learned, real: bool) -> AnyAngle<'_> {
        AnyAngle { tables: &self.tables, mass: c.mass, place, shape: if real { c.shape } else { Shape::Fixed }, base_pressure: if c.base_pressure && real { BASE_PRESSURE } else { 0.0 }, learned, border: Border { back_above: c.back_above, tally: Some(TALLY.with(|t| *t)) } }
    }

    fn motion<'a>(&'a self, c: &Case, body: AnyAngle<'a>, air: &'a dyn EntryAir) -> Limited<'a> {
        Limited { body, course: Course { body: &NOTHING, air, env: ENV, h_flip: self.entries.h_flip }, angles: [c.angles.first, c.angles.belly], belly_below: c.angles.belly_below, limit: c.limit, room: room::limited() }
    }

    pub fn sensors_of(&self, c: &Case) -> Sensors {
        match c.errors {
            Errors::All => self.sensors,
            Errors::NoAttitude => Sensors { gyro_bias: 0.0, gyro_walk: 0.0, ..self.sensors },
            Errors::None => Sensors::PERFECT,
            // of these only how the accelerometers read is used
            Errors::Filtered { .. } => Sensors { reader: self.sensors.reader, ..Sensors::PERFECT },
        }
    }

    fn navigation_of(&self, c: &Case) -> Option<Navigation> {
        match c.errors {
            Errors::Filtered { loose, outage } => Some(Navigation { unit: self.unit, attitude: if loose { ATTITUDE_REPORT_ONLY } else { ATTITUDE }, outage, fastest: fastest(c.limit) }),
            _ => None,
        }
    }

    pub fn seed(c: &Case) -> u64 {
        SEED * SEEDS + c.number as u64
    }

    pub fn with_mission<'a, R>(&'a self, c: &Case, run: impl for<'f> FnOnce(&Mission<'a, Limited<'a>, &'f dyn Fn(Learned) -> Limited<'a>>) -> R) -> Result<R, InputError> {
        if !c.development && !RULES_ARE_FINAL {
            return Err(InputError::OutOfDomain("the rules are not final: only the development cases may fly"));
        }
        let e = &self.entries;
        let truth = self.body(c, c.truth, Learned::NONE, true);
        let corridor = Corridor::try_new(&e.start.r, &e.landing)?;
        let onboard = |k: Learned| self.motion(c, self.body(c, c.onboard, k, false), &e.nominal);
        let (world, case) = (self, c.clone());
        let bodies = move |k: Learned, above: Option<[f64; 2]>, below: [f64; 2]| world.motion(&case, world.body(&case, Place { above: above.unwrap_or(case.onboard.above), below }, k, false), &world.entries.nominal);
        let case = c.clone();
        let late = move |k: Learned, below: [f64; 2]| world.motion(&case, AnyAngle { shape: Shape::OnceAt(case.angles.belly, below), ..world.body(&case, case.onboard, k, false) }, &world.entries.nominal);
        let late = matches!(c.rules, Rules::Last(Last { late: true, .. })).then(|| std::rc::Rc::new(late) as LateBodies<'a, Limited<'a>>);
        let reserve = c.rules.reserves()
            .then(|| Reserve { bodies: std::rc::Rc::new(bodies), late, parts: c.rules.parts(), above_known: c.onboard.above == c.truth.above && c.errors == Errors::None, target: e.landing, grid: GRID, wait: if c.rules.waits() { WAIT } else { 0.0 }, changes_from: Some(c.angles.first).filter(|_| c.rules.waits() && c.angles.belly_below < 5.0), most: c.rules == Rules::ReserveMost, backwards: c.rules == Rules::ReserveBackwards });
        Ok(run(&Mission {
            onboard: &onboard, model: self.body(c, c.onboard, Learned::NONE, false), model_air: &e.nominal,
            truth: self.motion(c, truth, self.real_air(c)), truth_body: truth, truth_air: self.real_air(c), h_flip: e.h_flip, start: e.start,
            goal: Goal::Point(corridor.along(&e.landing)), corridor, side: c.side, lateral: c.lateral, learning: c.learning, filter: FILTER,
            sensors: self.sensors_of(c), seed: Self::seed(c), steps: c.steps, fixed_drift: c.fixed_drift, planning: c.planning, rules: c.rules, navigation: self.navigation_of(c), reserve, on_guidance_error: c.on_guidance_error,
        }))
    }

    pub fn try_fly(&self, c: &Case, watch: &mut dyn Watch) -> Result<Arrival, InputError> {
        self.with_mission(c, |m| m.try_fly(watch))?
    }

    pub fn row(&self, c: &Case) -> Value {
        let label = self.label(c);
        let mut seen = Record::new(self, c);
        match self.try_fly(c, &mut seen) {
            Ok(a) => {
                let mut result = self.arrival(&a);
                if result["within_reach_without_reversals"] == "yes" && result["within_reach"] != "yes" {
                    result["steady_flights"] = self.steady(c, a.allowed);
                }
                json!({ "case": label, "result": result, "along": seen.json() })
            }
            Err(e) => json!({ "case": label, "error": format!("{e:?}") }),
        }
    }

    /// `row` with when the target leaves what the true coefficients can still
    /// reach (ruling 127, section 1): only for telling causes apart.
    pub fn row_with_range(&self, c: &Case) -> Value {
        let mut seen = WithRange { record: Record::new(self, c), all: Vec::new() };
        match self.try_fly(c, &mut seen) {
            Ok(a) => json!({ "case": self.label(c), "result": self.arrival(&a), "along": seen.record.json(), "range_left": left(&seen.all, a.allowed) }),
            Err(e) => json!({ "case": self.label(c), "error": format!("{e:?}") }),
        }
    }

    /// `row` with the way of judging of ruling 127, section 2: what the real
    /// coefficients reach with the attitude errors that this very flight had.
    pub fn row_judged(&self, c: &Case) -> Value {
        let (mut seen, mut given) = (Record::new(self, c), Vec::new());
        let flown = self.with_mission(c, |m| {
            let a = m.try_fly_given(&mut seen, &mut Draws::new(m.seed, false), &m.sensors, &mut given)?;
            let past: Vec<Past> = given.iter().map(|g| Past { speed: g.speed, error: g.error }).collect();
            let plain = m.try_reach_flown(0.0, &past, a.allowed)?;
            // what the trim adds counts as within reach (ruling 129, method section 3.4)
            let trims: Vec<f64> = if c.rules.trims().is_some() { vec![-MOST, MOST] } else { Vec::new() };
            let reach = trims.iter().try_fold(plain, |r, by| m.try_reach_flown(*by, &past, a.allowed).map(|x| [r[0].min(x[0]), r[1].max(x[1])]))?;
            let mut result = self.arrival(&a);
            if c.density != Density::Nominal {
                // `arrival` reads the usual air; only the density is another
                let h = ellipsoid_height(&a.state.r);
                let density = |air: &Air| air.try_air(h).map(|x| x.density);
                let q = result["flip"]["dynamic_pressure_Pa"].as_f64().unwrap_or(f64::NAN);
                result["flip"]["dynamic_pressure_Pa"] = json!(q * density(self.real_air(c))? / density(&self.entries.truth)?);
            }
            let target = m.corridor.along(&self.entries.landing);
            let gap = (reach[0] - target).max(target - reach[1]).max(0.0);
            let now = Reach::of([result["gap_m"]["guidance"].as_f64().unwrap(), gap]).name();
            result["reach_flown_m"] = json!(reach);
            result["reach_flown_without_trim_m"] = json!(plain);
            result["gap_flown_m"] = json!(gap);
            result["within_reach_flown"] = json!(now);
            if result["within_reach"] == "yes" && now != "yes" {
                let far = (0..=18).map(|i| 5.0 * f64::from(i)).map(|deg| m.try_steady_flown(deg.to_radians(), 0.0, &past, a.allowed).map(|s| (deg, self.away(&s)))).collect::<Result<Vec<_>, _>>()?;
                result["steady_flights_flown"] = json!({ "one_arrives": far.iter().any(|x| x.1 < a.allowed), "bank_deg_and_distance_m": far });
            }
            Ok::<_, InputError>(result)
        });
        match flown.and_then(|x| x) {
            Ok(result) => json!({ "case": self.label(c), "result": result, "along": seen.json() }),
            Err(e) => json!({ "case": self.label(c), "error": format!("{e:?}") }),
        }
    }

    /// From the landing place on the ground [m].
    fn away(&self, s: &State3) -> f64 {
        s.r.normalize().cross(&self.entries.landing.normalize()).norm().asin() * WGS84_A
    }

    /// Ruling 127, section 5 item 2: the orders of the flight with the usual step
    /// given to one with half of it, and to one with the same step, which has to
    /// be the flight itself.
    pub fn orders_again(&self, c: &Case) -> Value {
        let mut given = Vec::new();
        let flown = self.with_mission(c, |m| {
            let a = m.try_fly_given(&mut (), &mut Draws::new(m.seed, false), &m.sensors, &mut given)?;
            let again = |steps: u32| m.try_again(&given, a.first_sigma, steps);
            Ok::<_, InputError>((a.state, a.allowed, again(c.steps)?, again(2 * c.steps)?))
        });
        let far = |r: &Vector3<f64>, to: &Vector3<f64>| r.normalize().cross(&to.normalize()).norm().asin() * WGS84_A;
        match flown.and_then(|x| x) {
            Ok((end, allowed, same, half)) => json!({
                "case": self.label(c), "allowed_m": allowed, "same_step_is_the_flight": same.0.r == end.r && same.0.v == end.v,
                "distance_m": far(&end.r, &self.entries.landing), "distance_half_step_m": far(&half.0.r, &self.entries.landing),
                "end_moves_m": far(&half.0.r, &end.r), "end_moves_over_allowed": far(&half.0.r, &end.r) / allowed,
                "speed_changes_by": (half.0.v.norm() / end.v.norm() - 1.0).abs(),
            }),
            Err(e) => json!({ "case": self.label(c), "error": format!("{e:?}") }),
        }
    }

    /// Method, section 3: a case that only the old way of judging can reach. The
    /// nearest end of the steady flights has to lie outside the allowed distance.
    fn steady(&self, c: &Case, allowed: f64) -> Value {
        match self.with_mission(c, |m| m.try_steady_ends(allowed)).and_then(|x| x) {
            Ok(ends) => {
                let all: Vec<_> = ends.iter().map(|(deg, s)| (*deg, self.away(s))).collect();
                json!({ "bank_deg_and_distance_m": all, "one_arrives": all.iter().any(|x| x.1 < allowed) })
            }
            Err(e) => json!({ "error": format!("{e:?}") }),
        }
    }

    fn label(&self, c: &Case) -> Value {
        let place = |p: Place| json!({ "above_mach_5_C_N_C_A": p.above, "below_C_N_C_A": p.below });
        json!({ "number": c.number, "development": c.development, "entry_mass_kg": c.mass, "alpha_first_deg": c.angles.first, "alpha_belly_deg": c.angles.belly, "belly_below_mach": c.angles.belly_below,
            "place_between_the_ends": place(c.truth), "guidance_starts_from": place(c.onboard), "first_side": c.side, "angular_acceleration_deg_s2": c.limit,
            "sensor_errors": format!("{:?}", c.errors), "learning": format!("{:?}", c.learning), "lateral": format!("{:?}", c.lateral), "base_pressure": c.base_pressure, "steps_per_2_s": c.steps, "rules": format!("{:?}", c.rules), "place_changes": format!("{:?}", c.shape), "real_density": format!("{:?}", c.density), "planning": format!("{:?}", c.planning) })
    }

    pub fn arrival(&self, a: &Arrival) -> Value {
        let e = &self.entries;
        let (h, speed) = (ellipsoid_height(&a.state.r), a.state.v.norm());
        let air = e.truth.try_air(h).unwrap();
        let corridor = Corridor::try_new(&e.start.r, &e.landing).unwrap();
        let target = corridor.along(&e.landing);
        let gaps_of = |reach: [[f64; 2]; 2]| reach.map(|r| (r[0] - target).max(target - r[1]).max(0.0));
        let (gaps, old) = (gaps_of([a.reach, a.reach_truth]), gaps_of(a.reach_without_reversals));
        json!({
            "flip": { "speed_m_s": speed, "path_angle_deg": (height_rate(&a.state) / speed).clamp(-1.0, 1.0).asin().to_degrees(), "dynamic_pressure_Pa": 0.5 * air.density * speed * speed, "mach": speed / air.speed_of_sound, "time_s": a.t },
            "end_position_m": [a.state.r.x, a.state.r.y, a.state.r.z],
            "distance_m": a.state.r.normalize().cross(&e.landing.normalize()).norm().asin() * WGS84_A,
            "along_m": corridor.along(&a.state.r) - target, "across_m": corridor.crossrange(&a.state.r), "allowed_m": a.allowed,
            "reach_m": { "guidance": a.reach, "truth": a.reach_truth }, "gap_m": { "guidance": gaps[0], "truth": gaps[1] }, "within_reach": Reach::of(gaps).name(),
            "reach_without_reversals_m": { "guidance": a.reach_without_reversals[0], "truth": a.reach_without_reversals[1] }, "within_reach_without_reversals": Reach::of(old).name(),
            "rounds_of_the_first_plan": a.first_rounds.0, "first_plan_settled": a.first_rounds.1, "cycles_whose_plan_did_not_settle": a.unsettled, "cycles_that_kept_the_last_bank": a.stayed,
            "plan_reads_first_angle_s": a.clamped.0, "cycles_in_which_the_change_comes_too_late": a.clamped.1,
            "reversals_planned": a.planned, "reversal_times_s": a.reversals, "cycles_without_usable_lift": a.without_lift, "planned_anew": a.replanned, "cycles_with_the_last_bank": a.held, "cycles_looking_beyond_half_the_earth": a.beyond, "reserve": reserve_of(&a.reserve), "reserve_for_the_change": reserve_of(&a.reserve_for_the_change), "reserve_before_learning": reserve_of(&a.reserve_before_learning),
            "some_bank_is_safe_at_the_entry": a.reserve_before_learning.first.as_ref().map(|x| x.margin >= 0.0),
            "trim": { "cycles": a.trim.cycles, "cycles_at_the_limit": a.trim.at_the_limit, "least_deg": a.trim.least, "most_deg": a.trim.most, "changes_of_side": a.trim.changes, "holding_it": "not shown" },
        })
    }
}

/// What the reserve for the coefficients under Mach 5 did; null without it.
fn reserve_of(log: &Log) -> Value {
    let one = |x: &Left| json!({ "margin_m": x.margin, "near_far_of_the_corners_m": x.spans.to_vec(), "way_flown_aside_of_the_target_deg": x.aside });
    log.first.as_ref().zip(log.last.as_ref()).map_or(Value::Null, |(first, last)| json!({ "cycles_short": log.short, "cycles_with_another_plan": log.changed, "cycles_whose_flown_plan_left_too_little": log.below_zero, "first": one(first), "last": one(last) }))
}

/// Both ends and every whole degree between them: 30 and 60 deg, where the
/// tables change, are whole.
fn every_degree(low: f64, high: f64) -> impl Iterator<Item = f64> {
    let whole = (low.floor() as i32 + 1..high.ceil() as i32).map(f64::from);
    [low, high].into_iter().chain(whole)
}

/// `Limited` never asks the body of its course.
struct Nothing;
static NOTHING: Nothing = Nothing;
impl starship_core::gnc::entry_range::EntryBody for Nothing {
    fn try_aero(&self, _: starship_core::gnc::entry_range::Leg, _: f64, _: f64, _: &starship_core::gnc::entry_range::AirState, _: &dyn EntryAir) -> Result<starship_core::gnc::entry3d::Aero3, InputError> {
        Err(InputError::OutOfDomain("body"))
    }
    fn leg_after(&self, leg: starship_core::gnc::entry_range::Leg, _: f64) -> starship_core::gnc::entry_range::Leg {
        leg
    }
}

/// Least and most with the dynamic pressure [Pa] at which each came.
#[derive(Clone, Copy, Debug)]
struct Extremes([(f64, f64); 2]);

impl Extremes {
    const EMPTY: Self = Self([(f64::INFINITY, 0.0), (f64::NEG_INFINITY, 0.0)]);
    fn add(&mut self, x: f64, q: f64) {
        if x < self.0[0].0 {
            self.0[0] = (x, q);
        }
        if x > self.0[1].0 {
            self.0[1] = (x, q);
        }
    }
    fn json(&self) -> Value {
        json!({ "least": self.0[0].0, "at_Pa": self.0[0].1, "most": self.0[1].0, "at_Pa_most": self.0[1].1 })
    }
}

/// Moments of one band of the Mach number ÷ (q S) [m] and in N m.
#[derive(Clone, Copy, Debug)]
struct Band {
    /// To turn: roll, pitch, yaw.
    turning: [Extremes; 3],
    turning_newton: [Extremes; 3],
    /// Of the body alone, and turning less body in the same instant with the same
    /// arrangement: what something else has to give in pitch.
    body: Extremes,
    needed: Extremes,
}

const EMPTY: Band = Band { turning: [Extremes::EMPTY; 3], turning_newton: [Extremes::EMPTY; 3], body: Extremes::EMPTY, needed: Extremes::EMPTY };

/// What happens along one flight.
pub struct Record<'a> {
    world: &'a ClosedWorld,
    body: AnyAngle<'a>,
    air: &'a dyn EntryAir,
    parts: Vec<&'a Arrangement>,
    angles: Angles,
    bands: [Option<Band>; 4],
    normal: [f64; 2],
    axial: [f64; 2],
    unlearned_cycles: u32,
    full_cycles: u32,
    cycles: u32,
    errors: [f64; 3],
    /// Largest of the angle of attack, the bank and the whole attitude [deg] where the air is dense
    /// enough to learn, and of the position [m].
    dense_errors: [f64; 3],
    position_error: f64,
    fastest: [f64; 2],
    past_last_angle: f64,
    carried: f64,
    peak_pressure: f64,
    peak_load: f64,
}

impl<'a> Record<'a> {
    pub fn new(world: &'a ClosedWorld, c: &Case) -> Self {
        let body = world.body(c, c.truth, Learned::NONE, true);
        // cases of the same mass fly the same path; every arrangement counts
        let parts: Vec<&Arrangement> = if c.development {
            world.arrangements.iter().filter(|(m, _)| (m - c.mass).abs() < 1.0).flat_map(|(_, a)| a).collect()
        } else {
            world.check.iter().filter(|(k, _)| k.number == c.number).flat_map(|(_, a)| a).collect()
        };
        Self { world, body, air: &world.entries.truth, parts, angles: c.angles, bands: [None; 4], normal: [1.0; 2], axial: [0.0; 2], unlearned_cycles: 0, full_cycles: 0, cycles: 0, errors: [0.0; 3], dense_errors: [0.0; 3], position_error: 0.0, fastest: [0.0; 2], past_last_angle: 0.0, carried: 0.0, peak_pressure: 0.0, peak_load: 0.0 }
    }

    /// Ends of the centre of pressure [m] at every angle between the ordered and
    /// the real one; while the angle changes above Mach 5, between both attitudes
    /// and the real one (ruling 117).
    fn centre(&self, s: &Seen, speed: f64, h: f64) -> [f64; 2] {
        let ordered = s.angles.alpha.angle;
        let real = (ordered + s.error.alpha).min(LAST_ANGLE);
        let (first, belly) = (self.angles.first, self.angles.belly);
        let wide = |out: [f64; 2], c: [f64; 2]| [out[0].min(c[0]), out[1].max(c[1])];
        let none = [f64::INFINITY, f64::NEG_INFINITY];
        if s.angles.above {
            let turning = ordered != first && ordered != belly;
            let (low, high) = if turning { (first.min(belly).min(real), first.max(belly).max(real)) } else { (ordered.min(real), ordered.max(real)) };
            return every_degree(low, high).map(|a| self.world.fast_centre(a)).fold(none, wide);
        }
        let at = self.air.try_air(h).unwrap();
        let across = |alpha: f64| at.density * speed * alpha.to_radians().sin() * self.world.tables.diameter / at.viscosity;
        let mach = (speed / at.speed_of_sound).min(BANDS[0]);
        every_degree(ordered.min(real), ordered.max(real)).map(|a| self.world.tables.belly.try_at(a, mach, across(a)).unwrap()).map(|row| [row[2], row[3]]).fold(none, wide)
    }

    pub fn json(&self) -> Value {
        let named = |v: &[Extremes; 3]| AXES.iter().zip(v).map(|(n, e)| (n.to_string(), e.json())).collect::<serde_json::Map<_, _>>();
        let bands: Vec<Value> = self.bands.iter().zip(NAMES).filter_map(|(b, name)| b.map(|b| json!({
            "band": name, "turning_over_q_S_m": named(&b.turning), "turning_N_m": named(&b.turning_newton), "body_over_q_S_m": b.body.json(), "needed_pitch_over_q_S_m": b.needed.json() }))).collect();
        json!({ "bands": bands, "arrangements": self.parts.len(), "normal_factor": self.normal, "axial_difference": self.axial, "normal_factor_unusual": self.normal[0] < UNUSUAL[0] || self.normal[1] > UNUSUAL[1],
            "time_without_learning_s": 2 * self.unlearned_cycles, "time_at_full_scale_s": 2 * self.full_cycles, "cycles": self.cycles,
            "largest_attitude_error_deg": { "alpha": self.errors[0], "bank": self.errors[1], "sideslip_not_simulated": self.errors[2] }, "largest_attitude_error_while_learning_deg": { "alpha": self.dense_errors[0], "bank": self.dense_errors[1], "whole": self.dense_errors[2] }, "largest_position_error_m": self.position_error, "largest_angle_past_the_tables_deg": self.past_last_angle,
            "fastest_deg_s": { "alpha": self.fastest[0], "bank": self.fastest[1], "velocity_in_space": self.carried }, "peak_dynamic_pressure_Pa": self.peak_pressure, "peak_aerodynamic_acceleration_m_s2": self.peak_load })
    }
}

fn grow(into: &mut f64, x: f64) {
    *into = into.max(x.abs());
}

impl Watch for Record<'_> {
    fn measured(&mut self, m: &Measured) {
        self.cycles += 1;
        self.unlearned_cycles += u32::from(!m.learned);
        self.full_cycles += u32::from(m.full);
        self.normal = [self.normal[0].min(m.correction.normal), self.normal[1].max(m.correction.normal)];
        self.axial = [self.axial[0].min(m.correction.axial), self.axial[1].max(m.correction.axial)];
        grow(&mut self.errors[0], m.alpha_error);
        grow(&mut self.errors[1], m.bank_error.to_degrees());
        grow(&mut self.errors[2], m.sideslip);
        grow(&mut self.position_error, m.position_error);
        if m.learned {
            grow(&mut self.dense_errors[0], m.alpha_error);
            grow(&mut self.dense_errors[1], m.bank_error.to_degrees());
            grow(&mut self.dense_errors[2], m.attitude_error);
        }
    }

    fn seen(&mut self, s: &Seen) {
        let (h, speed) = (ellipsoid_height(&s.state.r), s.state.v.norm());
        let at = self.air.try_air(h).unwrap();
        let (mach, q) = (speed / at.speed_of_sound, 0.5 * at.density * speed * speed);
        let above = s.angles.above;
        let alpha = s.angles.alpha.angle + s.error.alpha;
        self.past_last_angle = self.past_last_angle.max(alpha - LAST_ANGLE);
        grow(&mut self.fastest[0], s.angles.alpha.rate);
        grow(&mut self.fastest[1], s.angles.bank.rate.to_degrees());
        let [cn, ca] = self.body.try_coefficients(above, alpha, h, speed, &at, self.air).unwrap();
        let scale = q * self.body.area(above);
        self.peak_pressure = self.peak_pressure.max(q);
        self.peak_load = self.peak_load.max(scale * cn.hypot(ca) / self.body.mass);
        let centre = self.centre(s, speed, h);
        let bank = s.angles.bank.angle + s.error.bank;
        let aero = self.body.try_aero(above, alpha, h, speed, &at, self.air).unwrap();
        let pull = deriv(&s.state, &aero, bank, ENV, &|_: &Vector3<f64>| at.density).v;
        let carried = carried(&s.state, &pull, alpha, bank, ENV.spin);
        self.carried = self.carried.max(carried.norm().to_degrees());
        let band = &mut self.bands[if above { 0 } else { 1 + BANDS[1..].iter().filter(|b| mach < **b).count() }];
        let b = band.get_or_insert(EMPTY);
        for part in &self.parts {
            let turning = turning_moment(&part.inertia, &s.angles, &carried);
            for i in 0..3 {
                b.turning[i].add(turning[i] / scale, q);
                b.turning_newton[i].add(turning[i], q);
            }
            for c in centre {
                let own = moment(cn, ca, c, part.x, part.z);
                b.body.add(own, q);
                b.needed.add(turning[1] / scale - own, q);
            }
        }
    }
}

/// A record and, every cycle, how far past the target both ends of the bank carry.
struct WithRange<'a> {
    record: Record<'a>,
    all: Vec<(f64, [f64; 2])>,
}

impl Watch for WithRange<'_> {
    fn measured(&mut self, m: &Measured) {
        self.record.measured(m);
    }
    fn seen(&mut self, s: &Seen) {
        self.record.seen(s);
    }
    fn asks_range(&self) -> bool {
        true
    }
    fn range_left(&mut self, t: f64, past: [f64; 2]) {
        self.all.push((t, past));
    }
}

/// Every this many cycles one row is kept.
const RANGE_ROW_EVERY: usize = 10;

/// `leaves_s`: the first cycle from which on the target stays more than the
/// allowed distance outside; none when it never does.
fn left(all: &[(f64, [f64; 2])], allowed: f64) -> Value {
    let inside = |p: &[f64; 2]| p[0] <= allowed && -allowed <= p[1];
    let last = all.iter().rposition(|x| inside(&x.1));
    let leaves = all.get(last.map_or(0, |i| i + 1)).map(|x| x.0);
    let rows: Vec<Value> = all.iter().step_by(RANGE_ROW_EVERY).map(|(t, p)| json!([t, p[0], p[1]])).collect();
    json!({ "leaves_s": leaves, "last_cycle_s": all.last().map(|x| x.0), "t_s_nearer_and_farther_past_the_target_m": rows })
}
