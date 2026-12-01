//! C19 — Tank thermodynamics: closed tank (spec §13.3).
//! Pass: with heat flowing in and propellant evaporating, total mass drift is
//! < 1e−6 and total energy equals initial energy plus integrated heat within
//! 1e−6 (relative), over a long run; with no heat input the energy is exactly
//! constant. Property values are test inputs (order of magnitude of a
//! cryogenic liquid), not sourced propellant data.

use starship_core::thermo::tank::{step, TankProps, TankState};

#[test]
fn c19_closed_tank_conserves_mass_and_energy() {
    let p = TankProps { c_l: 1700.0, c_v: 650.0, latent: 2.0e5, f_evap: 0.3, t_ref: 90.0 };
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
    println!("C19: 1 h heated closed tank: evaporated {:.1} kg, T_l {:.3} K, T_g {:.2} K; max mass drift {dm:.1e}, max energy drift {de:.1e}", s0.m_l - s.m_l, s.t_l, s.t_g);
    assert!(dm < 1e-6 && de < 1e-6);
    assert!(s.m_l < s0.m_l, "heating must evaporate liquid");

    // Adiabatic: nothing changes.
    let mut a = s0;
    for _ in 0..1000 {
        a = step(&a, &p, dt, 0.0, 0.0);
    }
    assert_eq!(a, s0);
}
