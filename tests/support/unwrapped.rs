//! C113: the checked functions with `unwrap`, under the names the formulas have
//! in the tests. A test that passes a bad value stops here with the error.
#![allow(dead_code)]

use nalgebra::Vector3;
use starship_core::aero::{newtonian, rarefied};
use starship_core::env::{earth, gravity};
use starship_core::raptor::nozzle;

pub use newtonian::Panel;
pub use rarefied::Bridge;

pub fn area_ratio(m: f64, gamma: f64) -> f64 {
    nozzle::try_area_ratio(m, gamma).unwrap()
}
pub fn mach_from_area_ratio(eps: f64, gamma: f64, supersonic: bool) -> f64 {
    nozzle::try_mach_from_area_ratio(eps, gamma, supersonic).unwrap()
}
pub fn pressure_ratio(m: f64, gamma: f64) -> f64 {
    nozzle::try_pressure_ratio(m, gamma).unwrap()
}
pub fn temperature_ratio(m: f64, gamma: f64) -> f64 {
    nozzle::try_temperature_ratio(m, gamma).unwrap()
}
pub fn thrust_coefficient(eps: f64, gamma: f64, pc: f64, pa: f64) -> f64 {
    nozzle::try_thrust_coefficient(eps, gamma, pc, pa).unwrap()
}
pub fn cp_max(mach: f64, gamma: f64) -> f64 {
    newtonian::try_cp_max(mach, gamma).unwrap()
}
pub fn panel_cp(p: &Panel, v_hat: &Vector3<f64>, cpm: f64) -> f64 {
    newtonian::try_panel_cp(p, v_hat, cpm).unwrap()
}
pub fn newton_force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64) -> (Vector3<f64>, Vector3<f64>) {
    newtonian::try_force_over_q(panels, v_hat, mach, gamma).unwrap()
}
pub fn sphere(r: f64, n_lat: usize, n_lon: usize) -> Vec<Panel> {
    newtonian::try_sphere(r, n_lat, n_lon).unwrap()
}
pub fn cylinder(r: f64, len: f64, n_len: usize, n_circ: usize) -> Vec<Panel> {
    newtonian::try_cylinder(r, len, n_len, n_circ).unwrap()
}
pub fn bridge(kn: f64, b: &Bridge) -> f64 {
    rarefied::try_bridge(kn, b).unwrap()
}
#[allow(clippy::too_many_arguments)]
pub fn bridged_force_over_q(panels: &[Panel], v_hat: &Vector3<f64>, mach: f64, gamma: f64, s: f64, tau: f64, kn: f64, b: &Bridge) -> Vector3<f64> {
    rarefied::try_force_over_q(panels, v_hat, mach, gamma, s, tau, kn, b).unwrap()
}
pub fn point_mass(r: &Vector3<f64>) -> Vector3<f64> {
    gravity::try_point_mass(r).unwrap()
}
pub fn accel(r: &Vector3<f64>) -> Vector3<f64> {
    gravity::try_accel(r).unwrap()
}
pub fn normal_gravity(lat: f64) -> f64 {
    earth::try_normal_gravity(lat).unwrap()
}
pub fn geopotential_height(z: f64, lat: f64) -> f64 {
    earth::try_geopotential_height(z, lat).unwrap()
}
pub fn geometric_height(h: f64, lat: f64) -> f64 {
    earth::try_geometric_height(h, lat).unwrap()
}
