//! C27 — L0 table consistency (spec §13.3).
//! Pass: the L0 lookup (built from L1) agrees with a direct L1 solve within
//! 0.5 % in thrust and mass flow over the whole table domain — every node,
//! every between-node midpoint, at vacuum, half and full sea-level ambient
//! pressure. Throttle domain and node count are design values in vehicle.yaml.
//! MA-002: L0 and the reference L1 points use fixed turbine geometry (preburner
//! mixture ratios solved per operating point).

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, solve_off_design, L1Params};
#[path = "../support/gates.rs"]
mod gates;

fn vehicle() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    let mut v = doc;
    for k in path.split('.') {
        v = &v[k];
    }
    v["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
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

#[test]
fn c27_l0_matches_l1_over_domain() {
    let doc = vehicle();
    let b = base(&doc);
    let tmin = val(&doc, "raptor.raptor3.l0.throttle_min");
    let nodes = val(&doc, "raptor.raptor3.l0.table_nodes") as usize;
    let __d = design_turbines(&b, P0, val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb"), val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb")).expect("design point must close (MA-002)");
    let table = L0Table::from_l1_design(&b, &__d, tmin, nodes).expect("L1 network must close over the whole L0 domain");
    let mut points: Vec<f64> = table.throttle.clone();
    for w in table.throttle.windows(2) {
        points.push(0.5 * (w[0] + w[1]));
    }
    let mut worst_f = 0.0f64;
    let mut worst_m = 0.0f64;
    for &tau in &points {
        for pa in [0.0, 0.5 * P0, P0] {
            let mut p = b.clone();
            p.chamber_pressure = tau * b.chamber_pressure;
            let s = solve_off_design(&p, pa, &__d).unwrap().0;
            let (f, m) = table.eval(tau, pa).unwrap();
            worst_f = worst_f.max(((f - s.thrust) / s.thrust).abs());
            worst_m = worst_m.max(((m - s.mdot_total) / s.mdot_total).abs());
        }
    }
    let (f40, _) = table.eval(tmin, P0).unwrap();
    println!(
        "C27: {} nodes over throttle [{tmin}, 1]; {} points × 3 ambient pressures: worst thrust {worst_f:.2e}, mass flow {worst_m:.2e}; sea-level thrust at {tmin}: {:.0} kN",
        nodes,
        points.len(),
        f40 / 1e3
    );
    gates::gate("C27.thrust_worst_rel", worst_f);
    gates::gate("C27.mass_flow_worst_rel", worst_m);
    assert!(worst_f < 5e-3 && worst_m < 5e-3);
    assert!(table.eval(tmin - 1e-6, 0.0).is_none() && table.eval(1.0 + 1e-6, 0.0).is_none(), "no extrapolation");
}

/// The lookup starts at an estimated interval (C48). It must give the bits of
/// a search from the first interval, on even and on uneven grids.
#[test]
fn c27_lookup_is_bit_identical_to_a_search_from_the_start() {
    let search = |t: &L0Table, tau: f64, p: f64| {
        let i = (0..t.throttle.len() - 1).find(|&i| tau <= t.throttle[i + 1]).unwrap();
        let u = (tau - t.throttle[i]) / (t.throttle[i + 1] - t.throttle[i]);
        let at = |v: &[f64]| v[i] + u * (v[i + 1] - v[i]);
        (at(&t.thrust_vac) - p * t.exit_area, at(&t.mdot))
    };
    for power in [1.0, 3.0] {
        let nodes: Vec<f64> = (0..25).map(|i| 0.4 + 0.6 * (i as f64 / 24.0f64).powf(power)).collect();
        let t = L0Table { thrust_vac: nodes.iter().map(|x| 2.7e6 * x * x).collect(), mdot: nodes.iter().map(|x| 700.0 * x.sqrt()).collect(), throttle: nodes, exit_area: 1.3 };
        let (first, last) = (t.throttle[0], t.throttle[24]);
        let between = (0..=5000).map(|i| (first + (last - first) * i as f64 / 5000.0).clamp(first, last));
        for tau in between.chain(t.throttle.iter().copied()) {
            let (a, b) = (t.eval(tau, P0).unwrap(), search(&t, tau, P0));
            assert_eq!((a.0.to_bits(), a.1.to_bits()), (b.0.to_bits(), b.1.to_bits()), "tau {tau}");
        }
        assert!(t.eval(first - 1e-9, P0).is_none() && t.eval(last + 1e-9, P0).is_none());
    }
}
