//! C75 — Fuel-rich gas temperature uncertainty propagated to the design point
//! (supervisor ruling 10 K-1, K-3; report-only).
//! Pass: with the fuel-rich preburner gas temperature scaled by the measured
//! deviation from equilibrium of the Astrium LOX/CH4 fuel-rich gas generator
//! (Soller et al., EUCASS 2013, Fig. 8 p.6, read off the figure: thermocouple
//! readings 0.942-0.995 and 0.811-0.825 T_ref against the equilibrium line at
//! 1.071 T_ref, i.e. 7-24 % below equilibrium, error bars about +-0.02-0.03
//! T_ref), the design point at the adopted design temperature and the lowest
//! closable design temperature (fold) are computed for factors 1, 0.93 and
//! 0.76 and written to data/reports/fuel_rich_uncertainty.json, which must be
//! current. Ruling 11 L-1: the cooler gas is an adiabatic, energy-conserving
//! mixture of equilibrium products and unreacted propellant
//! (tools/fuel_rich_partial.py), with its own cp, gamma and molecular weight.

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve, with_fpb_tables, FpbTables, L1Params};
use starship_core::raptor::l1_tables::{FPB_CP, FPB_GAMMA, FPB_T};

fn val(doc: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(doc, |x, k| &x[k]);
    n["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
}

#[test]
fn c75_fuel_rich_uncertainty() {
    let doc: Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    let l = |k: &str| val(&doc, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    let b = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(&doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(&doc, "raptor.family.film_fraction_2019"),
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
    let (to, tf) = (l("turbine_inlet_temperature_opb"), l("turbine_inlet_temperature_fpb"));
    // Ruling 11 L-1: partially reacted gas (equilibrium products + unreacted
    // propellant, adiabatic, energy-conserving) from tools/fuel_rich_partial.py.
    let partial: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/fuel_rich_partial_tables.json")).unwrap()).unwrap();
    let table = |factor: f64| -> FpbTables {
        if factor == 1.0 {
            return [FPB_T, FPB_CP, FPB_GAMMA];
        }
        let tb = &partial["tables"][format!("{factor}")];
        let mut out = [[[0.0; 8]; 12]; 3];
        for (k, key) in ["T", "cp", "gamma"].iter().enumerate() {
            for i in 0..12 {
                for j in 0..8 {
                    out[k][i][j] = tb[key][i][j].as_f64().unwrap();
                }
            }
        }
        out
    };
    let mut rows = Vec::new();
    for factor in [1.0, 0.93, 0.76] {
        let tables = table(factor);
        let top = tables[0][11].iter().cloned().fold(0.0, f64::max);
        let row = with_fpb_tables(&tables, || {
            let at_design = match design_turbines(&b, P0, to, tf) {
                Ok(d) => {
                    let mut q = b.clone();
                    q.opb_mixture_ratio = d.opb_mixture_ratio;
                    q.fpb_mixture_ratio = d.fpb_mixture_ratio;
                    let s = solve(&q, P0).unwrap();
                    format!("\"fpb_of\": {:.4}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"loop_gain\": {:.4}", d.fpb_mixture_ratio, s.p_opb / 1e5, s.p_fpb / 1e5, s.loop_gain)
                }
                Err(e) => format!("\"design_point\": \"{}\"", format!("{e:?}").replace('"', "'")),
            };
            // Lowest closable design temperature: 2 K scan from 900 K up to
            // the scaled table top, then bisection to 0.01 K.
            let closes = |t: f64| design_turbines(&b, P0, to, t).is_ok();
            let first = (0..).map(|i| 900.0 + 2.0 * i as f64).take_while(|&t| t <= top).find(|&t| closes(t));
            let fold = first.map(|f| {
                let (mut lo, mut hi) = (f - 2.0, f);
                while hi - lo > 0.005 {
                    let m = 0.5 * (lo + hi);
                    if closes(m) {
                        hi = m
                    } else {
                        lo = m
                    }
                }
                hi
            });
            format!(
                "  {{\"fpb_temperature_factor\": {factor}, \"at_design_temperature_{tf:.2}_K\": {{{at_design}}}, \"lowest_closable_design_K\": {}}}",
                fold.map(|x| format!("{x:.2}")).unwrap_or_else(|| "null".into())
            )
        });
        println!("C75: {row}");
        rows.push(row);
    }
    let text = format!(
        "{{\n \"note\": \"Supervisor ruling 10 K-1/K-3, report-only. Fuel-rich preburner gas: factor 1 = gri30 gas-phase equilibrium; factors 0.93 / 0.76 = adiabatic frozen mixture of equilibrium products and unreacted propellant whose temperature is factor x equilibrium (supervisor ruling 11 L-1, data/reports/fuel_rich_partial_tables.json; energy and mass conserved, cp / gamma / MW from the mixture). Factors from the Astrium LOX/CH4 fuel-rich gas generator (Soller et al., EUCASS 2013, Fig. 8 p.6, 47-63 bar, O/F 0.27-0.46): thermocouple readings 7-24 % below the equilibrium line (error bars about +-2-3 % of T_ref; thermocouple radiation and conduction losses bias readings low and are not quantified; T_ref and the test O/F are not given). Rows: design point at the adopted fuel-rich design temperature (same actual gas temperature, so the preburner O/F moves) and the lowest closable design temperature (design-point fold); null = no design point within the scaled fuel-rich table.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/fuel_rich_uncertainty.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "fuel_rich_uncertainty.json out of date");
}
