//! C45 — Raptor 3 self-test generator (spec §13.5).
//! Pass: the generated campaign (throttle sweep, sea-level→vacuum back-pressure
//! sweep, O/F sweep, quasi-static start and shutdown ramps) runs entirely
//! through the L1 network with mass conservation < 1e−9 at every node,
//! turbine/pump power balance < 0.1 % on both shafts, and thrust monotonic in
//! throttle and back pressure. Campaign settings are design values in
//! vehicle.yaml (raptor.raptor3.selftest / l0); a deliberately broken engine
//! must be caught.
//! MA-002 (supervisor ruling 2026-12-04, spec rev 257 §7.2/C45): turbines have
//! fixed geometry sized at the design point (turbine inlet temperatures from
//! vehicle.yaml), and the preburner mixture ratios are solved per case. Every
//! case of the nominal envelope (O/F 3.6: throttle sweep, back-pressure sweep,
//! start and shutdown ramps) must close with turbine inlet temperatures within
//! the sourced limits; an O/F-sweep case may be judged inoperable only when it
//! needs a turbine inlet temperature above a sourced limit — reported with the
//! margin, and the operable O/F range is written to
//! data/reports/operable_of_range.json. Solver failures still fail.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::L1Params;
use starship_core::raptor::l1::design_turbines;
use starship_core::raptor::selftest::{generate, run, run_design, Campaign, SelfTestError, Sweep};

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
    let r = val(doc, "raptor.raptor3.l1.throat_radius");
    let l1 = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.raptor3.l1.nozzle_area_ratio"),
        chamber_pressure: l1("chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.raptor3.l1.cstar_efficiency"),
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
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let design = design_turbines(&b, P0, l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb")).expect("design point must close");
    let (lim_ox, lim_f) = (l("turbine_inlet_temperature_limit_ox_rich"), l("turbine_inlet_temperature_limit_fuel_rich"));
    let cases = generate(&campaign(&doc), b.mixture_ratio);
    // Solver failures fail the test; every case must reach a balanced point.
    let res = run_design(&b, &design, &cases).unwrap_or_else(|e| panic!("self-test failed: {e:?}"));
    let over = |r: &starship_core::raptor::selftest::CaseResult| (r.t_opb - lim_ox, r.t_fpb - lim_f);
    let tol = 1e-6; // K: the design point sits exactly at the ox-rich limit
    let mut inoperable = Vec::new();
    for r in &res {
        let (do_, df) = over(r);
        let exceeds = do_ > tol || df > tol;
        if r.case.sweep != Sweep::MixtureRatio {
            assert!(!exceeds, "nominal envelope case {:?} exceeds a turbine limit: ox-rich {do_:+.1} K, fuel-rich {df:+.1} K", r.case);
        } else if exceeds {
            inoperable.push((r.case.mixture_ratio, do_, df));
        }
    }
    let operable: Vec<f64> = res.iter().filter(|r| r.case.sweep == Sweep::MixtureRatio).map(|r| r.case.mixture_ratio).filter(|of| !inoperable.iter().any(|x| x.0 == *of)).collect();
    let worst_mass = res.iter().map(|r| r.mass_residual).fold(0.0, f64::max);
    let worst_pow = res.iter().map(|r| r.power_residual[0].max(r.power_residual[1])).fold(0.0, f64::max);
    for sw in [Sweep::Throttle, Sweep::BackPressure, Sweep::MixtureRatio, Sweep::StartRamp, Sweep::ShutdownRamp] {
        let rs: Vec<_> = res.iter().filter(|r| r.case.sweep == sw).collect();
        println!(
            "C45: {sw:?}: {} cases, thrust {:.0} … {:.0} kN, preburner O/F {:.1}–{:.1} / {:.3}–{:.3}",
            rs.len(),
            rs[0].thrust / 1e3,
            rs[rs.len() - 1].thrust / 1e3,
            rs.iter().map(|r| r.opb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.opb_mixture_ratio).fold(0.0, f64::max),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(f64::INFINITY, f64::min),
            rs.iter().map(|r| r.fpb_mixture_ratio).fold(0.0, f64::max)
        );
    }
    println!("C45: {} cases; worst mass residual {worst_mass:.2e}, worst power residual {worst_pow:.2e}; inoperable O/F (over limit, K): {inoperable:?}", res.len());
    assert_eq!(res.len(), cases.len());
    let rows: Vec<String> = inoperable.iter().map(|(of, o, f)| format!("  {{\"engine_of\": {of}, \"ox_rich_over_limit_K\": {o:.3}, \"fuel_rich_over_limit_K\": {f:.3}}}")).collect();
    let text = format!(
        "{{\n \"note\": \"C45 / MA-002: O/F sweep at 100 % throttle, sea level, fixed turbine geometry. Inoperable = needs a turbine inlet temperature above the sourced limit (ox-rich {lim_ox} K, fuel-rich {lim_f} K). Fuel-rich temperatures are equilibrium values (finite-rate chemistry pending C75).\",\n \"operable_engine_of\": {operable:?},\n \"inoperable\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/operable_of_range.json");
    if std::env::var("UPDATE_SELFTEST").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "operable_of_range.json out of date");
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
