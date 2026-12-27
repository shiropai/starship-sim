//! C134 part 1 — saturation properties of methane and oxygen (spec §16.9;
//! Duet D-114). This part alone does not make C134 pass.
//!
//! Pass (this part only; it does not tick C134):
//! - 實作核對 (implementation check, not an independent validation): the
//!   ancillary equations at CoolProp 8.1.0's normal boiling point
//!   (data/fluid_properties.yaml). CoolProp evaluates the same NIST reference
//!   equations of state, so agreement shows the implementation and the
//!   transcribed coefficients are right. Tolerances are the published
//!   uncertainties of the ancillary equations (data file `uncertainty`),
//!   which are larger than the numerical error (shown separately).
//! - Independent: measured methane vapor pressures of Armstrong, Brickwedde
//!   and Scott (NBS 1955), within the ±0.3 % that Setzmann & Wagner give for
//!   their Group 2 data, to which they assign this set.
//! - Latent heat from Clapeyron with the real volume change; the ideal-gas
//!   approximation is the counterexample.
//! - Analytic dp_s/dT against a refined central difference (second order).

use starship_core::check::InputError;
use starship_core::thermo::saturation::{Ancillary, DensityForm, Term};

type Y = serde_yaml::Value;

fn yaml(rel: &str) -> Y {
    let p = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn data() -> Y {
    yaml("data/reference/c134/saturation/ancillary.yaml")
}

fn exponent(v: &Y) -> f64 {
    match v.as_sequence() {
        Some(f) => f[0].as_f64().unwrap() / f[1].as_f64().unwrap(),
        None => v.as_f64().unwrap(),
    }
}

fn terms(eq: &Y) -> Vec<Term> {
    let n = eq["n"].as_sequence().unwrap();
    let e = eq["e"].as_sequence().unwrap();
    assert_eq!(n.len(), e.len());
    n.iter().zip(e).map(|(n, e)| Term { n: n.as_f64().unwrap(), e: exponent(e) }).collect()
}

fn rhoc(eq: &Y, molar: f64) -> f64 {
    eq["rhoc_kg_m3"].as_f64().unwrap_or_else(|| eq["rhoc_mol_dm3"].as_f64().unwrap() * molar)
}

fn form(eq: &Y) -> DensityForm {
    match eq["form"].as_str().unwrap() {
        "log" => DensityForm::Log,
        "one_plus" => DensityForm::OnePlus,
        f => panic!("form {f}"),
    }
}

fn fluid(name: &str) -> (Ancillary, Y) {
    let d = data();
    let f = d["fluids"][name].clone();
    let molar = f["molar_mass_g_mol"]["value"].as_f64().unwrap();
    let vp = &f["vapor_pressure"];
    let (l, v) = (&f["liquid_density"], &f["vapor_density"]);
    for eq in [vp, l, v] {
        assert!(eq["page_pdf"].as_u64().is_some() && eq["quote"].as_str().is_some());
        assert_eq!(eq["tc_k"].as_f64(), vp["tc_k"].as_f64());
        // Every coefficient appears in its quote.
        for n in eq["n"].as_sequence().unwrap() {
            let s = format!("{}", n.as_f64().unwrap().abs());
            assert!(eq["quote"].as_str().unwrap().contains(&s.trim_end_matches('0').to_string()) || eq["quote"].as_str().unwrap().contains(&s), "{name}: {s}");
        }
    }
    assert!((rhoc(l, molar) - rhoc(v, molar)).abs() < 1e-12);
    let a = Ancillary::try_new(
        vp["tc_k"].as_f64().unwrap(),
        vp["pc_pa"].as_f64().unwrap(),
        rhoc(l, molar),
        f["triple_point"]["temperature_k"].as_f64().unwrap(),
        terms(vp),
        (form(l), terms(l)),
        (form(v), terms(v)),
    )
    .unwrap();
    (a, f)
}

fn coolprop(name: &str, key: &str) -> f64 {
    yaml("data/fluid_properties.yaml")[name][key]["value"].as_f64().unwrap()
}

/// Relative pressure tolerance from methane's normal-boiling-point
/// uncertainty (±0.0025 K, Setzmann & Wagner eq. 2.2, to which eq. 3.2 is
/// constrained): δp/p = δT · d ln p_s/dT at T_b.
fn nbp_pressure_tolerance(a: &Ancillary, tb: f64, dt: f64) -> f64 {
    dt * a.try_dpdt(tb).unwrap() / a.try_pressure(tb).unwrap()
}

#[test]
fn c134_implementation_check_against_coolprop() {
    let (ch4, fc) = fluid("methane");
    let (o2, fo) = fluid("oxygen");
    let tol_p = nbp_pressure_tolerance(&ch4, 111.668, fc["uncertainty"]["normal_boiling_point"]["plus_minus_k"].as_f64().unwrap());
    let cases = [
        ("methane", &ch4, tol_p, fc["uncertainty"]["liquid_density_band"]["relative"].as_f64().unwrap(), fc["uncertainty"]["vapor_density_vs_eos"]["relative"].as_f64().unwrap()),
        // Oxygen: no stated uncertainty for eq. 7 (【找不到】), so the methane
        // NBP pressure tolerance is used and labelled as such.
        ("oxygen", &o2, tol_p, fo["uncertainty"]["liquid_density_band"]["relative"].as_f64().unwrap(), fo["uncertainty"]["vapor_density_band"]["relative"].as_f64().unwrap()),
    ];
    for (name, a, tp, tl, tv) in cases {
        let tb = coolprop(name, "normal_boiling_point");
        let ep = a.try_pressure(tb).unwrap() / 101_325.0 - 1.0;
        let el = a.try_liquid_density(tb).unwrap() / coolprop(name, "liquid_density") - 1.0;
        let ev = a.try_vapor_density(tb).unwrap() / coolprop(name, "vapor_density") - 1.0;
        let lat = a.try_latent_heat(tb).unwrap();
        let el2 = lat / coolprop(name, "latent_heat") - 1.0;
        // Latent-heat tolerance 【推導】: first-order propagation through
        // L = T Δv dp/dT of the density tolerances (weighted by v''/Δv and
        // v'/Δv) and twice the pressure tolerance for dp/dT.
        let (vl, vv) = (1.0 / a.try_liquid_density(tb).unwrap(), 1.0 / a.try_vapor_density(tb).unwrap());
        let tlat = tv * vv / (vv - vl) + tl * vl / (vv - vl) + 2.0 * tp;
        println!("C134 實作核對 {name} at T_b {tb:.5} K: p_s {ep:+.2e} (tol {tp:.1e}), ρ' {el:+.2e} (tol {tl:.0e}), ρ'' {ev:+.2e} (tol {tv:.0e}), L {el2:+.2e} (tol {tlat:.1e}) = {lat:.1} J/kg");
        assert!(ep.abs() < tp && el.abs() < tl && ev.abs() < tv && el2.abs() < tlat, "{name}");
    }
}

#[test]
fn c134_ideal_gas_latent_heat_is_the_counterexample() {
    for (name, r_specific) in [("methane", 8.314462618e3 / 16.0428), ("oxygen", 8.314462618e3 / 31.9988)] {
        let (a, _) = fluid(name);
        let tb = coolprop(name, "normal_boiling_point");
        let real = a.try_latent_heat(tb).unwrap();
        // Ideal gas, liquid volume neglected: L = T (R T / p) dp/dT
        // (R_u = 8.314462618 J/(mol K), CODATA, as in data/fluid_properties.yaml).
        let ideal = tb * (r_specific * tb / a.try_pressure(tb).unwrap()) * a.try_dpdt(tb).unwrap();
        let reference = coolprop(name, "latent_heat");
        let (er, ei) = ((real / reference - 1.0).abs(), (ideal / reference - 1.0).abs());
        println!("C134 {name}: Clapeyron with real Δv {er:.2e}, ideal-gas form {ei:.2e} from CoolProp's latent heat");
        assert!(ei > 10.0 * er && ei > 0.01, "the ideal-gas form must be clearly worse");
    }
}

#[test]
fn c134_measured_methane_vapor_pressure() {
    let (ch4, f) = fluid("methane");
    let d = data();
    let group2 = f["uncertainty"]["vapor_pressure_group2"]["relative"].as_f64().unwrap();
    let mmhg = 101_325.0 / 760.0;
    for pt in d["measured"]["methane"]["points"].as_sequence().unwrap() {
        let t = pt["temperature_k"].as_f64().unwrap();
        let p = pt["pressure_mmhg"].as_f64().map(|x| x * mmhg).unwrap_or_else(|| pt["pressure_atm"].as_f64().unwrap() * 101_325.0);
        let dt = pt["temperature_uncertainty_k"].as_f64().unwrap();
        let id = pt["id"].as_str().unwrap();
        if id == "triple_point" {
            // The measured triple point (90.660 K on the scale of its time) is
            // below Setzmann & Wagner's 90.6941 K (ITS-90), so compare the
            // triple-point pressures: eq. (3.2) at its own triple point
            // against the measured one, allowed the Group 2 band plus the
            // stated ±0.10 mm.
            let rel = ch4.try_pressure(ch4.t_min).unwrap() / p - 1.0;
            let allowed = group2 + pt["pressure_uncertainty_mmhg"].as_f64().unwrap() * mmhg / p;
            println!("C134 measured triple point: {p:.1} Pa at {t} K; eq. (3.2) at {} K is {rel:+.4} relative (allowed {allowed:.4}); temperature difference {:+.4} K (scale not converted)", ch4.t_min, ch4.t_min - t);
            assert!(rel.abs() < allowed);
            continue;
        }
        let rel = ch4.try_pressure(t).unwrap() / p - 1.0;
        let t_eq = ch4.try_temperature(p).unwrap();
        // Allowed: Group 2 band plus the measurement's temperature uncertainty
        // in pressure terms; the 1937-1955 temperature scale is not converted.
        let allowed = group2 + dt * ch4.try_dpdt(t).unwrap() / ch4.try_pressure(t).unwrap();
        println!("C134 measured {id}: T {t} K, p {p:.1} Pa: eq. (3.2) {rel:+.4} relative, T_eq(p) − T = {:+.4} K (allowed {allowed:.4})", t_eq - t);
        assert!(rel.abs() < allowed);
    }
}

#[test]
fn c134_triple_points_and_inverse() {
    let (ch4, f) = fluid("methane");
    let pt = f["triple_point"]["pressure_pa"].as_f64().unwrap();
    let r = ch4.try_pressure(90.6941).unwrap() / pt - 1.0;
    // Eq. (3.2) is constrained through the triple point: ±0.02e2 Pa of 11696.
    println!("C134 methane triple point: eq. (3.2) {r:+.2e} relative to 11696 Pa");
    assert!(r.abs() < 2.0 / 11_696.0);
    let (o2, fo) = fluid("oxygen");
    let ro = o2.try_pressure(54.361).unwrap() / fo["triple_point"]["pressure_pa"].as_f64().unwrap() - 1.0;
    println!("C134 oxygen triple point: eq. (7) {ro:+.2e} relative to 146.33 Pa (report only)");
    for a in [&ch4, &o2] {
        for t in [a.t_min + 0.5, 0.5 * (a.t_min + a.tc), a.tc - 1.0] {
            let p = a.try_pressure(t).unwrap();
            assert!((a.try_temperature(p).unwrap() - t).abs() < 1e-9);
            // Liquid denser than vapor below T_c.
            assert!(a.try_liquid_density(t).unwrap() > a.try_vapor_density(t).unwrap());
        }
    }
}

#[test]
fn c134_dpdt_is_the_derivative() {
    for name in ["methane", "oxygen"] {
        let (a, _) = fluid(name);
        let t = 0.5 * (a.t_min + a.tc);
        let exact = a.try_dpdt(t).unwrap();
        let errs: Vec<f64> = [1e-1, 5e-2, 2.5e-2].iter().map(|&h| ((a.try_pressure(t + h).unwrap() - a.try_pressure(t - h).unwrap()) / (2.0 * h) / exact - 1.0).abs()).collect();
        let order = (errs[0] / errs[1]).log2();
        println!("C134 {name}: central-difference error {errs:?}, order {order:.2}");
        assert!(errs[2] < 1e-5 && (order - 2.0).abs() < 0.2);
    }
}

#[test]
fn c134_illegal_inputs() {
    let (a, _) = fluid("methane");
    assert!(matches!(a.try_pressure(80.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(a.try_pressure(190.564), Err(InputError::OutOfDomain(_))));
    assert!(matches!(a.try_latent_heat(f64::NAN), Err(InputError::NotFinite(_))));
    assert!(matches!(a.try_temperature(5.0e6), Err(InputError::OutOfDomain(_))));
    assert!(matches!(a.try_temperature(100.0), Err(InputError::OutOfDomain(_))));
    let t = vec![Term { n: 1.0, e: 1.0 }];
    assert!(matches!(Ancillary::try_new(100.0, 1e6, 100.0, 120.0, t.clone(), (DensityForm::Log, t.clone()), (DensityForm::Log, t.clone())), Err(InputError::OutOfDomain(_))));
    assert!(matches!(Ancillary::try_new(100.0, 1e6, 100.0, 50.0, vec![], (DensityForm::Log, t.clone()), (DensityForm::Log, t.clone())), Err(InputError::OutOfDomain(_))));
    assert!(matches!(Ancillary::try_new(100.0, 1e6, 100.0, 50.0, vec![Term { n: 1.0, e: 0.0 }], (DensityForm::Log, t.clone()), (DensityForm::Log, t)), Err(InputError::OutOfDomain(_))));
}
