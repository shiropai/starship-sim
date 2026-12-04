//! C75 — Raptor L1 physics (spec §16.3), part: injector pressure-drop
//! sensitivity over the NASA SP-125 range (review 8 minor 3). MA-002: the
//! turbines are re-sized at each Δp with the design turbine inlet temperatures.
//! Pass: for injector Δp = 15, 17.5 and 20 % of the downstream stagnation
//! pressure the Raptor 3 chamber pressure is recalibrated and the L1 network
//! solved; cases without a power-balance point are reported, not hidden; the
//! yaml value (15 %) must close; data/reports/sensitivity_injector_dp.json is
//! current. C75 is in progress: the preburner mixture ratios, turbomachinery
//! efficiencies and pump inlet pressures are still unverified `placeholder`
//! values, so the preburner pressures here are mechanics, not predictions.

/// Review 8 minor 3: injector pressure drop over the NASA SP-125 range
/// (15–20 % of the downstream stagnation pressure; vehicle.yaml uses the
/// lower end). For each value the Raptor 3 chamber pressure is recalibrated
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
        // MA-002: the design point is re-sized for each Δp (turbine inlet
        // temperatures fixed at the vehicle.yaml design values).
        let sol = design_turbines(&p, P0, v("raptor.raptor3.l1.turbine_inlet_temperature_opb"), v("raptor.raptor3.l1.turbine_inlet_temperature_fpb")).and_then(|d| {
            let mut q = p.clone();
            q.opb_mixture_ratio = d.opb_mixture_ratio;
            q.fpb_mixture_ratio = d.fpb_mixture_ratio;
            solve(&q, P0)
        });
        match sol {
            Ok(s) => {
                println!("C75: injector Δp {k}: Pc {:.2} bar, OPB {:.1} bar, FPB {:.1} bar", p.chamber_pressure / 1e5, s.p_opb / 1e5, s.p_fpb / 1e5);
                rows.push(format!(
                    "  {{\"k_injector\": {k}, \"pc_bar\": {:.6}, \"p_opb_bar\": {:.6}, \"p_fpb_bar\": {:.6}, \"mdot_kg_s\": {:.6}}}",
                    p.chamber_pressure / 1e5,
                    s.p_opb / 1e5,
                    s.p_fpb / 1e5,
                    s.mdot_total
                ));
            }
            Err(e) => {
                println!("C75: injector Δp {k}: Pc {:.2} bar, no power-balance point ({e:?})", p.chamber_pressure / 1e5);
                rows.push(format!("  {{\"k_injector\": {k}, \"pc_bar\": {:.6}, \"balance\": \"none: {}\"}}", p.chamber_pressure / 1e5, format!("{e:?}").replace('"', "'")));
            }
        }
    }
    // The value used in vehicle.yaml must close the network.
    assert!(!rows[0].contains("none"), "the yaml injector Δp no longer closes the L1 network");
    let text = format!(
        "{{\n \"note\": \"Injector pressure drop over the NASA SP-125 rule-of-thumb range 15-20 % (C75, review 8). Preburner mixture ratios, efficiencies and pump inlet pressures are the unverified placeholders, so the preburner pressures are mechanics, not predictions.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_injector_dp.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_injector_dp.json out of date");
}
