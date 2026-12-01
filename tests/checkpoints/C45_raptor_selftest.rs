//! C45 — Raptor 3 self-test generator (spec §13.5).
//! Pass: the generated campaign (throttle sweep, sea-level→vacuum back-pressure
//! sweep, O/F sweep, quasi-static start and shutdown ramps) runs entirely
//! through the L1 network with mass conservation < 1e−9 at every node,
//! turbine/pump power balance < 0.1 % on both shafts, and thrust monotonic in
//! throttle and back pressure. Campaign settings are design values in
//! vehicle.yaml (raptor.raptor3.selftest / l0); a deliberately broken engine
//! must be caught.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::L1Params;
use starship_core::raptor::selftest::{generate, run, Campaign, SelfTestError, Sweep};

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().or(v["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
}
fn base(doc: &Value) -> L1Params {
    let r = val(doc, "raptor.family.throat_radius_2019");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.family.nozzle_area_ratio_booster"),
        chamber_pressure: l1("chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.family.cstar_efficiency_2019"),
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
fn campaign(doc: &Value) -> Campaign {
    let s = |k: &str| val(doc, &format!("raptor.raptor3.selftest.{k}"));
    Campaign {
        throttle_min: val(doc, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
    }
}

#[test]
fn c45_generated_campaign_passes_all_invariants() {
    let doc = vehicle();
    let b = base(&doc);
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    let res = run(&b, &cases).unwrap_or_else(|e| panic!("self-test failed: {e:?}"));
    let worst_mass = res.iter().map(|r| r.mass_residual).fold(0.0, f64::max);
    let worst_pow = res.iter().map(|r| r.power_residual[0].max(r.power_residual[1])).fold(0.0, f64::max);
    for sw in [Sweep::Throttle, Sweep::BackPressure, Sweep::MixtureRatio, Sweep::StartRamp, Sweep::ShutdownRamp] {
        let f: Vec<f64> = res.iter().filter(|r| r.case.sweep == sw).map(|r| r.thrust / 1e3).collect();
        println!("C45: {sw:?}: {} cases, thrust {:.0} … {:.0} kN", f.len(), f[0], f[f.len() - 1]);
    }
    println!("C45: {} cases total; worst mass residual {worst_mass:.2e}, worst power residual {worst_pow:.2e}", res.len());
    assert_eq!(res.len(), cases.len());
}

#[test]
fn c45_catches_a_broken_engine() {
    // A preburner mixture ratio that cannot pass all the oxidiser (flow split
    // goes negative) must be reported, not silently produce numbers.
    let doc = vehicle();
    let mut b = base(&doc);
    b.opb_mixture_ratio = 1.0;
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    match run(&b, &cases) {
        Err(SelfTestError::Solve(..)) => {}
        other => panic!("broken engine not caught: {other:?}"),
    }
}
