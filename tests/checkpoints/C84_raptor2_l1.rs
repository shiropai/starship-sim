//! C84 — Raptor 2 L1 model (spec §16.7 item 8).
//! Pass: the Raptor 2 L1 model uses the Raptor 3 equations and solver with
//! analog geometry (2019 FAA engine: throat, area ratio, c* and CF
//! efficiency — each with reference system, pages and similarity); the
//! calibrated 100 % chamber pressure and RVac 2 area ratio in vehicle.yaml
//! equal a fresh calibration against the sourced 230 tf / 258 tf and the
//! solver residual is ≤ 1e−6 (a fit reproducing its own target: solver
//! convergence, not validation; same gate as A15); an L0 table built from
//! this L1 covers 40–100 % throttle and reproduces the sea-level thrust.
//! C73: this checkpoint is 待補依據. The calibration rests on the unverified
//! propellant inlet temperature, and the L0 turbomachinery uses the Raptor 3
//! `placeholder` values (unverified) only so the mechanics keep running.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::calibration::{fit_rvac_area_ratio, rvac_thrust_vac};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{calibrate_chamber_pressure, design_turbines, thrust_chamber, L1Params};

fn vehicle() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn at<'a>(doc: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(doc, |v, k| &v[k])
}
fn val(doc: &Value, path: &str) -> f64 {
    let n = at(doc, path);
    n["value"].as_f64().or(n["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
}

fn params(doc: &Value, pc: f64) -> L1Params {
    let r = val(doc, "raptor.raptor2.l1.throat_radius");
    let tm = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.raptor2.l1.nozzle_area_ratio"),
        chamber_pressure: pc,
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.raptor2.l1.cstar_efficiency"),
        cf_efficiency: val(doc, "raptor.raptor2.l1.cf_efficiency"),
        film_fraction: val(doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: tm("opb_mixture_ratio"),
        fpb_mixture_ratio: tm("fpb_mixture_ratio"),
        eta_pump_ox: tm("eta_pump_ox"),
        eta_pump_fuel: tm("eta_pump_fuel"),
        eta_turbine_ox: tm("eta_turbine_ox"),
        eta_turbine_fuel: tm("eta_turbine_fuel"),
        k_main_injector: tm("k_main_injector"),
        k_preburner_injector: tm("k_preburner_injector"),
        k_cooling_jacket: tm("k_cooling_jacket"),
        pump_inlet_ox: tm("pump_inlet_ox"),
        pump_inlet_fuel: tm("pump_inlet_fuel"),
    }
}

#[test]
fn c84_raptor2_calibration_converges_and_matches_yaml() {
    let doc = vehicle();
    for k in ["throat_radius", "nozzle_area_ratio", "cstar_efficiency", "cf_efficiency"] {
        let n = at(&doc, &format!("raptor.raptor2.l1.{k}"));
        assert_eq!(n["status"].as_str(), Some("analog"), "{k}");
        for f in ["analog_of", "reference_system", "pages", "similarity"] {
            assert!(n[f].as_str().map_or(false, |s| !s.is_empty()), "{k}: {f}");
        }
    }
    let t_sl = val(&doc, "raptor.raptor2.thrust_sl");
    let t_vac = val(&doc, "raptor.rvac2.thrust_vac");
    assert_eq!(at(&doc, "raptor.raptor2.thrust_sl")["status"].as_str(), Some("sourced"));
    assert_eq!(at(&doc, "raptor.rvac2.thrust_vac")["status"].as_str(), Some("sourced"));
    let base = params(&doc, 3.0e7);
    let pc = calibrate_chamber_pressure(&base, t_sl, P0).unwrap();
    let p = params(&doc, pc);
    let f_sl = thrust_chamber(&p, P0).unwrap().4;
    let eps = fit_rvac_area_ratio(pc, p.throat_area, p.cf_efficiency, t_vac).unwrap();
    let f_vac = rvac_thrust_vac(pc, p.throat_area, p.cf_efficiency, eps).unwrap();
    let (r1, r2) = ((f_sl - t_sl) / t_sl, (f_vac - t_vac) / t_vac);
    println!("C84: Raptor 2 Pc {:.2} bar → F_sl {:.1} kN ({r1:+.1e}); RVac 2 ε {eps:.3} → F_vac {:.1} kN ({r2:+.1e})", pc / 1e5, f_sl / 1e3, f_vac / 1e3);
    assert!(r1.abs() <= 1e-6 && r2.abs() <= 1e-6, "calibration solver did not converge");
    let y_pc = val(&doc, "raptor.raptor2.l1.chamber_pressure_100");
    let y_eps = val(&doc, "raptor.rvac2.area_ratio");
    assert!(((y_pc - pc) / pc).abs() < 1e-9, "stale: yaml Pc {y_pc}, refit {pc:.9e}");
    assert!(((y_eps - eps) / eps).abs() < 1e-9, "stale: yaml ε {y_eps}, refit {eps:.9e}");
    // RVac 2 out-thrusts the sea-level engine in vacuum.
    assert!(f_vac > thrust_chamber(&p, 0.0).unwrap().3);
}

#[test]
fn c84_raptor2_l0_table_from_l1() {
    let doc = vehicle();
    let p = params(&doc, val(&doc, "raptor.raptor2.l1.chamber_pressure_100"));
    let tmin = val(&doc, "raptor.raptor3.l0.throttle_min");
    let nodes = val(&doc, "raptor.raptor3.l0.table_nodes") as usize;
    // MA-002: Raptor 2 turbines sized at its own design point with the same
    // analog design temperatures as Raptor 3 (no Raptor 2 values are public).
    let __d = design_turbines(&p, P0, val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb"), val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb")).expect("design point must close (MA-002)");
    let t = L0Table::from_l1_design(&p, &__d, tmin, nodes).expect("Raptor 2 L1 network must close over the L0 domain");
    let (f, _) = t.eval(1.0, P0).unwrap();
    let t_sl = val(&doc, "raptor.raptor2.thrust_sl");
    println!("C84: Raptor 2 L0 {nodes} nodes [{tmin}, 1]; sea-level thrust at 100 % {:.1} kN (target {:.1})", f / 1e3, t_sl / 1e3);
    assert!(((f - t_sl) / t_sl).abs() < 5e-3);
}
