//! C50 — Ship entry guidance: nominal and Monte Carlo (spec §13.6), Block 2.
//! 待補依據. The spec's criteria are: flip miss inside the range the catch can
//! still correct (needs C136), heat flux not above the derived limit, dynamic
//! pressure only once a limit has a source. Supervisor ruling 33 (2026-12-22):
//! the unsourced 30 kPa and 1,000 m are no longer judged, only the values are
//! reported; no input may be chosen from this table.
//!
//! Six cases, all Block 2 (ruling 33 §2): Ship dry mass at the lower end, the
//! DLR V2 model (analog) and the upper end (both ends read from
//! data/reports/c49_dry_mass_range.json), each with the header-tank propellant
//! and either nothing or the upper case left in the main tanks (ruling 31).
//!
//! Pass (written before the runs):
//!  1. every undisturbed flight, guidance re-solved every 2 s, misses the flip
//!     point by less than the ground distance flown in one guidance period
//!     (horizontal speed at the flip × 2 s, from that flight);
//!  2. the same flight with the bank angle fixed at 0° misses by more than
//!     that, so check 1 can fail (the first command held for the whole flight
//!     is reported as well: with nothing disturbed it may also arrive);
//!  3. with all else equal, a heavier Ship has a higher undisturbed peak
//!     dynamic pressure and a higher peak heat flux;
//!  4. feedback matters (ruling 33 §7): the same Monte Carlo draws flown with
//!     only the first command miss by more than the allowance of check 1 at
//!     worst, and the runs with guidance re-solved have a smaller worst miss;
//!  5. data/reports/c50_entry_heat.json equals the values computed here.
//! Not passed today: heat flux. Each peak (stagnation, Sutton–Graves, C17) is
//! classified against limits.heat_flux_tps (358 kW/m², analog, C76) with
//! decision 0009's symmetric ±25 % band, for every case and run.
//!
//! Dispersions: entry angle, speed and aero factors are G-07 rows 13, 14 and
//! 16 (analog), 1 sigma of a normal distribution. The lift factor uses the drag
//! value and has no source of its own, so the runs are repeated with it at 0.
//! Density: C76's height-dependent table through `TrueAtmosphere`, one normal
//! number of sigmas per run; the table ends at 90 km and above that no
//! dispersion is applied (no data); the heights of the peaks are reported. All cases use the same draws.
//! Atmospheres (C105 part 3, D-39): guidance `NominalAtmosphere`, simulation
//! `TrueAtmosphere`, Flight 10's day; the site is Starbase as a stand-in, no
//! sourced entry location (D-39 review 2 ruling). Both are tabulated every
//! metre, checked below against the model itself.
//! C73 (spec §16): angle of attack, entry state, target range and flip altitude
//! are unverified and read from their `placeholder`, so this is a mechanics
//! regression and says nothing about whether a Ship would exceed a limit.

#[path = "../support/c95_checks.rs"]
mod c95_checks;
#[path = "../support/entry_atm.rs"]
mod entry_atm;
use entry_atm::atmospheres;
use nalgebra::Vector3;
use starship_core::aero::newtonian::{cylinder, force_over_q};
use starship_core::determinism::SplitMix64;
use starship_core::check::InputError;
use starship_core::env::dispersion::{try_sigma_rel, CvRow};
use starship_core::gnc::entry::{try_guidance, try_loads, try_step, DensityModel, EntryModel, EntryState};

/// Entry location used for the NRLMSISE-00 part of both atmospheres.
const ENTRY_SITE_FLAG: &str =
    "【找不到】 entry location of Flights 10-15 not found from a sourced document; Starbase coordinates (data/vehicle.yaml) used as a stand-in (D-39 review 2 ruling); C50 entry results report-only";

fn yaml(p: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(d: &serde_yaml::Value, a: &str, b: &str) -> f64 {
    d[a][b]["value"].as_f64().or(d[a][b]["placeholder"].as_f64()).unwrap_or_else(|| panic!("{a}.{b}"))
}

/// CL, CD at angle of attack α from the panel model (reference area = sref).
fn aero(len: f64, dia: f64, alpha_deg: f64, sref: f64) -> (f64, f64) {
    let panels = cylinder(0.5 * dia, len, 60, 72);
    let a = alpha_deg.to_radians();
    // Body axis +x; flow at α in the x–z plane, coming from −x/+z towards the belly (−z side faces flow).
    let v = Vector3::new(a.cos(), 0.0, a.sin());
    let (f, _) = force_over_q(&panels, &v, 20.0, 1.4);
    let drag = f.dot(&v);
    let lift_dir = Vector3::new(-a.sin(), 0.0, a.cos());
    (f.dot(&lift_dir) / sref, drag / sref)
}

/// Guidance is re-solved this often [s].
const GUIDANCE_PERIOD: f64 = 2.0;
const STEPS_PER_PERIOD: u32 = 20;
const TABLE_TOP_M: usize = 125_000;

/// ln(density) of an atmosphere every metre from 0 to `TABLE_TOP_M`, linear in
/// between: the predictor asks for the density millions of times.
struct Table(Vec<f64>);

impl Table {
    fn new(atm: &dyn DensityModel) -> Table {
        Table((0..=TABLE_TOP_M).map(|h| atm.try_density(h as f64).unwrap().ln()).collect())
    }
}

impl DensityModel for Table {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        if !(h >= 0.0 && h < TABLE_TOP_M as f64) {
            return Err(InputError::OutOfDomain("h"));
        }
        let i = h as usize;
        Ok((self.0[i] + (h - i as f64) * (self.0[i + 1] - self.0[i])).exp())
    }
}

/// The truth with `sigmas` standard deviations of density (C76's table), and
/// none above the table's last row, where there is no data.
struct Dispersed<'a> {
    truth: &'a Table,
    rows: &'a [CvRow],
    sigmas: f64,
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

struct Run {
    miss: f64,
    q_max: f64,
    heat_max: f64,
    /// Heights of the two peaks [m].
    q_height: f64,
    heat_height: f64,
    /// Horizontal speed at the flip altitude [m/s].
    flip_speed: f64,
}

/// How the bank angle is commanded.
#[derive(Clone, Copy)]
enum Bank {
    Guided,
    FirstCommandHeld,
    Fixed(f64),
}

/// Everything a flight needs besides its own model, start and truth.
struct Setup<'a> {
    target: f64,
    h_flip: f64,
    onboard: &'a Table,
}

fn fly(set: &Setup, nominal: &EntryModel, truth: &EntryModel, s0: EntryState, sim: &dyn DensityModel, bank: Bank) -> Run {
    let solve = |s: &EntryState| try_guidance(s, nominal, set.target, set.h_flip, set.onboard).unwrap();
    let dt = GUIDANCE_PERIOD / f64::from(STEPS_PER_PERIOD);
    let mut s = s0;
    let (mut q_max, mut heat_max) = (0.0f64, 0.0f64);
    let (mut q_height, mut heat_height) = (s0.h, s0.h);
    let mut sigma = if let Bank::Fixed(b) = bank { b } else { solve(&s) };
    for k in 0..50_000u32 {
        if k > 0 && k % STEPS_PER_PERIOD == 0 && matches!(bank, Bank::Guided) {
            sigma = solve(&s);
        }
        let n = try_step(&s, sigma, truth, dt, sim).unwrap();
        let (heat, q) = try_loads(&n, truth, sim).unwrap();
        if heat > heat_max {
            (heat_max, heat_height) = (heat, n.h);
        }
        if q > q_max {
            (q_max, q_height) = (q, n.h);
        }
        if n.h <= set.h_flip {
            let f = (s.h - set.h_flip) / (s.h - n.h);
            let range = s.range + f * (n.range - s.range);
            return Run { miss: range - set.target, q_max, heat_max, q_height, heat_height, flip_speed: n.v * n.gamma.cos() };
        }
        s = n;
    }
    panic!("entry did not finish");
}

/// `f` of every case, in case order, on all available cores.
fn in_parallel<T: Sync, R: Send>(cases: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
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
fn entry_masses(e: &serde_yaml::Value, v: &serde_yaml::Value) -> Vec<(&'static str, f64, f64, f64)> {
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

/// One Monte Carlo run's normal draws.
struct Draw {
    density: f64,
    lift: f64,
    drag: f64,
    fpa: f64,
    speed: f64,
}

fn counts(peaks: &[f64], limit: f64) -> [usize; 3] {
    ["below", "within band", "above"].map(|k| peaks.iter().filter(|q| c95_checks::heat_verdict(**q, limit) == k).count())
}

/// Rounded to 1/`per` and never "-0".
fn tidy(x: f64, per: f64) -> f64 {
    (x * per).round() / per + 0.0
}

fn max_of(runs: &[Run], f: impl Fn(&Run) -> f64) -> f64 {
    runs.iter().map(f).fold(0.0, f64::max)
}

#[test]
fn c50_nominal_and_monte_carlo() {
    let e = yaml("entry.yaml");
    let v = yaml("vehicle.yaml");
    let len = v["ship"]["height_block2"]["value"].as_f64().unwrap();
    let dia = v["ship"]["diameter"]["value"].as_f64().unwrap();
    let sref = val(&e, "vehicle", "reference_area");
    assert!((sref - len * dia).abs() < 0.5, "reference area must be length × diameter");
    let (cl, cd) = aero(len, dia, val(&e, "vehicle", "angle_of_attack"), sref);
    println!("C50: panel aero at α {}°: CL {cl:.3}, CD {cd:.3}, L/D {:.3}", val(&e, "vehicle", "angle_of_attack"), cl / cd);
    let s0 = EntryState {
        h: val(&e, "entry", "interface_altitude"),
        range: 0.0,
        v: val(&e, "entry", "interface_speed"),
        gamma: val(&e, "entry", "interface_fpa").to_radians(),
    };
    assert!(e["limits"]["heat_flux"].is_null(), "the unverified 1 MW/m² placeholder must not come back");
    assert!(e["limits"]["dynamic_pressure"]["placeholder"].is_null(), "the unsourced 30 kPa must not come back (ruling 33)");
    assert_eq!(e["limits"]["heat_flux_tps"]["status"].as_str(), Some("analog"));
    let heat_lim = e["limits"]["heat_flux_tps"]["value"].as_f64().unwrap();

    println!("C50: entry site: {ENTRY_SITE_FLAG}");
    let (guid, sim) = atmospheres("flight10");
    let (onboard, truth_air) = (Table::new(&guid), Table::new(&sim));
    for k in 0..1000 {
        let h = 0.5 + 124.0 * f64::from(k);
        let (a, b) = (onboard.try_density(h).unwrap(), guid.try_density(h).unwrap());
        assert!((a / b - 1.0).abs() < 1e-5, "density table at {h} m: {a} vs {b}");
    }
    let set = Setup { target: val(&e, "entry", "target_range"), h_flip: val(&e, "entry", "flip_altitude"), onboard: &onboard };

    let mc = |k: &str| val(&e, "monte_carlo", k);
    let runs = mc("runs") as usize;
    let mut rng = SplitMix64(50);
    let draws: Vec<Draw> = (0..runs)
        .map(|_| Draw { density: rng.gaussian(), lift: rng.gaussian(), drag: rng.gaussian(), fpa: rng.gaussian(), speed: rng.gaussian() })
        .collect();

    let mut rows = Vec::new();
    let mut peaks: Vec<(f64, f64, f64)> = Vec::new(); // mass, nominal q, nominal heat
    let mut problems = Vec::new();
    for (name, dry, main, mass) in entry_masses(&e, &v) {
        let model = EntryModel {
            mass,
            sref,
            cl,
            cd,
            nose_radius: val(&e, "vehicle", "nose_radius"),
            wall_enthalpy: val(&e, "vehicle", "wall_enthalpy"),
            density_scale: 1.0,
            aero_scale_l: 1.0,
            aero_scale_d: 1.0,
        };
        let undisturbed = in_parallel(&[Bank::Guided, Bank::FirstCommandHeld, Bank::Fixed(0.0)], |b| fly(&set, &model, &model, s0, &truth_air, *b));
        let [nom, held, fixed] = &undisturbed[..] else { unreachable!() };
        let allowed = nom.flip_speed * GUIDANCE_PERIOD;
        if nom.miss.abs() >= allowed {
            problems.push(format!("check 1: {name}, main {main}: miss {:.1} m, allowed {allowed:.1} m", nom.miss));
        }
        if fixed.miss.abs() <= allowed {
            problems.push(format!("check 2: {name}, main {main}: fixed bank misses by only {:.1} m", fixed.miss));
        }
        peaks.push((mass, nom.q_max, nom.heat_max));

        // Every draw three times: guided, guided without the unsourced lift
        // dispersion, and with the first command held.
        let ways = [(1.0, Bank::Guided), (0.0, Bank::Guided), (1.0, Bank::FirstCommandHeld)];
        let cases: Vec<(&Draw, f64, Bank)> = ways.iter().flat_map(|&(l, b)| draws.iter().map(move |d| (d, l, b))).collect();
        let mut all = in_parallel(&cases, |(d, lift, bank)| {
            let truth = EntryModel { aero_scale_l: 1.0 + lift * mc("aero_scale") * d.lift, aero_scale_d: 1.0 + mc("aero_scale") * d.drag, ..model };
            let start = EntryState { gamma: s0.gamma + mc("sigma_fpa").to_radians() * d.fpa, v: s0.v + mc("sigma_speed") * d.speed, ..s0 };
            let air = Dispersed { truth: &truth_air, rows: &sim.rows, sigmas: d.density };
            fly(&set, &model, &truth, start, &air, *bank)
        });
        let open_loop = all.split_off(2 * runs);
        let no_lift = all.split_off(runs);
        let (miss_guided, miss_open) = (max_of(&all, |r| r.miss.abs()), max_of(&open_loop, |r| r.miss.abs()));
        if !(miss_open > allowed && miss_guided < miss_open) {
            problems.push(format!("check 4: {name}, main {main}: worst miss {miss_guided:.1} m guided, {miss_open:.1} m with the first command held, allowed {allowed:.1} m"));
        }
        let (q_top, heat_top) = (max_of(&all, |r| r.q_height), max_of(&all, |r| r.heat_height));
        let heats: Vec<f64> = all.iter().map(|r| r.heat_max.round()).collect();
        let [below, band, above] = counts(&heats, heat_lim);
        let (q_mc, q_no_lift) = (max_of(&all, |r| r.q_max), max_of(&no_lift, |r| r.q_max));
        let nominal_heat = nom.heat_max.round();
        let verdict = c95_checks::heat_verdict(nominal_heat, heat_lim);
        println!(
            "C50: {name} {dry:.0} kg, main {main:.0} kg, entry {mass:.0} kg: miss {:.1} m (allowed {allowed:.1}; first command held {:.0}, bank 0° {:.0}), q {:.1} kPa, heat {:.0} kW/m² {verdict}; {runs} runs: miss {miss_guided:.1} m (first command held {miss_open:.0}), peaks at {:.1}/{:.1} km (highest {:.1}/{:.1}), q {:.1} kPa (lift dispersion 0: {:.1}), heat {:.0} kW/m², below {below} band {band} above {above}",
            nom.miss, held.miss, fixed.miss, nom.q_max / 1e3, nominal_heat / 1e3, nom.q_height / 1e3, nom.heat_height / 1e3, q_top / 1e3, heat_top / 1e3, q_mc / 1e3, q_no_lift / 1e3, max_of(&all, |r| r.heat_max) / 1e3
        );
        let list = heats.iter().map(|q| format!("{q:.0}")).collect::<Vec<_>>().join(", ");
        rows.push(format!(
            "  {{\"dry_mass\": \"{name}\", \"dry_mass_kg\": {dry:.0}, \"main_tank_residual_kg\": {main:.0}, \"entry_mass_kg\": {mass:.0},\n   \"nominal\": {{\"flip_miss_m\": {:.1}, \"one_guidance_period_m\": {allowed:.1}, \"first_command_held_miss_m\": {:.0}, \"bank_0_miss_m\": {:.0}, \"peak_q_Pa\": {:.0}, \"peak_q_height_m\": {:.0}, \"peak_heat_W_m2\": {nominal_heat:.0}, \"peak_heat_height_m\": {:.0}, \"heat_verdict\": \"{verdict}\"}},\n   \"monte_carlo\": {{\"worst_flip_miss_m\": {miss_guided:.1}, \"worst_flip_miss_first_command_held_m\": {miss_open:.0}, \"highest_peak_q_height_m\": {q_top:.0}, \"highest_peak_heat_height_m\": {heat_top:.0}, \"worst_peak_q_Pa\": {q_mc:.0}, \"worst_peak_q_without_lift_dispersion_Pa\": {q_no_lift:.0}, \"heat_below\": {below}, \"heat_within_band\": {band}, \"heat_above\": {above},\n    \"peak_heat_W_m2\": [{list}]}}}}",
            tidy(nom.miss, 10.0), tidy(held.miss, 1.0), tidy(fixed.miss, 1.0), nom.q_max, nom.q_height, nom.heat_height
        ));
    }
    peaks.sort_by(|a, b| a.0.total_cmp(&b.0));
    for w in peaks.windows(2) {
        if !(w[1].1 > w[0].1 && w[1].2 > w[0].2) {
            problems.push(format!("check 3: {:.0} kg and {:.0} kg: peak q or heat does not grow with mass", w[0].0, w[1].0));
        }
    }
    let text = format!(
        "{{\n \"title\": \"C50 Ship entry, Block 2 configuration\",\n \"note\": \"Written by C50_entry_guidance.rs (UPDATE_C50=1). NOT PASSED: heat flux must not exceed the limit in any case. Verdicts follow decision 0009 (+/-25 %): below if 1.25 x peak <= limit, above if 0.75 x peak > limit, otherwise within band. Dynamic pressure and flip miss are values only: neither has a sourced limit (the earlier 30 kPa placeholder is retired and named here only for comparison with old reports). Angle of attack, entry speed, entry angle (-1.5 deg, about twice Flight 10's measured -0.78 deg), target range and flip altitude are still placeholders, so this table does not say whether a Ship would exceed a limit and must not be used to choose a dry mass, a residual or any other input (supervisor ruling 33). The lift dispersion uses the drag value and has no source of its own. No density dispersion above 90 km (no data). The equations do not include the Earth's rotation (不含地球自轉). Entry location not found (Starbase stand-in).\",\n \"heat_limit_W_m2\": {heat_lim:.0},\n \"runs_per_case\": {runs},\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c50_entry_heat.json");
    if std::env::var("UPDATE_C50").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "c50_entry_heat.json out of date (UPDATE_C50=1)");
}
