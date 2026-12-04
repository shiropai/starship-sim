//! C61 — Design-parameter sensitivity, part 1: Bond-number settling threshold
//! (spec §15.4). Pass: the threshold in vehicle.yaml is swept ±20 %; the
//! settling result (time at which a test settling burn — acceleration ramping
//! linearly, test inputs — first declares the propellant settled) is reported
//! in data/reports/sensitivity_bond.json; a parameter whose ±20 % moves the
//! result by more than the ±3 % accuracy target is flagged needs_source, and
//! the flag must also appear in its vehicle.yaml note ("需來源").
//! Regenerate: UPDATE_SENSITIVITY=1 cargo test --release --test C61_settling_sensitivity
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use starship_core::fluid::settling::{bond_number, Settling, SettlingMonitor};

fn yaml() -> serde_yaml::Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

/// Liquid-oxygen Δρ (liquid − vapour) and surface tension at the normal
/// boiling point from data/fluid_properties.yaml (NIST EOS via CoolProp, C80).
fn lox() -> (f64, f64) {
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/fluid_properties.yaml")).unwrap()).unwrap();
    let o = |k: &str| d["oxygen"][k]["value"].as_f64().unwrap();
    (o("liquid_density") - o("vapor_density"), o("surface_tension"))
}

/// Time [s] at which the monitor first reports Settled during a linear
/// acceleration ramp a(t) = 1e−3 t m/s² (ramp and the radius L = 0.5 m are
/// test inputs; Δρ and σ are liquid oxygen, C80).
fn settle_time(threshold: f64, band: f64) -> f64 {
    let (drho, sigma) = lox();
    let mut m = SettlingMonitor::new(threshold, band, Settling::Unsettled);
    let dt = 1e-3;
    for i in 0..10_000_000u64 {
        let t = i as f64 * dt;
        if m.update(bond_number(drho, 1e-3 * t, 0.5, sigma)) == Settling::Settled {
            return t;
        }
    }
    panic!("never settled");
}

#[test]
fn c61_bond_threshold_sensitivity() {
    let doc = yaml();
    let thr = doc["sim"]["settling_bond_threshold"]["value"].as_f64().or(doc["sim"]["settling_bond_threshold"]["placeholder"].as_f64()).unwrap();
    let band = doc["sim"]["settling_hysteresis_band"]["value"].as_f64().or(doc["sim"]["settling_hysteresis_band"]["placeholder"].as_f64()).unwrap();
    let note = doc["sim"]["settling_bond_threshold"]["note"].as_str().unwrap();
    let t0 = settle_time(thr, band);
    let mut cases = Vec::new();
    for f in [0.8, 1.2] {
        let t = settle_time(thr * f, band);
        let rel = (t - t0) / t0;
        let needs = rel.abs() > 0.03;
        println!("C61: Bond threshold ×{f}: settle time {t:.3} s vs {t0:.3} s ({:+.1} %) needs_source = {needs}", 100.0 * rel);
        cases.push(serde_json::json!({
            "parameter": "sim.settling_bond_threshold", "factor": f, "value": thr * f,
            "relative_change": { "settle_time": rel }, "worst_abs_change": rel.abs(), "needs_source": needs
        }));
        if needs {
            assert!(note.contains("需來源"), "flagged parameter must say 需來源 in vehicle.yaml");
        }
    }
    let report = serde_json::json!({
        "generator": "tests/checkpoints/C61_settling_sensitivity.rs", "accuracy_target": 0.03,
        "nominal": { "settling_bond_threshold": thr, "settle_time_s": t0 }, "cases": cases
    });
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_bond.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_bond.json out of date");
}

/// Review 8 minor 3: injector pressure drop over the NASA SP-125 range
/// (15–20 % of the downstream stagnation pressure; vehicle.yaml uses the
/// lower end). For each value the Raptor 3 chamber pressure is recalibrated
/// to the sourced 2,452 kN and the L1 network is solved; the report lists the
/// preburner pressures and pump powers. Thrust-chamber quantities (Pc, ṁ,
/// Isp) do not depend on the injector Δp; only the turbomachinery does.
/// Regenerate: UPDATE_SENSITIVITY=1 cargo test --release --test C61_settling_sensitivity
#[test]
fn c61_injector_dp_sensitivity() {
    use starship_core::env::us1976::P0;
    use starship_core::raptor::l1::{calibrate_chamber_pressure, solve, L1Params};
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let v = |p: &str| {
        let n = p.split('.').fold(&d, |x, k| &x[k]);
        n["value"].as_f64().or(n["placeholder"].as_f64()).unwrap()
    };
    let l = |k: &str| v(&format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    let base = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: 0.0,
        mixture_ratio: v("raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: v("raptor.family.film_fraction_2019"),
        opb_mixture_ratio: l("opb_mixture_ratio"),
        fpb_mixture_ratio: l("fpb_mixture_ratio"),
        eta_pump_ox: l("eta_pump_ox"),
        eta_pump_fuel: l("eta_pump_fuel"),
        eta_turbine_ox: l("eta_turbine_ox"),
        eta_turbine_fuel: l("eta_turbine_fuel"),
        k_main_injector: l("k_main_injector"),
        k_preburner_injector: l("k_preburner_injector"),
        k_cooling_jacket: l("k_cooling_jacket"),
        pump_inlet_ox: l("pump_inlet_ox"),
        pump_inlet_fuel: l("pump_inlet_fuel"),
    };
    let target = v("raptor.raptor3.thrust_sl");
    let mut rows: Vec<String> = Vec::new();
    for k in [0.15, 0.175, 0.20] {
        let mut p = base.clone();
        p.k_main_injector = k;
        p.k_preburner_injector = k;
        p.chamber_pressure = calibrate_chamber_pressure(&p, target, P0).unwrap();
        match solve(&p, P0) {
            Ok(s) => {
                println!("C61: injector Δp {k}: Pc {:.2} bar, OPB {:.1} bar, FPB {:.1} bar", p.chamber_pressure / 1e5, s.p_opb / 1e5, s.p_fpb / 1e5);
                rows.push(format!(
                    "  {{\"k_injector\": {k}, \"pc_bar\": {:.6}, \"p_opb_bar\": {:.6}, \"p_fpb_bar\": {:.6}, \"mdot_kg_s\": {:.6}}}",
                    p.chamber_pressure / 1e5,
                    s.p_opb / 1e5,
                    s.p_fpb / 1e5,
                    s.mdot_total
                ));
            }
            Err(e) => {
                println!("C61: injector Δp {k}: Pc {:.2} bar, no power-balance point ({e:?})", p.chamber_pressure / 1e5);
                rows.push(format!("  {{\"k_injector\": {k}, \"pc_bar\": {:.6}, \"balance\": \"none: {}\"}}", p.chamber_pressure / 1e5, format!("{e:?}").replace('"', "'")));
            }
        }
    }
    // The value used in vehicle.yaml must close the network.
    assert!(!rows[0].contains("none"), "the yaml injector Δp no longer closes the L1 network");
    let text = format!(
        "{{\n \"note\": \"Injector pressure drop over the NASA SP-125 rule-of-thumb range 15-20 % (C61, review 8). Preburner mixture ratios, efficiencies and pump inlet pressures are the unverified placeholders, so the preburner pressures are mechanics, not predictions.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_injector_dp.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_injector_dp.json out of date");
}
