// Moment that turns the Ship (C136_closed_loop_method.md, section 4):
// M = I·ω̇ + ω × (I·ω) about the axes of the body, x to the nose, z to the
// windward side, y nose up. The slow turning of the velocity itself is left out.
#![allow(dead_code)]

use super::entry_given::json;
use nalgebra::{Matrix3, Vector3};
use serde_json::Value;
use starship_core::gnc::entry_free::Angles;
use starship_core::gnc::entry_turn::Swing;

/// One arrangement of the parts: its centre of mass (z towards the leeward side)
/// and its own inertia about it.
#[derive(Clone, Debug)]
pub struct Arrangement {
    pub name: String,
    pub x: f64,
    pub z: f64,
    pub inertia: Matrix3<f64>,
}

impl Arrangement {
    pub fn read(v: &Value) -> Self {
        let n = |k: &str| v[k].as_f64().unwrap();
        Self {
            name: format!("{} {}", v["end"].as_str().unwrap(), v["height"].as_str().unwrap()),
            x: n("x"),
            z: n("z_leeward"),
            inertia: Matrix3::new(n("Ixx"), 0.0, -n("Ixz"), 0.0, n("Iyy"), 0.0, -n("Ixz"), 0.0, n("Izz")),
        }
    }
}

/// The four arrangements of every entry mass, in the order of the masses of part 1.
pub fn arrangements() -> Vec<(f64, Vec<Arrangement>)> {
    let d = json("reference/c136/inertia.json");
    d["cases"].as_array().unwrap().iter().map(|c| (c["entry_mass"].as_f64().unwrap(), c["arrangements"].as_array().unwrap().iter().map(Arrangement::read).collect())).collect()
}

/// Rate [rad/s] and its derivative on the axes of the body. The bank turns about
/// the velocity, which lies at (cos α, 0, sin α).
pub fn rates(a: &Angles) -> (Vector3<f64>, Vector3<f64>) {
    let Swing { angle, rate, acceleration } = a.alpha;
    let [alpha, pitch, push] = [angle, rate, acceleration].map(f64::to_radians);
    let (about, turned) = (Vector3::new(alpha.cos(), 0.0, alpha.sin()), Vector3::new(-alpha.sin(), 0.0, alpha.cos()));
    let rate = Vector3::y() * pitch + about * a.bank.rate;
    (rate, Vector3::y() * push + about * a.bank.acceleration + turned * (pitch * a.bank.rate))
}

/// [N m]: roll, pitch (nose up), yaw.
pub fn turning_moment(inertia: &Matrix3<f64>, a: &Angles) -> Vector3<f64> {
    let (w, dw) = rates(a);
    inertia * dw + w.cross(&(inertia * w))
}
