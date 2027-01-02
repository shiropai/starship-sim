// Vehicle, atmosphere, dispersions and flight loop shared by the C50 tests
// (C50_entry_guidance.rs, C50_feedback.rs); the text of the checks is there.
#![allow(dead_code)]

use super::entry_aero::{aero, height_rate, start_state, Start, Table};
use super::entry_atm::atmospheres;
use starship_core::thermo::stagnation::try_tauber_swept_cylinder;
use starship_core::check::InputError;
use starship_core::determinism::SplitMix64;
use starship_core::env::dispersion::{try_sigma_rel, CvRow};
use starship_core::gnc::entry::{try_loads, DensityModel, EntryModel, EntryState};
use starship_core::gnc::entry3d::{ellipsoid_height, track_length, try_guidance, try_predict, try_step, Aero3, Env3, State3};
use std::f64::consts::FRAC_PI_2;

/// Guidance is re-solved this often [s].
pub const GUIDANCE_PERIOD: f64 = 2.0;
pub const STEPS_PER_PERIOD: u32 = 20;
pub const ENV: Env3 = Env3 { spin: 1.0, j2: 1.0 };

pub fn yaml(p: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
pub fn val(d: &serde_yaml::Value, a: &str, b: &str) -> f64 {
    d[a][b]["value"].as_f64().unwrap_or_else(|| panic!("{a}.{b}"))
}

/// The truth with `sigmas` standard deviations of density (C76's table), and
/// none above the table's last row, where there is no data.
pub struct Dispersed<'a> {
    pub truth: &'a (dyn DensityModel + Sync),
    pub rows: &'a [CvRow],
    pub sigmas: f64,
}

impl DensityModel for Dispersed<'_> {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        let rho = self.truth.try_density(h)?;
        if h / 1000.0 > self.rows[self.rows.len() - 1].altitude_km {
            return Ok(rho);
        }
        Ok(rho * (1.0 + self.sigmas * try_sigma_rel(self.rows, h / 1000.0)?))
    }
}

/// The atmosphere with every height read `offset` metres higher.
pub struct Shifted<'a> {
    pub air: &'a Table,
    pub offset: f64,
}

impl DensityModel for Shifted<'_> {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        self.air.try_density((h + self.offset).max(0.0))
    }
}

#[derive(Clone, Copy)]
pub struct Run {
    pub miss: f64,
    pub q_max: f64,
    /// Barrel windward line, swept cylinder (ruling 39).
    pub barrel_heat_max: f64,
    /// Earlier model: the barrel as a sphere of the same radius.
    pub heat_max: f64,
    /// Heights of the peak dynamic pressure and of the barrel's peak heat [m].
    pub q_height: f64,
    pub heat_height: f64,
    /// Bank angle at the peak dynamic pressure [rad].
    pub q_bank: f64,
    /// Horizontal speed at the flip altitude [m/s].
    pub flip_speed: f64,
}

/// How the bank angle is commanded.
#[derive(Clone, Copy)]
pub enum Bank {
    Guided,
    FirstCommandHeld,
    Fixed(f64),
    /// Broken on purpose: re-solved every period, result thrown away.
    SolvedNotApplied,
    /// Broken on purpose: every correction to the first command is applied
    /// with the wrong sign (kept between 0° and 90° on the same side).
    Reversed,
}

/// Vehicle: aerodynamics plus what the heat flux needs.
#[derive(Clone, Copy)]
pub struct Ship {
    pub aero: Aero3,
    /// Radius of the sphere of the earlier model [m].
    pub nose_radius: f64,
    /// Radius of the barrel [m] and sweep of its windward line [rad].
    pub barrel_radius: f64,
    pub sweep: f64,
    pub wall_enthalpy: f64,
}

impl Ship {
    /// Heat flux [W/m²] on the windward line of the barrel (TP-2914, C76
    /// part 2). Free-stream enthalpy 0, as in the sphere model (`try_loads`),
    /// which also counts only the kinetic energy.
    pub fn barrel_heat(&self, rho: f64, speed: f64) -> f64 {
        try_tauber_swept_cylinder(rho, speed, self.barrel_radius, self.sweep, 0.0, self.wall_enthalpy).unwrap()
    }

    /// Heat flux [W/m²] of the earlier model and dynamic pressure [Pa].
    pub fn loads(&self, s: &State3, air: &dyn DensityModel) -> (f64, f64) {
        let a = self.aero;
        let m = EntryModel { mass: a.mass, sref: a.sref, cl: a.cl, cd: a.cd, nose_radius: self.nose_radius, wall_enthalpy: self.wall_enthalpy, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0, omega_normal: 0.0 };
        try_loads(&EntryState { h: ellipsoid_height(&s.r), range: 0.0, v: s.v.norm(), gamma: 0.0 }, &m, air).unwrap()
    }
}

/// Everything a flight needs besides its own model, start and truth.
#[derive(Clone, Copy)]
pub struct Setup<'a> {
    pub target: f64,
    pub h_flip: f64,
    pub side: f64,
    pub onboard: &'a (dyn DensityModel + Sync),
    /// Integration steps per guidance period.
    pub steps: u32,
}

pub fn fly(set: &Setup, nominal: &Ship, truth: &Ship, s0: State3, air: &dyn DensityModel, bank: Bank) -> Run {
    fly_watched(set, nominal, truth, s0, air, bank, &mut |_, _, _| {})
}

/// `fly`, telling `watch` the height [m], density [kg/m³] and speed [m/s] after
/// every step.
pub fn fly_watched(set: &Setup, nominal: &Ship, truth: &Ship, s0: State3, air: &dyn DensityModel, bank: Bank, watch: &mut dyn FnMut(f64, f64, f64)) -> Run {
    let solve = |s: &State3, flown: f64| try_guidance(s, &nominal.aero, set.side, ENV, set.target - flown, set.h_flip, set.onboard).unwrap();
    let rho = |r: &nalgebra::Vector3<f64>| air.try_density(ellipsoid_height(r)).unwrap();
    let dt = GUIDANCE_PERIOD / f64::from(set.steps);
    let (mut s, mut h, mut range) = (s0, ellipsoid_height(&s0.r), 0.0);
    let (mut q_max, mut heat_max, mut barrel_heat_max) = (0.0f64, 0.0f64, 0.0f64);
    let (mut q_height, mut heat_height, mut q_bank) = (h, h, 0.0);
    let first = if let Bank::Fixed(b) = bank { b } else { solve(&s, 0.0) };
    let mut sigma = first;
    for k in 0..200_000u32 {
        if k > 0 && k % set.steps == 0 {
            sigma = match bank {
                Bank::Guided => solve(&s, range),
                Bank::Reversed => set.side * (set.side * (2.0 * first - solve(&s, range))).clamp(0.0, FRAC_PI_2),
                Bank::SolvedNotApplied => {
                    std::hint::black_box(solve(&s, range));
                    first
                }
                Bank::FirstCommandHeld | Bank::Fixed(_) => first,
            };
        }
        let n = try_step(&s, &truth.aero, sigma, ENV, &rho, dt).unwrap();
        let (h_next, leg) = (ellipsoid_height(&n.r), track_length(&s.r, &n.r));
        let (heat, q) = truth.loads(&n, air);
        heat_max = heat_max.max(heat);
        let barrel = truth.barrel_heat(rho(&n.r), n.v.norm());
        watch(h_next, rho(&n.r), n.v.norm());
        if barrel > barrel_heat_max {
            (barrel_heat_max, heat_height) = (barrel, h_next);
        }
        if q > q_max {
            (q_max, q_height, q_bank) = (q, h_next, sigma);
        }
        if h_next <= set.h_flip {
            let f = (h - set.h_flip) / (h - h_next);
            let climb = height_rate(&n);
            return Run { miss: range + f * leg - set.target, q_max, barrel_heat_max, heat_max, q_height, heat_height, q_bank, flip_speed: (n.v.norm_squared() - climb * climb).max(0.0).sqrt() };
        }
        (s, h) = (n, h_next);
        range += leg;
    }
    panic!("entry did not finish");
}

/// `f` of every case, in case order, on all available cores.
pub fn in_parallel<T: Sync, R: Send>(cases: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    in_parallel_on(std::thread::available_parallelism().map_or(1, |n| n.get()), cases, f)
}

/// The same on `workers` threads.
pub fn in_parallel_on<T: Sync, R: Send>(workers: usize, cases: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(c) = cases.get(i) else { return done };
            done.push((i, f(c)));
        }
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers).map(|_| s.spawn(work)).collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, r)| r).collect()
}

/// The six Block 2 entry masses: (dry-mass name, dry mass, main-tank residual, entry mass) [kg].
pub fn entry_masses(e: &serde_yaml::Value, v: &serde_yaml::Value) -> Vec<(&'static str, f64, f64, f64)> {
    let range: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c49_dry_mass_range.json")).unwrap()).unwrap();
    let block2 = &range["vehicles"]["vehicle"];
    let dry = [
        ("lower end", block2["six_engines_dry_kg"].as_f64().unwrap()),
        ("DLR V2 model", v["ship"]["dry_mass_dlr_v2_model"]["value"].as_f64().unwrap()),
        ("upper end", block2["largest_dry_mass_kg"].as_f64().unwrap()),
    ];
    let header = e["vehicle"]["header_tank_propellant"]["value"].as_f64().unwrap();
    let main = e["vehicle"]["main_tank_residual_upper"]["value"].as_f64().unwrap();
    dry.iter().flat_map(|&(name, d)| [0.0, main].map(|m| (name, d, m, d + header + m))).collect()
}

/// One Monte Carlo draw of normal numbers.
pub struct Draw {
    pub density: f64,
    pub lift: f64,
    pub drag: f64,
    pub fpa: f64,
    pub speed: f64,
}

/// `n` draws of the generator started with `seed`.
pub fn draws(seed: u64, n: usize) -> Vec<Draw> {
    let mut rng = SplitMix64(seed);
    (0..n).map(|_| Draw { density: rng.gaussian(), lift: rng.gaussian(), drag: rng.gaussian(), fpa: rng.gaussian(), speed: rng.gaussian() }).collect()
}

/// Entry point `position` of entry.yaml with the entry state.
pub fn start(e: &serde_yaml::Value, position: &str) -> Start {
    let at = |k: &str| e["entry"][position][k]["value"].as_f64().unwrap();
    Start { lat: at("latitude"), lon: at("longitude"), heading: at("heading"), h: val(e, "entry", "interface_altitude"), v: val(e, "entry", "interface_speed"), gamma: val(e, "entry", "interface_fpa") }
}

/// One of the 18 combinations; masses in kg.
pub struct Combo {
    pub alpha: f64,
    pub name: &'static str,
    pub dry: f64,
    pub main: f64,
    pub mass: f64,
    pub ship: Ship,
}

/// Flight 10's entry with every input of C50.
pub struct World {
    pub e: serde_yaml::Value,
    pub combos: Vec<Combo>,
    pub onboard: Table,
    pub truth: Table,
    pub rows: Vec<CvRow>,
    pub entry: Start,
    pub target: f64,
    h_flip: f64,
    sigma_fpa: f64,
    sigma_speed: f64,
    sigma_aero: f64,
}

/// Sweep of the barrel's windward line [rad] at an angle of attack [deg]: the
/// angle between the flow and the normal of the cylinder (ruling 39).
pub fn windward_sweep(alpha: f64) -> f64 {
    (90.0 - alpha).to_radians()
}

impl World {
    pub fn load() -> World {
        let (e, v) = (yaml("entry.yaml"), yaml("vehicle.yaml"));
        let (len, dia) = (val(&e, "vehicle", "model_length"), val(&e, "vehicle", "model_diameter"));
        let sref = val(&e, "vehicle", "reference_area");
        assert_eq!(sref, len * dia, "reference area must be length × diameter of the panel model");
        let (nose_radius, wall_enthalpy) = (val(&e, "vehicle", "nose_radius"), val(&e, "vehicle", "wall_enthalpy"));
        let angles = ["near_branch", "far_branch_low", "far_branch_high"].map(|k| e["vehicle"]["angle_of_attack"][k]["value"].as_f64().unwrap());
        let masses = entry_masses(&e, &v);
        let mut combos = Vec::new();
        for alpha in angles {
            let (cl, cd) = aero(len, dia, alpha, sref);
            combos.extend(masses.iter().map(|&(name, dry, main, mass)| Combo { alpha, name, dry, main, mass, ship: Ship { aero: Aero3 { mass, sref, cl, cd }, nose_radius, barrel_radius: 0.5 * dia, sweep: windward_sweep(alpha), wall_enthalpy } }));
        }
        let (guid, sim) = atmospheres("flight10");
        let mc = |k: &str| val(&e, "monte_carlo", k);
        World {
            combos,
            onboard: Table::new(&guid),
            truth: Table::new(&sim),
            rows: sim.rows.clone(),
            entry: start(&e, "position"),
            target: val(&e, "entry", "target_range"),
            h_flip: val(&e, "entry", "flip_altitude"),
            sigma_fpa: mc("sigma_fpa"),
            sigma_speed: mc("sigma_speed"),
            sigma_aero: mc("aero_scale"),
            e,
        }
    }

    pub fn setup(&self) -> Setup<'_> {
        Setup { target: self.target, h_flip: self.h_flip, side: 1.0, onboard: &self.onboard, steps: STEPS_PER_PERIOD }
    }

    /// Ship, start state and air of one draw; `lift` = 0 leaves the lift
    /// factor out.
    pub fn dispersed(&self, ship: &Ship, d: &Draw, lift: f64) -> (Ship, State3, Dispersed<'_>) {
        let a = ship.aero;
        let aero = Aero3 { cl: a.cl * (1.0 + lift * self.sigma_aero * d.lift), cd: a.cd * (1.0 + self.sigma_aero * d.drag), ..a };
        let start = start_state(&Start { gamma: self.entry.gamma + self.sigma_fpa * d.fpa, v: self.entry.v + self.sigma_speed * d.speed, ..self.entry });
        (Ship { aero, ..*ship }, start, Dispersed { truth: &self.truth, rows: &self.rows, sigmas: d.density })
    }

    pub fn fly_draw(&self, ship: &Ship, d: &Draw, lift: f64, bank: Bank) -> Run {
        self.fly_draw_watched(ship, d, lift, bank, &mut |_, _, _| {})
    }

    pub fn fly_draw_watched(&self, ship: &Ship, d: &Draw, lift: f64, bank: Bank, watch: &mut dyn FnMut(f64, f64, f64)) -> Run {
        let (truth, start, air) = self.dispersed(ship, d, lift);
        fly_watched(&self.setup(), ship, &truth, start, &air, bank, watch)
    }

    /// Range at bank `b` held from `s` to the flip altitude [m].
    pub fn range(&self, s: &State3, a: &Aero3, b: f64, air: &dyn DensityModel) -> f64 {
        try_predict(s, a, b, ENV, self.h_flip, 1.0, air).unwrap().range
    }

    /// Ranges of one draw at bank 90° and 0° with its own dispersions: whether
    /// the target can be reached at all, without looking at any guidance.
    pub fn reach_of_draw(&self, ship: &Ship, d: &Draw) -> [f64; 2] {
        let (truth, start, air) = self.dispersed(ship, d, 1.0);
        [FRAC_PI_2, 0.0].map(|b| self.range(&start, &truth.aero, b, &air))
    }
}
