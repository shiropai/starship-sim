// Panel aerodynamics, tabulated density and start state shared by the C50 tests.
#![allow(dead_code)]

#[path = "unwrapped.rs"]
mod unwrapped;
use unwrapped::{cylinder, newton_force_over_q as force_over_q};
use nalgebra::Vector3;
use starship_core::check::InputError;
use starship_core::env::earth::WGS84_A;
use starship_core::gnc::entry::DensityModel;
use starship_core::gnc::entry3d::{ellipsoid_height, try_from_spherical, State3};

/// CL, CD at angle of attack α from the panel model (reference area = sref).
pub fn aero(len: f64, dia: f64, alpha_deg: f64, sref: f64) -> (f64, f64) {
    let panels = cylinder(0.5 * dia, len, 60, 72);
    let a = alpha_deg.to_radians();
    // Body axis +x; flow at α in the x–z plane, coming from −x/+z towards the belly (−z side faces flow).
    let v = Vector3::new(a.cos(), 0.0, a.sin());
    let (f, _) = force_over_q(&panels, &v, 20.0, 1.4);
    let drag = f.dot(&v);
    let lift_dir = Vector3::new(-a.sin(), 0.0, a.cos());
    (f.dot(&lift_dir) / sref, drag / sref)
}

/// Top of the density table [m]. A lift-up entry can climb back above the
/// 121.92 km interface, so the table goes far beyond it.
pub const TABLE_TOP_M: usize = 400_000;

/// ln(density) of an atmosphere every metre from 0 to `TABLE_TOP_M`, linear in
/// between: the predictor asks for the density millions of times.
pub struct Table(Vec<f64>);

impl Table {
    pub fn new(atm: &dyn DensityModel) -> Table {
        Table((0..=TABLE_TOP_M).map(|h| atm.try_density(h as f64).unwrap().ln()).collect())
    }
}

impl DensityModel for Table {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        if !(h >= 0.0 && h < TABLE_TOP_M as f64) {
            return Err(InputError::OutOfDomain("h"));
        }
        let i = h as usize;
        Ok((self.0[i] + (h - i as f64) * (self.0[i + 1] - self.0[i])).exp())
    }
}

/// Where and how an entry starts: geocentric latitude, longitude and heading
/// of the Earth-relative velocity from north [deg], height above the
/// ellipsoid [m], Earth-relative speed [m/s], and flight-path angle [deg] as
/// measured, asin(height rate / speed) with the height above the ellipsoid.
#[derive(Clone, Copy)]
pub struct Start {
    pub lat: f64,
    pub lon: f64,
    pub heading: f64,
    pub h: f64,
    pub v: f64,
    pub gamma: f64,
}

/// Rate of the height above the ellipsoid [m/s].
pub fn height_rate(s: &State3) -> f64 {
    let dt = 1e-2;
    (ellipsoid_height(&(s.r + s.v * dt)) - ellipsoid_height(&(s.r - s.v * dt))) / (2.0 * dt)
}

/// State whose height rate above the ellipsoid is v·sin γ. `entry3d` measures
/// its angle from the geocentric horizontal, so it is corrected here.
pub fn start_state(p: &Start) -> State3 {
    let lat = p.lat.to_radians();
    let on_surface = try_from_spherical(lat, p.lon.to_radians(), WGS84_A, 0.0, 0.0, 0.0).unwrap();
    let r = WGS84_A - ellipsoid_height(&on_surface.r) + p.h;
    let mut gamma = p.gamma.to_radians();
    for _ in 0..5 {
        let s = try_from_spherical(lat, p.lon.to_radians(), r, p.v, gamma, p.heading.to_radians()).unwrap();
        gamma += (p.v * p.gamma.to_radians().sin() - height_rate(&s)) / (p.v * gamma.cos());
    }
    try_from_spherical(lat, p.lon.to_radians(), r, p.v, gamma, p.heading.to_radians()).unwrap()
}
