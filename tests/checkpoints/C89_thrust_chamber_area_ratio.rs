//! C89 — Raptor thrust chamber: one area ratio for CF and back pressure
//! (spec §16.9 C89; external audit #3, re-audit #16).
//! Pass (thresholds fixed before the run): (1) the CF table's ε = 34.34
//! slice equals the main-chamber table MAIN_CF_VAC (same CEA problem) to
//! 1e−12; (2) for ε = 34.34, 60 and 100 the thrust chamber's vacuum CF is the
//! table value at that ε times the CF efficiency, and F_vac − F(p_amb) =
//! p_amb ε A_t to 1e−9 relative, so both terms move together when ε changes;
//! (3) the table covers spec §16.6: O/F 3.2 and 4.0, Pc from 40 % of the
//! Raptor 2 rated value to 109 % of the Raptor 3 one, ε of the sea-level
//! engines and the calibrated RVac 2 and 3; (4) NaN, infinite and
//! out-of-table inputs (ε 300, O/F 5, Pc 600 bar) return an error; (5) the
//! RVac goes through the same L1 thrust chamber: an L1 engine with the RVac
//! area ratio gives exactly the calibration helper's vacuum thrust, and an
//! L0 table can be built for it.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::calibration::rvac_thrust_vac;
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{cf_vac_ideal, design_turbines, thrust_chamber, L1Params};
use starship_core::raptor::l1_tables as t;

fn vehicle() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let v = path.split('.').fold(doc, |v, k| &v[k]);
    assert_ne!(v["status"].as_str(), Some("unverified"), "{path}");
    v["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}
fn raptor3(doc: &Value) -> L1Params {
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l1("throat_radius");
    L1Params {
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
    }
}

#[test]
fn c89_table_slice_equals_main_chamber_table() {
    let mut worst = 0.0f64;
    for (i, of) in t::MAIN_OF.iter().enumerate() {
        for (j, pc) in t::MAIN_PC_BAR.iter().enumerate() {
            worst = worst.max((cf_vac_ideal(*of, *pc, t::EPS_2019).unwrap() - t::MAIN_CF_VAC[i][j]).abs());
        }
    }
    println!("C89: ε 34.34 slice vs MAIN_CF_VAC, worst difference {worst:.1e}");
    assert!(worst <= 1e-12);
}

#[test]
fn c89_cf_and_back_pressure_use_the_same_area_ratio() {
    let doc = vehicle();
    let p = raptor3(&doc);
    for eps in [34.34, 60.0, 100.0] {
        let q = L1Params { area_ratio: eps, ..p.clone() };
        let (_, _, cf_vac, f_vac, f_sl) = thrust_chamber(&q, P0).unwrap();
        let want_cf = q.cf_efficiency * cf_vac_ideal(q.mixture_ratio, q.chamber_pressure / 1e5, eps).unwrap();
        assert!((cf_vac / want_cf - 1.0).abs() < 1e-12, "ε {eps}");
        let back = P0 * eps * q.throat_area;
        let rel = ((f_vac - f_sl) / back - 1.0).abs();
        println!("C89: ε {eps}: CF_vac {cf_vac:.5}, F_vac {:.1} kN, F_sl {:.1} kN, (F_vac − F_sl)/(p0 ε A_t) − 1 = {rel:.1e}", f_vac / 1e3, f_sl / 1e3);
        assert!(rel < 1e-9);
    }
}

#[test]
fn c89_table_covers_the_operating_range() {
    let doc = vehicle();
    let pc2 = val(&doc, "raptor.raptor2.l1.chamber_pressure_100") / 1e5;
    let pc3 = val(&doc, "raptor.raptor3.l1.chamber_pressure_100") / 1e5;
    let tmin = val(&doc, "raptor.raptor3.l0.throttle_min");
    let eps = [val(&doc, "raptor.raptor3.l1.nozzle_area_ratio"), val(&doc, "raptor.rvac2.area_ratio"), val(&doc, "raptor.rvac3.area_ratio")];
    for of in [3.2, 4.0] {
        for pc in [tmin * pc2, tmin * pc3, pc2, pc3, 1.09 * pc3] {
            for e in eps {
                assert!(cf_vac_ideal(of, pc, e).is_ok(), "O/F {of}, Pc {pc:.1} bar, ε {e}");
            }
        }
    }
    println!("C89: covered O/F 3.2–4.0, Pc {:.0}–{:.0} bar, ε {:.2}–{:.2}", tmin * pc2, 1.09 * pc3, eps[0], eps[1].max(eps[2]));
}

#[test]
fn c89_bad_inputs_are_errors() {
    for (of, pc, e) in [(3.6, 350.0, f64::NAN), (f64::NAN, 350.0, 60.0), (3.6, f64::NAN, 60.0), (3.6, 350.0, f64::INFINITY), (3.6, 350.0, 300.0), (5.0, 350.0, 60.0), (3.6, 600.0, 60.0)] {
        assert!(cf_vac_ideal(of, pc, e).is_err(), "O/F {of}, Pc {pc}, ε {e}");
    }
    let doc = vehicle();
    let p = raptor3(&doc);
    assert!(thrust_chamber(&L1Params { area_ratio: f64::NAN, ..p.clone() }, P0).is_err());
    assert!(thrust_chamber(&L1Params { area_ratio: 300.0, ..p }, P0).is_err());
}

#[test]
fn c89_rvac_uses_the_l1_thrust_chamber_and_l0() {
    let doc = vehicle();
    let p = L1Params { chamber_pressure: val(&doc, "raptor.rvac3.chamber_pressure_100"), ..raptor3(&doc) };
    let eps = val(&doc, "raptor.rvac3.area_ratio");
    let rv = L1Params { area_ratio: eps, ..p.clone() };
    let (_, _, _, f_vac, _) = thrust_chamber(&rv, 0.0).unwrap();
    let helper = rvac_thrust_vac(p.chamber_pressure, p.throat_area, p.cf_efficiency, eps).unwrap();
    println!("C89: RVac 3 (ε {eps:.3}) L1 vacuum thrust {:.1} kN, calibration helper {:.1} kN", f_vac / 1e3, helper / 1e3);
    assert!((f_vac / helper - 1.0).abs() < 1e-12);
    let d = design_turbines(&p, P0, val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb"), val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb")).unwrap();
    let l0 = L0Table::from_l1_design(&rv, &d, val(&doc, "raptor.raptor3.l0.throttle_min"), 7).unwrap();
    assert!((l0.exit_area - eps * p.throat_area).abs() < 1e-12);
}

/// Review 18 R18-1: the table interpolation between ε (and Pc) nodes agrees
/// with CEA computed directly there (data/reports/cf_interpolation_check.json,
/// tools/cf_interp_check.py, rerun by C74) within 0.1 % (fixed beforehand),
/// including the RVac 2 (calibrated) and RVac 3 (from the exit diameter) area ratios.
#[test]
fn c89_interpolation_between_nodes_matches_cea() {
    let r: serde_json::Value = serde_json::from_str(include_str!("../../data/reports/cf_interpolation_check.json")).unwrap();
    assert_eq!(r["threshold_rel"].as_f64(), Some(1e-3));
    let doc = vehicle();
    let rv = [val(&doc, "raptor.rvac2.area_ratio"), val(&doc, "raptor.rvac3.area_ratio")];
    let mut worst = (0.0f64, 0.0, 0.0, 0.0);
    let mut seen_rvac = 0;
    for p in r["points"].as_array().unwrap() {
        let (of, pc, eps, cea) = (p["of"].as_f64().unwrap(), p["pc_bar"].as_f64().unwrap(), p["eps"].as_f64().unwrap(), p["cf_vac_cea"].as_f64().unwrap());
        if rv.iter().any(|x| (x - eps).abs() < 1e-9) {
            seen_rvac += 1;
        }
        let d = (cf_vac_ideal(of, pc, eps).unwrap() / cea - 1.0).abs();
        if d > worst.0 {
            worst = (d, of, pc, eps);
        }
    }
    println!("C89: interpolation vs CEA between nodes, worst {:.2e} at O/F {}, Pc {} bar, ε {:.2}", worst.0, worst.1, worst.2, worst.3);
    assert_eq!(seen_rvac, 18, "both RVac area ratios at 9 O/F-Pc points");
    assert!(worst.0 <= 1e-3);
}
