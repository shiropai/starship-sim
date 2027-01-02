//! The guided entry of the Ship in the simulator (C136; reviews 2027-01-02-g, section 4,
//! and -h, section 3): one flight of batch 5, number `NUMBER`, from the entry interface to
//! the height of the flip. It is a segment of its own, not the flight that the ascent
//! began. Its inputs are generated (`entry_tables`) from data/ by
//! tests/checkpoints/C136_product_entry.rs. C136 has not passed: `LABEL`.

use super::entry_tables as input;
use crate::aero::belly_range::BellyRange;
use crate::aero::table::CoeffTable;
use crate::check::{self, InputError};
use crate::determinism::{fnv, FNV_START};
use crate::env::dispersion::{AtmosphereConfig, NominalAtmosphere};
use crate::env::earth::WGS84_A;
use crate::env::nrlmsise00::SpaceWeather;
use crate::gnc::closed::air::TabledAir;
use crate::gnc::closed::flight::{Flight, Goal, Mission, OnGuidanceError, Seen, Watch};
use crate::gnc::closed::nav::{fastest, Axis, Navigation, Outage, Unit, ATTITUDE};
use crate::gnc::closed::orders::Lateral;
use crate::gnc::closed::reserve::{Bodies, LateBodies, Reserve, GRID, WAIT};
use crate::gnc::closed::rules::{Draws, Learning, Planning, Sensors, LAST, MOST_ROUNDS};
use crate::gnc::closed::{ENV, GUIDANCE_PERIOD, STEPS};
use crate::gnc::entry3d::{ellipsoid_height, Aero3, State3};
use crate::gnc::entry_any_angle::{AnyAngle, Band, Place, Shape, ShipTables};
use crate::gnc::entry_body::{Border, TABLES_MEET};
use crate::gnc::entry_estimate::{Filter, Learned, Reader};
use crate::gnc::entry_free::{AttitudeError, Limited, Motion, Pose};
use crate::gnc::entry_range::{Corridor, Course};
use crate::gnc::entry_room::{Room, MOST_TRACKS};
use crate::math::atan2;
use crate::thermo::attachment_line::{AirRow, EquilibriumAir};
use nalgebra::Vector3;
use std::cell::Cell;
use std::rc::Rc;

/// The flight of batch 5 that is flown: real coefficients in the middle of their ranges.
pub const NUMBER: u32 = input::NUMBER;

/// Always visible next to the flight (review 2027-01-02-h, section 3).
pub const LABEL: &str = "沒通過檢查（第五批 501 條裡 24 條沒過）・沒有風・沒有證明配得平・沒有證明襟翼做得到這個攻角・81 公里以下要收得到定位";
/// What the page explains with it.
pub const EXPLANATION: &str = "這是單獨的一段，不是同一趟飛行的延續。81.4 到 21.3 公里一直收不到定位時，115 條裡 110 條沒過、飛不完或出錯。襟翼角度沒有計算。";

/// Most points of one guidance period: the last of the one before, the steps, and one more
/// where the bank reverses within a step.
const MOST_POINTS: usize = STEPS as usize + 2;

type Onboard = Box<dyn Fn(Learned) -> Limited<'static>>;
type Entry = Mission<'static, Limited<'static>, Onboard>;

/// What every flight reads and none changes.
struct World {
    tables: ShipTables,
    air: TabledAir,
    room: Rc<Room<Pose>>,
}

fn line(x: &[f64], y: &[f64]) -> CoeffTable {
    CoeffTable::new(vec![x.to_vec()], y.to_vec())
}

fn try_tables() -> Result<ShipTables, InputError> {
    let belly = BellyRange::try_new(input::BELLY_MACH.to_vec(), input::BELLY_ANGLE.to_vec(), [input::BELLY_SLOW.to_vec(), input::BELLY_BETWEEN.to_vec(), input::BELLY_FAST.to_vec()])?;
    Ok(ShipTables {
        fast: [line(&input::FAST_ANGLE, &input::FAST_NORMAL), line(&input::FAST_ANGLE, &input::FAST_AXIAL)],
        bands: input::BANDS.iter().map(|&[from, to, a, b, c, d]| Band { from, to, ratio: [[a, b], [c, d]] }).collect(),
        belly,
        axial_at_zero: line(&input::AXIAL_MACH, &input::AXIAL_COEFFICIENT),
        areas: input::AREAS,
        diameter: input::DIAMETER,
    })
}

/// The air of the day without an error of its density: the same for the guidance and for
/// the real Ship.
fn try_air() -> Result<TabledAir, InputError> {
    let (f107a, f107, ap) = input::SPACE_WEATHER;
    let (iyd, sec) = input::ENTRY_DAY;
    let day = NominalAtmosphere { cfg: AtmosphereConfig { space_weather: SpaceWeather { iyd, sec, f107a, f107, ap: [ap; 7] }, glat_deg: input::SITE_DEG[0], glong_deg: input::SITE_DEG[1] } };
    let row = |&[temperature, log10_pressure, enthalpy, log10_density_over_pressure, log10_viscosity]: &[f64; 5]| AirRow { temperature, log10_pressure, enthalpy, log10_density_over_pressure, log10_viscosity };
    let rows: Vec<AirRow> = input::EQUILIBRIUM_AIR.iter().map(row).collect();
    TabledAir::try_new(&EquilibriumAir::try_new(&rows)?, &|h| day.try_at(h))
}

thread_local! {
    static WORLD: Cell<Option<&'static World>> = const { Cell::new(None) };
}

/// Made once for a thread and kept as long as the program runs: no input of it can change.
fn try_world() -> Result<&'static World, InputError> {
    if let Some(world) = WORLD.get() {
        return Ok(world);
    }
    let world: &'static World = Box::leak(Box::new(World { tables: try_tables()?, air: try_air()?, room: Room::new(MOST_TRACKS) }));
    WORLD.set(Some(world));
    Ok(world)
}

/// `Limited` never asks the body of its course.
static UNUSED: Aero3 = Aero3 { mass: 1.0, sref: 1.0, cl: 0.0, cd: 0.0 };

const MIDDLE: Place = Place { above: [0.5; 2], below: [0.5; 2] };

impl World {
    fn body(&'static self, place: Place, shape: Shape, learned: Learned) -> AnyAngle<'static> {
        AnyAngle { tables: &self.tables, mass: input::MASS, place, shape, base_pressure: 0.0, learned, border: Border::USUAL }
    }

    fn motion(&'static self, body: AnyAngle<'static>) -> Limited<'static> {
        let [first, belly, belly_below] = input::PROGRAMME;
        Limited { body, course: Course { body: &UNUSED, air: &self.air, env: ENV, h_flip: input::FLIP_HEIGHT }, angles: [first, belly], belly_below, limit: input::ANGULAR_ACCELERATION, room: &self.room }
    }

    fn reserve(&'static self, target: Vector3<f64>) -> Reserve<'static, Limited<'static>> {
        let [first, belly, belly_below] = input::PROGRAMME;
        let bodies: Bodies<'static, Limited<'static>> = Rc::new(move |k, above, below| self.motion(self.body(Place { above: above.unwrap_or(MIDDLE.above), below }, Shape::Fixed, k)));
        let late: LateBodies<'static, Limited<'static>> = Rc::new(move |k, below| self.motion(self.body(MIDDLE, Shape::OnceAt(belly, below), k)));
        Reserve {
            bodies, late: Some(late), parts: LAST.parts(), above_known: false, target, grid: GRID, wait: WAIT,
            changes_from: Some(first).filter(|_| belly_below < TABLES_MEET), most: false, backwards: false,
        }
    }
}

fn unit() -> Unit {
    let axis = |[rate, noise, quantum, full_scale, bias, bias_walk]: [f64; 6]| Axis { rate, noise, quantum, full_scale, bias, bias_walk };
    let [fix, position, speed] = input::FIX_AND_START;
    Unit { gyro: axis(input::GYRO), accelerometer: axis(input::ACCELEROMETER), fix, position, speed }
}

fn try_mission(world: &'static World) -> Result<Entry, InputError> {
    let [r, v] = input::START.map(Vector3::from);
    let (start, landing) = (State3 { r, v }, Vector3::from(input::LANDING));
    let corridor = Corridor::try_new(&start.r, &landing)?;
    let body = world.body(MIDDLE, Shape::Fixed, Learned::NONE);
    let [time_constant, threshold] = input::FILTER;
    let [quantum, full_scale] = input::ACCELEROMETER_READING;
    Ok(Mission {
        onboard: Box::new(move |k| world.motion(world.body(MIDDLE, Shape::Fixed, k))),
        model: body, model_air: &world.air, truth: world.motion(body), truth_body: body, truth_air: &world.air,
        h_flip: input::FLIP_HEIGHT, start, goal: Goal::Point(corridor.along(&landing)), corridor, side: input::SIDE,
        lateral: Lateral::Smith, learning: Learning::On, filter: Filter { time_constant, threshold },
        sensors: Sensors { reader: Reader { quantum, full_scale }, ..Sensors::PERFECT },
        seed: input::SEED, steps: STEPS, fixed_drift: None, planning: Planning::Together(MOST_ROUNDS), rules: LAST,
        navigation: Some(Navigation { unit: unit(), attitude: ATTITUDE, outage: Outage::Eft1, fastest: fastest(input::ANGULAR_ACCELERATION) }),
        reserve: Some(world.reserve(landing)), on_guidance_error: OnGuidanceError::KeepLast,
    })
}

/// The points of the guidance period flown last, the last of the one before first.
struct Points(Vec<Seen>);

impl Watch for Points {
    fn seen(&mut self, s: &Seen) {
        debug_assert!(self.0.len() < MOST_POINTS);
        self.0.push(*s);
    }
}

/// What the page shows of one instant; nothing else of the entry is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    /// Since the entry interface [s].
    pub t: f64,
    /// Above the WGS84 ellipsoid [m].
    pub height: f64,
    /// Relative to the Earth, which without wind is the air too [m/s].
    pub speed: f64,
    pub mach: f64,
    /// Of the real Ship, not the ordered ones [rad].
    pub bank: f64,
    pub alpha: f64,
    /// Along the ground to the landing point [m].
    pub distance: f64,
    pub fix: bool,
}

/// The entry while it flies. The guidance and the Ship go on one guidance period at a
/// time; `try_shown` only reads what they left.
pub struct EntryFlight {
    mission: Entry,
    flight: Flight<Pose>,
    draws: Draws,
    points: Points,
    periods: u32,
    end: Option<(State3, f64)>,
    hash: u64,
}

impl EntryFlight {
    /// At the entry interface. The only place that takes memory (C93).
    pub fn try_new() -> Result<Self, InputError> {
        let mission = try_mission(try_world()?)?;
        let flight = mission.try_load_flight()?;
        let mut points = Points(Vec::with_capacity(MOST_POINTS));
        points.seen(&Seen { t: 0.0, state: flight.ship.s, angles: mission.truth.angles(flight.ship.pose, 0.0), error: AttitudeError::default() });
        Ok(Self { draws: Draws::new(mission.seed, false), mission, flight, points, periods: 0, end: None, hash: FNV_START })
    }

    /// Flies until the time `t` [s] can be shown; nothing more after the height of the flip.
    pub fn try_fly_to(&mut self, t: f64) -> Result<(), InputError> {
        check::finite("t", t)?;
        while self.end.is_none() && t > f64::from(self.periods) * GUIDANCE_PERIOD {
            let before = self.points.0.len() - 1;
            self.points.0.drain(..before);
            let (_, arrival) = self.mission.try_next(&mut self.flight, &mut self.points, &mut self.draws, &self.mission.sensors)?;
            self.end = arrival.map(|a| (a.state, a.t));
            self.periods += 1;
            self.points.0[1..].iter().for_each(|p| fold(&mut self.hash, p));
        }
        Ok(())
    }

    /// State and time at the height of the flip, once it is there.
    pub fn end(&self) -> Option<(State3, f64)> {
        self.end
    }

    /// Of the bits of every point flown so far: the same on every machine and in every
    /// browser (as C42).
    pub fn hash(&self) -> u64 {
        self.hash
    }

    /// Cycles flown with the command of the one before.
    pub fn kept(&self) -> u32 {
        self.flight.kept()
    }

    /// The instant `t` [s], or the nearest one there is. Between two points of the flight
    /// the position follows the cubic with their positions and velocities, the angles the
    /// straight line; the error of the attitude is that of the guidance period. Nothing of
    /// this goes back into the flight.
    pub fn try_shown(&self, t: f64) -> Result<Shown, InputError> {
        check::finite("t", t)?;
        let points = &self.points.0;
        let next = points.partition_point(|p| p.t < t).min(points.len() - 1);
        let (a, b) = (&points[next.saturating_sub(1)], &points[next]);
        let t = t.clamp(a.t, b.t);
        let f = if b.t > a.t { (t - a.t) / (b.t - a.t) } else { 1.0 };
        let state = between(&a.state, &b.state, b.t - a.t, f);
        let angle = |of: fn(&Seen) -> f64| of(a) + f * (of(b) - of(a));
        let (height, speed) = (ellipsoid_height(&state.r), state.v.norm());
        let landing = Vector3::from(input::LANDING);
        Ok(Shown {
            t, height, speed, mach: speed / self.mission.truth_air.try_air(height)?.speed_of_sound,
            bank: angle(|s| s.angles.bank.angle) + b.error.bank,
            alpha: (angle(|s| s.angles.alpha.angle) + b.error.alpha).to_radians(),
            distance: atan2(state.r.cross(&landing).norm(), state.r.dot(&landing)) * WGS84_A,
            fix: Outage::Eft1.try_available(t, height)?,
        })
    }
}

fn fold(hash: &mut u64, p: &Seen) {
    let angles = [p.t, p.angles.alpha.angle, p.angles.bank.angle, p.error.alpha, p.error.bank];
    p.state.r.iter().chain(&p.state.v).chain(&angles).for_each(|x| fnv(hash, *x));
}

/// The cubic through two states `time` [s] apart, at the part `f` of the way.
fn between(a: &State3, b: &State3, time: f64, f: f64) -> State3 {
    if f == 0.0 || time == 0.0 {
        return *a;
    }
    if f == 1.0 {
        return *b;
    }
    let g = 1.0 - f;
    let r = a.r * (g * g * (1.0 + 2.0 * f)) + b.r * (f * f * (1.0 + 2.0 * g)) + (a.v * g - b.v * f) * (f * g * time);
    let v = (b.r - a.r) * (6.0 * f * g / time) + a.v * (g * (g - 2.0 * f)) + b.v * (f * (f - 2.0 * g));
    State3 { r, v }
}
