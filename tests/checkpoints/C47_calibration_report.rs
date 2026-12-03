//! C47 — Calibration report and regression (spec §13.5).
//! Pass: for every `calibrated` value in data/vehicle.yaml there is a
//! registered calibrator; re-running it from the current vehicle.yaml inputs
//! reproduces the stored value (so any engine-parameter edit that is not
//! followed by re-calibration fails), the value lies inside its declared
//! physical range, and the calibration solver converged: residual against its
//! sourced target ≤ 1e−6 (a fit reproducing its own target is not a ±3 % check).
//! The report docs/calibration-report.md (source, fitted value, range,
//! residual for each parameter) must equal the freshly generated one.
//! Regenerate with: UPDATE_CALIBRATION_REPORT=1 cargo test --release --test C47_calibration_report
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::calibration::{fit_rvac_area_ratio, rvac_thrust_vac};
use starship_core::raptor::l1::{calibrate_chamber_pressure, thrust_chamber, L1Params};

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

fn at<'a>(doc: &'a Value, path: &str) -> &'a Value {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v
}

fn val(doc: &Value, path: &str) -> f64 {
    at(doc, path)["value"].as_f64().or(at(doc, path)["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}: no value"))
}

/// All dotted paths whose status is `calibrated`.
fn calibrated_paths(v: &Value, prefix: &str, out: &mut Vec<String>) {
    if let Value::Mapping(m) = v {
        if m.get("status").and_then(|s| s.as_str()) == Some("calibrated") {
            out.push(prefix.to_string());
            return;
        }
        for (k, child) in m {
            let k = k.as_str().unwrap_or_default();
            let p = if prefix.is_empty() { k.to_string() } else { format!("{prefix}.{k}") };
            calibrated_paths(child, &p, out);
        }
    }
}

fn l1_params(doc: &Value, pc: f64) -> L1Params {
    engine_params(doc, "raptor3", pc)
}

/// L1 thrust-chamber parameters of an engine (`raptor3` or `raptor2`, C84):
/// geometry and efficiencies from its own analog entries; turbomachinery
/// fields from Raptor 3 (they do not enter the thrust chamber).
fn engine_params(doc: &Value, engine: &str, pc: f64) -> L1Params {
    let g = |k: &str| val(doc, &format!("raptor.{engine}.l1.{k}"));
    let r = g("throat_radius");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: g("nozzle_area_ratio"),
        chamber_pressure: pc,
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: g("cstar_efficiency"),
        cf_efficiency: g("cf_efficiency"),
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

struct Entry {
    path: String,
    target_path: &'static str,
    target: f64,
    stored: f64,
    fitted: f64,
    model_at_stored: f64,
    unit: String,
    min: f64,
    max: f64,
}

/// Registered calibrators: (calibrated path, sourced target path, fit, model output at a value).
fn calibrate(doc: &Value, path: &str) -> Option<(&'static str, f64, f64)> {
    match path {
        "raptor.raptor3.l1.chamber_pressure_100" => {
            let target_path = "raptor.raptor3.thrust_sl";
            let target = val(doc, target_path);
            let base = l1_params(doc, 0.0);
            let fitted = calibrate_chamber_pressure(&base, target, P0).ok()?;
            Some((target_path, target, fitted))
        }
        "raptor.rvac3.area_ratio" => {
            let target_path = "raptor.rvac3.thrust_vac";
            let target = val(doc, target_path);
            let b = l1_params(doc, val(doc, "raptor.raptor3.l1.chamber_pressure_100"));
            let fitted = fit_rvac_area_ratio(b.chamber_pressure, b.throat_area, b.cf_efficiency, target)?;
            Some((target_path, target, fitted))
        }
        "raptor.raptor2.l1.chamber_pressure_100" => {
            let target_path = "raptor.raptor2.thrust_sl";
            let target = val(doc, target_path);
            let fitted = calibrate_chamber_pressure(&engine_params(doc, "raptor2", 0.0), target, P0).ok()?;
            Some((target_path, target, fitted))
        }
        "raptor.rvac2.area_ratio" => {
            let target_path = "raptor.rvac2.thrust_vac";
            let target = val(doc, target_path);
            let b = engine_params(doc, "raptor2", val(doc, "raptor.raptor2.l1.chamber_pressure_100"));
            let fitted = fit_rvac_area_ratio(b.chamber_pressure, b.throat_area, b.cf_efficiency, target)?;
            Some((target_path, target, fitted))
        }
        _ => None,
    }
}

fn model_output(doc: &Value, path: &str, x: f64) -> f64 {
    match path {
        "raptor.raptor3.l1.chamber_pressure_100" => thrust_chamber(&l1_params(doc, x), P0).unwrap().4,
        "raptor.rvac3.area_ratio" => {
            let b = l1_params(doc, val(doc, "raptor.raptor3.l1.chamber_pressure_100"));
            rvac_thrust_vac(b.chamber_pressure, b.throat_area, b.cf_efficiency, x).unwrap()
        }
        "raptor.raptor2.l1.chamber_pressure_100" => thrust_chamber(&engine_params(doc, "raptor2", x), P0).unwrap().4,
        "raptor.rvac2.area_ratio" => {
            let b = engine_params(doc, "raptor2", val(doc, "raptor.raptor2.l1.chamber_pressure_100"));
            rvac_thrust_vac(b.chamber_pressure, b.throat_area, b.cf_efficiency, x).unwrap()
        }
        _ => unreachable!(),
    }
}

fn entries(doc: &Value) -> Vec<Entry> {
    let mut paths = Vec::new();
    calibrated_paths(doc, "", &mut paths);
    assert!(!paths.is_empty());
    paths
        .into_iter()
        .map(|p| {
            let (target_path, target, fitted) = calibrate(doc, &p).unwrap_or_else(|| panic!("{p}: calibrated value has no registered calibrator"));
            let node = at(doc, &p);
            Entry {
                stored: node["value"].as_f64().or(node["placeholder"].as_f64()).unwrap(),
                unit: node["unit"].as_str().unwrap().to_string(),
                min: node["physical_range"]["min"]["value"].as_f64().or(node["physical_range"]["min"]["placeholder"].as_f64()).unwrap_or_else(|| panic!("{p}: no physical_range.min")),
                max: node["physical_range"]["max"]["value"].as_f64().or(node["physical_range"]["max"]["placeholder"].as_f64()).unwrap_or_else(|| panic!("{p}: no physical_range.max")),
                model_at_stored: model_output(doc, &p, node["value"].as_f64().or(node["placeholder"].as_f64()).unwrap()),
                path: p,
                target_path,
                target,
                fitted,
            }
        })
        .collect()
}

fn report(es: &[Entry]) -> String {
    let mut s = String::from(
        "# 校準報告（C47）\n\n由 `tests/checkpoints/C47_calibration_report.rs` 產生，請勿手改。vehicle.yaml 任何引擎參數變動後，測試會重跑校準並比對本檔。\n\n| 參數 | 校準目標（來源路徑） | 目標值 | 擬合值 | 單位 | 物理範圍（design） | 模型在擬合值的輸出 | 殘差 |\n|---|---|---|---|---|---|---|---|\n",
    );
    for e in es {
        let resid = (e.model_at_stored - e.target) / e.target;
        s += &format!(
            "| `{}` | `{}` | {:.6e} | {:.9e} | {} | {:.3e} – {:.3e} | {:.6e} | {:+.3e} |\n",
            e.path, e.target_path, e.target, e.fitted, e.unit, e.min, e.max, e.model_at_stored, resid
        );
    }
    s
}

#[test]
fn c47_every_calibrated_value_reproduces_in_range_and_within_3_percent() {
    let doc = vehicle();
    let es = entries(&doc);
    for e in &es {
        let resid = (e.model_at_stored - e.target) / e.target;
        println!(
            "C47: {} = {:.6e} {} (refit {:.6e}); range [{:.2e}, {:.2e}]; model {:.6e} vs target {:.6e} ({:+.2e})",
            e.path, e.stored, e.unit, e.fitted, e.min, e.max, e.model_at_stored, e.target, resid
        );
        assert!((e.fitted - e.stored).abs() <= 1e-6 * e.stored.abs(), "{}: stale, refit gives {:.9e}", e.path, e.fitted);
        assert!(e.min < e.max && e.stored >= e.min && e.stored <= e.max, "{}: outside physical range", e.path);
        assert!(resid.abs() <= 1e-6, "{}: calibration did not converge, residual {resid:+.3e}", e.path);
    }
}

#[test]
fn c47_report_is_current() {
    let doc = vehicle();
    let text = report(&entries(&doc));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/calibration-report.md");
    if std::env::var("UPDATE_CALIBRATION_REPORT").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    let committed = std::fs::read_to_string(path).unwrap_or_default();
    assert_eq!(committed, text, "docs/calibration-report.md is out of date; regenerate it");
}

#[test]
fn c47_detects_unrecalibrated_input_change() {
    // Changing an engine input that the thrust depends on (the throat radius;
    // note c* efficiency does not enter steady thrust F = CF·Pc·A*) without
    // re-calibrating must make the stored value stale.
    let mut doc = vehicle();
    let r = &mut doc["raptor"]["raptor3"]["l1"]["throat_radius"]["value"];
    *r = Value::from(r.as_f64().unwrap() * 1.01);
    let e = &entries(&doc)[0];
    assert!((e.fitted - e.stored).abs() > 1e-6 * e.stored, "input change went unnoticed");
}

/// Review 3 R3-1 / S2-1: the derived 2019 CF efficiency (raptor.family.
/// cf_efficiency_2019) is recomputed from its inputs: η_CF = Isp_2019 /
/// Isp_vac(η_CF = 1) at the 2019 FAA operating point, and the sea-level reading
/// of 349.6 s must still exceed the ideal shifting-equilibrium vacuum limit
/// (otherwise the vacuum reading is no longer forced).
#[test]
fn c47_cf_efficiency_2019_derivation_is_current() {
    let doc = vehicle();
    let g0 = 9.80665;
    let r = val(&doc, "raptor.family.throat_radius_2019");
    let mut p = l1_params(&doc, val(&doc, "raptor.family.chamber_pressure_2019"));
    p.throat_area = core::f64::consts::PI * r * r;
    p.area_ratio = val(&doc, "raptor.family.nozzle_area_ratio_booster");
    p.cstar_efficiency = val(&doc, "raptor.family.cstar_efficiency_2019");
    p.cf_efficiency = 1.0;
    let isp_ref = val(&doc, "raptor.family.isp_unlabelled_2019");
    let flow_ref = val(&doc, "raptor.family.total_flow_2019");
    let de = val(&doc, "raptor.family.exit_diameter_2019");
    let (m1, _, _, fv1, _) = thrust_chamber(&p, P0).unwrap();
    let eta_cf = isp_ref / (fv1 / (m1 * g0));
    let mut ideal = p.clone();
    ideal.cstar_efficiency = 1.0;
    let (mi, _, _, fvi, _) = thrust_chamber(&ideal, P0).unwrap();
    let isp_vac_ideal = fvi / (mi * g0);
    let isp_vac_if_sl = isp_ref + P0 * core::f64::consts::PI * de * de / 4.0 / (flow_ref * g0);
    println!("C47: η_CF(2019) = {eta_cf:.5}; 349.6 s read as sea level → {isp_vac_if_sl:.1} s vacuum > ideal {isp_vac_ideal:.1} s");
    assert!(isp_vac_if_sl > isp_vac_ideal);
    let stored = at(&doc, "raptor.family.cf_efficiency_2019");
    assert_eq!(stored["status"].as_str(), Some("derived"));
    assert!((stored["value"].as_f64().unwrap() - eta_cf).abs() < 5e-5);
}
