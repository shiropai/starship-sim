//! C113 part 5 — illegal inputs to the engine, panel, gravity and height
//! functions (ruling 124, §2). The inventory of every public function is in
//! C113_inventory.rs.
//!
//! Pass (fixed before running):
//!  1. Every numeric argument in turn is NaN, ±∞, 0, −1, ±10³⁰⁰. NaN and ±∞
//!     must be refused (Err or None); 0 where the argument must be > 0; −1 and
//!     −10³⁰⁰ where it must be ≥ 0; everything else must be refused or give
//!     finite numbers. Never a panic.
//!  2. The five calls of ruling 124 §2 are refused.
//!  3. `thrust_chamber`, `calibrate_chamber_pressure` and
//!     `thrust_log_sensitivity` do not use the pump and turbine numbers, nor
//!     the calibration its starting chamber pressure: NaN there changes no bit
//!     of the result. Every number they do use is scanned as in 1.
//!
//! All numbers below are test inputs, not physical claims.

use nalgebra::Vector3;
use starship_core::aero::newtonian::{self, Panel};
use starship_core::aero::rarefied::{self, Bridge};
use starship_core::aero::rarefied_moment::{try_bridged, try_limit_loads, try_sine_squared_weight};
use starship_core::aero::table::CoeffTable;
use starship_core::env::{earth, gravity, sounding};
use starship_core::mission::programme::{LowSpeed, Programme, ThrottleLaw};
use starship_core::nozzle_flow::separation::try_check_exit_tp1207;
use starship_core::raptor::arclength::{correct, follow, jacobian, lin_solve, tangent};
use starship_core::raptor::calibration::{fit_rvac_area_ratio, fit_rvac_chamber_pressure, rvac_cf_vac, rvac_thrust_vac, thrust_log_sensitivity, Knob};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{balance_equations, calibrate_chamber_pressure, cf_vac_ideal, design_turbines, solution_at, solve, solve_off_design, solve_with_pass_limit, thrust_chamber, L1Params, L1Solution, TurbineDesign};
use starship_core::raptor::nozzle;
use starship_core::raptor::selftest::{run, run_design, Case, Sweep};
use starship_core::raptor::stability::{equilibria_fixed_valves, shaft_stability};
use starship_core::thermo::stagnation::try_tp2914_rho_mu_ratio;
use std::panic::{catch_unwind, AssertUnwindSafe};

const NAN: f64 = f64::NAN;

#[derive(Clone, Copy, PartialEq)]
enum Dom {
    Any,
    NonNeg,
    Pos,
}
use Dom::{Any, NonNeg, Pos};

type Args = Vec<(&'static str, f64, Dom)>;
/// None: refused.
type Call = Box<dyn Fn(&[f64]) -> Option<Vec<f64>>>;

fn classes(dom: Dom) -> Vec<(f64, bool)> {
    let (zero, negative) = (dom == Pos, dom != Any);
    vec![(NAN, true), (f64::INFINITY, true), (f64::NEG_INFINITY, true), (0.0, zero), (-1.0, negative), (-1e300, negative), (1e300, false)]
}

/// Failures of one function; `args` themselves must be accepted.
fn scan(name: &str, args: &Args, call: &Call) -> Vec<String> {
    let base: Vec<f64> = args.iter().map(|a| a.1).collect();
    let good = call(&base);
    let mut bad = Vec::new();
    if !good.is_some_and(|v| !v.is_empty() && v.iter().all(|x| x.is_finite())) {
        bad.push(format!("{name}: the legal call is refused or not finite"));
    }
    for (i, &(arg, _, dom)) in args.iter().enumerate() {
        for (value, must_refuse) in classes(dom) {
            let mut a = base.clone();
            a[i] = value;
            match catch_unwind(AssertUnwindSafe(|| call(&a))) {
                Err(_) => bad.push(format!("{name}({arg} = {value}): panic")),
                Ok(Some(v)) if must_refuse || v.iter().any(|x| !x.is_finite()) => bad.push(format!("{name}({arg} = {value}): accepted, {v:?}")),
                Ok(_) => {}
            }
        }
    }
    bad
}

const PARAMS: [(&str, f64, Dom); 18] = [
    ("throat_area", 0.0385646, Pos),
    ("area_ratio", 34.34, Pos),
    ("chamber_pressure", 35703600.0, Pos),
    ("mixture_ratio", 3.6, Pos),
    ("cstar_efficiency", 0.986, Pos),
    ("cf_efficiency", 0.9644, Pos),
    ("film_fraction", 0.012, NonNeg),
    ("opb_mixture_ratio", 40.0, Pos),
    ("fpb_mixture_ratio", 0.45, Pos),
    ("eta_pump_ox", 0.718, Pos),
    ("eta_pump_fuel", 0.75, Pos),
    ("eta_turbine_ox", 0.746, Pos),
    ("eta_turbine_fuel", 0.811, Pos),
    ("k_main_injector", 0.078, NonNeg),
    ("k_preburner_injector", 0.15, NonNeg),
    ("k_cooling_jacket", 0.977, NonNeg),
    ("pump_inlet_ox", 64702.0, NonNeg),
    ("pump_inlet_fuel", 45512.0, NonNeg),
];

fn params(a: &[f64]) -> L1Params {
    L1Params {
        throat_area: a[0],
        area_ratio: a[1],
        chamber_pressure: a[2],
        mixture_ratio: a[3],
        cstar_efficiency: a[4],
        cf_efficiency: a[5],
        film_fraction: a[6],
        opb_mixture_ratio: a[7],
        fpb_mixture_ratio: a[8],
        eta_pump_ox: a[9],
        eta_pump_fuel: a[10],
        eta_turbine_ox: a[11],
        eta_turbine_fuel: a[12],
        k_main_injector: a[13],
        k_preburner_injector: a[14],
        k_cooling_jacket: a[15],
        pump_inlet_ox: a[16],
        pump_inlet_fuel: a[17],
    }
}

fn legal() -> L1Params {
    params(&PARAMS.map(|p| p.1))
}

/// The engine parameters followed by `more`.
fn engine(more: &[(&'static str, f64, Dom)]) -> Args {
    PARAMS.iter().chain(more).copied().collect()
}

/// How many of `PARAMS`, from the first, the thrust chamber uses.
const CHAMBER: usize = 6;

/// The thrust-chamber parameters followed by `more`.
fn chamber(more: &[(&'static str, f64, Dom)]) -> Args {
    PARAMS[..CHAMBER].iter().chain(more).copied().collect()
}

/// `a` holds the thrust-chamber parameters; the numbers the thrust chamber
/// does not use are NaN.
fn chamber_only(a: &[f64]) -> L1Params {
    params(&[&a[..CHAMBER], &[NAN; PARAMS.len() - CHAMBER]].concat())
}

fn without_pressure(args: Args) -> Args {
    args.into_iter().filter(|a| a.0 != "chamber_pressure").collect()
}

fn numbers(s: &L1Solution) -> Vec<f64> {
    vec![s.mdot_total, s.thrust, s.thrust_vac, s.p_opb, s.p_fpb, s.t_opb, s.t_fpb, s.power_pump_ox, s.power_pump_fuel, s.power_turbine_ox, s.power_turbine_fuel, s.loop_gain]
}

fn turbines(a: &[f64]) -> TurbineDesign {
    TurbineDesign { opb_mixture_ratio: a[0], fpb_mixture_ratio: a[1], cap_ox: a[2], cap_fuel: a[3], design_mixture_ratio: a[4], design_chamber_pressure: a[5] }
}

const T_OPB: f64 = 932.0;
const T_FPB: f64 = 1065.79;

fn design() -> TurbineDesign {
    design_turbines(&legal(), 0.0, T_OPB, T_FPB).unwrap()
}

fn l0() -> L0Table {
    L0Table { throttle: vec![0.4, 0.7, 1.0], thrust_vac: vec![1.0e6, 1.8e6, 2.6e6], mdot: vec![300.0, 520.0, 750.0], exit_area: 1.3 }
}

fn plate(a: &[f64]) -> Panel {
    Panel { centroid: Vector3::new(a[0], a[1], a[2]), normal: Vector3::new(a[3], a[4], a[5]), area: a[6] }
}

const PLATE: [(&str, f64, Dom); 7] = [("cx", 1.0, Any), ("cy", 2.0, Any), ("cz", 3.0, Any), ("nx", -1.0, Any), ("ny", 0.0, Any), ("nz", 0.0, Any), ("area", 2.0, NonNeg)];
const WIND: [(&str, f64, Dom); 3] = [("vx", 1.0, Any), ("vy", 0.0, Any), ("vz", 0.0, Any)];

fn wind(a: &[f64]) -> Vector3<f64> {
    Vector3::new(a[0], a[1], a[2])
}

fn cat(parts: &[&[(&'static str, f64, Dom)]]) -> Args {
    parts.concat()
}

fn flat(v: &Vector3<f64>) -> Vec<f64> {
    v.iter().copied().collect()
}

struct Entry(&'static str, Args, Call);

fn entry(name: &'static str, args: Args, call: impl Fn(&[f64]) -> Option<Vec<f64>> + 'static) -> Entry {
    Entry(name, args, Box::new(call))
}

fn one(x: Option<f64>) -> Option<Vec<f64>> {
    x.map(|x| vec![x])
}

fn nozzle_functions() -> Vec<Entry> {
    let g = ("gamma", 1.14, Pos);
    vec![
        entry("try_area_ratio", vec![("m", 3.0, Pos), g], |a| one(nozzle::try_area_ratio(a[0], a[1]).ok())),
        entry("try_mach_from_area_ratio, supersonic", vec![("eps", 34.0, Pos), g], |a| one(nozzle::try_mach_from_area_ratio(a[0], a[1], true).ok())),
        entry("try_mach_from_area_ratio, subsonic", vec![("eps", 34.0, Pos), g], |a| one(nozzle::try_mach_from_area_ratio(a[0], a[1], false).ok())),
        entry("try_pressure_ratio", vec![("m", 3.0, NonNeg), g], |a| one(nozzle::try_pressure_ratio(a[0], a[1]).ok())),
        entry("try_temperature_ratio", vec![("m", 3.0, NonNeg), g], |a| one(nozzle::try_temperature_ratio(a[0], a[1]).ok())),
        entry("try_thrust_coefficient", vec![("eps", 34.0, Pos), g, ("pc", 3e7, Pos), ("pa", 1e5, NonNeg)], |a| one(nozzle::try_thrust_coefficient(a[0], a[1], a[2], a[3]).ok())),
        entry("chamber_gamma", vec![("of", 3.6, Pos), ("pc_bar", 300.0, Pos)], |a| one(nozzle::chamber_gamma(a[0], a[1]))),
        entry("try_check_exit_tp1207", vec![("p_exit", 5e4, Pos), ("p_ambient", 1e5, Pos), ("exit_mach", 3.0, Pos)], |a| try_check_exit_tp1207(a[0], a[1], a[2]).ok().map(|c| vec![c.exit_over_ambient, c.criterion])),
    ]
}

fn engine_functions() -> Vec<Entry> {
    let amb = ("p_amb", 1e5, NonNeg);
    let back = |s: &L1Solution| (s.p_opb, s.p_fpb);
    let (p_opb, p_fpb) = back(&solve(&legal(), 0.0).unwrap());
    let d = design();
    let design_args: Args = vec![("d.opb", d.opb_mixture_ratio, Pos), ("d.fpb", d.fpb_mixture_ratio, Pos), ("d.cap_ox", d.cap_ox, Pos), ("d.cap_fuel", d.cap_fuel, Pos), ("d.of", d.design_mixture_ratio, Pos), ("d.pc", d.design_chamber_pressure, Pos)];
    let case = |a: &[f64]| [Case { sweep: Sweep::Throttle, throttle: a[0], p_amb: a[1], mixture_ratio: a[2] }];
    let case_args: Args = vec![("throttle", 1.0, Pos), ("p_amb", 1e5, NonNeg), ("of", 3.6, Pos)];
    vec![
        entry("solve", engine(&[amb]), |a| solve(&params(a), a[18]).ok().map(|s| numbers(&s))),
        entry("solve_with_pass_limit", engine(&[amb]), |a| solve_with_pass_limit(&params(a), a[18], 5000).ok().map(|s| numbers(&s))),
        entry("thrust_chamber", chamber(&[amb]), |a| thrust_chamber(&chamber_only(a), a[CHAMBER]).ok().map(|s| vec![s.0, s.1, s.2, s.3, s.4])),
        entry("balance_equations", engine(&[amb, ("p_opb", p_opb, Pos), ("p_fpb", p_fpb, Pos)]), |a| balance_equations(&params(a), a[18], a[19], a[20]).ok().map(|b| vec![b.g[0], b.g[1], b.cap[0], b.cap[1], b.t[0], b.t[1], b.loop_gain])),
        entry("solution_at", engine(&[amb, ("p_opb", p_opb, Pos), ("p_fpb", p_fpb, Pos)]), |a| solution_at(&params(a), a[18], a[19], a[20]).ok().map(|s| numbers(&s))),
        entry("design_turbines", engine(&[amb, ("t_opb", T_OPB, Pos), ("t_fpb", T_FPB, Pos)]), |a| design_turbines(&params(a), a[18], a[19], a[20]).ok().map(|d| vec![d.opb_mixture_ratio, d.fpb_mixture_ratio, d.cap_ox, d.cap_fuel])),
        entry("solve_off_design", [engine(&[amb]), design_args].concat(), |a| solve_off_design(&params(a), a[18], &turbines(&a[19..])).ok().map(|s| [numbers(&s.0), vec![s.1, s.2]].concat())),
        entry("calibrate_chamber_pressure", without_pressure(chamber(&[("target", thrust_chamber(&legal(), 0.0).unwrap().4, Pos), amb])), |a| {
            let base = L1Params { throat_area: a[0], area_ratio: a[1], chamber_pressure: NAN, mixture_ratio: a[2], cstar_efficiency: a[3], cf_efficiency: a[4], ..chamber_only(&[NAN; CHAMBER]) };
            one(calibrate_chamber_pressure(&base, a[5], a[6]).ok())
        }),
        entry("cf_vac_ideal", vec![("of", 3.6, Pos), ("pc_bar", 300.0, Pos), ("eps", 100.0, Pos)], |a| one(cf_vac_ideal(a[0], a[1], a[2]).ok())),
        entry("thrust_log_sensitivity", chamber(&[amb]), |a| one(thrust_log_sensitivity(&chamber_only(a), Knob::ChamberPressure, a[CHAMBER]).ok())),
        entry("shaft_stability", engine(&[amb]), move |a| {
            let s = solve(&legal(), 0.0).unwrap();
            shaft_stability(&params(a), a[18], &s).ok().map(|x| vec![x.equilibrium_residual])
        }),
        entry("from_l1", engine(&[("throttle_min", 0.9, Pos)]), |a| L0Table::from_l1(&params(a), a[18], 2).ok().map(|t| [t.thrust_vac, t.mdot].concat())),
        entry("from_l1_design", vec![("throttle_min", 0.9, Pos)], move |a| L0Table::from_l1_design(&legal(), &d, a[0], 2).ok().map(|t| [t.thrust_vac, t.mdot].concat())),
        entry("L0Table::eval", vec![("tau", 0.8, Pos), ("p_amb", 1e5, NonNeg)], |a| l0().eval(a[0], a[1]).map(|x| vec![x.0, x.1])),
        entry("try_throttle_for", vec![("thrust", 2e6, Any), ("p_amb", 1e5, NonNeg)], |a| one(l0().try_throttle_for(a[0], a[1]).ok())),
        entry("run", case_args.clone(), move |a| run(&legal(), &case(a)).ok().map(|_| vec![0.0])),
        entry("run_design", case_args, move |a| run_design(&legal(), &d, &case(a)).ok().map(|_| vec![0.0])),
        entry("rvac_cf_vac", vec![("pc", 300e5, Pos), ("eps", 100.0, Pos)], |a| one(rvac_cf_vac(a[0], a[1]))),
        entry("rvac_thrust_vac", vec![("pc", 300e5, Pos), ("throat", 0.04, Pos), ("cf_eff", 0.98, Pos), ("eps", 100.0, Pos)], |a| one(rvac_thrust_vac(a[0], a[1], a[2], a[3]))),
        entry("fit_rvac_chamber_pressure", vec![("throat", 0.04, Pos), ("cf_eff", 0.98, Pos), ("eps", 100.0, Pos), ("target", rvac_thrust_vac(300e5, 0.04, 0.98, 100.0).unwrap(), Pos)], |a| one(fit_rvac_chamber_pressure(a[0], a[1], a[2], a[3]))),
        entry("fit_rvac_area_ratio", vec![("pc", 300e5, Pos), ("throat", 0.04, Pos), ("cf_eff", 0.98, Pos), ("target", rvac_thrust_vac(300e5, 0.04, 0.98, 100.0).unwrap(), Pos)], |a| one(fit_rvac_area_ratio(a[0], a[1], a[2], a[3]))),
    ]
}

fn panel_functions() -> Vec<Entry> {
    let flow: [(&str, f64, Dom); 2] = [("mach", 5.0, NonNeg), ("gamma", 1.4, Pos)];
    let thin: [(&str, f64, Dom); 4] = [("s", 5.0, Pos), ("tau", 0.5, Pos), ("kn", 0.1, Pos), ("kn_m", 0.2, Pos)];
    let b = |a: f64| Bridge { delta_kn: 6.2, kn_m: a };
    vec![
        entry("try_cp_max", flow.to_vec(), |a| one(newtonian::try_cp_max(a[0], a[1]).ok())),
        entry("try_panel_cp", cat(&[&PLATE, &WIND, &[("cpm", 1.8, NonNeg)]]), |a| one(newtonian::try_panel_cp(&plate(a), &wind(&a[7..]), a[10]).ok())),
        entry("newtonian::try_force_over_q", cat(&[&PLATE, &WIND, &flow]), |a| newtonian::try_force_over_q(&[plate(a)], &wind(&a[7..]), a[10], a[11]).ok().map(|x| [flat(&x.0), flat(&x.1)].concat())),
        entry("try_sphere", vec![("r", 2.0, Pos)], |a| newtonian::try_sphere(a[0], 4, 4).ok().map(|v| v.iter().map(|p| p.area).collect())),
        entry("try_cylinder", vec![("r", 2.0, Pos), ("len", 9.0, Pos)], |a| newtonian::try_cylinder(a[0], a[1], 4, 4).ok().map(|v| v.iter().map(|p| p.area).collect())),
        entry("try_fm_panel", vec![("sin", 0.6, Any), ("cos", 0.8, Any), ("s", 5.0, Pos), ("tau", 0.5, Pos)], |a| rarefied::try_fm_panel(a[0], a[1], a[2], a[3]).ok().map(|x| vec![x.0, x.1])),
        entry("try_bridge", vec![("kn", 0.1, Pos), ("delta_kn", 6.2, Pos), ("kn_m", 0.2, Pos)], |a| one(rarefied::try_bridge(a[0], &Bridge { delta_kn: a[1], kn_m: a[2] }).ok())),
        entry("blanchard_bridge", vec![("kn", 0.1, Pos), ("a", 0.3, Any), ("b", 1.3, Any), ("c", 1.9, Any)], |a| one(rarefied::blanchard_bridge(a[0], a[1], a[2], a[3]))),
        entry("rarefied::try_force_over_q", cat(&[&PLATE, &WIND, &flow, &thin]), move |a| rarefied::try_force_over_q(&[plate(a)], &wind(&a[7..]), a[10], a[11], a[12], a[13], a[14], &b(a[15])).ok().map(|x| flat(&x))),
        entry("try_limit_loads", cat(&[&PLATE, &WIND, &[("ax", 0.0, Any), ("s", 5.0, Pos), ("tau", 0.5, Pos)], &[("mach", 5.0, Pos), ("gamma", 1.4, Pos)]]), |a| {
            try_limit_loads(&[plate(a)], &wind(&a[7..]), &Vector3::new(a[10], 0.0, 0.0), a[11], a[12], a[13], a[14]).ok().map(|l| [flat(&l.force_fm), flat(&l.moment_fm), flat(&l.force_cont), flat(&l.moment_cont)].concat())
        }),
        entry("try_sine_squared_weight", vec![("kn", 0.1, Pos), ("cont", 0.01, Pos), ("fm", 10.0, Pos)], |a| one(try_sine_squared_weight(a[0], a[1], a[2]).ok())),
        entry("try_bridged", vec![("cont", 1.0, Any), ("fm", 2.0, Any), ("w", 0.5, NonNeg)], |a| one(try_bridged(a[0], a[1], a[2]).ok())),
        entry("try_tp2914_rho_mu_ratio", vec![("h_e", 2e6, Pos), ("h_w", 1e6, Any)], |a| one(try_tp2914_rho_mu_ratio(a[0], a[1]).ok())),
    ]
}

fn earth_functions() -> Vec<Entry> {
    let r: Args = vec![("x", 6.5e6, Any), ("y", 1e5, Any), ("z", 2e6, Any)];
    vec![
        entry("try_point_mass", r.clone(), |a| gravity::try_point_mass(&wind(a)).ok().map(|x| flat(&x))),
        entry("try_j2_perturbation", r.clone(), |a| gravity::try_j2_perturbation(&wind(a)).ok().map(|x| flat(&x))),
        entry("try_accel", r, |a| gravity::try_accel(&wind(a)).ok().map(|x| flat(&x))),
        entry("try_normal_gravity", vec![("lat", 0.5, Any)], |a| one(earth::try_normal_gravity(a[0]).ok())),
        entry("try_geopotential_height", vec![("z", 1e4, Any), ("lat", 0.5, Any)], |a| one(earth::try_geopotential_height(a[0], a[1]).ok())),
        entry("try_geometric_height", vec![("h", 1e4, Any), ("lat", 0.5, Any)], |a| one(earth::try_geometric_height(a[0], a[1]).ok())),
        entry("try_pitch", vec![("speed", 60.0, Any), ("clear", 20.0, Any)], |a| one(programme().try_pitch(a[0], Some(a[1])).ok())),
    ]
}

/// A made-up pitch table; below 100 m/s the thrust turns evenly from vertical.
fn programme() -> Programme {
    Programme {
        pitch: CoeffTable::new(vec![vec![100.0, 200.0]], vec![1.4, 1.2]),
        low_speed: LowSpeed::Linear,
        azimuth: 1.6,
        throttle: ThrottleLaw::Full,
        tower_clear_height: 150.0,
        meco_speed: 1500.0,
        engines_after_meco: 3,
        meco_to_staging: 5.0,
    }
}

#[test]
fn c113_engine_panel_and_earth_functions_refuse_illegal_input() {
    let all = [nozzle_functions(), engine_functions(), panel_functions(), earth_functions()].concat_entries();
    let failures: Vec<String> = all.iter().flat_map(|Entry(name, args, call)| scan(name, args, call)).collect();
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

trait Concat {
    fn concat_entries(self) -> Vec<Entry>;
}
impl<const N: usize> Concat for [Vec<Entry>; N] {
    fn concat_entries(self) -> Vec<Entry> {
        self.into_iter().flatten().collect()
    }
}

#[test]
fn c113_numbers_the_thrust_chamber_does_not_use_change_nothing() {
    let (full, target) = (legal(), 2.4e6);
    let used: Vec<f64> = PARAMS[..CHAMBER].iter().map(|p| p.1).collect();
    let bare = chamber_only(&used);
    for p_amb in [0.0, 1e5] {
        let bits = |p: &L1Params| {
            let c = thrust_chamber(p, p_amb).unwrap();
            [c.0, c.1, c.2, c.3, c.4, thrust_log_sensitivity(p, Knob::CfEfficiency, p_amb).unwrap()].map(f64::to_bits)
        };
        assert_eq!(bits(&full), bits(&bare));
        let fitted = calibrate_chamber_pressure(&full, target, p_amb).unwrap().to_bits();
        for start in [NAN, 0.0, -1.0] {
            assert_eq!(calibrate_chamber_pressure(&L1Params { chamber_pressure: start, ..bare.clone() }, target, p_amb).unwrap().to_bits(), fitted);
        }
    }
    // The network does use them: it refuses the same parameters.
    assert!(solve(&bare, 0.0).is_err());
}

#[test]
fn c113_the_calls_of_ruling_124_are_refused() {
    assert!(l0().try_throttle_for(NAN, 0.0).is_err());
    assert!(nozzle::try_mach_from_area_ratio(5.0, NAN, true).is_err());
    assert!(nozzle::try_mach_from_area_ratio(5.0, 1.0, true).is_err());
    assert!(nozzle::try_mach_from_area_ratio(0.5, 1.2, true).is_err());
    assert!(l0().eval(NAN, 0.0).is_none());
    assert!(l0().eval(0.8, 0.0).is_some() && l0().eval(0.8, -1e-9).is_none() && l0().eval(0.8, -1e5).is_none());
    assert!(nozzle::chamber_gamma(NAN, 100.0).is_none());
    // Cases a single number cannot express.
    let s = solve(&legal(), 0.0).unwrap();
    assert!(!equilibria_fixed_valves(&legal(), 0.0, &s, &[[1.0, 1.0]]).is_empty());
    assert!(equilibria_fixed_valves(&legal(), 0.0, &s, &[[NAN, 1.0]]).is_empty());
    assert!(equilibria_fixed_valves(&legal(), NAN, &s, &[[1.0, 1.0]]).is_empty());
    assert!(equilibria_fixed_valves(&L1Params { eta_pump_ox: NAN, ..legal() }, 0.0, &s, &[[1.0, 1.0]]).is_empty());
    assert!(L0Table::from_l1(&legal(), 0.4, 1).is_err());
    assert!(L0Table::from_l1(&legal(), 1.0, 2).is_err());
    assert!(newtonian::try_sphere(1.0, 0, 4).is_err());
    assert!(newtonian::try_cylinder(1.0, 1.0, 1, 2).is_err());
    assert!(gravity::try_accel(&Vector3::zeros()).is_err());
    assert!(programme().try_pitch(NAN, None).is_err());
    let level = |zh_m: f64, p_pa: f64, t_k: f64| sounding::ProfileLevel { zh_m, p_pa, t_k };
    let air = sounding::MoistProfile {
        profile: sounding::FlightProfile { levels: vec![level(0.0, 1e5, 290.0), level(5e3, 5.4e4, 260.0)], band_m: 1e3, below_lowest_m: 10.0, flag: "test" },
        mixing_ratio: vec![0.01, 0.002],
    };
    assert!(sounding::moist_profile_at(&air, 1e3, 0.5).is_some());
    assert!(sounding::moist_profile_at(&air, NAN, 0.5).is_none());
    assert!(sounding::moist_profile_at(&air, 1e3, NAN).is_none());
}

#[test]
fn c113_the_curve_follower_gives_no_answer_from_nan() {
    let line = |y: &[f64]| -> Result<Vec<f64>, ()> { Ok(vec![y[0] + y[1] - 2.0]) };
    assert!(correct(&line, &[1.0, 0.5], &[1.0, 0.0]).is_some());
    let step = [0.5f64.sqrt(), -(0.5f64.sqrt())];
    assert!(follow(&line, &[1.0, 1.0], &step, 0.1, |_| 0.1, 50, |_, now, _| now[0] > 1.5));
    for (y0, t0, ds) in [([NAN, 1.0], step, 0.1), ([1.0, 1.0], [NAN, 0.0], 0.1), ([1.0, 1.0], step, NAN)] {
        assert!(!follow(&line, &y0, &t0, ds, |_| 0.1, 50, |_, now, _| now[0] > 1.5), "{y0:?} {t0:?} {ds}");
    }
    let of_nan = tangent(&line, &[NAN, 1.0], &step).unwrap();
    assert!(of_nan.is_none_or(|t| t.iter().any(|x| x.is_nan())));
    assert!(correct(&line, &[NAN, 0.5], &[1.0, 0.0]).is_none());
    assert!(correct(&line, &[1.0, 0.5], &[NAN, 0.0]).is_none());
    assert!(lin_solve(vec![vec![NAN]], vec![1.0]).is_none());
    assert!(lin_solve(vec![vec![2.0]], vec![NAN]).unwrap()[0].is_nan());
    assert!(jacobian(&line, &[NAN, 1.0]).unwrap()[0][0].is_nan());
}
