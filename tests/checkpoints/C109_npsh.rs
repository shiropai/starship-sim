//! C109 part 1 — NPSH and cavitation check (spec §16.9; Duet D-113).
//! This part alone does not make C109 pass.
//!
//! Pass (this part only; it does not tick C109):
//! - NASA SP-125 (Huzel & Huang 1971, NTRS 19710019929) Sample Calculation
//!   6-3, printed pp. 193-194: available NPSH of the A-1 stage pumps, worked
//!   by hand in the book (LOX 60 psia tank, 3.5 ft, 5 psi loss, 14.7 psia
//!   vapor, 71.38 lb/ft³: (60 − 5 − 14.7) × 144 / 71.38 + 3.5 = 81.5 + 3.5 =
//!   85 ft; RP-1 50 psia, 25 ft, 8 psi, 0.031 psia, 50.45 lb/ft³: 120 + 25 =
//!   145 ft). The module is fed the same data in SI (exact unit factors, NIST
//!   SP 811: 1 lb = 0.45359237 kg, 1 ft = 0.3048 m, 1 lbf = 0.45359237 kg ×
//!   9.80665 m/s², 1 in = 0.0254 m) and must give the printed heads within the
//!   book's rounding (it prints to 0.5 ft: ±0.5 ft).
//! - Static and steady-flow hand cases worked out below from SP-125 eq. 6-8.
//! - NASA TN D-7451 (Gross 1973, NTRS 19730025014) printed p. 13: the inlet
//!   static pressure equals the vapor pressure when NPSH equals the velocity
//!   head.
//! - Required NPSH: J-2 LOX pump, TN D-7451 Table 2 (printed p. 15), data in
//!   data/reference/c109/sources.yaml (analog, not Raptor 3): at 91.6 K the
//!   required NPSH is the NPSH without thermodynamic effects minus the
//!   thermodynamic effect (【推導】 from what Table 2 lists: 5.98 − 1.77 m at
//!   Q/N = 1.05e-3 m³/rev, 7.19 − 1.70 m at 1.12e-3). Outside that Q/N range
//!   or at another temperature the lookup is an error.
//! The vapor pressure is an input here; its own check is D-114.

use starship_core::check::InputError;
use starship_core::env::constants::G0;
use starship_core::fluid::npsh::{try_inlet_boils, try_inlet_static_pressure, try_npsh_available, try_npsh_margin, try_npsp_available, FeedState, RequiredNpsh};

const LB: f64 = 0.45359237;
const FT: f64 = 0.3048;
const IN: f64 = 0.0254;
const PSI: f64 = LB * 9.80665 / (IN * IN);
const LB_FT3: f64 = LB / (FT * FT * FT);

fn yaml(rel: &str) -> serde_yaml::Value {
    let p = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

#[test]
fn c109_sp125_sample_calculation() {
    // (pump, tank psia, Z ft, loss psi, vapor psia, density lb/ft³, printed pressure part, printed total)
    let cases = [("oxidizer (LOX)", 60.0, 3.5, 5.0, 14.7, 71.38, 81.5, 85.0), ("fuel (RP-1)", 50.0, 25.0, 8.0, 0.031, 50.45, 120.0, 145.0)];
    for (name, pt, z, dp, pv, rho, printed_p, printed) in cases {
        let s = FeedState { p_ullage: pt * PSI, rho: rho * LB_FT3, accel: G0, height: z * FT, dp_loss: dp * PSI, p_vapor: pv * PSI, velocity: 0.0 };
        let h_ft = try_npsh_available(&s).unwrap() / FT;
        let pressure_part = h_ft - z;
        println!("C109: SP-125 sample 6-3 {name}: NPSH_a = {h_ft:.3} ft (pressure part {pressure_part:.3} ft); the book prints {printed_p} + {z} = {printed} ft");
        assert!((h_ft - printed).abs() <= 0.5 && (pressure_part - printed_p).abs() <= 0.5, "{name}");
    }
}

#[test]
fn c109_static_and_flowing_hand_cases() {
    // Static: LOX-like liquid 1141 kg/m³, ullage 3.5 bar, 20 m column at 1 g,
    // vapor 1.0 bar, no loss, at rest:
    //   NPSH = (3.5e5 + 1141·9.80665·20 − 1.0e5) / (1141·9.80665)
    //        = 2.5e5 / 11189.38765 + 20 = 22.34261... + 20 = 42.34261... m.
    let s = FeedState { p_ullage: 3.5e5, rho: 1141.0, accel: G0, height: 20.0, dp_loss: 0.0, p_vapor: 1.0e5, velocity: 0.0 };
    let h = try_npsh_available(&s).unwrap();
    let hand = 2.5e5 / (1141.0 * 9.80665) + 20.0;
    println!("C109: static NPSH {h:.9} m, by hand {hand:.9} m");
    assert!((h - hand).abs() < 1e-12 * hand);
    // At rest the inlet static pressure equals the total pressure.
    assert_eq!(try_inlet_static_pressure(&s).unwrap(), 3.5e5 + 1141.0 * G0 * 20.0);
    // Steady flow: 8 m/s, 0.3 bar duct loss; NPSH drops by the loss head only
    // (dynamic head is part of NPSH, SP-125), the static pressure by loss + ½ρV².
    let f = FeedState { velocity: 8.0, dp_loss: 0.3e5, ..s };
    let hf = try_npsh_available(&f).unwrap();
    assert!((hf - (hand - 0.3e5 / (1141.0 * 9.80665))).abs() < 1e-12 * hand);
    let ps = try_inlet_static_pressure(&f).unwrap();
    assert!((ps - (3.5e5 + 1141.0 * G0 * 20.0 - 0.3e5 - 0.5 * 1141.0 * 64.0)).abs() < 1e-9 * ps);
    // In flight at 3 g the column gives three times the head (SP-125: Z
    // corrected for acceleration).
    let g3 = FeedState { accel: 3.0 * G0, ..s };
    assert!((try_npsh_available(&g3).unwrap() - (2.5e5 / (1141.0 * 9.80665) + 60.0)).abs() < 1e-12 * 100.0);
    // NPSP is NPSH × ρ g₀.
    assert!((try_npsp_available(&s).unwrap() - h * 1141.0 * G0).abs() < 1e-9 * 2.5e5);
}

#[test]
fn c109_velocity_head_boundary() {
    // TN D-7451 p. 13: static pressure = vapor pressure at NPSH = velocity head.
    // Choose V so that V²/(2 g₀) equals NPSH_a.
    let s = FeedState { p_ullage: 2.0e5, rho: 1141.0, accel: G0, height: 5.0, dp_loss: 0.2e5, p_vapor: 1.6e5, velocity: 0.0 };
    let h = try_npsh_available(&s).unwrap();
    let v = (2.0 * G0 * h).sqrt();
    let at = FeedState { velocity: v, ..s };
    let ps = try_inlet_static_pressure(&at).unwrap();
    println!("C109: NPSH {h:.6} m = velocity head at V = {v:.6} m/s: inlet static {ps:.6} Pa, vapor {} Pa", s.p_vapor);
    assert!((ps - s.p_vapor).abs() < 1e-9 * s.p_vapor);
    assert!(try_inlet_boils(&FeedState { velocity: v * 1.001, ..s }).unwrap());
    assert!(!try_inlet_boils(&FeedState { velocity: v * 0.999, ..s }).unwrap());
}

/// J-2 LOX pump required NPSH at 91.6 K from TN D-7451 Table 2 (analog).
fn j2_table() -> RequiredNpsh {
    let src = yaml("data/reference/c109/sources.yaml");
    let rec = src["records"].as_sequence().unwrap().iter().find(|r| r["id"] == "j2_lox_pump_npsh").unwrap();
    assert_eq!(rec["analog"].as_bool(), Some(true));
    let vals = rec["values"].as_sequence().unwrap();
    let get = |name: &str, q: f64| vals.iter().find(|v| v["name"] == name && v["flow_coefficient_m3_per_rev"].as_f64() == Some(q)).unwrap();
    let mut pts = vec![];
    let mut temp = None;
    for q in [1.05e-3, 1.12e-3] {
        let thermo = get("thermodynamic_effect_on_npsh", q);
        temp = thermo["temperature_K"].as_f64();
        let cold = get("npsh_without_thermodynamic_effects", q)["value"].as_f64().unwrap();
        pts.push((q, cold - thermo["value"].as_f64().unwrap()));
    }
    RequiredNpsh::try_new(temp.unwrap(), pts).unwrap()
}

#[test]
fn c109_required_npsh_and_margin() {
    let t = j2_table();
    println!("C109: J-2 LOX required NPSH at {} K: {:?}", t.temperature, t.points);
    assert!((t.try_at(1.05e-3, 91.6).unwrap() - (5.98 - 1.77)).abs() < 1e-12);
    assert!((t.try_at(1.12e-3, 91.6).unwrap() - (7.19 - 1.70)).abs() < 1e-12);
    let mid = t.try_at(1.085e-3, 91.6).unwrap();
    assert!((mid - 0.5 * ((5.98 - 1.77) + (7.19 - 1.70))).abs() < 1e-12);
    // Outside the data: error, no extrapolation.
    assert!(matches!(t.try_at(1.21e-3, 91.6), Err(InputError::OutOfDomain(_))));
    assert!(matches!(t.try_at(1.0e-3, 91.6), Err(InputError::OutOfDomain(_))));
    assert!(matches!(t.try_at(1.08e-3, 95.0), Err(InputError::OutOfDomain(_))));
    // Margin: the static case above against the table (positive), and a
    // starved inlet (negative).
    let s = FeedState { p_ullage: 1.2e5, rho: 1141.0, accel: G0, height: 1.0, dp_loss: 0.1e5, p_vapor: 1.05e5, velocity: 3.0 };
    let m = try_npsh_margin(&s, &t, 1.08e-3, 91.6).unwrap();
    let hand = (1.2e5 + 1141.0 * G0 * 1.0 - 0.1e5 - 1.05e5) / (1141.0 * G0) - t.try_at(1.08e-3, 91.6).unwrap();
    println!("C109: margin {m:.6} m (by hand {hand:.6} m)");
    assert!((m - hand).abs() < 1e-12 && m < 0.0);
    let ok = FeedState { p_ullage: 2.5e5, ..s };
    assert!(try_npsh_margin(&ok, &t, 1.08e-3, 91.6).unwrap() > 0.0);
}

#[test]
fn c109_illegal_inputs() {
    let s = FeedState { p_ullage: 2.0e5, rho: 1141.0, accel: G0, height: 5.0, dp_loss: 0.0, p_vapor: 1.0e5, velocity: 1.0 };
    for bad in [FeedState { rho: 0.0, ..s }, FeedState { p_ullage: -1.0, ..s }, FeedState { height: -0.1, ..s }, FeedState { dp_loss: -1.0, ..s }, FeedState { p_vapor: -1.0, ..s }, FeedState { velocity: -1.0, ..s }] {
        assert!(matches!(try_npsh_available(&bad), Err(InputError::OutOfDomain(_))), "{bad:?}");
    }
    assert!(matches!(try_npsh_available(&FeedState { accel: f64::NAN, ..s }), Err(InputError::NotFinite(_))));
    assert!(matches!(RequiredNpsh::try_new(91.6, vec![]), Err(InputError::OutOfDomain(_))));
    assert!(matches!(RequiredNpsh::try_new(91.6, vec![(1.0, 2.0), (1.0, 3.0)]), Err(InputError::OutOfDomain(_))));
    assert!(matches!(RequiredNpsh::try_new(91.6, vec![(1.0, -2.0)]), Err(InputError::OutOfDomain(_))));
    assert!(matches!(RequiredNpsh::try_new(0.0, vec![(1.0, 2.0)]), Err(InputError::OutOfDomain(_))));
}
