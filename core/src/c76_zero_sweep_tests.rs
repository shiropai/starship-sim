//! C76, moved here from tests/checkpoints/C76_swept_cylinder_heating.rs by C113
//! (review 12-28-b); inputs, numbers and band are the ones that file had.
//!
//! The report's enthalpies count from 298.15 K, so the still air ahead of the
//! vehicle, colder than that, has a small negative enthalpy. The checked
//! `try_tauber_swept_cylinder` refuses a negative enthalpy (its zero is 0 K);
//! the comparison therefore calls the formula itself, which only the crate can.

#[cfg(test)]
use crate::env::us1976::at_geometric;
#[cfg(test)]
use crate::thermo::stagnation::tauber_swept_cylinder;

#[test]
fn c76_zero_sweep_within_decision_band_of_fay_riddell() {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("../../data/reports/stagnation_heating.json")).unwrap();
    let rn = json["nose_radius_m"].as_f64().unwrap();
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for c in json["cases"].as_array().unwrap() {
        let z = c["altitude_m"].as_f64().unwrap();
        let v = c["velocity_m_s"].as_f64().unwrap();
        let h_s = c["h_stag_J_kg"].as_f64().unwrap();
        let h_w = c["h_wall_J_kg"].as_f64().unwrap();
        let rho = at_geometric(z).unwrap().density;
        let h_inf = h_s - 0.5 * v * v;
        let q_sphere = std::f64::consts::SQRT_2 * tauber_swept_cylinder(rho, v, rn, 0.0, h_inf, h_w);
        let ratio = q_sphere / c["q_fay_riddell_W_m2"].as_f64().unwrap();
        lo = lo.min(ratio);
        hi = hi.max(ratio);
    }
    println!("C76: eq. (41) × √2 / Fay–Riddell = {lo:.3} … {hi:.3} (decision 0009 band 0.75 … 1.25)");
    assert!(lo >= 0.75 && hi <= 1.25);
}
