//! C113 part 4 — illegal inputs to the stagnation-point heating functions
//! `thermo::stagnation` (spec §16.9 C113, Duet D-31).
//!
//! Pass (fixed before running; the same rules as parts 1 and 3, D-06 and
//! D-11):
//!  1. Table-driven: for every public function of `thermo::stagnation`, the
//!     checked `try_*` entry point is called with each numeric argument
//!     replaced in turn by NaN, +∞, −∞, 0, −1, −10³⁰⁰ and +10³⁰⁰:
//!       - NaN and ±∞ must return Err;
//!       - 0 must return Err where the argument must be > 0 (K, C, radii,
//!         absolute temperature); −1 and −10³⁰⁰ must return Err where it must
//!         be ≥ 0 (pressure, density, speed, enthalpy, emissivity); for the
//!         sweep (|Λ| ≤ π/2) 0 and −1 are legal and ±10³⁰⁰ must return Err;
//!       - +10³⁰⁰ must return Err or a finite value: never a NaN or ∞ returned
//!         as a value, never a panic.
//!  2. With the legal inputs every checked function returns Ok with exactly
//!     the bits of the unchecked function, and so does the C76 swept-cylinder
//!     sweep over Λ in [0, π/2] (results for legal inputs are unchanged).
//!  3. Cases a single number cannot express: the sweep edges ±π/2 (legal)
//!     and just past them (error), ε = 0 and ε = 1 (legal) and ε > 1 (error),
//!     h_s < h_w (legal, a negative flux with the unchecked bits), and
//!     V = h∞ = 0 for Tauber (legal, zero flux, C91).
//!  4. The unchecked functions really misbehave on the same inputs (a NaN or
//!     ∞, or a wrong value such as a negative flux at Λ = π or a flux above
//!     σT⁴ at ε = 2, returned silently), so each check guards against
//!     something real.
//!
//! All numbers below are test inputs, not physical claims.

use starship_core::thermo::stagnation::{
    radiative_equilibrium_flux, sutton_graves, tauber_swept_cylinder, try_radiative_equilibrium_flux, try_sutton_graves,
    try_tauber_swept_cylinder, SUTTON_GRAVES_K_AIR,
};
use std::f64::consts::{FRAC_PI_2, PI};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, PartialEq)]
enum Dom {
    /// Must be ≥ 0.
    NonNeg,
    /// Must be inside [−π/2, π/2].
    Sweep,
    /// Must be > 0.
    Pos,
}

type Checked = fn(&[f64]) -> Result<f64, String>;
type Unchecked = fn(&[f64]) -> f64;

struct Api {
    name: &'static str,
    args: Vec<(&'static str, f64, Dom)>,
    checked: Checked,
    unchecked: Unchecked,
}

const HUGE: f64 = 1e300;

fn classes(dom: Dom) -> Vec<(&'static str, f64, bool)> {
    vec![
        ("NaN", f64::NAN, true),
        ("+Inf", f64::INFINITY, true),
        ("-Inf", f64::NEG_INFINITY, true),
        ("0", 0.0, dom == Dom::Pos),
        ("-1", -1.0, dom != Dom::Sweep),
        ("-1e300", -HUGE, true),
        ("+1e300", HUGE, dom == Dom::Sweep),
    ]
}

fn e<T: std::fmt::Debug>(x: T) -> String {
    format!("{x:?}")
}

fn apis() -> Vec<Api> {
    vec![
        Api {
            name: "sutton_graves",
            args: vec![("k", SUTTON_GRAVES_K_AIR, Dom::Pos), ("p_s", 2.0e4, Dom::NonNeg), ("r_n", 1.0, Dom::Pos), ("h_s", 2.5e7, Dom::NonNeg), ("h_w", 1.0e6, Dom::NonNeg)],
            checked: |a| try_sutton_graves(a[0], a[1], a[2], a[3], a[4]).map_err(e),
            unchecked: |a| sutton_graves(a[0], a[1], a[2], a[3], a[4]),
        },
        Api {
            name: "tauber_swept_cylinder",
            args: vec![
                ("rho", 1.0e-4, Dom::NonNeg),
                ("v", 7.0e3, Dom::NonNeg),
                ("r", 0.5, Dom::Pos),
                ("sweep", 0.6, Dom::Sweep),
                ("h_inf", 2.0e5, Dom::NonNeg),
                ("h_w", 1.0e6, Dom::NonNeg),
            ],
            checked: |a| try_tauber_swept_cylinder(a[0], a[1], a[2], a[3], a[4], a[5]).map_err(e),
            unchecked: |a| tauber_swept_cylinder(a[0], a[1], a[2], a[3], a[4], a[5]),
        },
        Api {
            name: "radiative_equilibrium_flux",
            args: vec![("eps", 0.85, Dom::NonNeg), ("t", 1600.0, Dom::Pos)],
            checked: |a| try_radiative_equilibrium_flux(a[0], a[1]).map_err(e),
            unchecked: |a| radiative_equilibrium_flux(a[0], a[1]),
        },
    ]
}

fn legal(api: &Api) -> Vec<f64> {
    api.args.iter().map(|x| x.1).collect()
}

#[test]
fn rule1_table_of_illegal_inputs() {
    let mut fails = Vec::new();
    let mut count = 0;
    for api in apis() {
        for (i, &(arg, _, dom)) in api.args.iter().enumerate() {
            for (label, bad, must_err) in classes(dom) {
                let mut a = legal(&api);
                a[i] = bad;
                count += 1;
                match catch_unwind(AssertUnwindSafe(|| (api.checked)(&a))) {
                    Err(_) => fails.push(format!("{}({arg} = {label}): panic", api.name)),
                    Ok(Ok(q)) if must_err => fails.push(format!("{}({arg} = {label}): Ok({q}), want Err", api.name)),
                    Ok(Ok(q)) if !q.is_finite() => fails.push(format!("{}({arg} = {label}): non-finite Ok({q})", api.name)),
                    _ => {}
                }
            }
        }
    }
    println!("C113 stagnation: {count} illegal-input cases");
    assert!(fails.is_empty(), "{fails:#?}");
}

#[test]
fn rule2_legal_inputs_unchanged_bits() {
    for api in apis() {
        let a = legal(&api);
        let q = (api.checked)(&a).unwrap_or_else(|err| panic!("{}: {err}", api.name));
        assert_eq!(q.to_bits(), (api.unchecked)(&a).to_bits(), "{}", api.name);
    }
    // The C76 use: Λ over [0, π/2] at several speeds and densities.
    for i in 0..=90 {
        let sweep = FRAC_PI_2 * i as f64 / 90.0;
        for &(rho, v) in &[(1.0e-5, 7.5e3), (3.0e-4, 5.0e3), (1.0e-3, 2.0e3)] {
            let q = try_tauber_swept_cylinder(rho, v, 0.3, sweep, 2.3e5, 1.2e6).unwrap();
            assert_eq!(q.to_bits(), tauber_swept_cylinder(rho, v, 0.3, sweep, 2.3e5, 1.2e6).to_bits(), "sweep {sweep}");
        }
    }
}

#[test]
fn rule3_edges() {
    let t = |sweep: f64| try_tauber_swept_cylinder(1.0e-4, 7.0e3, 0.5, sweep, 2.0e5, 1.0e6);
    for s in [FRAC_PI_2, -FRAC_PI_2] {
        assert_eq!(t(s).unwrap().to_bits(), tauber_swept_cylinder(1.0e-4, 7.0e3, 0.5, s, 2.0e5, 1.0e6).to_bits());
    }
    for s in [FRAC_PI_2 * (1.0 + 1e-15), -FRAC_PI_2 * (1.0 + 1e-15), PI] {
        assert!(t(s).is_err(), "sweep {s}");
    }
    for eps in [0.0, 1.0] {
        assert_eq!(try_radiative_equilibrium_flux(eps, 1600.0).unwrap().to_bits(), radiative_equilibrium_flux(eps, 1600.0).to_bits());
    }
    assert!(try_radiative_equilibrium_flux(1.0 + 1e-15, 1600.0).is_err());
    let cool = try_sutton_graves(SUTTON_GRAVES_K_AIR, 2.0e4, 1.0, 1.0e6, 2.5e7).unwrap();
    assert!(cool < 0.0);
    assert_eq!(cool.to_bits(), sutton_graves(SUTTON_GRAVES_K_AIR, 2.0e4, 1.0, 1.0e6, 2.5e7).to_bits());
    assert_eq!(try_tauber_swept_cylinder(1.0e-4, 0.0, 0.5, 0.6, 0.0, 1.0e6).unwrap(), 0.0);
}

#[test]
fn rule4_unchecked_misbehave() {
    // NaN or ∞ returned as a value.
    assert!(sutton_graves(SUTTON_GRAVES_K_AIR, -1.0, 1.0, 2.5e7, 1.0e6).is_nan());
    assert!(!sutton_graves(SUTTON_GRAVES_K_AIR, 2.0e4, 0.0, 2.5e7, 1.0e6).is_finite());
    assert!(!tauber_swept_cylinder(1.0e-4, 7.0e3, 0.0, 0.6, 2.0e5, 1.0e6).is_finite());
    assert!(tauber_swept_cylinder(-1.0, 7.0e3, 0.5, 0.6, 2.0e5, 1.0e6).is_nan());
    assert!(radiative_equilibrium_flux(f64::NAN, 1600.0).is_nan());
    assert!(!sutton_graves(SUTTON_GRAVES_K_AIR, HUGE, 1.0e-300, 2.5e7, 1.0e6).is_finite());
    // Wrong values returned silently.
    // Λ = π (outside ±π/2): since D-81's cos^1.5 sweep law the unchecked
    // function returns NaN there (before: a negative flux from cos Λ = −1).
    assert!(tauber_swept_cylinder(1.0e-4, 7.0e3, 0.5, PI, 2.0e5, 1.0e6).is_nan());
    assert!(tauber_swept_cylinder(1.0e-4, -7.0e3, 0.5, 0.6, 2.0e5, 1.0e6) < 0.0);
    assert!(radiative_equilibrium_flux(2.0, 1600.0) > radiative_equilibrium_flux(1.0, 1600.0));
    // ... and the checked versions refuse each of them.
    assert!(try_sutton_graves(SUTTON_GRAVES_K_AIR, -1.0, 1.0, 2.5e7, 1.0e6).is_err());
    assert!(try_sutton_graves(SUTTON_GRAVES_K_AIR, 2.0e4, 0.0, 2.5e7, 1.0e6).is_err());
    assert!(try_tauber_swept_cylinder(1.0e-4, 7.0e3, 0.0, 0.6, 2.0e5, 1.0e6).is_err());
    assert!(try_tauber_swept_cylinder(-1.0, 7.0e3, 0.5, 0.6, 2.0e5, 1.0e6).is_err());
    assert!(try_radiative_equilibrium_flux(f64::NAN, 1600.0).is_err());
    assert!(try_sutton_graves(SUTTON_GRAVES_K_AIR, HUGE, 1.0e-300, 2.5e7, 1.0e6).is_err());
    assert!(try_tauber_swept_cylinder(1.0e-4, 7.0e3, 0.5, PI, 2.0e5, 1.0e6).is_err());
    assert!(try_tauber_swept_cylinder(1.0e-4, -7.0e3, 0.5, 0.6, 2.0e5, 1.0e6).is_err());
    assert!(try_radiative_equilibrium_flux(2.0, 1600.0).is_err());
}
