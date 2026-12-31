// The cases of C136 part 1 and what is written of each (method, sections 3, 5).
#![allow(dead_code)]

use super::entry_aero::{height_rate, start_state};
use super::entry_atm::atmospheres;
use super::entry_c50::{start, val, yaml};
use super::entry_given::{json, programmes, Air, Angles, Stores, BASE_PRESSURE};
use super::entry_given_flaps::{held, End, FlapForce, Flapped};
use super::entry_given_flight::{course, try_fly, Arrival, Lateral, Mission, Seen, Version, STEPS};
use super::entry_given_moment::range;
use nalgebra::Vector3;
use serde_json::{json, Value};
use starship_core::aero::belly_range::flags;
use starship_core::check::InputError;
use starship_core::gnc::entry3d::{ellipsoid_height, State3};
use starship_core::gnc::entry_body::RangedBody;
use starship_core::gnc::entry_range::{Corridor, EntryAir, Leg};

/// Every tenth case is for the development of the second lateral logic; the others
/// may not fly with it before the program is final and reviewed (ruling 105).
pub const DEVELOPMENT: usize = 10;
pub const SECOND_IS_FINAL: bool = true;

/// Whether the target lies between the ranges at bank 0 and 90 deg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Yes,
    /// The two airs do not agree: listed, neither passed nor failed.
    Border,
    No,
}

impl Reach {
    /// From the gaps [m] in the nominal air and in the air of the day.
    pub fn of(gaps: [f64; 2]) -> Self {
        match gaps.map(|g| g == 0.0) {
            [true, true] => Self::Yes,
            [false, false] => Self::No,
            _ => Self::Border,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::Border => "border",
            Self::No => "no",
        }
    }
}

/// Knudsen number (free path ÷ diameter) above which the flow is no longer
/// taken as continuous (method, section 3).
const RAREFIED: f64 = 0.01;
/// Mach numbers that part the output; the first is where the tables meet.
const BANDS: [f64; 3] = [5.0, 1.2, 0.4];
const NAMES: [&str; 4] = ["Mach 5 and above", "Mach 1.2 to 5", "Mach 0.4 to 1.2", "below Mach 0.4"];

#[derive(Clone, Debug)]
pub struct Mass {
    pub name: String,
    pub entry: f64,
    pub x: [f64; 2],
    pub z: [f64; 2],
}

/// One flight. `onboard` and `upper`: ends of C_N and C_A the guidance and the
/// simulation use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub mass: usize,
    pub angles: usize,
    pub upper: [bool; 2],
    pub onboard: [bool; 2],
    pub side: f64,
    pub base_pressure: bool,
    /// Four flaps with their largest C_N where it is inferred (ruling 125).
    pub flaps: bool,
    pub steps: u32,
    pub lateral: Lateral,
    pub version: Version,
}

pub struct Entries {
    pub stores: Stores,
    pub flaps: FlapForce,
    pub nominal: Air,
    pub truth: Air,
    pub masses: Vec<Mass>,
    pub programmes: Vec<Angles>,
    pub start: State3,
    pub landing: Vector3<f64>,
    pub target: f64,
    pub h_flip: f64,
}

impl Entries {
    pub fn load() -> Self {
        let e = yaml("entry.yaml");
        let (guidance, simulation) = atmospheres("flight10");
        let place = |lat: f64, lon: f64| {
            let (lat, lon) = (lat.to_radians(), lon.to_radians());
            Vector3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
        };
        let pair = |v: &Value| [0, 1].map(|i| v[i].as_f64().unwrap());
        let cg = json("reference/c136/cg_range.json");
        let masses = cg["cases"].as_array().unwrap().iter().filter(|c| c["layer"] == "spread").map(|c| Mass {
            name: format!("{}, dry {} kg, main tanks {} kg", c["ship"].as_str().unwrap(), c["dry_mass"], c["main_tank_residual"]),
            entry: c["entry_mass"].as_f64().unwrap(),
            x: pair(&c["x"]),
            z: pair(&c["z"]),
        });
        Self {
            stores: Stores::load(),
            flaps: FlapForce::load(End::Upper),
            nominal: Air::new(move |h| guidance.try_at(h).unwrap()),
            truth: Air::new(move |h| simulation.try_at(h).unwrap()),
            masses: masses.collect(),
            programmes: programmes(),
            start: start_state(&start(&e, "position")),
            landing: place(val(&e, "entry", "landing_latitude"), val(&e, "entry", "landing_longitude")),
            target: val(&e, "entry", "target_range"),
            h_flip: val(&e, "entry", "flip_altitude"),
        }
    }

    /// The 960 main cases: 12 masses, 10 programmes, 4 pairs of ends, 2 sides.
    pub fn main_cases(&self) -> Vec<Case> {
        let mut out = Vec::new();
        for mass in 0..self.masses.len() {
            for angles in 0..self.programmes.len() {
                for ends in 0..4usize {
                    let upper = [ends & 1 == 1, ends & 2 == 2];
                    out.extend([1.0, -1.0].map(|side| Case { mass, angles, upper, onboard: upper, side, base_pressure: false, flaps: false, steps: STEPS, lateral: Lateral::Smith, version: Version::First }));
                }
            }
        }
        out
    }

    /// Place of the case in the list of the main ones.
    pub fn number(&self, c: &Case) -> usize {
        let ends = usize::from(c.upper[0]) + 2 * usize::from(c.upper[1]);
        ((c.mass * self.programmes.len() + c.angles) * 4 + ends) * 2 + usize::from(c.side < 0.0)
    }

    pub fn body(&self, c: &Case, upper: [bool; 2]) -> RangedBody {
        self.stores.body(self.masses[c.mass].entry, &self.programmes[c.angles], upper, if c.base_pressure { BASE_PRESSURE } else { 0.0 })
    }

    pub fn try_fly(&self, c: &Case, watch: &mut dyn FnMut(&Seen)) -> Result<Arrival, InputError> {
        if c.version == Version::Second && !SECOND_IS_FINAL && self.number(c) % DEVELOPMENT != 0 {
            return Err(InputError::OutOfDomain("second version not final: only the development cases may fly (ruling 105)"));
        }
        let with = |upper| Flapped { body: self.body(c, upper), flaps: c.flaps.then_some(&self.flaps) };
        let (flown, thought) = (with(c.upper), with(c.onboard));
        let truth = course(&flown, &self.truth, self.h_flip);
        let leg = flown.body.leg_at_start(truth.try_mach(&self.start)?);
        let corridor = Corridor::try_new(&self.start.r, &self.landing)?;
        try_fly(&Mission { onboard: course(&thought, &self.nominal, self.h_flip), truth, start: self.start, leg, target: self.target, corridor, side: c.side, lateral: c.lateral, version: c.version, steps: c.steps }, watch)
    }

    /// The row of one case; a flight that stops with an error is a row too.
    pub fn row(&self, c: &Case) -> Value {
        let label = self.label(c);
        let mut seen = Record::new(self, c);
        match self.try_fly(c, &mut |s| seen.add(s)) {
            Ok(a) => {
                let mut result = self.arrival(&a);
                if c.version == Version::Second {
                    result["planned_anew"] = json!(a.replanned);
                    result["cycles_with_the_last_bank"] = json!(a.held);
                }
                json!({ "case": label, "result": result, "along": seen.json() })
            }
            Err(e) => json!({ "case": label, "error": format!("{e:?}") }),
        }
    }

    fn label(&self, c: &Case) -> Value {
        let (m, a) = (&self.masses[c.mass], &self.programmes[c.angles]);
        let ends = |u: [bool; 2]| json!({ "C_N": if u[0] { "upper" } else { "lower" }, "C_A": if u[1] { "upper" } else { "lower" } });
        let mut out = json!({ "mass": m.name, "entry_mass_kg": m.entry, "alpha_first_deg": a.first, "alpha_belly_deg": a.belly, "belly_below_mach": a.belly_below,
            "simulated": ends(c.upper), "guidance": ends(c.onboard), "first_side": c.side, "base_pressure": c.base_pressure, "steps_per_2_s": c.steps });
        // only where there are any: rows stored before the flaps lack it
        if c.flaps {
            out["flaps"] = json!("four, largest C_N, below Mach 1.46 (aft) and 1.96 (forward), from 60 deg");
        }
        out
    }

    fn arrival(&self, a: &Arrival) -> Value {
        let (h, speed) = (ellipsoid_height(&a.state.r), a.state.v.norm());
        let air = self.truth.try_air(h).unwrap();
        // within reach only when the predictions in both airs hold the target (ruling 104)
        let gaps = [a.reach, a.reach_truth].map(|r| (r[0] - self.target).max(self.target - r[1]).max(0.0));
        json!({
            "flip": { "speed_m_s": speed, "path_angle_deg": (height_rate(&a.state) / speed).clamp(-1.0, 1.0).asin().to_degrees(), "dynamic_pressure_Pa": 0.5 * air.density * speed * speed, "mach": speed / air.speed_of_sound, "time_s": a.t },
            "range_error_m": a.range_error, "crossrange_m": a.crossrange, "allowed_m": a.allowed, "allowed_from_horizontal_speed_m": a.allowed_horizontal,
            "distance_to_landing_point_m": a.state.r.normalize().dot(&self.landing).clamp(-1.0, 1.0).acos() * starship_core::env::earth::WGS84_A,
            "reach_m": { "nominal_air": a.reach, "air_of_the_day": a.reach_truth }, "gap_m": { "nominal_air": gaps[0], "air_of_the_day": gaps[1] }, "within_reach": Reach::of(gaps).name(),
            "reversals_planned": a.planned,
            "reversals": a.reversals.iter().map(|r| json!({ "time_s": r.t, "bank_deg": r.sigma.to_degrees(), "dynamic_pressure_Pa": r.dynamic_pressure })).collect::<Vec<_>>(),
            "cycles_without_usable_lift": a.without_lift,
        })
    }
}

/// Key of the moment ÷ (q S); results stored before 2026-12-28 lack it.
pub const LENGTH: &str = "moment_over_q_S_m";

/// What the body does along the flight, per band of the Mach number.
struct Record<'a> {
    world: &'a Entries,
    case: Case,
    body: RangedBody,
    fast: [([f64; 2], [f64; 2], [f64; 2]); 2],
    moment: [Option<[f64; 2]>; 4],
    /// Moment ÷ (q S) [m], S the area of the table of that band (ruling 112).
    length: [Option<[f64; 2]>; 4],
    doubled: [Option<[f64; 2]>; 4],
    report_only: [bool; 4],
    no_measurement: [bool; 4],
    states: [Option<Value>; 3],
    last: Option<(f64, f64)>,
    peak_pressure: f64,
    peak_load: f64,
    rarefied_loss: f64,
    loss: f64,
}

fn widen(into: &mut Option<[f64; 2]>, m: [f64; 2]) {
    *into = Some(into.map_or(m, |o| [o[0].min(m[0]), o[1].max(m[1])]));
}

impl<'a> Record<'a> {
    fn new(world: &'a Entries, case: &Case) -> Self {
        let a = &world.programmes[case.angles];
        let fast = [a.first, a.belly].map(|alpha| {
            let (low, high) = (world.stores.fast(alpha, [false, false]), world.stores.fast(alpha, [true, true]));
            ([low[0], high[0]], [low[1], high[1]], world.stores.fast_centre(alpha))
        });
        Self { world, case: *case, body: world.body(case, case.upper), fast, moment: [None; 4], length: [None; 4], doubled: [None; 4], report_only: [false; 4], no_measurement: [false; 4], states: [None, None, None], last: None, peak_pressure: 0.0, peak_load: 0.0, rarefied_loss: 0.0, loss: 0.0 }
    }

    /// Both ends of C_N, C_A and centre [m] in this state, whatever end is flown.
    fn ends(&self, leg: Leg, h: f64, speed: f64) -> ([f64; 2], [f64; 2], [f64; 2]) {
        let air = &self.world.truth;
        let at = air.try_air(h).unwrap();
        let at = if self.case.flaps { held(&at, speed) } else { at };
        if leg.above {
            let (cp, f) = (air.try_cp_max(h, speed).unwrap(), &self.fast[usize::from(leg.belly)]);
            return (f.0.map(|c| c * cp), f.1.map(|c| c * cp), f.2);
        }
        let row = self.body.try_belly_row(leg, speed, &at).unwrap();
        let axial = [false, true].map(|u| RangedBody { upper: [false, u], ..self.body.clone() }.try_coefficients(leg, h, speed, &at, air).unwrap()[1]);
        ([row[0], row[1]], axial, [row[2], row[3]])
    }

    fn add(&mut self, s: &Seen) {
        let (h, speed) = (ellipsoid_height(&s.state.r), s.state.v.norm());
        let truth = self.world.truth.try_air(h).unwrap();
        let mach = speed / truth.speed_of_sound;
        let at = if self.case.flaps { held(&truth, speed) } else { truth };
        let q = 0.5 * at.density * speed * speed;
        let band = if s.leg.above { 0 } else { 1 + BANDS[1..].iter().filter(|b| mach < **b).count() };
        let m = &self.world.masses[self.case.mass];
        let (cn, ca, centre) = self.ends(s.leg, h, speed);
        let scale = q * self.body.area(s.leg);
        let half = 0.5 * (centre[1] - centre[0]);
        let length = range(cn, ca, centre, m.x, m.z);
        widen(&mut self.length[band], length);
        widen(&mut self.moment[band], length.map(|x| x * scale));
        widen(&mut self.doubled[band], range(cn, ca, [centre[0] - half, centre[1] + half], m.x, m.z).map(|x| x * scale));
        if !s.leg.above {
            let f = flags(mach, self.body.attitude(s.leg).alpha);
            self.report_only[band] |= f.report_only;
            self.no_measurement[band] |= f.no_measurement;
        }
        let used = self.body.try_coefficients(s.leg, h, speed, &at, &self.world.truth).unwrap();
        self.peak_pressure = self.peak_pressure.max(q);
        let flaps = Flapped { body: self.body.clone(), flaps: self.case.flaps.then_some(&self.world.flaps) }.try_added(s.leg, speed, &truth).unwrap();
        self.peak_load = self.peak_load.max(scale * (used[0] + flaps).hypot(used[1]) / m.entry);
        if let Some((mach_before, speed_before)) = self.last {
            for (i, b) in BANDS.iter().enumerate() {
                if self.states[i].is_none() && mach_before >= *b && mach < *b {
                    self.states[i] = Some(json!({ "mach": b, "time_s": s.t, "height_m": h, "speed_m_s": speed, "dynamic_pressure_Pa": q, "path_angle_deg": (height_rate(&s.state) / speed).asin().to_degrees() }));
                }
            }
            let lost = speed_before - speed;
            self.loss += lost;
            self.rarefied_loss += if self.world.truth.free_path(h) / self.body.diameter > RAREFIED { lost } else { 0.0 };
        }
        self.last = Some((mach, speed));
    }

    fn json(&self) -> Value {
        let bands: Vec<Value> = (0..4).filter_map(|i| self.moment[i].map(|m| json!({
            "band": NAMES[i], "body_moment_N_m": m, LENGTH: self.length[i], "sign_known": m[0] * m[1] > 0.0, "with_doubled_shift_N_m": self.doubled[i],
            "report_only": self.report_only[i], "no_measurement": self.no_measurement[i] }))).collect();
        json!({ "bands": bands, "states": self.states, "peak_dynamic_pressure_Pa": self.peak_pressure, "peak_aerodynamic_acceleration_m_s2": self.peak_load,
            "share_of_speed_lost_above_Knudsen_0.01": self.rarefied_loss / self.loss })
    }
}
