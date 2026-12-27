//! C134 part 2 — fitting losses and water hammer (spec §16.9; Duet D-115).
//! This part alone does not make C134 pass.
//!
//! Pass (this part only; it does not tick C134), independent checks:
//! - NASA SP-125 (Huzel & Huang 1971, NTRS 19710019929) Sample Calculation
//!   7-2, printed pp. 286-287: pressure drop of the A-1 stage LOX flexible
//!   duct (equivalent length 6d, f = 0.0112 read off the Moody chart, 4.34
//!   psi) and main oxidizer butterfly valve (K = 0.31, 24.65 psi).
//! - SP-125 Sample Calculation 8-5, printed pp. 342-343: restrained acoustic
//!   velocity of hydrazine in an aluminium tube (eq. 8-38, 43 100 in/s) and the
//!   impact surge of eq. 8-37 (964 psi).
//! - Water hammer, frictionless, instantaneous closure: the exact square wave
//!   P_valve = P₀ + ρ a V₀ for 0 < t < 2L/a and P₀ − ρ a V₀ for 2L/a < t <
//!   4L/a (Joukowsky; SP-125 eq. 8-37 is the same ρ c ΔV).
//! - Counterexample: closure slower than 2L/a gives a rise below ρ a V₀;
//!   closure faster than 2L/a still reaches ρ a V₀.
//! - Pressure at or below the vapor pressure is an error.
//! - With friction: grid refinement converges; the volume balance of
//!   Turpin eq. (2), d/dt ∫ P/(ρa²) dx = V_in − V_out, holds and its error
//!   falls with refinement.
//! Unit factors are the exact NIST SP 811 definitions.

use starship_core::check::InputError;
use starship_core::fluid::losses::{try_characteristic_velocity, try_component_drop, try_line_drop, LineRun};
use starship_core::fluid::waterhammer::{try_joukowsky, try_run, try_wave_speed, Friction, History, Line, Transient};

const LB: f64 = 0.45359237;
const FT: f64 = 0.3048;
const IN: f64 = 0.0254;
const G0: f64 = 9.80665;
const PSI: f64 = LB * G0 / (IN * IN);
const LB_FT3: f64 = LB / (FT * FT * FT);

#[test]
fn c134_sp125_fitting_losses() {
    let rho = 71.38 * LB_FT3;
    let v = 79.4 * FT;
    // (a) Flexible duct: d = 8 in, L = 16 in, Le = 6 d, ε = 0.00005 ft,
    // μ = 0.1282e-3 lb/(ft s). The book reads f = 0.0112 off the Moody chart
    // (Re = 2.94e7, ε/D = 0.000075) and prints 4.34 psi; `fluid::pipe` solves
    // Colebrook, so the difference is the chart reading (tolerance 3 %).
    let run = LineRun { diameter: 8.0 * IN, length: 16.0 * IN, equivalent_length: 6.0 * 8.0 * IN, roughness: 0.00005 * FT, k_sum: 0.0 };
    let mu = 0.1282e-3 * LB / FT;
    let dp = try_line_drop(&run, rho, mu, v).unwrap() / PSI;
    println!("C134: SP-125 sample 7-2 (a) duct drop {dp:.4} psi (book 4.34 psi with chart f = 0.0112)");
    assert!((dp / 4.34 - 1.0).abs() < 0.03);
    // (b) Valve: characteristic area 78 % of the duct, K = 0.31 (Table 7-4,
    // butterfly 90° open): v = 79.4 / 0.78 = 101.6 ft/s, 24.65 psi.
    let area = 0.78 * core::f64::consts::PI * (4.0 * IN) * (4.0 * IN);
    let mdot = rho * v * core::f64::consts::PI * (4.0 * IN) * (4.0 * IN);
    let vc = try_characteristic_velocity(mdot, rho, area).unwrap();
    assert!((vc / FT - 79.4 / 0.78).abs() < 1e-9);
    // The book rounds the velocity to 101.6 ft/s and uses g = 32.2 ft/s²
    // (exact 32.174): evaluate at its 101.6 ft/s, tolerance 0.1 % for g.
    let dpv = try_component_drop(0.31, rho, 101.6 * FT).unwrap() / PSI;
    println!("C134: SP-125 sample 7-2 (b) valve drop {dpv:.4} psi at 101.6 ft/s (book 24.65 psi)");
    assert!((dpv / 24.65 - 1.0).abs() < 1e-3);
    // Same valve inside a run: friction plus K adds exactly.
    let both = try_line_drop(&LineRun { k_sum: 0.9, ..run }, rho, mu, v).unwrap();
    let parts = try_line_drop(&run, rho, mu, v).unwrap() + try_component_drop(0.9, rho, v).unwrap();
    assert!((both - parts).abs() <= 1e-12 * both);
    // Reverse flow reverses the sign.
    assert_eq!(try_component_drop(0.31, rho, -vc).unwrap(), -try_component_drop(0.31, rho, vc).unwrap());
}

#[test]
fn c134_sp125_wave_speed_and_surge() {
    // Sample 8-5: N2H4, c' = 80 100 in/s, E_p = 6.06e5 psi, aluminium E =
    // 10.4e6 psi, ν = 0.36, a = 4 in, t_c = 0.167 in. Eq. 8-38 in the D form:
    // c₁ = 1.25 − ν (2.5 a (1 − 0.8ν) = 2a (1.25 − ν)).
    let c = try_wave_speed(80100.0 * IN, 6.06e5 * PSI, 8.0 * IN, 0.167 * IN, 10.4e6 * PSI, 1.25 - 0.36).unwrap();
    let hand = 80100.0 / (1.0f64 + 2.5 * 6.06e5 * 4.0 * (1.0 - 0.8 * 0.36) / (10.4e6 * 0.167)).sqrt();
    println!("C134: SP-125 sample 8-5 wave speed {:.1} in/s (eq. 8-38 evaluated {hand:.1}; the book prints 43 100)", c / IN);
    assert!((c / IN - hand).abs() < 1e-9 * hand);
    // The printed 43 100 is 0.45 % above the evaluated expression (book
    // arithmetic); keep it as the book's number within 0.5 %.
    assert!((c / IN / 43100.0 - 1.0).abs() < 0.005);
    // Eq. 8-37 with the book's numbers: p_s = c ẇ /(π a² g) = 964 psi for the
    // 6 ft drop (ẇ = 434.5 lb/s, c = 43 100 in/s). As ρ c V: ẇ = ρ π a² V.
    let rho = 63.17 * LB_FT3;
    let v = 434.5 * LB / (rho * core::f64::consts::PI * (4.0 * IN) * (4.0 * IN));
    let ps = try_joukowsky(rho, 43100.0 * IN, v).unwrap() / PSI;
    println!("C134: SP-125 sample 8-5 surge {ps:.1} psi (book 964 psi)");
    assert!((ps - 964.0).abs() < 1.0);
}

/// SP-125 sample 8-5 liquid and wave speed (hydrazine in aluminium), test line
/// 30 m × 0.2 m (not a Starship line).
fn hydrazine_line(n: usize) -> Line {
    let a = try_wave_speed(80100.0 * IN, 6.06e5 * PSI, 8.0 * IN, 0.167 * IN, 10.4e6 * PSI, 1.25 - 0.36).unwrap();
    Line { length: 30.0, diameter: 0.2, wave_speed: a, rho: 63.17 * LB_FT3, friction: Friction::None, reaches: n }
}

fn fmt_e(v: &[f64]) -> String {
    v.iter().map(|x| format!("{x:.3e}")).collect::<Vec<_>>().join(", ")
}

fn max_rise(h: &History) -> f64 {
    h.p_valve.iter().fold(f64::MIN, |m, &p| m.max(p)) - h.p_valve[0]
}

#[test]
fn c134_instant_closure_is_joukowsky() {
    for n in [4, 16, 64] {
        let line = hydrazine_line(n);
        let tr = Transient { p_reservoir: 7.0e6, p_back: 6.5e6, v0: 5.0, p_vapor: 2.0e3, closure_time: 0.0, duration: 4.0 * line.length / line.wave_speed };
        let h = try_run(&line, &tr).unwrap();
        let j = try_joukowsky(line.rho, line.wave_speed, tr.v0).unwrap();
        let t2 = 2.0 * line.length / line.wave_speed;
        for (k, &p) in h.p_valve.iter().enumerate().skip(1) {
            let t = k as f64 * h.dt;
            // The instants t = 2L/a and 4L/a themselves are the jumps (the
            // discrete solution takes the new level one step later): skipped.
            if (t - t2).abs() < 0.5 * h.dt || t > 2.0 * t2 - 0.5 * h.dt {
                continue;
            }
            let expect = if t < t2 { 7.0e6 + j } else { 7.0e6 - j };
            assert!((p - expect).abs() < 1e-9 * 7.0e6, "n {n} k {k}: {p} vs {expect}");
        }
        assert!(h.v_outlet[1..].iter().all(|&v| v == 0.0));
        println!("C134: instant closure, n = {n}: rise {:.6e} Pa = ρaV₀ {:.6e} Pa", max_rise(&h), j);
    }
}

#[test]
fn c134_closure_time_counterexample() {
    let line = hydrazine_line(32);
    let t2 = 2.0 * line.length / line.wave_speed;
    let j = try_joukowsky(line.rho, line.wave_speed, 5.0).unwrap();
    let run = |tc: f64| try_run(&line, &Transient { p_reservoir: 7.0e6, p_back: 6.5e6, v0: 5.0, p_vapor: 2.0e3, closure_time: tc, duration: 3.0 * t2 + tc }).unwrap();
    for f in [2.0, 4.0, 8.0] {
        let r = max_rise(&run(f * t2));
        println!("C134: closure {f} × 2L/a: rise {:.4e} Pa = {:.3} ρaV₀", r, r / j);
        assert!(r < 0.95 * j, "slow closure must stay below Joukowsky");
    }
    let fast = max_rise(&run(0.5 * t2));
    println!("C134: closure 0.5 × 2L/a: rise {:.6e} Pa, ρaV₀ {:.6e} Pa", fast, j);
    assert!((fast - j).abs() < 1e-9 * j);
}

#[test]
fn c134_vapor_pressure_is_an_error() {
    let line = hydrazine_line(16);
    // Reservoir 3 MPa: the reflected wave would take the valve to 3 MPa − ρaV₀ < 0.
    let tr = Transient { p_reservoir: 3.0e6, p_back: 2.5e6, v0: 5.0, p_vapor: 2.0e3, closure_time: 0.0, duration: 4.0 * line.length / line.wave_speed };
    assert!(matches!(try_run(&line, &tr), Err(InputError::OutOfDomain(_))));
    // A start already at the vapor pressure is refused too.
    assert!(matches!(try_run(&line, &Transient { p_vapor: 6.9e6, ..tr }), Err(InputError::OutOfDomain(_))));
}

/// LOX with SP-125 sample 7-2 density and viscosity; wave speed 1000 m/s is a
/// numerical test input (no sourced LOX bulk modulus in the repo yet).
fn lox_line(n: usize) -> Line {
    Line { length: 30.0, diameter: 0.2, wave_speed: 1000.0, rho: 71.38 * LB_FT3, friction: Friction::Darcy { mu: 0.1282e-3 * LB / FT, roughness: 0.00005 * FT }, reaches: n }
}

fn lox_tr() -> Transient {
    Transient { p_reservoir: 9.0e6, p_back: 8.0e6, v0: 8.0, p_vapor: 1.0e5, closure_time: 0.1, duration: 0.4 }
}

/// Valve pressure at fixed times by linear interpolation in the history.
fn sample(h: &History, t: f64) -> f64 {
    let x = t / h.dt;
    let k = x as usize;
    let w = x - k as f64;
    h.p_valve[k] * (1.0 - w) + h.p_valve[k + 1] * w
}

#[test]
fn c134_friction_converges_and_conserves_volume() {
    let ns = [8usize, 16, 32, 64, 128];
    let times: Vec<f64> = (1..=30).map(|i| i as f64 * 0.01).collect();
    let hs: Vec<History> = ns.iter().map(|&n| try_run(&lox_line(n), &lox_tr()).unwrap()).collect();
    // Steady start: initial valve pressure = reservoir − Darcy drop of `fluid::pipe`.
    let dp_pipe = starship_core::fluid::pipe::try_pressure_drop(lox_line(8).rho, 0.1282e-3 * LB / FT, 8.0, 0.2, 30.0, 0.00005 * FT).unwrap();
    assert!((hs[0].p_valve[0] - (9.0e6 - dp_pipe)).abs() < 1e-6 * dp_pipe);
    let reference = &hs[ns.len() - 1];
    let mut errs = vec![];
    for h in &hs[..ns.len() - 1] {
        let e = times.iter().map(|&t| (sample(h, t) - sample(reference, t)).abs()).fold(0.0, f64::max);
        errs.push(e);
    }
    println!("C134: valve-pressure difference to n = 128: {} Pa", fmt_e(&errs));
    for w in errs.windows(2) {
        assert!(w[1] < 0.75 * w[0], "refinement must reduce the error: {errs:?}");
    }
    // Volume balance of eq. (2): Σ ΔP Δx/(ρa²) (trapezoid in x) against
    // ∫ (V_in − V_out) dt (trapezoid in t), per unit area.
    let mut bal = vec![];
    for (h, &n) in hs.iter().zip(&ns) {
        let line = lox_line(n);
        let dx = line.length / n as f64;
        let k = line.rho * line.wave_speed * line.wave_speed;
        let stored: f64 = (0..=n).map(|i| {
            let w = if i == 0 || i == n { 0.5 } else { 1.0 };
            w * (h.p_final[i] - h.p_initial[i]) * dx / k
        }).sum();
        let flowed: f64 = (1..h.v_inlet.len()).map(|j| 0.5 * h.dt * ((h.v_inlet[j] - h.v_outlet[j]) + (h.v_inlet[j - 1] - h.v_outlet[j - 1]))).sum();
        let rel = (stored - flowed).abs() / flowed.abs();
        bal.push(rel);
    }
    println!("C134: volume balance error (relative) per n {ns:?}: {}", fmt_e(&bal));
    assert!(bal.iter().all(|&e| e < 0.02));
    assert!(bal[ns.len() - 1] < bal[0]);
}

#[test]
fn c134_illegal_inputs() {
    let line = hydrazine_line(8);
    let tr = Transient { p_reservoir: 7.0e6, p_back: 6.5e6, v0: 5.0, p_vapor: 2.0e3, closure_time: 0.0, duration: 0.1 };
    assert!(matches!(try_run(&Line { reaches: 0, ..line }, &tr), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_run(&Line { wave_speed: 0.0, ..line }, &tr), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_run(&line, &Transient { p_back: 7.5e6, ..tr }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_run(&line, &Transient { closure_time: -1.0, ..tr }), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_run(&line, &Transient { p_reservoir: f64::NAN, ..tr }), Err(InputError::NotFinite(_))));
    assert!(matches!(try_wave_speed(1000.0, 1e9, 0.1, 0.0, 7e10, 0.9), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_component_drop(-0.1, 1000.0, 1.0), Err(InputError::OutOfDomain(_))));
    assert!(matches!(try_characteristic_velocity(1.0, 1000.0, 0.0), Err(InputError::OutOfDomain(_))));
}
