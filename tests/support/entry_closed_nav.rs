// The inertial unit of data/sensors.yaml for the closed loop (starship_core::gnc::closed::nav).

use super::entry_c50::yaml;
use starship_core::gnc::closed::nav::{Axis, Unit};

/// 1σ of each axis at the entry [m, m/s]: those of C137.
const POSITION: f64 = 10.0;
const SPEED: f64 = 0.1;

pub fn unit() -> Unit {
    let file = yaml("sensors.yaml");
    let all = file["sensors"].as_sequence().unwrap();
    let read = |id: &str, field: &str| all.iter().find(|s| s["id"].as_str() == Some(id)).unwrap()[field]["value"].as_f64().unwrap_or_else(|| panic!("{id}.{field}"));
    let axis = |id: &str, unit: f64| Axis {
        rate: read(id, "sample_rate"),
        noise: read(id, "noise_sigma") * unit,
        quantum: read(id, "quantum") * unit,
        full_scale: read(id, "range_max") * unit,
        bias: read(id, "bias_turn_on") * unit,
        bias_walk: read(id, "bias_random_walk") * unit,
    };
    Unit { gyro: axis("ss_imu_rate_roll", 1f64.to_radians()), accelerometer: axis("ss_imu_accel_axial", 1.0), fix: read("ss_nav_altitude", "noise_sigma"), position: POSITION, speed: SPEED }
}
