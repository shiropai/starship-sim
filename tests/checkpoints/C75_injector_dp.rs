//! C75 — Raptor L1 physics (spec §16.3), part: injector pressure-drop
//! sensitivity over the NASA SP-125 range (review 8 minor 3). MA-002: the
//! turbines are re-sized at each Δp with the design turbine inlet temperatures.
//! Pass: for injector Δp = 15, 17.5 and 20 % of the downstream stagnation
//! pressure the Raptor 3 chamber pressure is recalibrated and the L1 network
//! solved; cases without a power-balance point are reported, not hidden; the
//! current vehicle.yaml pair (main injector and preburner injectors, now
//! different values) is run as well and must close; data/reports/sensitivity_injector_dp.json is
//! current. Since MA-002 and supervisor ruling 8 the preburner mixture ratios
//! are solved, the efficiencies are SP-8107 analogs and the pump inlet
//! pressures and cooling-jacket Δp are analogs; C75 stays in progress for the
//! finite-rate fuel-rich chemistry and the F-4 branch stability analysis.

/// Review 8 minor 3: injector pressure drop over the NASA SP-125 range
/// (15–20 % of the downstream stagnation pressure, main and preburner injectors
/// alike), and the current vehicle.yaml pair, whose main injector lies below
/// that range. For each value the Raptor 3 chamber pressure is recalibrated
/// to the sourced 2,452 kN and the L1 network is solved; the report lists the
/// preburner pressures and pump powers. Thrust-chamber quantities (Pc, ṁ,
/// Isp) do not depend on the injector Δp; only the turbomachinery does.
/// Regenerate: UPDATE_SENSITIVITY=1 cargo test --release --test C75_injector_dp
#[test]
fn c75_injector_dp_sensitivity() {
    use starship_core::env::us1976::P0;
    use starship_core::raptor::l1::{calibrate_chamber_pressure, design_turbines, solve, L1Params};
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let v = |p: &str| {
        let n = p.split('.').fold(&d, |x, k| &x[k]);
        n["value"].as_f64().unwrap()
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
    let t_opb = v("raptor.raptor3.l1.turbine_inlet_temperature_opb");
    let mut rows: Vec<String> = Vec::new();
    let current = (base.k_main_injector, base.k_preburner_injector);
    for (k, k_pb) in [current, (0.15, 0.15), (0.175, 0.175), (0.20, 0.20)] {
        let mut p = base.clone();
        p.k_main_injector = k;
        p.k_preburner_injector = k_pb;
        p.chamber_pressure = calibrate_chamber_pressure(&p, target, P0).unwrap();
        // Review 9 R9-3: re-size the design point for each Δp and find the
        // lowest fuel-rich turbine inlet temperature at which it closes
        // (bisection to 0.01 K, ox-rich at the design value).
        let closes = |t: f64| design_turbines(&p, P0, t_opb, t).is_ok();
        let (mut lo, mut hi) = (950.0, 1200.0);
        if !closes(hi) {
            // 1200 K is near the top of the fuel-rich table (O/F 0.6 ≈ 1216 K at 300 bar).
            println!("C75: injector Δp {k} main, {k_pb} preburner: Pc {:.2} bar; no design point with a fuel-rich turbine inlet ≤ 1200 K (ox-rich 932 K)", p.chamber_pressure / 1e5);
            rows.push(format!("  {{\"k_main_injector\": {k}, \"k_preburner_injector\": {k_pb}, \"pc_bar\": {:.6}, \"min_closable_fpb_K\": null, \"note\": \"no design point with a fuel-rich turbine inlet up to 1200 K (ox-rich 932 K)\"}}", p.chamber_pressure / 1e5));
            continue;
        }
        while hi - lo > 0.005 {
            let m = 0.5 * (lo + hi);
            if closes(m) {
                hi = m;
            } else {
                lo = m;
            }
        }
        let dsg = design_turbines(&p, P0, t_opb, hi).unwrap();
        let mut q = p.clone();
        q.opb_mixture_ratio = dsg.opb_mixture_ratio;
        q.fpb_mixture_ratio = dsg.fpb_mixture_ratio;
        let s = solve(&q, P0).unwrap();
        println!(
            "C75: injector Δp {k} main, {k_pb} preburner: Pc {:.2} bar; lowest closable fuel-rich inlet {hi:.2} K; OPB {:.1} bar, FPB {:.1} bar, LOX pump out {:.1} bar, CH4 pump out {:.1} bar, preburner O/F {:.2} / {:.4}",
            p.chamber_pressure / 1e5, s.p_opb / 1e5, s.p_fpb / 1e5, s.p_pump_ox_out / 1e5, s.p_pump_fuel_out / 1e5, dsg.opb_mixture_ratio, dsg.fpb_mixture_ratio
        );
        rows.push(format!(
            "  {{\"k_main_injector\": {k}, \"k_preburner_injector\": {k_pb}, \"pc_bar\": {:.6}, \"min_closable_fpb_K\": {hi:.2}, \"p_opb_bar\": {:.3}, \"p_fpb_bar\": {:.3}, \"p_pump_ox_out_bar\": {:.3}, \"p_pump_fuel_out_bar\": {:.3}, \"opb_of\": {:.4}, \"fpb_of\": {:.5}}}",
            p.chamber_pressure / 1e5, s.p_opb / 1e5, s.p_fpb / 1e5, s.p_pump_ox_out / 1e5, s.p_pump_fuel_out / 1e5, dsg.opb_mixture_ratio, dsg.fpb_mixture_ratio
        ));
    }
    // The first row is the pair used in vehicle.yaml: it must give a design point.
    assert!(!rows[0].contains("null"), "the yaml injector Δp no longer closes the design point");
    let text = format!(
        "{{\n \"note\": \"Injector pressure drop over the NASA SP-125 range 15-20 % (C75, reviews 8 and 9); the first case is the current vehicle.yaml pair. MA-002 model: SP-8107 efficiencies, fixed-geometry turbines; for each Δp the design point is re-sized and the lowest closable fuel-rich turbine inlet temperature found (ox-rich at 932 K). Pump inlet pressures and cooling-jacket Δp are analog values since supervisor ruling 8 (NASA CR 19810014653 Tables III and IX).\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_injector_dp.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_injector_dp.json out of date");
}
