//! C25 — L1 balance: Raptor 3 at sea level, 100 % throttle (spec §13.3).
//! Pass: calibration-solver convergence — with the calibrated chamber
//! pressure the L1 thrust equals the 2,452 kN target (S3) to ≤ 1e−6 relative.
//! (Supervisor review 1, P1-2: this reproduces a fit, so it is not a ±3 %
//! validation; the spec's ±3 % applies to independent data only.)
//! The spec labels this a calibration check, not independent validation:
//! the chamber pressure is the one calibrated parameter (spec §13.5), so the
//! substance of this checkpoint is that the full-flow network actually closes
//! at that pressure — both shafts in power balance, mass conserved at every
//! node, preburners cooler than the main chamber — with every input read from
//! data/vehicle.yaml, at the MA-002 design point (turbine inlets at the design
//! temperatures, review 11 R11-1).

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{calibrate_chamber_pressure, design_turbines, solve, L1Params};
#[path = "../support/gates.rs"]
mod gates;

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

/// `value` of a parameter at a dotted path, checking its status.
fn param(doc: &Value, path: &str, allowed: &[&str]) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    let status = v["status"].as_str().unwrap_or_else(|| panic!("{path}: no status"));
    assert!(allowed.contains(&status), "{path}: status {status} not in {allowed:?}");
    v["value"].as_f64().unwrap_or_else(|| panic!("{path}: no numeric value"))
}

fn params(doc: &Value, chamber_pressure: f64) -> L1Params {
    let src = ["sourced", "analog"];
    let des = ["design", "unverified", "analog"];
    let r = param(doc, "raptor.raptor3.l1.throat_radius", &src);
    let l1 = |k: &str| param(doc, &format!("raptor.raptor3.l1.{k}"), &des);
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: param(doc, "raptor.raptor3.l1.nozzle_area_ratio", &src),
        chamber_pressure,
        mixture_ratio: param(doc, "raptor.family.mixture_ratio", &src),
        cstar_efficiency: param(doc, "raptor.raptor3.l1.cstar_efficiency", &src),
        cf_efficiency: l1("cf_efficiency"),
        film_fraction: param(doc, "raptor.family.film_fraction_2019", &src),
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
    }
}

#[test]
fn c25_raptor3_sea_level_balance() {
    let doc = vehicle();
    let target = param(&doc, "raptor.raptor3.thrust_sl", &["sourced"]);
    let pc = param(&doc, "raptor.raptor3.l1.chamber_pressure_100", &["calibrated"]);
    let p = params(&doc, pc);

    // The stored calibrated value must be what the model calibration gives
    // today (regression: any change to the model or inputs forces a re-run).
    let pc_fit = calibrate_chamber_pressure(&p, target, P0).unwrap();
    println!("C25: calibrated Pc {:.9e} Pa ({:.2} bar); vehicle.yaml {:.6e} Pa", pc_fit, pc_fit / 1e5, pc);
    assert!((pc_fit - pc).abs() <= 1e-6 * pc, "vehicle.yaml chamber_pressure_100 is stale: model gives {pc_fit:.6e}");

    // Review 11 R11-1: check the network at the MA-002 design point (preburner
    // mixture ratios that put the turbine inlets at the design temperatures),
    // not at the iteration start values in vehicle.yaml.
    let (t_opb, t_fpb) = (param(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb", &["analog"]), param(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb", &["simulated"]));
    let d = design_turbines(&p, P0, t_opb, t_fpb).expect("MA-002 design point");
    let mut p = p;
    p.opb_mixture_ratio = d.opb_mixture_ratio;
    p.fpb_mixture_ratio = d.fpb_mixture_ratio;
    let s = solve(&p, P0).unwrap();
    assert!((s.t_opb - t_opb).abs() < 1e-6 && (s.t_fpb - t_fpb).abs() < 1e-6, "not at the design temperatures: {:.3} / {:.3} K", s.t_opb, s.t_fpb);
    let err = (s.thrust - target) / target;
    println!(
        "C25: F_sl {:.1} kN (target {:.1} kN, {:+.2e}), F_vac {:.1} kN, mdot {:.2} kg/s, Isp_sl {:.1} s, Isp_vac {:.1} s",
        s.thrust / 1e3,
        target / 1e3,
        err,
        s.thrust_vac / 1e3,
        s.mdot_total,
        s.thrust / (s.mdot_total * starship_core::env::constants::G0),
        s.thrust_vac / (s.mdot_total * starship_core::env::constants::G0),
    );
    println!(
        "C25: OPB {:.1} bar {:.0} K (PR {:.3}), FPB {:.1} bar {:.0} K (PR {:.3}), chamber {:.0} K; pumps LOX {:.1} MW CH4 {:.1} MW; {} iterations",
        s.p_opb / 1e5,
        s.t_opb,
        s.pr_turbine_ox,
        s.p_fpb / 1e5,
        s.t_fpb,
        s.pr_turbine_fuel,
        s.t_chamber,
        s.power_pump_ox / 1e6,
        s.power_pump_fuel / 1e6,
        s.iterations
    );
    assert!(err.abs() <= 1e-6, "calibration solver did not converge: thrust error {err:+.3e}");

    // Power balance on both shafts.
    let res_o = (s.power_turbine_ox - s.power_pump_ox).abs() / s.power_pump_ox;
    let res_f = (s.power_turbine_fuel - s.power_pump_fuel).abs() / s.power_pump_fuel;
    println!("C25: shaft power residuals LOX {res_o:.1e}, CH4 {res_f:.1e}");
    gates::gate("C25.shaft_power_residual_lox", res_o);
    gates::gate("C25.shaft_power_residual_ch4", res_f);
    assert!(res_o < 1e-9 && res_f < 1e-9);

    // Mass conservation at every node.
    let rel = |a: f64, b: f64| (a - b).abs() / b;
    assert!(rel(s.opb_ox + s.fpb_ox, s.mdot_ox) < 1e-12);
    assert!(rel(s.opb_fuel + s.fpb_fuel + s.mdot_film, s.mdot_fuel) < 1e-12);
    assert!(rel(s.opb_ox + s.opb_fuel + s.fpb_ox + s.fpb_fuel + s.mdot_film, s.mdot_total) < 1e-12);
    assert!(rel(s.mdot_ox / s.mdot_fuel, p.mixture_ratio) < 1e-12);

    // Physical ordering (spec §7.2): preburners well below chamber temperature;
    // pressures fall from pump outlet → preburner → turbine exit → chamber.
    assert!(s.t_opb < s.t_chamber && s.t_fpb < s.t_chamber);
    assert!(s.p_pump_ox_out > s.p_opb.max(s.p_fpb) && s.p_pump_fuel_out > s.p_pump_ox_out);
    assert!(s.p_opb > s.p_turbine_exit && s.p_fpb > s.p_turbine_exit && s.p_turbine_exit > pc);
}

/// Supplementary, not a pass criterion: the same model at the 2019 engine's
/// published operating point (FAA Appendix G: Pc 3669.5 psia, film 13.89 lb/s
/// = 1.2 % → 525.03 kg/s total flow). Printed so drift is visible.
#[test]
fn c25_supplementary_2019_flow() {
    let doc = vehicle();
    let pc = param(&doc, "raptor.family.chamber_pressure_2019", &["sourced"]);
    let flow = param(&doc, "raptor.family.total_flow_2019", &["sourced"]);
    let s = solve(&params(&doc, pc), P0).unwrap();
    println!(
        "C25 (2019 check): Pc 253 bar → mdot {:.1} kg/s vs FAA-implied {:.1} kg/s ({:+.2}%), F_sl {:.1} kN",
        s.mdot_total,
        flow,
        100.0 * (s.mdot_total - flow) / flow,
        s.thrust / 1e3
    );
}

/// The solver must report a missing balance point, not return a number: the
/// first design tried (OPB O/F 60 → 700 K, FPB O/F 0.25 → 870 K; decision
/// 0004) cannot drive the pumps at the calibrated chamber pressure.
#[test]
fn c25_no_balance_point_is_an_error() {
    let doc = vehicle();
    let pc = param(&doc, "raptor.raptor3.l1.chamber_pressure_100", &["calibrated"]);
    let mut p = params(&doc, pc);
    p.opb_mixture_ratio = 60.0;
    p.fpb_mixture_ratio = 0.25;
    let r = solve(&p, P0);
    println!("C25 (cold preburners): {:?}", r.as_ref().map(|s| s.p_opb).map_err(|e| format!("{e:?}")));
    assert!(r.is_err());
}
