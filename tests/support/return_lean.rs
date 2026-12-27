// Groups B and C of C135 part 1: the booster falls at a given angle to the
// stream (docs/findings/C135_booster_return_method.md, sections 5, 6, 8, 13).
#![allow(dead_code)]

use super::booster_return::{Staging, THROTTLES};
use super::booster_stage::report;
use super::return_cases::{case, no_way, try_level, Choice, Variant, BANDS, HEIGHT, SPEED, STEP};
use nalgebra::Vector3;
use serde_json::{json, Value};
use starship_core::check::InputError;
use starship_core::mission::booster_air::{Body, End, Ends, ReturnAir};
use starship_core::mission::booster_moment::{Alone, Liquid, Roll, Stations};
use starship_core::mission::booster_return::{Engines, Jets, Lean, Phase, Point, NO_JETS};
use starship_core::mission::return_solve::{Aim, Case, Flown, Found, Site};
use starship_core::mission::return_world::Earth;

/// The runs of C112 that are flown: how it held the acceleration and turned.
pub const GROUP_B: [&str; 2] = ["hold, linear", "full, vertical"];
pub const GROUP_C: [&str; 1] = ["hold, linear"];
pub const ANGLES: [usize; 2] = [1, 2];
/// Where the lift points: part along the way out, part to the right of it.
pub const WAYS: [(&str, [f64; 2]); 4] = [("uprange", [-1.0, 0.0]), ("downrange", [1.0, 0.0]), ("left", [0.0, -1.0]), ("right", [0.0, 1.0])];
/// Three cases of the landing burn: as without jets, no force, turned round.
pub const JETS: [Jets; 3] = [NO_JETS, [0.0, 0.0], [-1.0, 0.0]];

/// A landing burn that has used up half of the dry mass as well was never a
/// flight: the trial ends there. Only the search needs it; a flight that ends
/// lighter than dry says so (`left_kg`). 【本專案自訂】
pub const LEAST_MASS: f64 = 0.5;

/// A flight whose first landing engines never see it come down this fast [m/s]
/// almost flies level: counted by itself, never left out. 【本專案自訂】
pub const LEVEL: f64 = 30.0;

/// The same flights again with something else; the first is the one that counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Again {
    Outer,
    InnerFins,
    WakeAlong,
    WakeAgainst,
    Measured,
}
pub const AGAIN: [Again; 5] = [Again::Outer, Again::InnerFins, Again::Measured, Again::WakeAlong, Again::WakeAgainst];
/// Group B ends above Mach 0.6, where the wake is not asked for: the first three.
pub const AGAIN_B: usize = 3;

/// One flight to staging and through the return burn, from group A.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub choice: Choice,
    pub cheapest: bool,
}

/// The ends one fall takes, the body's axial end being that of the source.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub angle: usize,
    pub way: usize,
    pub engine_end: bool,
    pub crossflow: End,
    pub fins_normal: End,
    pub fins_axial: End,
    pub again: Again,
}

const BOTH: [End; 2] = [End::Least, End::Most];

pub fn falls(landing: bool) -> Vec<Fall> {
    let mut out = Vec::new();
    for again in AGAIN.into_iter().take(if landing { AGAIN.len() } else { AGAIN_B }) {
        for angle in ANGLES {
            for way in 0..WAYS.len() {
                for engine_end in [false, true] {
                    for crossflow in BOTH {
                        for fins_normal in BOTH {
                            for fins_axial in BOTH {
                                out.push(Fall { angle, way, engine_end, crossflow, fins_normal, fins_axial, again });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// `landing`: group C, else group B.
pub fn sources(starts: &[Staging], landing: bool) -> Vec<Source> {
    let names: &[&str] = if landing { &GROUP_C } else { &GROUP_B };
    let of = |s: &Staging| names.iter().any(|n| s.name == *n);
    let mut out = Vec::new();
    for variant in [Variant::Main, Variant::PropellantLeft] {
        for start in (0..starts.len()).filter(|i| of(&starts[*i])) {
            for cheapest in [false, true] {
                for burn_throttle in THROTTLES {
                    for landing_throttle in THROTTLES {
                        for drag in BOTH {
                            // B: landing burn at 100 %; C: thrust horizontal, return burn at 100 %
                            let wanted = if landing { !cheapest && burn_throttle == 1.0 } else { landing_throttle == 1.0 };
                            if wanted {
                                out.push(Source { choice: Choice { start, burn_throttle, landing_throttle, drag, jets: false, high_catch: false, variant }, cheapest });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn stations() -> Stations {
    let t = report("data/reference/c135/return_moments.json");
    let n = |v: &Value| v.as_f64().unwrap();
    let liquid = |l: &Value| Liquid { full: n(&l["full_kg"]), bottom: n(&l["bottom_m"]), length: n(&l["length_m"]) };
    let alone = |b: &Value| Alone { dry: n(&b["dry_kg"]), dry_station: n(&b["dry_x_m"]), liquids: [liquid(&b["liquids"][0]), liquid(&b["liquids"][1])] };
    Stations {
        boosters: t["booster alone"].as_array().unwrap().iter().map(alone).collect(),
        length: n(&t["length_m"]),
        middle: n(&t["body_middle_m"]),
        shifts: t["shift_m below mach"].as_array().unwrap().iter().map(|s| [n(&s[0]), n(&s[1])]).collect(),
        fins: n(&t["fin_station_m"]),
        arm: n(&t["fin_arm_m"]),
    }
}

/// The ends of the flight, from those of the source.
pub fn ends_of(source: &Ends, f: &Fall) -> Ends {
    let body = match f.again {
        Again::Outer | Again::InnerFins => Body::Rule,
        Again::WakeAlong => Body::WakeAlong,
        Again::WakeAgainst => Body::WakeAgainst,
        Again::Measured => Body::Measured,
    };
    Ends { fins_axial: f.fins_axial, fins_inner: f.again == Again::InnerFins, engine_end: f.engine_end, crossflow: f.crossflow, fins_normal: f.fins_normal, body, ..*source }
}

/// East and north of the way out over the ground: from the target to where the
/// booster is at `p`.
pub fn try_way_out(site: &dyn Site, p: &Point) -> Result<[f64; 2], InputError> {
    let m = site.try_miss(p.t, &p.s.r)?;
    if m.norm() < 1.0 {
        return Err(InputError::OutOfDomain("way out"));
    }
    Ok([m.x / m.norm(), m.y / m.norm()])
}

/// Out along the way and to the right of it, from east and north.
fn turned(out: [f64; 2], east_north: [f64; 2]) -> [f64; 2] {
    let ([e, n], [x, y]) = (out, east_north);
    [e * x + n * y, n * x - e * y]
}

pub fn try_lean(site: &dyn Site, burn_end: &Point, angle: usize, way: usize) -> Result<Lean, InputError> {
    let ([e, n], [along, right]) = (try_way_out(site, burn_end)?, WAYS[way].1);
    let lift = site.try_axes(burn_end.t, &burn_end.s.r)? * Vector3::new(along * e + right * n, along * n - right * e, 0.0);
    Ok(Lean { angle, lift })
}

/// What is kept of the moments in one range of Mach numbers.
#[derive(Clone, Copy)]
struct Band {
    q: f64,
    impulse: f64,
    /// By roll: least and most moment [N m], and on q x area [m].
    pitch: [[f64; 2]; 2],
    lever: [[f64; 2]; 2],
    body: [f64; 2],
    yaw: f64,
    /// Of the thrust, which points against the way over the ground [N m].
    thrust: [f64; 2],
}

const NONE: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];

/// Collects the moments along a flight.
pub struct Seen<'a> {
    case: &'a Case<'a>,
    stations: &'a Stations,
    bands: [Band; BANDS.len() - 1],
    last: Option<(f64, f64)>,
    pub felt: f64,
    pub needed: [f64; 2],
    /// Most dynamic pressure [Pa], and least rate of descent [m/s] with the first
    /// landing engines.
    pub most_q: f64,
    pub least_descent: f64,
    error: Option<InputError>,
}

fn widen(to: &mut [f64; 2], range: [f64; 2], by: f64) {
    *to = [to[0].min(range[0] * by).min(range[1] * by), to[1].max(range[0] * by).max(range[1] * by)];
}

impl<'a> Seen<'a> {
    pub fn new(case: &'a Case<'a>, stations: &'a Stations) -> Self {
        let empty = Band { q: 0.0, impulse: 0.0, pitch: [NONE; 2], lever: [NONE; 2], body: NONE, yaw: 0.0, thrust: NONE };
        Seen { case, stations, bands: [empty; BANDS.len() - 1], last: None, felt: 0.0, needed: NONE, most_q: 0.0, least_descent: f64::INFINITY, error: None }
    }

    pub fn see(&mut self, p: &Point, phase: &Phase) {
        if let Err(e) = self.try_see(p, phase) {
            self.error.get_or_insert(e);
        }
    }

    fn try_see(&mut self, p: &Point, phase: &Phase) -> Result<(), InputError> {
        let b = &self.case.booster;
        let m = b.try_motion(p.t, &p.s, p.leg, phase)?;
        self.felt = self.felt.max(m.felt);
        if let Engines::Hold { .. } = phase.engines {
            widen(&mut self.needed, [m.needed; 2], 1.0);
        }
        self.most_q = self.most_q.max(m.dynamic_pressure);
        if let Engines::Brake { .. } = phase.engines {
            let up = self.case.site.try_axes(p.t, &p.s.r)?.column(2).into_owned();
            self.least_descent = self.least_descent.min(-m.around.ground_velocity.dot(&up));
        }
        let speed = m.around.air_velocity.norm();
        let mach = speed / m.around.speed_of_sound;
        let i = BANDS.partition_point(|x| *x <= mach) - 1;
        let force = m.dynamic_pressure * b.air.area;
        let reynolds = m.around.density * speed * b.air.diameter / m.around.viscosity;
        if let Some((t, q)) = self.last {
            self.bands[i].impulse += 0.5 * (q + m.dynamic_pressure) * (p.t - t);
        }
        self.last = Some((p.t, m.dynamic_pressure));
        self.bands[i].q = self.bands[i].q.max(m.dynamic_pressure);
        let across = m.thrust * b.air.angles[phase.lean.angle].to_radians().sin();
        for alone in &self.stations.boosters {
            widen(&mut self.bands[i].thrust, [-alone.try_centre(p.s.m)?; 2], across);
        }
        if reynolds == 0.0 {
            return Ok(());
        }
        for (k, roll) in [Roll::Windward, Roll::Leeward].into_iter().enumerate() {
            let found = self.stations.try_at(b.air, p.leg, mach, reynolds, phase.lean.angle, &b.ends, phase.jets, p.s.m, roll)?;
            let band = &mut self.bands[i];
            widen(&mut band.pitch[k], found.pitch, force);
            widen(&mut band.lever[k], found.pitch, 1.0);
            widen(&mut band.body, found.body, force);
            band.yaw = band.yaw.max(found.yaw * force);
        }
        Ok(())
    }

    /// Mach from, most q [Pa], share of q dt; moments in MN m: both rolls, body
    /// alone, to the side; levers M / (q S) in m of both rolls; of the thrust, from
    /// the four centres of mass, positive as the others: it makes the angle smaller.
    pub fn try_rows(&self) -> Result<Vec<Value>, InputError> {
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        let whole: f64 = self.bands.iter().map(|b| b.impulse).sum();
        let mega = |r: [f64; 2]| r.map(|x| x / 1e6);
        let seen = self.bands.iter().zip(BANDS).filter(|(b, _)| b.body[0].is_finite());
        Ok(seen.map(|(b, from)| json!([from, b.q, b.impulse / whole, b.pitch.map(mega), mega(b.body), b.yaw / 1e6, b.lever, mega(b.thrust)])).collect())
    }
}

/// The return burn of one source.
pub fn try_source(earth: &Earth, air: &ReturnAir, starts: &[Staging], s: &Source) -> Result<Result<Flown, Value>, InputError> {
    let c = case(earth, air, &starts[s.choice.start], &s.choice, STEP);
    c.check()?;
    let level = match try_level(&c, &starts[s.choice.start])? {
        Ok(f) => f,
        Err(why) => return Ok(Err(no_way(&why))),
    };
    if !s.cheapest {
        return Ok(Ok(level));
    }
    Ok(match c.try_cheapest(&level)? {
        Ok(b) => Ok(b.flown),
        Err(i) => Err(no_way(&i.why)),
    })
}

/// A case of its own for one fall of a source.
pub fn case_of<'a>(earth: &'a Earth, air: &'a ReturnAir, start: &Staging, s: &Source, f: &Fall) -> Case<'a> {
    let mut c = case(earth, air, start, &s.choice, STEP);
    c.booster.ends = ends_of(&c.booster.ends, f);
    c.order.landing_least_mass = LEAST_MASS * c.dry;
    c
}

/// Falls from the end of the return burn to `height` above the catch height.
pub fn try_down(c: &Case, from: Point, lean: Lean, height: f64, see: &mut dyn FnMut(&Point, &Phase)) -> Result<Point, InputError> {
    let phase = Phase { engines: Engines::Off, lean, jets: NO_JETS };
    see(&from, &phase);
    let above = |t: f64, s: &starship_core::gnc::ascent::State| c.booster.world.try_around(t, &s.r, &s.v).map(|a| a.height - c.order.catch_height - height);
    c.booster.try_to(from, &phase, &above, see)
}

fn height_of(c: &Case, p: &Point) -> Result<f64, InputError> {
    c.booster.world.try_around(p.t, &p.s.r, &p.s.v).map(|a| a.height - c.order.catch_height)
}

/// Where a flight is from where the straight one is, out and to the right [m].
fn try_moved(site: &dyn Site, out: [f64; 2], p: &Point, straight: &Point) -> Result<[f64; 2], InputError> {
    let (a, b) = (site.try_miss(p.t, &p.s.r)?, site.try_miss(straight.t, &straight.s.r)?);
    Ok(turned(out, [a.x - b.x, a.y - b.y]))
}

const STRAIGHT: Lean = Lean { angle: 0, lift: Vector3::new(0.0, 0.0, 0.0) };

/// The end of the same flight at 0 deg, or why there is none.
pub type Straight = Result<Point, Value>;

pub fn try_straight(c: &Case, flown: &Flown, landing: bool) -> Result<Straight, InputError> {
    if landing {
        return Ok(try_lit(c, flown, STRAIGHT)?.map(|(_, p, _)| p[2]).map_err(|why| no_way(&why)));
    }
    try_down(c, flown.burn_end, STRAIGHT, height_of(c, &flown.ignition)?, &mut |_, _| {}).map(Ok)
}

/// The landing burn after a fall: its start, its points and what is left above
/// the catch height.
fn try_lit(c: &Case, flown: &Flown, lean: Lean) -> Result<Found<(Point, [Point; 3], f64)>, InputError> {
    let near = flown.fall[flown.fall.len() - 1].t - flown.ignition.t;
    c.try_ignition(&c.try_fall(flown.burn_end, lean)?, Some(near), lean)
}

/// Group B: one fall down to the height at which the source lights its engines.
pub fn try_fall_row(c: &Case, stations: &Stations, flown: &Flown, f: &Fall, straight: &Straight) -> Result<Value, InputError> {
    let (out, height) = (try_way_out(c.site, &flown.burn_end)?, height_of(c, &flown.ignition)?);
    let mut seen = Seen::new(c, stations);
    let lean = try_lean(c.site, &flown.burn_end, f.angle, f.way)?;
    let end = try_down(c, flown.burn_end, lean, height, &mut |p, phase| seen.see(p, phase))?;
    let speed = |p: &Point| c.booster.world.try_around(p.t, &p.s.r, &p.s.v).map(|a| a.ground_velocity.norm());
    let straight = straight.as_ref().map_err(|_| InputError::OutOfDomain("straight fall"))?;
    Ok(json!({ "moved_m": try_moved(c.site, out, &end, straight)?, "speed_mps": [speed(&end)?, speed(straight)?], "seconds": end.t - flown.burn_end.t, "felt_mps2": seen.felt, "bands": seen.try_rows()? }))
}

/// Group C: the same fall, then the landing burn, lit where it ends at the catch
/// height.
pub fn try_landing_row(c: &Case, stations: &Stations, flown: &Flown, f: &Fall, straight: &Straight) -> Result<Value, InputError> {
    let out = try_way_out(c.site, &flown.burn_end)?;
    let lean = try_lean(c.site, &flown.burn_end, f.angle, f.way)?;
    let (start, points, above) = match try_lit(c, flown, lean)? {
        Ok(x) => x,
        Err(why) => return Ok(json!({ "none": no_way(&why) })),
    };
    let mut seen = Seen::new(c, stations);
    try_down(c, flown.burn_end, lean, height_of(c, &start)?, &mut |p, phase| seen.see(p, phase))?;
    let (falling, fall_q, fall_rows) = (seen.felt, seen.most_q, seen.try_rows()?);
    let mut seen = Seen::new(c, stations);
    c.try_landing(start, lean, &mut |p, phase| seen.see(p, phase))?;
    let end = points[2];
    let around = c.booster.world.try_around(end.t, &end.s.r, &end.s.v)?;
    let least = c.booster.engine.thrust_vac[0] / c.booster.engine.thrust_vac[c.booster.engine.thrust_vac.len() - 1];
    let mut reasons = Vec::new();
    if seen.needed[1] > 1.0 {
        reasons.push("too heavy: more than full thrust needed");
    }
    if seen.needed[0] < least {
        reasons.push("less than the least throttle needed");
    }
    // where it really ends, not what the search was told
    let height = height_of(c, &end)?;
    if above.abs() >= HEIGHT || height.abs() >= HEIGHT || (around.ground_velocity.norm() - c.order.end_speed).abs() > SPEED {
        reasons.push("not converged");
    }
    let left = end.s.m - c.dry;
    if !c.empty_at_end && left < 0.0 {
        reasons.push("propellant runs out");
    }
    let straight = match straight {
        Ok(p) => json!(try_moved(c.site, out, &end, p)?),
        Err(why) => why.clone(),
    };
    let miss = c.site.try_miss(end.t, &end.s.r)?;
    let beyond = c.booster.air.angles[f.angle] > gimbal()[1];
    Ok(json!({
        // nothing may be called possible beyond the analog gimbal: only compared
        "possible": (!beyond).then_some(reasons.is_empty()), "solved": reasons.is_empty(), "reasons": reasons, "end_height_m": height,
        "landing_s": end.t - start.t, "most_q_pa": [fall_q, seen.most_q], "least_descent_mps": seen.least_descent, "nearly_level": seen.least_descent < LEVEL, "left_kg": left, "used_landing_kg": start.s.m - end.s.m,
        "ignition_height_m": height_of(c, &start)?, "miss_out_right_m": turned(out, [miss.x, miss.y]), "moved_m": straight,
        "needed_thrust_share": seen.needed, "felt_mps2": [falling, seen.felt], "bands": fall_rows, "bands_landing": seen.try_rows()?,
    }))
}

/// The analog gimbal range and its upper sensitivity end [deg].
pub fn gimbal() -> [f64; 2] {
    static GIMBAL: std::sync::OnceLock<[f64; 2]> = std::sync::OnceLock::new();
    *GIMBAL.get_or_init(|| {
        let text = std::fs::read_to_string(format!("{}/../data/vehicle.yaml", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let vehicle: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
        ["gimbal_limit", "gimbal_limit_sensitivity_high"].map(|k| vehicle["tvc"][k]["value"].as_f64().unwrap())
    })
}

/// What the angle between thrust and axis means (ruling 121).
pub fn gimbal_note(angle: f64) -> String {
    let [analog, most] = gimbal();
    if angle > most {
        format!("only compared: the thrust is {angle} deg off the axis, beyond the analog gimbal range ({analog}, at most {most} deg)")
    } else {
        format!("uses {:.0} % of the analog gimbal range ({analog} deg): nothing left for control", 100.0 * angle / analog)
    }
}

pub fn fault(e: &InputError) -> Value {
    json!({ "error": format!("{e:?}") })
}

/// Everything of one source, in the order of `falls`; group C three times,
/// in the order of `JETS`.
pub fn rows(earth: &Earth, air: &ReturnAir, stations: &Stations, starts: &[Staging], s: &Source, landing: bool, every: usize) -> Value {
    let start = &starts[s.choice.start];
    let label = json!({ "start": start.name, "ship_dry_mass_kg": start.ship_dry, "variant": format!("{:?}", s.choice.variant), "direction": if s.cheapest { "cheapest" } else { "level" },
        "burn_throttle": s.choice.burn_throttle, "landing_throttle": s.choice.landing_throttle, "body_axial": format!("{:?}", s.choice.drag) });
    let flown = match try_source(earth, air, starts, s) {
        Ok(Ok(f)) => f,
        Ok(Err(why)) => return json!({ "source": label, "none": why }),
        Err(e) => return json!({ "source": label, "none": fault(&e) }),
    };
    let one = |c: &Case, f: &Fall, s: &Straight| if landing { try_landing_row(c, stations, &flown, f, s) } else { try_fall_row(c, stations, &flown, f, s) }.unwrap_or_else(|e| fault(&e));
    let mut found = Vec::new();
    for jets in if landing { &JETS[..] } else { &JETS[..1] } {
        // at 0 deg only the axial force of the fins differs between the falls
        let mut straight: Vec<((End, bool), Straight)> = Vec::new();
        for f in falls(landing).iter().step_by(every) {
            let mut c = case_of(earth, air, start, s, f);
            c.order.landing_jets = *jets;
            let key = (f.fins_axial, f.again == Again::InnerFins);
            if !straight.iter().any(|s| s.0 == key) {
                straight.push((key, try_straight(&c, &flown, landing).unwrap_or_else(|e| Err(fault(&e)))));
            }
            let same = straight.iter().find(|s| s.0 == key).expect("just added");
            found.push(one(&c, f, &same.1));
        }
    }
    let Aim { azimuth, pitch, burn, mass } = flown.aim;
    json!({ "source": label, "aim": { "azimuth_deg": azimuth.to_degrees(), "pitch_deg": pitch.to_degrees(), "burn_first_s": burn, "staging_mass_kg": mass }, "flights": found })
}

/// Errors anywhere in the rows of a source.
pub fn faults(v: &Value) -> usize {
    match v {
        Value::Object(m) => usize::from(m.contains_key("error")) + m.values().map(faults).sum::<usize>(),
        Value::Array(a) => a.iter().map(faults).sum(),
        _ => 0,
    }
}
