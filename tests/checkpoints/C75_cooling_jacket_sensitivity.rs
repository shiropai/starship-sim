//! C75 — Cooling-jacket pressure-drop sensitivity (supervisor ruling 8 item 3).
//! Pass: for jacket ΔP/Pc = 0.52, 0.75 and 0.977 (NASA CR 19810014653 Table IX,
//! 2669 kN methane cooling at 4000 psia, midway, and 5000 psia) the fuel-rich
//! design temperature is re-derived with the ruling 4/7/8 rule (lowest value,
//! bisection to 0.01 K, at which the rated nominal envelope and the 109 %
//! full-power-level point all balance on the low-pressure branch, ox-rich
//! 932 K), and the design-point preburner pressures and the full-power-level
//! turbine temperatures are reported in data/reports/sensitivity_cooling_jacket.json,
//! which must be current. Report-only: the uncertainty of the adopted 0.977 is
//! not quantified (two opposite biases, see vehicle.yaml k_cooling_jacket).

use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve, L1Params};
use starship_core::raptor::selftest::{generate, run_design, Campaign, Sweep};

fn doc() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(d: &Value, path: &str) -> f64 {
    let n = path.split('.').fold(d, |x, k| &x[k]);
    n["value"].as_f64().or(n["placeholder"].as_f64()).unwrap_or_else(|| panic!("{path}"))
}

#[test]
fn c75_cooling_jacket_sensitivity() {
    let d = doc();
    let l = |k: &str| val(&d, &format!("raptor.raptor3.l1.{k}"));
    let r = l("throat_radius");
    let base = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: l("nozzle_area_ratio"),
        chamber_pressure: l("chamber_pressure_100"),
        mixture_ratio: val(&d, "raptor.family.mixture_ratio"),
        cstar_efficiency: l("cstar_efficiency"),
        cf_efficiency: l("cf_efficiency"),
        film_fraction: val(&d, "raptor.family.film_fraction_2019"),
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
    let s = |k: &str| val(&d, &format!("raptor.raptor3.selftest.{k}"));
    let camp = Campaign {
        throttle_min: val(&d, "raptor.raptor3.l0.throttle_min"),
        throttle_steps: s("throttle_steps") as usize,
        p_amb_sea_level: P0,
        back_pressure_steps: s("back_pressure_steps") as usize,
        of_min: s("of_min"),
        of_max: s("of_max"),
        of_steps: s("of_steps") as usize,
        ramp_steps: s("ramp_steps") as usize,
        full_power_level: s("full_power_level"),
    };
    let t_opb = l("turbine_inlet_temperature_opb");
    let mut rows = Vec::new();
    for k in [0.52, 0.75, 0.977] {
        let mut b = base.clone();
        b.k_cooling_jacket = k;
        let nominal: Vec<_> = generate(&camp, b.mixture_ratio).into_iter().filter(|c| c.sweep != Sweep::MixtureRatio).collect();
        let ok = |t: f64| design_turbines(&b, P0, t_opb, t).ok().and_then(|dd| run_design(&b, &dd, &nominal).ok()).is_some_and(|r| r.iter().all(|x| x.loop_gain < 1.0));
        // First closing value on a 2 K grid from 1000 K, then bisection to 0.01 K.
        let first = (0..=150).map(|i| 1000.0 + 2.0 * i as f64).find(|&t| ok(t)).expect("no design temperature up to 1300 K");
        let (mut lo, mut hi) = (first - 2.0, first);
        while hi - lo > 0.005 {
            let m = 0.5 * (lo + hi);
            if ok(m) {
                hi = m
            } else {
                lo = m
            }
        }
        let t = (hi * 100.0).ceil() / 100.0;
        let dd = design_turbines(&b, P0, t_opb, t).unwrap();
        let mut q = b.clone();
        q.opb_mixture_ratio = dd.opb_mixture_ratio;
        q.fpb_mixture_ratio = dd.fpb_mixture_ratio;
        let s0 = solve(&q, P0).unwrap();
        let fpl = run_design(&b, &dd, &nominal).unwrap().into_iter().find(|x| x.case.sweep == Sweep::FullPowerLevel).unwrap();
        println!("C75: jacket dP/Pc {k}: design fuel-rich {t:.2} K, preburners {:.1} / {:.1} bar; full power level {:.1} / {:.1} K", s0.p_opb / 1e5, s0.p_fpb / 1e5, fpl.t_opb, fpl.t_fpb);
        rows.push(format!(
            "  {{\"k_cooling_jacket\": {k}, \"design_fuel_rich_K\": {t:.2}, \"above_analog_K\": {:.2}, \"p_opb_bar\": {:.1}, \"p_fpb_bar\": {:.1}, \"opb_of\": {:.3}, \"fpb_of\": {:.4}, \"full_power_level_ox_rich_K\": {:.1}, \"full_power_level_fuel_rich_K\": {:.1}}}",
            t - 1028.15,
            s0.p_opb / 1e5,
            s0.p_fpb / 1e5,
            dd.opb_mixture_ratio,
            dd.fpb_mixture_ratio,
            fpl.t_opb,
            fpl.t_fpb
        ));
    }
    let text = format!(
        "{{\n \"note\": \"Supervisor ruling 8 item 3: report-only sensitivity of the cooling-jacket pressure drop (dP/Pc). 0.52 and 0.977 are NASA CR 19810014653 Table IX (2669 kN, methane cooling, coolant fraction 1.0) at 4000 and 5000 psia; 0.75 lies between. Fuel-rich design temperature by the ruling 4/7/8 rule (lowest value with the rated nominal envelope and the 109 % full-power-level point balanced on the low-pressure branch; ox-rich 932 K); analog 1028.15 K (SSME). The adopted value is 0.977; its uncertainty is not quantified.\",\n \"cases\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/sensitivity_cooling_jacket.json");
    if std::env::var("UPDATE_SENSITIVITY").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "sensitivity_cooling_jacket.json out of date");
}
