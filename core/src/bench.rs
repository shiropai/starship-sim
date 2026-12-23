//! Performance-budget workload (spec §11.4, C48).
//!
//! `PoweredStep` performs the work of one 1 ms powered-flight physics step of
//! the full vehicle: 42 Raptor L0 lookups (thrust and flow, summed as forces
//! and torques), US1976 atmosphere, aero coefficient-table lookups, J2
//! gravity, four slosh pendulums, a 6DOF RK4 step, and ten 0.1 ms contact
//! sub-steps with event location. `CoastStep` is one 50 ms vacuum step.
//! Engine parameters are passed in from vehicle.yaml by the caller; nothing
//! here is vehicle data.
//!
//! C92 (Duet D-15): the loads (engines, atmosphere, aerodynamics, gravity) are
//! evaluated at every RK4 stage from that stage's time and state, not frozen
//! over the step; the airspeed is the velocity relative to the atmosphere that
//! turns with the Earth, v − ω×r (ω = WGS84_OMEGA about the ECI z axis,
//! `env::earth`). Errors pass up as `Result` and leave the wasm exports as JS
//! exceptions.

use crate::aero::table::CoeffTable;
use crate::check::InputError;
use crate::env::earth::{WGS84_A, WGS84_OMEGA};
use crate::env::{gravity, us1976};
use crate::fluid::slosh::SloshPendulum;
use crate::physics::{contact_gaps, contact_signature, plane_contact, try_derivative, try_rk4_step, try_rk4_substeps_events, BodyDeriv, BodyState, ContactParams, Loads, Plane};
use crate::raptor::l0::L0Table;
use crate::raptor::l1::L1Params;
use nalgebra::{Matrix3, Vector3};
use wasm_bindgen::prelude::*;

const ENGINES: usize = 42;

#[wasm_bindgen]
pub struct PoweredStep {
    l0: L0Table,
    aero: CoeffTable,
    slosh: [SloshPendulum; 4],
    state: BodyState,
    inertia: Matrix3<f64>,
    inv: Matrix3<f64>,
    mounts: Vec<Vector3<f64>>,
    /// Unit thrust direction of each engine (fixed, so normalised once).
    dirs: Vec<Vector3<f64>>,
    contact_points: Vec<Vector3<f64>>,
    contact: ContactParams,
    t: f64,
}

#[wasm_bindgen]
impl PoweredStep {
    /// `p` = L1 parameters in the order of `L1Params` (18 values).
    #[wasm_bindgen(constructor)]
    pub fn new(p: &[f64]) -> PoweredStep {
        assert_eq!(p.len(), 18);
        let lp = L1Params {
            throat_area: p[0], area_ratio: p[1], chamber_pressure: p[2], mixture_ratio: p[3], cstar_efficiency: p[4], cf_efficiency: p[5],
            film_fraction: p[6], opb_mixture_ratio: p[7], fpb_mixture_ratio: p[8], eta_pump_ox: p[9], eta_pump_fuel: p[10],
            eta_turbine_ox: p[11], eta_turbine_fuel: p[12], k_main_injector: p[13], k_preburner_injector: p[14], k_cooling_jacket: p[15],
            pump_inlet_ox: p[16], pump_inlet_fuel: p[17],
        };
        let l0 = L0Table::from_l1(&lp, 0.4, 25).expect("L0 table");
        let axes = vec![vec![0.3, 0.8, 1.2, 2.0, 5.0], vec![0.0, 10.0, 30.0, 60.0, 90.0, 180.0], vec![-10.0, 0.0, 10.0], vec![-20.0, 0.0, 20.0]];
        let n: usize = axes.iter().map(|a| a.len()).product();
        let values = (0..n).map(|i| (i as f64 * 0.37).fract()).collect(); // synthetic table contents (timing only)
        let mounts = (0..ENGINES).map(|i| { let a = i as f64 * 0.7; Vector3::new(-30.0, 3.5 * crate::math::cos(a), 3.5 * crate::math::sin(a)) }).collect();
        let contact_points = vec![Vector3::new(20.0, 4.5, 0.0), Vector3::new(20.0, -4.5, 0.0), Vector3::new(20.0, 0.0, 4.5), Vector3::new(20.0, 0.0, -4.5)];
        let inertia = Matrix3::from_diagonal(&Vector3::new(2e7, 4e8, 4e8));
        PoweredStep {
            l0,
            aero: CoeffTable::new(axes, values),
            slosh: [SloshPendulum::for_cylinder(9.8, 4.5, 10.0, 0.02); 4],
            state: BodyState::new(Vector3::new(6.4e6, 0.0, 0.0), Vector3::new(0.0, 500.0, 300.0), 3.0e6),
            inv: inertia.try_inverse().unwrap(),
            inertia,
            mounts,
            dirs: (0..ENGINES).map(|i| Vector3::new(1.0, 0.001 * i as f64, -0.001 * i as f64).normalize()).collect(),
            contact_points,
            contact: ContactParams { k: 1e8, c: 1e6, mu: 0.3, v_slip: 0.01 },
            t: 0.0,
        }
    }

    /// Run `n` powered steps; returns a checksum so the work cannot be optimised away.
    pub fn run(&mut self, n: u32) -> Result<f64, JsError> {
        self.try_run(n).map_err(js)
    }
}

/// Velocity relative to the atmosphere turning with the Earth, v − ω×r.
fn airspeed(r: &Vector3<f64>, v: &Vector3<f64>) -> Vector3<f64> {
    v - Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(r)
}

fn js(e: InputError) -> JsError {
    JsError::new(&format!("{e:?}"))
}

impl PoweredStep {
    /// Powered-flight loads and derivative at stage time `t` and state `x`.
    fn rate(&self, t: f64, x: &BodyState) -> Result<BodyDeriv, InputError> {
        let alt = x.r.norm() - WGS84_A;
        let atm = us1976::at_geometric(alt.clamp(-5000.0, 86000.0)).ok_or(InputError::OutOfDomain("altitude"))?;
        let rot = x.try_attitude()?;
        let mut f_body = Vector3::zeros();
        let mut tq = Vector3::zeros();
        let mut mdot = 0.0;
        for (i, (m, dir)) in self.mounts.iter().zip(&self.dirs).enumerate() {
            let tau = 0.6 + 0.4 * ((i as f64 * 0.13 + t).fract());
            let (f, md) = self.l0.eval(tau, atm.pressure).ok_or(InputError::OutOfDomain("throttle"))?;
            f_body += f * dir;
            tq += m.cross(&(f * dir));
            mdot -= md;
        }
        let va = airspeed(&x.r, &x.v);
        let mach = (va.norm() / atm.speed_of_sound).clamp(0.3, 5.0);
        let q = 0.5 * atm.density * va.norm_squared();
        let mut cf = Vector3::zeros();
        for (k, c) in cf.iter_mut().enumerate() {
            *c = self.aero.eval(&[mach, 20.0 + k as f64, 2.0, 5.0]).ok_or(InputError::OutOfDomain("aero table"))?;
        }
        let force = rot * (f_body + q * 50.0 * cf);
        let loads = Loads { force_eci: force, accel_eci: gravity::accel(&x.r), torque_body: tq, mdot };
        Ok(try_derivative(x, &self.inertia, &self.inv, &loads)?)
    }

    /// [`PoweredStep::run`] with the error as an [`InputError`].
    pub fn try_run(&mut self, n: u32) -> Result<f64, InputError> {
        let dt = 1e-3;
        let mut acc = 0.0;
        for _ in 0..n {
            for s in &mut self.slosh {
                s.step(dt, 9.8, 0.1);
                acc += s.theta;
            }
            let next = try_rk4_step(self.t, &self.state, dt, |t, x| self.rate(t, x))?;
            self.state = next;
            // Contact sub-steps (0.1 ms) against a plane near the vehicle, as during a catch.
            let plane = Plane { n: Vector3::new(-1.0, 0.0, 0.0), d0: -self.state.r.x - 19.999 };
            let (s2, _) = try_rk4_substeps_events(
                self.t,
                &self.state,
                dt,
                10,
                |_, x| -> Result<BodyDeriv, InputError> {
                    let cl = plane_contact(x, &self.contact_points, &plane, &self.contact)?;
                    Ok(try_derivative(x, &self.inertia, &self.inv, &Loads { force_eci: cl.force_eci, torque_body: cl.torque_body, ..Default::default() })?)
                },
                |x| contact_signature(x, &self.contact_points, &plane, &self.contact),
                |x| contact_gaps(x, &self.contact_points, &plane),
            )?;
            acc += s2.r.x * 1e-12;
            self.t += dt;
        }
        Ok(acc + self.state.r.x)
    }
}

#[wasm_bindgen]
pub struct CoastStep {
    state: BodyState,
    inertia: Matrix3<f64>,
}

#[wasm_bindgen]
impl CoastStep {
    #[wasm_bindgen(constructor)]
    pub fn new() -> CoastStep {
        CoastStep { state: BodyState::new(Vector3::new(6.6e6, 0.0, 0.0), Vector3::new(0.0, 7700.0, 0.0), 1.0e5), inertia: Matrix3::from_diagonal(&Vector3::new(1e7, 2e8, 2e8)) }
    }
    pub fn run(&mut self, n: u32) -> Result<f64, JsError> {
        self.try_run(n).map_err(js)
    }
}

impl CoastStep {
    /// [`CoastStep::run`] with the error as an [`InputError`]; gravity is
    /// evaluated at every RK4 stage. The stage time restarts at 0 on each call
    /// (`i as f64 * dt`); that is harmless while the only load is gravity, which
    /// does not depend on time, but must become an accumulated time once a
    /// time-dependent load is added (D-15 review 1).
    pub fn try_run(&mut self, n: u32) -> Result<f64, InputError> {
        let dt = 0.05;
        let inv = self.inertia.try_inverse().ok_or(InputError::OutOfDomain("inertia"))?;
        for i in 0..n {
            let inertia = self.inertia;
            self.state = try_rk4_step(i as f64 * dt, &self.state, dt, |_, x| -> Result<BodyDeriv, InputError> {
                Ok(try_derivative(x, &inertia, &inv, &Loads { accel_eci: gravity::accel(&x.r), ..Default::default() })?)
            })?;
        }
        Ok(self.state.r.x)
    }
}

impl Default for CoastStep {
    fn default() -> Self {
        Self::new()
    }
}
