// The V3 booster stage from the repository's data, shared by the C112 tests:
// Raptor 3 table (as in C27), Saturn V forebody and base force curves (analog,
// supervisor ruling 17), Pad 2 and the air of Flight 13.
#![allow(dead_code)]

#[path = "flight_env.rs"]
mod flight_env;
#[allow(unused_imports)]
pub use flight_env::{environment, parts, read, starbase, undulation};
use serde_yaml::Value;
use starship_core::aero::table::CoeffTable;
use starship_core::env::earth::Geodetic;
use starship_core::env::us1976::P0;
use starship_core::mission::ascent::{Ascent, Stage};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, L1Params};

/// 2026-07-24 22:51 UTC, Flight 13 (data/reference/era5); UT1 − UTC is below
/// 1 s and does not matter here.
pub const LIFTOFF_JD: f64 = 2_461_246.452_083_333;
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
    Ascent { air: environment(13), stage, liftoff_jd_ut1: LIFTOFF_JD }
}
