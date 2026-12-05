//! C82 — Numerical-setting evidence (spec §16.3), part 1: L0 table nodes.
//! Pass (original criterion, fixed before the first run): the L0 table built
//! from L1 with N throttle nodes (N = 7, 13, 25, 49) shows second-order
//! convergence of the worst interpolation error at every doubling (linear
//! interpolation: error ∝ h², observed order between 1.7 and 2.3), and the
//! vehicle.yaml node count gives a worst thrust and mass-flow error below
//! 1e−3; data/reports/convergence_l0_nodes.json is current.
//! ⚠ 模型調整 (spec §16.1 rule 9, decision 0007): the first run failed (error
//! floor ~3.5e−6 from bilinear interpolation of the L1 combustion tables,
//! docs/findings/C82_l0_node_convergence.rs.txt); the L1 tables are now
//! interpolated with monotone cubic (PCHIP). C82 is in progress (step-size
//! Richardson study and GNC rate follow). C95: no input is read from an
//! unverified `placeholder` (all L1 inputs now have analog, calibrated or
//! design values); this measures interpolation error only.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, solve_off_design, L1Params, TurbineDesign};

fn vehicle() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let v = path.split('.').fold(doc, |v, k| &v[k]);
    // C95 (verification #28): C82 is in progress, so it may not read an
    // unverified placeholder (spec §16.2); every input must have a value.
    assert_ne!(v["status"].as_str(), Some("unverified"), "{path} is unverified");
    v["value"].as_f64().unwrap_or_else(|| panic!("{path}: no value"))
}
fn base(doc: &Value) -> L1Params {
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

fn worst_error(b: &L1Params, d: &TurbineDesign, tmin: f64, nodes: usize) -> (f64, f64) {
    let t = L0Table::from_l1_design(b, d, tmin, nodes).unwrap();
    let (mut wf, mut wm) = (0.0f64, 0.0f64);
    // Midpoints between nodes are where linear interpolation errs most.
    for w in t.throttle.windows(2) {
        let tau = 0.5 * (w[0] + w[1]);
        for pa in [0.0, P0] {
            let mut p = b.clone();
            p.chamber_pressure = tau * b.chamber_pressure;
            let s = solve_off_design(&p, pa, d).unwrap().0;
            let (f, m) = t.eval(tau, pa).unwrap();
            wf = wf.max(((f - s.thrust) / s.thrust).abs());
            wm = wm.max(((m - s.mdot_total) / s.mdot_total).abs());
        }
    }
    (wf, wm)
}

#[test]
fn c82_l0_node_convergence() {
    let doc = vehicle();
    let b = base(&doc);
    let __d = design_turbines(&b, P0, val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb"), val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb")).expect("design point must close (MA-002)");
    let tmin = val(&doc, "raptor.raptor3.l0.throttle_min");
    let n_yaml = val(&doc, "raptor.raptor3.l0.table_nodes") as usize;
    let ns = [7usize, 13, 25, 49];
    let errs: Vec<(f64, f64)> = ns.iter().map(|&n| worst_error(&b, &__d, tmin, n)).collect();
    let mut rows = Vec::new();
    for (i, (&n, &(ef, em))) in ns.iter().zip(&errs).enumerate() {
        let order = if i > 0 { (errs[i - 1].0 / ef).ln() / 2f64.ln() } else { f64::NAN };
        println!("C82: L0 {n:2} nodes: worst thrust error {ef:.3e}, mass flow {em:.3e}, observed order {order:.2}");
        rows.push(format!("  {{\"nodes\": {n}, \"worst_thrust_error\": {ef:.6e}, \"worst_mdot_error\": {em:.6e}}}"));
        if i > 0 {
            assert!((1.7..=2.3).contains(&order), "not second order between {} and {n} nodes", ns[i - 1]);
        }
    }
    let (ef, em) = worst_error(&b, &__d, tmin, n_yaml);
    assert!(ef < 1e-3 && em < 1e-3, "yaml node count {n_yaml}: errors {ef:e}, {em:e}");
    let text = format!("{{\n \"note\": \"C82: L0 throttle-node convergence (linear interpolation of the L1 network; midpoint errors, sea level and vacuum). Interpolation error only (all L1 inputs have analog, calibrated or design values; none is an unverified placeholder).\",\n \"yaml_nodes\": {n_yaml},\n \"cases\": [\n{}\n ]\n}}\n", rows.join(",\n"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/convergence_l0_nodes.json");
    if std::env::var("UPDATE_CONVERGENCE").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "convergence_l0_nodes.json out of date");
}
