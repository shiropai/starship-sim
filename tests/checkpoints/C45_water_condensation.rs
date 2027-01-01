//! C45, C75 — REPORT ONLY (ruling 141, section 3): what changes in the steady engine
//! when the water that condenses in the oxygen-rich preburner and its turbine is counted.
//! The steady model keeps its tables, which hold gas only, until the supervisor decides.
//!
//! Method: the turbines are those of the steady model (at the design point nothing
//! condenses; it lies 0.02 K from the edge of what can be solved, ruling 7, so it is not
//! solved again). The throttle points are solved again with other oxygen-rich tables
//! (tools/c45_water_tables.py): gas only on the new axes, liquid that
//! does nothing in the turbine, and gas and liquid in equilibrium all through it.
//! Pass: every point balances; gas only on the new axes gives the steady model's answer
//! within 1 K and 0.5 %; where nothing condenses on the way the other two give the same
//! as gas only; up to 60 % throttle, where water condenses, the turbine runs between the
//! two pressure ratios of the fit; the committed report is current. No limit on the differences themselves.
//! The mark for water (`L1Solution::below_dew_point`) must agree, at every 1 % of
//! throttle, with dew points from other software (CoolProp, with Cantera's gas): on
//! where the gas is colder, off where it is warmer, for the preburner and the outlet of
//! the LOX turbine; the fuel-rich side never condenses. The report lists up to which
//! throttle each is on.
//! Counterexample: a table with the temperature 30 K higher is seen.

use serde_json::Value as Json;
use serde_yaml::Value;
use starship_core::env::us1976::P0;
use starship_core::raptor::l1::{design_turbines, solve_off_design, with_opb_tables, L1Params, L1Solution, OpbTables, TurbineDesign};
use starship_core::raptor::dew::WATER_CONDENSES;
use starship_core::raptor::l1_tables as t;
use starship_core::raptor::stability::{shaft_stability, ShaftStability};

const THROTTLES: [f64; 8] = [0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.80, 1.00];
const MODELS: [&str; 3] = ["gas_only", "liquid_passes", "equilibrium"];
const REPORT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c45_water_comparison.json");

fn vehicle() -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    path.split('.').fold(doc, |v, k| &v[k])["value"].as_f64().unwrap_or_else(|| panic!("{path} has no value"))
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

fn numbers<const N: usize>(v: &Json) -> [f64; N] {
    let x: Vec<f64> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    x.try_into().expect("another count of numbers")
}
fn grid(v: &Json) -> [[f64; 12]; 25] {
    let x: Vec<[f64; 12]> = v.as_array().unwrap().iter().map(numbers).collect();
    x.try_into().expect("another count of rows")
}

struct File(Json);
impl File {
    fn load() -> Self {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/combustion/c45_water_tables.json")).unwrap();
        File(serde_json::from_str(&text).unwrap())
    }
    fn tables(&self, model: &str) -> OpbTables {
        let t = &self.0["tables"][model];
        OpbTables { of: numbers(&self.0["mixture_ratio"]), p_bar: numbers(&self.0["p_bar"]), values: [grid(&t[0]), grid(&t[1]), grid(&t[2])] }
    }
    /// Linear in both directions.
    fn at(&self, key: &str, of: f64, p_bar: f64) -> f64 {
        let (x, y, z): ([f64; 25], [f64; 12], _) = (numbers(&self.0["mixture_ratio"]), numbers(&self.0["p_bar"]), grid(&self.0[key]));
        let cell = |a: &[f64], v: f64| {
            let i = a.windows(2).position(|w| v >= w[0] && v <= w[1]).expect("outside the table");
            (i, (v - a[i]) / (a[i + 1] - a[i]))
        };
        let ((i, u), (j, w)) = (cell(&x, of), cell(&y, p_bar));
        (1.0 - u) * ((1.0 - w) * z[i][j] + w * z[i][j + 1]) + u * ((1.0 - w) * z[i + 1][j] + w * z[i + 1][j + 1])
    }
}

struct Point {
    throttle: f64,
    ro: f64,
    rf: f64,
    s: L1Solution,
    st: ShaftStability,
}

/// The throttle points of the engine `d`, with whatever tables are in force.
fn sweep(b: &L1Params, d: &TurbineDesign) -> Vec<Point> {
    let point = |&throttle: &f64| {
        let mut p = b.clone();
        p.chamber_pressure = throttle * b.chamber_pressure;
        let (s, ro, rf) = solve_off_design(&p, P0, d).unwrap_or_else(|e| panic!("throttle {throttle}: {e:?}"));
        (p.opb_mixture_ratio, p.fpb_mixture_ratio) = (ro, rf);
        let st = shaft_stability(&p, P0, &s).unwrap();
        assert!(st.equilibrium_residual < 1e-6, "throttle {throttle}: {st:?}");
        Point { throttle, ro, rf, s, st }
    };
    THROTTLES.iter().map(point).collect()
}

/// Highest throttle [%] with water below its dew point in the preburner and at the
/// outlet of the LOX turbine, by the mark of the steady model, checked against the file.
fn highest_wet(b: &L1Params, d: &TurbineDesign, file: &File) -> [u32; 2] {
    let mut highest = [0; 2];
    for percent in 40..=100 {
        let mut p = b.clone();
        p.chamber_pressure = f64::from(percent) / 100.0 * b.chamber_pressure;
        let (s, ro, _) = solve_off_design(&p, P0, d).unwrap();
        let g = gas(ro, s.p_opb);
        let t_out = s.t_opb * (1.0 - b.eta_turbine_ox * (1.0 - s.pr_turbine_ox.powf(-(g - 1.0) / g)));
        for (i, (t, p)) in [(s.t_opb, s.p_opb), (t_out, s.p_turbine_exit)].into_iter().enumerate() {
            let margin = t - file.at("dew_point_K", ro, p / 1e5);
            // 1 K: reading between the nodes of the file
            assert!(margin.abs() < 1.0 || s.below_dew_point[i] == (margin < 0.0), "{percent} %, place {i}: {margin:.2} K above the dew point, mark {}", s.below_dew_point[i]);
            if s.below_dew_point[i] {
                highest[i] = percent;
            }
        }
        assert_eq!(s.below_dew_point[2..], [false; 2], "{percent} %: fuel-rich side");
    }
    highest
}

/// γ of the steady tables, linear between the nodes (it changes by 0.03 in all).
fn gas(of: f64, p: f64) -> f64 {
    let j = t::PB_P_BAR.iter().rposition(|x| *x <= p / 1e5).unwrap();
    let i = t::OPB_OF.iter().rposition(|x| *x <= of).unwrap();
    let u = (of - t::OPB_OF[i]) / (t::OPB_OF[i + 1] - t::OPB_OF[i]);
    (1.0 - u) * t::OPB_GAMMA[i][j] + u * t::OPB_GAMMA[i + 1][j]
}

fn verdict(s: &ShaftStability) -> &'static str {
    match (s.stable_any_inertia, s.unstable_any_inertia) {
        (true, false) => "stable",
        (false, true) => "unstable",
        _ => "depends on the inertias",
    }
}

fn row(model: &str, p: &Point, temperature: f64, liquid: f64) -> String {
    let a = p.st.a;
    format!(
        "  {{\"model\": \"{model}\", \"throttle\": {:.2}, \"opb_mixture_ratio\": {:.2}, \"opb_p_bar\": {:.1}, \"opb_T_K\": {temperature:.1}, \"opb_liquid_water\": {liquid:.4}, \"opb_turbine_pressure_ratio\": {:.3}, \"fpb_mixture_ratio\": {:.4}, \"fpb_p_bar\": {:.1}, \"fpb_T_K\": {:.1}, \"loop_gain\": {:.4}, \"a\": [[{:.3}, {:.3}], [{:.3}, {:.3}]], \"max_real_part\": [{:.3}, {:.3}, {:.3}], \"verdict\": \"{}\", \"thrust_kN\": {:.2}, \"mdot_kg_s\": {:.3}}}",
        p.throttle, p.ro, p.s.p_opb / 1e5, p.s.pr_turbine_ox, p.rf, p.s.p_fpb / 1e5, p.s.t_fpb, p.s.loop_gain,
        a[0][0], a[0][1], a[1][0], a[1][1], p.st.max_real_part[0], p.st.max_real_part[1], p.st.max_real_part[2], verdict(&p.st), p.s.thrust / 1e3, p.s.mdot_total,
    )
}

#[test]
fn c45_water_condensation_report() {
    let (doc, file) = (vehicle(), File::load());
    let b = base(&doc);
    let (t_opb, t_fpb) = (val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_opb"), val(&doc, "raptor.raptor3.l1.turbine_inlet_temperature_fpb"));
    let d = design_turbines(&b, P0, t_opb, t_fpb).expect("design point");
    let now = sweep(&b, &d);
    let new: Vec<Vec<Point>> = MODELS.iter().map(|m| with_opb_tables(file.tables(m), || sweep(&b, &d))).collect();

    let close = |x: f64, y: f64, tol: f64| (x / y - 1.0).abs() < tol;
    let same = |x: &Point, y: &Point| (x.s.t_opb - y.s.t_opb).abs() < 1.0 && close(x.s.p_opb, y.s.p_opb, 5e-3) && close(x.ro, y.ro, 5e-3) && close(x.s.loop_gain, y.s.loop_gain, 5e-3);
    for (x, y) in now.iter().zip(&new[0]) {
        println!("C45 {:.2}: steady tables {:.2} K, {:.2} bar, O/F {:.3}, gain {:.4}; gas only on the new axes {:.2} K, {:.2} bar, O/F {:.3}, gain {:.4}", x.throttle, x.s.t_opb, x.s.p_opb / 1e5, x.ro, x.s.loop_gain, y.s.t_opb, y.s.p_opb / 1e5, y.ro, y.s.loop_gain);
        assert!(same(x, y), "gas only on the new axes differs at {}", x.throttle);
    }
    // at full throttle nothing condenses: the three must agree
    for m in &new[1..] {
        assert!(same(&new[0][7], &m[7]) && close(new[0][7].s.p_opb, m[7].s.p_opb, 1e-6));
    }
    let fit: [f64; 2] = numbers(&file.0["pressure_ratios_of_the_fit"]);
    for p in new[2].iter().filter(|p| p.throttle <= 0.60) {
        assert!(p.s.pr_turbine_ox > fit[0] && p.s.pr_turbine_ox < fit[1], "{} outside the fit", p.s.pr_turbine_ox);
    }
    let mut warm = file.tables("gas_only");
    warm.values[0].iter_mut().flatten().for_each(|t| *t += 30.0);
    let warm = with_opb_tables(warm, || sweep(&b, &d));
    assert!(now.iter().zip(&warm).any(|(x, y)| !same(x, y)), "a warmer table is not seen");

    let mut rows: Vec<String> = now.iter().map(|p| row("now", p, p.s.t_opb, 0.0)).collect();
    for (m, points) in MODELS.iter().zip(&new) {
        for p in points {
            let at = |key: &str| if *m == "gas_only" { f64::from(u8::from(key == "temperature_ratio")) } else { file.at(key, p.ro, p.s.p_opb / 1e5) };
            rows.push(row(m, p, p.s.t_opb * at("temperature_ratio"), at("liquid_water_mass_fraction")));
        }
    }
    rows.iter().for_each(|r| println!("{r}"));
    // thrust and flow do not depend on the preburners' gas
    for m in &new {
        for (x, y) in now.iter().zip(m) {
            assert_eq!((x.s.thrust, x.s.mdot_total), (y.s.thrust, y.s.mdot_total));
        }
    }
    let [inlet, outlet] = highest_wet(&b, &d, &file);
    println!("C45: water condenses up to {inlet} % in the preburner, up to {outlet} % at the outlet of the turbine: {WATER_CONDENSES}");
    assert!(outlet >= inlet && inlet >= 50, "at 40 to 50 % the preburner is below the dew point (ruling 141)");
    let text = format!(
        "{{\n \"note\": \"REPORT ONLY (ruling 141, section 3): the steady engine at sea level with the water that condenses in the oxygen-rich preburner counted. now = the steady model (gas only). gas_only = the same on the axes of the new tables. liquid_passes = gas and liquid in equilibrium at the inlet, drops do nothing in the turbine. equilibrium = also in equilibrium all through the turbine. Verdict of the two shafts for every pair of inertias (C75). Simulated, ideal gas.\",\n \"provenance\": {{\"kind\": \"generated\", \"generator\": \"tests/checkpoints/C45_water_condensation.rs\"}},\n \"water_condenses\": {{\"preburner_up_to_throttle_percent\": {inlet}, \"turbine_outlet_up_to_throttle_percent\": {outlet}, \"mark\": \"{WATER_CONDENSES}\"}},\n \"points\": [\n{}\n ]\n}}\n",
        rows.join(",\n")
    );
    if std::env::var("UPDATE_C45_WATER").is_ok() {
        std::fs::write(REPORT, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(REPORT).unwrap_or_default(), text, "c45_water_comparison.json out of date");
}
