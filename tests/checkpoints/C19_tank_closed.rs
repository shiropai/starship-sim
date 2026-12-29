//! C19 — Tank thermodynamics (spec §13.3; first-law closure with outflow and
//! pV work added for C80).
//! Pass: (1) closed tank — with heat flowing in and propellant evaporating,
//! total mass drift < 1e−6 and total energy equals initial energy plus the
//! integrated heat within 1e−6 (relative) over one hour; with no heat input
//! the state does not change; (2) open tank — draining liquid to the engine
//! while pressurant enters the ullage and heat flows in, the tank energy
//! equals the initial energy plus ∫(Q − ṁ_out h_out + ṁ_p h_p) dt within
//! 1e−6 (relative) and mass equals initial mass plus ∫(ṁ_p − ṁ_out) dt within
//! 1e−9, the ullage pressure follows the ideal-gas law, and draining without
//! pressurant lowers the pressure. Property values are test inputs (order of
//! a cryogenic oxygen tank) except the oxygen properties, which come from
//! data/fluid_properties.yaml (NIST reference EOS via CoolProp, C80): liquid
//! cp, vapour cv, latent internal energy, liquid density, gas constant.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::tank::{step, step_open, Contents, Flows, TankProps, TankState};
#[path = "../support/gates.rs"]
mod gates;

fn props() -> TankProps {
    let d: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/fluid_properties.yaml")).unwrap()).unwrap();
    let o = |k: &str| {
        assert_eq!(d["oxygen"][k]["status"].as_str(), Some("sourced"), "{k}");
        d["oxygen"][k]["value"].as_f64().unwrap()
    };
    // f_evap (share of liquid heat that evaporates), t_ref and the tank volume are test inputs.
    TankProps {
        c_l: o("liquid_cp"),
        c_v: o("vapor_cv"),
        latent: o("latent_internal_energy"),
        f_evap: 0.3,
        t_ref: 90.0,
        rho_l: o("liquid_density"),
        r_gas: o("gas_constant"),
        v_tank: 140.0,
    }
}

#[test]
fn c19_closed_tank_conserves_mass_and_energy() {
    let p = props();
    let s0 = TankState { m_l: 1.0e5, t_l: 91.0, m_g: 500.0, t_g: 120.0 };
    let (q_l, q_g) = (5.0e4, 1.0e4);
    let dt = 0.05;
    let n = 72_000; // one hour
    let mut s = s0;
    let (mut dm, mut de) = (0.0f64, 0.0f64);
    for i in 1..=n {
        s = step(&s, &p, dt, q_l, q_g);
        let t = i as f64 * dt;
        dm = dm.max((s.mass() - s0.mass()).abs() / s0.mass());
        let expect = s0.energy(&p) + (q_l + q_g) * t;
        de = de.max((s.energy(&p) - expect).abs() / expect.abs());
    }
    println!("C19: 1 h heated closed tank: evaporated {:.1} kg, T_l {:.3} K, T_g {:.2} K, p {:.0} → {:.0} Pa; max mass drift {dm:.1e}, max energy drift {de:.1e}", s0.m_l - s.m_l, s.t_l, s.t_g, s0.pressure(&p), s.pressure(&p));
    gates::gate("C19.closed_tank_mass_drift", dm);
    gates::gate("C19.closed_tank_energy_drift", de);
    assert!(dm < 1e-6 && de < 1e-6);
    assert!(s.m_l < s0.m_l, "heating must evaporate liquid");

    // Adiabatic: nothing changes.
    let mut a = s0;
    for _ in 0..1000 {
        a = step(&a, &p, dt, 0.0, 0.0);
    }
    assert_eq!(a, s0);
}

#[test]
fn c19_open_tank_first_law_closes() {
    let p = props();
    let s0 = TankState { m_l: 1.0e5, t_l: 91.0, m_g: 500.0, t_g: 120.0 };
    let (q_l, q_g) = (5.0e4, 1.0e4);
    // Pressurant: gas at 300 K on the e_g scale (c_v (T − T_r) + Δ) plus R T flow work.
    let h_p = p.c_v * (300.0 - p.t_ref) + p.latent + p.r_gas * 300.0;
    let f = Flows { mdot_out: 100.0, mdot_press: 0.8, h_press: h_p };
    let dt = 0.01;
    let n = 60_000; // 600 s, drains 60 t
    let mut s = s0;
    let (mut e_in, mut m_in) = (0.0f64, 0.0f64);
    let (mut de, mut dm) = (0.0f64, 0.0f64);
    for _ in 0..n {
        let h0 = s.outflow_enthalpy(&p);
        let next = step_open(&s, &p, dt, q_l, q_g, &f);
        let h1 = next.outflow_enthalpy(&p);
        // Boundary energy over the step (trapezoid; h_out varies smoothly).
        e_in += dt * (q_l + q_g + f.mdot_press * h_p - f.mdot_out * 0.5 * (h0 + h1));
        m_in += dt * (f.mdot_press - f.mdot_out);
        s = next;
        de = de.max((s.energy(&p) - (s0.energy(&p) + e_in)).abs() / s0.energy(&p).abs());
        dm = dm.max((s.mass() - (s0.mass() + m_in)).abs() / s0.mass());
        let v_g = p.v_tank - s.m_l / p.rho_l;
        assert!((s.pressure(&p) - s.m_g * p.r_gas * s.t_g / v_g).abs() <= 1e-12 * s.pressure(&p));
    }
    println!(
        "C19: open tank 600 s: drained {:.0} kg, pressurant {:.0} kg, p {:.0} → {:.0} Pa, T_g {:.1} K; max energy closure error {de:.1e}, mass {dm:.1e}",
        s0.m_l - s.m_l,
        s.m_g - s0.m_g,
        s0.pressure(&p),
        s.pressure(&p),
        s.t_g
    );
    gates::gate("C19.open_tank_energy_closure", de);
    gates::gate("C19.open_tank_mass_closure", dm);
    assert!(de < 1e-6 && dm < 1e-9);
    // Draining with no pressurant and no heat: the ullage expands, pressure falls.
    let mut d = s0;
    for _ in 0..1000 {
        d = step_open(&d, &p, 0.01, 0.0, 0.0, &Flows { mdot_out: 100.0, ..Flows::default() });
    }
    assert!(d.pressure(&p) < s0.pressure(&p) && d.t_g < s0.t_g, "unpressurised draining must lower ullage pressure and temperature");
}
