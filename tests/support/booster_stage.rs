// The V3 booster stage from the repository's data, shared by the C112 tests:
// Raptor 3 table (as in C27), Saturn V forebody and base force curves (analog,
// supervisor ruling 17), Pad 2 and the air of Flight 13.
#![allow(dead_code)]

#[path = "flight_env.rs"]
mod flight_env;
#[allow(unused_imports)]
pub use flight_env::{environment, environment_to_1_hpa, parts, read, starbase, undulation};
use serde_json::Value as Json;
use serde_yaml::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::env::constants::G0;
use starship_core::env::earth::WGS84_A;
use starship_core::env::earth::Geodetic;
use starship_core::env::us1976::P0;
use starship_core::gnc::ascent::{Target, Vehicle};
use starship_core::math::{asin, cos};
use starship_core::mission::ascent::{Ascent, Stage};
use starship_core::mission::booster::{Masses, ShipStart};
use starship_core::mission::programme::{LowSpeed, Programme, ThrottleLaw};
use starship_core::mission::ship::Drag;
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, L1Params};

/// 2026-07-24 22:51 UTC, Flight 13 (data/reference/era5); UT1 − UTC is below
/// 1 s and does not matter here.
pub const LIFTOFF_JD: f64 = 2_461_246.452_083_333;
/// The V3 flight whose air is used.
pub const FLIGHT: u32 = 13;

pub fn vehicle() -> Value {
    serde_yaml::from_str(&read("data/vehicle.yaml")).unwrap()
}

pub fn node<'a>(doc: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(doc, |v, k| &v[k])
}

pub fn val(doc: &Value, path: &str) -> f64 {
    node(doc, path)["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

/// Raptor 3 table, built as in C27.
fn raptor3(doc: &Value) -> L0Table {
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l1("throat_radius");
    let p = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l1("nozzle_area_ratio"),
        chamber_pressure: l1("chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: l1("cstar_efficiency"),
        cf_efficiency: l1("cf_efficiency"),
        film_fraction: val(doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l1("opb_mixture_ratio"),
        fpb_mixture_ratio: l1("fpb_mixture_ratio"),
        eta_pump_ox: l1("eta_pump_ox"),
        eta_pump_fuel: l1("eta_pump_fuel"),
        eta_turbine_ox: l1("eta_turbine_ox"),
        eta_turbine_fuel: l1("eta_turbine_fuel"),
        k_main_injector: l1("k_main_injector"),
        k_preburner_injector: l1("k_preburner_injector"),
        k_cooling_jacket: l1("k_cooling_jacket"),
        pump_inlet_ox: l1("pump_inlet_ox"),
        pump_inlet_fuel: l1("pump_inlet_fuel"),
    };
    let d = design_turbines(&p, P0, l1("turbine_inlet_temperature_opb"), l1("turbine_inlet_temperature_fpb")).unwrap();
    L0Table::from_l1_design(&p, &d, val(doc, "raptor.raptor3.l0.throttle_min"), val(doc, "raptor.raptor3.l0.table_nodes") as usize).unwrap()
}

/// Saturn V forebody axial force coefficient (analog, supervisor ruling 17).
fn axial_coefficient() -> CoeffTable {
    let d: Value = serde_yaml::from_str(&read("data/reference/aero/saturn_v_forebody_caf.yaml")).unwrap();
    let col = |k: &str| d["rows"].as_sequence().unwrap().iter().map(|r| r[k].as_f64().unwrap()).collect::<Vec<_>>();
    CoeffTable::new(vec![col("mach")], col("caf"))
}

/// S-IC base force per area [N/m²] against height [m], positive backwards:
/// −0.798 (P_b − P_∞), D5-15796-1 p. 2-13 and Fig. 2-9.
fn base_force() -> CoeffTable {
    let d: Value = serde_yaml::from_str(&read("data/reference/aero/saturn_v_base_pressure.yaml")).unwrap();
    let col = |k: &str, scale: f64| d["rows"].as_sequence().unwrap().iter().map(|r| scale * r[k].as_f64().unwrap()).collect::<Vec<_>>();
    CoeffTable::new(vec![col("altitude_km", 1e3)], col("dp_n_per_cm2", -0.798 * 1e4))
}

/// Height of the levelled ground around the pad above the ellipsoid [m]
/// (Copernicus GLO-30 + EGM2008, tools/c126_terrain.py). The vehicle's point is
/// its base; the height of the launch mount is not in data/ 【找不到】 and left
/// out.
pub fn ground_height() -> f64 {
    let j: serde_json::Value = serde_json::from_str(&read("data/reference/c126/glo30_starbase.json")).unwrap();
    j["mask"]["flat_height_m"].as_f64().unwrap()
}

/// Pad 2 (V3 flights); the coordinates are unofficial, a stand-in for the pad.
pub fn pad2() -> Geodetic {
    let doc = vehicle();
    for k in ["pad2_site_latitude", "pad2_site_longitude"] {
        assert_eq!(node(&doc, &format!("launch_site.{k}"))["status"].as_str(), Some("unofficial"), "{k}: the flag must reach the reports");
    }
    Geodetic { lat: val(&doc, "launch_site.pad2_site_latitude").to_radians(), lon: val(&doc, "launch_site.pad2_site_longitude").to_radians(), h: ground_height() }
}

pub fn engine_count() -> u32 {
    node(&vehicle(), "super_heavy.engine_count")["value"].as_u64().unwrap() as u32
}

pub fn ascent() -> Ascent {
    let doc = vehicle();
    let radius = 0.5 * val(&doc, "super_heavy.diameter");
    let stage = Stage { engine: raptor3(&doc), reference_area: core::f64::consts::PI * radius * radius, axial_coefficient: axial_coefficient(), base_force: base_force() };
    Ascent::new(environment(FLIGHT), stage, LIFTOFF_JD)
}

pub fn report(path: &str) -> Json {
    serde_json::from_str(&read(path)).unwrap()
}

/// Flight 7 inputs, all read from the files that measure or fit them.
pub struct Flight7 {
    pub pitch: CoeffTable,
    /// 1 σ of each pitch row [rad].
    pub pitch_sigma: Vec<f64>,
    pub cutoff_speed: f64,
    pub cutoff_to_staging: f64,
    pub engines_after_cutoff: u32,
    pub plateau: f64,
    pub plateau_range: [f64; 2],
}

pub fn flight7() -> Flight7 {
    let table = report("data/reference/webcast/f7_ascent_commands.json");
    let rows = table["rows"].as_array().unwrap();
    let col = |k: &str| rows.iter().map(|r| r[k].as_f64().unwrap()).collect::<Vec<_>>();
    let overlay = report("data/reference/webcast/f7_ascent_overlay.json");
    let cutoff = overlay["rows"].as_array().unwrap().iter().find(|r| r["T"] == 152.0).unwrap()["speed_kmh"].as_f64().unwrap() / 3.6;
    let f = vehicle();
    let event = |k: &str| val(&f, &format!("flights.flight7.events.{k}"));
    let c28 = report("data/reports/c28_calibration.json");
    let hold = |v: &Json| v["accel_hold_mps2"].as_f64().unwrap();
    // Without the high end of the liftoff mass: even its best fit misses the
    // Flight 7 speeds by 33 m/s per window (review 2026-12-22-c section 8.2).
    let fits = [&c28["full_fit"]["nominal"], &c28["full_fit"]["cd_minus"], &c28["full_fit"]["cd_plus"], &c28["fallback"]["low"]].map(hold);
    Flight7 {
        pitch: CoeffTable::new(vec![col("ground_speed_mps")], col("flight_path_deg").iter().map(|d| d.to_radians()).collect()),
        pitch_sigma: col("sigma_deg").iter().map(|d| d.to_radians()).collect(),
        cutoff_speed: cutoff,
        cutoff_to_staging: event("hot_staging") - event("meco"),
        engines_after_cutoff: 3,
        plateau: fits[0],
        plateau_range: [fits.iter().cloned().fold(f64::MAX, f64::min), fits.iter().cloned().fold(f64::MIN, f64::max)],
    }
}

/// Launch azimuth from the Flight 10 inclination (unofficial guidance input):
/// sin A = cos i / cos φ; data/ascent.yaml says which of the two solutions.
pub fn azimuth(pad: &Geodetic) -> f64 {
    let doc: Value = serde_yaml::from_str(&read("data/ascent.yaml")).unwrap();
    let north_east = asin(cos(val(&vehicle(), "flights.flight10.orbit.inclination").to_radians()) / cos(pad.lat));
    if val(&doc, "target.launch_azimuth") > 90.0 { core::f64::consts::PI - north_east } else { north_east }
}

pub fn programme(throttle: ThrottleLaw, low_speed: LowSpeed) -> Programme {
    let f7 = flight7();
    Programme {
        pitch: f7.pitch,
        low_speed,
        azimuth: azimuth(&pad2()),
        throttle,
        tower_clear_height: val(&vehicle(), "tower.height"),
        meco_speed: f7.cutoff_speed,
        engines_after_meco: f7.engines_after_cutoff,
        meco_to_staging: f7.cutoff_to_staging,
    }
}

/// Ruling 28 section 2: the true cutoff speed may be up to about 40 m/s above
/// the last common webcast reading; one run shows the effect.
const LATE_CUTOFF: f64 = 40.0;
/// Stagnation pressure coefficient of modified Newtonian flow, γ = 1.4, high
/// Mach number: the whole section at stagnation pressure (ruling 29 section 4).
pub const NEWTONIAN: f64 = 1.84;
/// Time between two guidance solutions [s] (C49 shows 0.5 to 2 s converged).
pub const GUIDANCE_CYCLE: f64 = 1.0;

pub fn hold() -> ThrottleLaw {
    ThrottleLaw::HoldAcceleration(flight7().plateau)
}

/// The four main booster cases: throttle law × low-speed law.
pub fn main_cases() -> Vec<(String, Programme)> {
    let laws = [("hold", hold()), ("full", ThrottleLaw::Full)];
    let lows = [("linear", LowSpeed::Linear), ("vertical", LowSpeed::Vertical)];
    laws.iter().flat_map(|(law, throttle)| lows.iter().map(move |(low, low_speed)| (format!("{law}, {low}"), programme(*throttle, *low_speed)))).collect()
}

/// The pitch table shifted by `k` times the 1 σ of each row.
fn shifted_pitch(k: f64) -> CoeffTable {
    let f7 = flight7();
    let angles = f7.pitch.values.iter().zip(&f7.pitch_sigma).map(|(a, s)| a + k * s).collect();
    CoeffTable::new(f7.pitch.axes.clone(), angles)
}

/// The main cases and the sensitivity cases of the booster.
pub fn booster_cases() -> Vec<(String, Programme)> {
    let base = || programme(hold(), LowSpeed::Linear);
    let mut cases = main_cases();
    for (name, k) in [("hold, linear, pitch table +1 sigma", 1.0), ("hold, linear, pitch table -1 sigma", -1.0)] {
        cases.push((name.into(), Programme { pitch: shifted_pitch(k), ..base() }));
    }
    cases.push(("hold, linear, cutoff 40 m/s later".into(), Programme { meco_speed: flight7().cutoff_speed + LATE_CUTOFF, ..base() }));
    cases
}

/// One flight from the pad to the Ship's engine cutoff.
pub struct ShipCase {
    pub name: String,
    pub programme: Programme,
    pub drag: Drag,
}

/// Every booster case without Ship drag, and the two drag cases for both
/// throttle laws (ruling 29 section 4).
pub fn ship_cases() -> Vec<ShipCase> {
    let plain = booster_cases().into_iter().map(|(name, programme)| ShipCase { name, programme, drag: Drag::None });
    let drags = [("Ship drag: Saturn V forebody curve", Drag::StageCurve), ("Ship drag: coefficient 1.84", Drag::Fixed(NEWTONIAN))];
    let dragged = main_cases().into_iter().filter(|(name, _)| name.ends_with("linear")).flat_map(|(name, p)| {
        drags.map(|(what, drag)| ShipCase { name: format!("{name}, {what}"), programme: p.clone(), drag })
    });
    plain.chain(dragged).collect()
}

/// The two ends of the possible V3 Ship dry mass: six engines (C49) and the
/// largest that still reaches orbit from this flight's own hot staging (C112).
pub fn ship_dry_range() -> [f64; 2] {
    [six_engines_dry(), report(SHIP_RANGE_REPORT)["largest_dry_mass_kg"].as_f64().unwrap()]
}

/// The largest dry mass of one scenario.
pub fn largest_ship_dry_mass(scenario: &str) -> f64 {
    let range = report(SHIP_RANGE_REPORT);
    range["cases"].as_array().unwrap().iter().find(|c| c["scenario"] == scenario).unwrap()["largest_dry_mass_kg"].as_f64().unwrap()
}

/// DLR's model of the V2 Ship (analog), not an estimate of the V3 Ship.
pub fn analog_ship_dry_mass() -> f64 {
    let doc = vehicle();
    assert_eq!(node(&doc, "ship.dry_mass_dlr_v2_model")["status"].as_str(), Some("analog"));
    val(&doc, "ship.dry_mass_dlr_v2_model")
}

pub const SHIP_RANGE_REPORT: &str = "data/reports/c112_ship_dry_mass_range.json";

pub fn six_engines_dry() -> f64 {
    report("data/reports/c49_dry_mass_range.json")["vehicles"]["vehicle_v3"]["six_engines_dry_kg"].as_f64().unwrap()
}

/// Target orbit and Ship engines of the C49 V3 case (data/ascent.yaml), and the
/// integration step of the guidance prediction [s] (C49 convergence study).
pub fn ship_start() -> ShipStart {
    let (v, a): (Value, Value) = (vehicle(), serde_yaml::from_str(&read("data/ascent.yaml")).unwrap());
    let thrust = val(&a, "vehicle_v3.thrust");
    ShipStart {
        target: Target {
            r_apogee: WGS84_A + val(&v, "flights.flight10.orbit.apogee_altitude"),
            r_perigee: WGS84_A + val(&a, "target.perigee_altitude"),
            inclination: val(&v, "flights.flight10.orbit.inclination").to_radians(),
            r_cutoff: WGS84_A + val(&a, "target.cutoff_altitude"),
        },
        cutoff_height: val(&a, "target.cutoff_altitude"),
        engines: Vehicle { thrust, mdot: thrust / (val(&a, "vehicle_v3.isp_vac") * G0) },
        engine_count: ["ship.sea_level_engine_count", "ship.rvac_engine_count_block3"].map(|k| node(&v, k)["value"].as_u64().unwrap() as u32).iter().sum(),
        prediction_step: 0.05,
    }
}

/// Official propellant capacities, assumed full.
pub fn masses(ship_dry: Option<f64>) -> Masses {
    let v = vehicle();
    Masses {
        booster_dry: val(&v, "super_heavy.dry_mass_block3"),
        booster_propellant: val(&v, "super_heavy.propellant_mass_block3"),
        ship_propellant: val(&v, "ship.propellant_mass_block3"),
        ship_dry,
    }
}
