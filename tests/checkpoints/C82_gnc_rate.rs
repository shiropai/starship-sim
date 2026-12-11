//! C82 part 4 — GNC rate against the highest modelled controlled mode.
//! Pass: (1) the first slosh mode of a full 9 m tank (NASA SP-106 eq. 2.19,
//! C20) at the IMU's full-scale acceleration of 40 g (sensors.yaml, LN-200
//! analog; a larger acceleration could not even be measured) is at most one
//! tenth of the Nyquist frequency of sim.gnc_rate, so every slosh mode the
//! vehicle can experience is resolved with margin; (2) sim.gnc_rate equals
//! the rate at which the Ares I navigation fed flight control (Norris et al.,
//! AIAA 2007, NTRS 20080048254 p. 2) and its Nyquist frequency equals the
//! 25 Hz the Ares I-X flight control could resolve (Brandon et al., NTRS
//! 20080040163 p. 8), both recorded in the gnc_rate evidence. Structural
//! bending is not modelled (rigid bodies), so it is not a controlled mode
//! here; the evidence states this.

use starship_core::fluid::slosh::try_first_mode_omega;

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap()
}

#[test]
fn c82_gnc_rate_resolves_slosh() {
    let v = yaml("vehicle.yaml");
    let rate = v["sim"]["gnc_rate"]["value"].as_f64().unwrap();
    let radius = 0.5 * v["ship"]["diameter"]["value"].as_f64().unwrap();
    let s = yaml("sensors.yaml");
    let imu = s["sensors"].as_sequence().unwrap().iter().find(|x| x["id"].as_str() == Some("ss_imu_accel_axial")).unwrap();
    let a_max = imu["range_max"]["value"].as_f64().unwrap();
    assert_eq!(imu["range_max"]["status"].as_str(), Some("analog"));
    // Deep tank (depth = 10 radii): tanh → 1, the highest frequency for a given acceleration.
    let f = try_first_mode_omega(a_max, radius, 10.0 * radius).unwrap() / (2.0 * std::f64::consts::PI);
    let nyquist = 0.5 * rate;
    println!("C82: GNC {rate} Hz (Nyquist {nyquist} Hz); first slosh mode of a 9 m tank at the IMU full scale {:.0} m/s²: {f:.2} Hz = {:.3} of Nyquist", a_max, f / nyquist);
    assert!(f <= 0.1 * nyquist);
    let ev = v["sim"]["gnc_rate"]["evidence"].as_str().unwrap();
    for k in ["20080048254", "20080040163", "rigid"] {
        assert!(ev.contains(k), "gnc_rate evidence must cite {k}");
    }
    assert_eq!(nyquist, 25.0);
}
