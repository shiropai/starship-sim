//! C113: the checked functions with `unwrap`, under the names the formulas have
//! in the tests. A test that passes a bad value stops here with the error.
#![allow(dead_code)]

use nalgebra::Vector3;
use starship_core::aero::flapped_body::{self, Blocker};
use starship_core::aero::{newtonian, rarefied};
use starship_core::env::{earth, gravity};
use starship_core::physics::{self, BodyState, ContactParams, Plane};
use starship_core::raptor::nozzle;
use starship_core::thermo::catalytic::{try_crossover_temperatures, ArrheniusFit};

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

/// A module of the crate with its unchecked functions replaced by the checked
/// ones: a local name goes before the same name from the glob import.
/// `None` still means "outside the table", as in the unchecked function.
pub mod wind {
    pub use starship_core::env::wind::*;

    pub fn mean_wind(levels: &[WindLevel], z: f64, lat: f64) -> Option<MeanWind> {
        try_mean_wind(levels, z, lat).ok()
    }
    pub fn turbulence_at(rows: &[TurbulenceRow], z: f64) -> Option<TurbulenceRow> {
        try_turbulence_at(rows, z).ok()
    }
    pub fn nasa1997_magnitude(k: f64, sigma: f64, scale: f64, dm: f64) -> f64 {
        try_nasa1997_magnitude(k, sigma, scale, dm).unwrap()
    }
    pub fn flight_day_mean_wind(era5: &[Era5Level], era5_flag: &'static str, z: f64, lat: f64) -> Option<MeanWind> {
        try_flight_day_mean_wind(era5, era5_flag, z, lat).ok()
    }
    pub trait Gusts {
        fn step(&mut self, p: &TurbulenceRow, airspeed: f64, dt: f64) -> [f64; 3];
    }
    impl Gusts for DrydenGenerator {
        fn step(&mut self, p: &TurbulenceRow, airspeed: f64, dt: f64) -> [f64; 3] {
            self.try_step(p, airspeed, dt).unwrap()
        }
    }
}

pub mod dispersion {
    pub use starship_core::env::dispersion::*;
    use starship_core::env::wind::{MeanWind, WindLevel};

    pub fn sigma_rel(rows: &[CvRow], h_km: f64) -> Option<f64> {
        try_sigma_rel(rows, h_km).ok()
    }
    pub fn dispersed_wind(levels: &[WindLevel], d: &WindDispersion, z: f64, lat: f64) -> Option<MeanWind> {
        try_dispersed_wind(levels, d, z, lat).ok()
    }
}

pub mod nrlmsise00 {
    pub use starship_core::env::nrlmsise00::*;

    pub fn gtd7(input: &Input, sw: &Switches) -> Output {
        try_gtd7(input, sw).unwrap()
    }
}

pub mod us1976 {
    pub use starship_core::env::us1976::*;

    pub fn geopotential(z: f64) -> f64 {
        try_geopotential(z).unwrap()
    }
    pub fn viscosity(t: f64) -> f64 {
        try_viscosity(t).unwrap()
    }
}

pub mod staging {
    use nalgebra::Matrix3;
    use starship_core::physics::BodyState;
    pub use starship_core::vehicle::staging::*;

    pub fn stack_inertia(parts: &[Part]) -> Matrix3<f64> {
        try_stack_inertia(parts).unwrap()
    }
    pub fn separate(stack: &BodyState, parts: &[Part]) -> Vec<BodyState> {
        try_separate(stack, parts).unwrap()
    }
}

pub mod supervisor {
    pub use starship_core::tower::supervisor::*;

    pub fn closing_time(s: &Settings) -> f64 {
        try_closing_time(s).unwrap()
    }
    pub fn run(s: &Settings, inj: Injection) -> Outcome {
        try_run(s, inj).unwrap()
    }
}

pub mod stagnation {
    pub use starship_core::thermo::stagnation::*;

    pub fn sutton_graves(k: f64, p_s: f64, r_n: f64, h_s: f64, h_w: f64) -> f64 {
        try_sutton_graves(k, p_s, r_n, h_s, h_w).unwrap()
    }
    pub fn tauber_swept_cylinder(rho: f64, v: f64, r: f64, sweep: f64, h_inf: f64, h_w: f64) -> f64 {
        try_tauber_swept_cylinder(rho, v, r, sweep, h_inf, h_w).unwrap()
    }
    pub fn radiative_equilibrium_flux(eps: f64, t: f64) -> f64 {
        try_radiative_equilibrium_flux(eps, t).unwrap()
    }
}

pub mod conduction {
    pub use starship_core::thermo::conduction::*;

    pub trait Conduction: Sized {
        fn uniform(thickness: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self;
        fn graded(dx0: f64, r: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self;
        fn centres(&self) -> Vec<f64>;
        fn step(&mut self, dt: f64, q_in: f64);
        fn energy(&self, t_ref: f64) -> f64;
    }
    impl Conduction for Wall {
        fn uniform(thickness: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
            Wall::try_uniform(thickness, cells, k, rho, cp, t0).unwrap()
        }
        fn graded(dx0: f64, r: f64, cells: usize, k: f64, rho: f64, cp: f64, t0: f64) -> Self {
            Wall::try_graded(dx0, r, cells, k, rho, cp, t0).unwrap()
        }
        fn centres(&self) -> Vec<f64> {
            self.try_centres().unwrap()
        }
        fn step(&mut self, dt: f64, q_in: f64) {
            self.try_step(dt, q_in).unwrap()
        }
        fn energy(&self, t_ref: f64) -> f64 {
            self.try_energy(t_ref).unwrap()
        }
    }
}

pub mod tank {
    pub use starship_core::thermo::tank::*;

    pub fn step(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64) -> TankState {
        try_step(s, p, dt, q_l, q_g).unwrap()
    }
    pub fn step_open(s: &TankState, p: &TankProps, dt: f64, q_l: f64, q_g: f64, f: &Flows) -> TankState {
        try_step_open(s, p, dt, q_l, q_g, f).unwrap()
    }
    pub trait Contents {
        fn energy(&self, p: &TankProps) -> f64;
        fn mass(&self) -> f64;
        fn pressure(&self, p: &TankProps) -> f64;
        fn outflow_enthalpy(&self, p: &TankProps) -> f64;
    }
    impl Contents for TankState {
        fn energy(&self, p: &TankProps) -> f64 {
            self.try_energy(p).unwrap()
        }
        fn mass(&self) -> f64 {
            self.try_mass().unwrap()
        }
        fn pressure(&self, p: &TankProps) -> f64 {
            self.try_pressure(p).unwrap()
        }
        fn outflow_enthalpy(&self, p: &TankProps) -> f64 {
            self.try_outflow_enthalpy(p).unwrap()
        }
    }
}

pub mod sensors {
    pub use starship_core::sensors::*;

    pub trait Readings: Sized {
        fn new(spec: SensorSpec, seed: u64) -> Self;
        fn measure(&mut self, truth: f64) -> f64;
        fn update(&mut self, t: f64, truth: f64) -> Option<f64>;
        fn update_step(&mut self, step: u64, steps_per_second: u64, truth: f64) -> Option<f64>;
    }
    impl Readings for Sensor {
        fn new(spec: SensorSpec, seed: u64) -> Self {
            Sensor::try_new(spec, seed).unwrap()
        }
        fn measure(&mut self, truth: f64) -> f64 {
            self.try_measure(truth).unwrap()
        }
        fn update(&mut self, t: f64, truth: f64) -> Option<f64> {
            self.try_update(t, truth).unwrap()
        }
        fn update_step(&mut self, step: u64, steps_per_second: u64, truth: f64) -> Option<f64> {
            self.try_update_step(step, steps_per_second, truth).unwrap()
        }
    }
}

pub mod tps {
    pub use starship_core::thermo::tps::*;

    pub trait Curve {
        fn eval(&self, v: f64) -> f64;
    }
    impl Curve for Table1 {
        fn eval(&self, v: f64) -> f64 {
            self.try_eval(v).unwrap()
        }
    }
    pub trait Conductivity {
        fn eval(&self, temp: f64, p: f64) -> f64;
    }
    impl Conductivity for ConductivityTable {
        fn eval(&self, temp: f64, p: f64) -> f64 {
            self.try_eval(temp, p).unwrap()
        }
    }
}

pub fn loads(panels: &[Panel], blockers: &[Blocker], v_hat: &Vector3<f64>, reference: &Vector3<f64>) -> flapped_body::Loads {
    flapped_body::try_loads(panels, blockers, v_hat, reference).unwrap()
}
pub fn contact_signature(s: &BodyState, points: &[Vector3<f64>], plane: &Plane, p: &ContactParams) -> u64 {
    physics::try_contact_signature(s, points, plane, p).unwrap()
}
pub fn crossover_temperatures(first: &[ArrheniusFit], second: &[ArrheniusFit]) -> Vec<f64> {
    try_crossover_temperatures(first, second).unwrap()
}
