//! Performance-budget workload (spec §11.4, C48).
//!
//! `PoweredStep` performs the work of one 1 ms powered-flight physics step of
//! the full vehicle: 42 Raptor L0 lookups (thrust and flow, summed as forces
//! and torques), US1976 atmosphere, aero coefficient-table lookups, J2
//! gravity, four slosh pendulums, a 6DOF RK4 step, and ten 0.1 ms contact
//! sub-steps with event location. `CoastStep` is one 50 ms vacuum step.
//! Engine parameters are passed in from vehicle.yaml by the caller; nothing
//! here is vehicle data.

use crate::aero::table::CoeffTable;
use crate::env::{gravity, us1976};
use crate::fluid::slosh::SloshPendulum;
use crate::physics::{contact_signature, derivative, plane_contact, rk4_step, rk4_substeps_events, BodyState, ContactParams, Loads, Plane};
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
            contact_points,
            contact: ContactParams { k: 1e8, c: 1e6, mu: 0.3, v_slip: 0.01 },
            t: 0.0,
        }
    }

    /// Run `n` powered steps; returns a checksum so the work cannot be optimised away.
    pub fn run(&mut self, n: u32) -> f64 {
        let dt = 1e-3;
        let mut acc = 0.0;
        for _ in 0..n {
            let alt = self.state.r.norm() - crate::env::earth::WGS84_A;
            let atm = us1976::at_geometric(alt.clamp(-5000.0, 86000.0)).unwrap();
            let rot = self.state.attitude();
            let mut f_body = Vector3::zeros();
            let mut tq = Vector3::zeros();
            let mut mdot = 0.0;
            for (i, m) in self.mounts.iter().enumerate() {
                let tau = 0.6 + 0.4 * ((i as f64 * 0.13 + self.t).fract());
                let (f, md) = self.l0.eval(tau, atm.pressure).unwrap();
                let dir = Vector3::new(1.0, 0.001 * i as f64, -0.001 * i as f64).normalize();
                f_body += f * dir;
                tq += m.cross(&(f * dir));
                mdot -= md;
            }
            let mach = (self.state.v.norm() / atm.speed_of_sound).clamp(0.3, 5.0);
            let q = 0.5 * atm.density * self.state.v.norm_squared();
            let mut cf = Vector3::zeros();
            for (k, c) in cf.iter_mut().enumerate() {
                *c = self.aero.eval(&[mach, 20.0 + k as f64, 2.0, 5.0]).unwrap();
            }
            for s in &mut self.slosh {
                s.step(dt, 9.8, 0.1);
                acc += s.theta;
            }
            let force = rot * (f_body + q * 50.0 * cf);
            let loads = Loads { force_eci: force, accel_eci: gravity::accel(&self.state.r), torque_body: tq, mdot };
            self.state = rk4_step(self.t, &self.state, dt, |_, x| derivative(x, &self.inertia, &self.inv, &loads));
            // Contact sub-steps (0.1 ms) against a plane near the vehicle, as during a catch.
            let plane = Plane { n: Vector3::new(-1.0, 0.0, 0.0), d0: -self.state.r.x - 19.999 };
            let (s2, _) = rk4_substeps_events(
                self.t,
                &self.state,
                dt,
                10,
                |_, x| {
                    let cl = plane_contact(x, &self.contact_points, &plane, &self.contact);
                    derivative(x, &self.inertia, &self.inv, &Loads { force_eci: cl.force_eci, torque_body: cl.torque_body, ..Default::default() })
                },
                |x| contact_signature(x, &self.contact_points, &plane, &self.contact),
            );
            acc += s2.r.x * 1e-12;
            self.t += dt;
        }
        acc + self.state.r.x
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
    pub fn run(&mut self, n: u32) -> f64 {
        let dt = 0.05;
        let inv = self.inertia.try_inverse().unwrap();
        for i in 0..n {
            let loads = Loads { accel_eci: gravity::accel(&self.state.r), ..Default::default() };
            self.state = rk4_step(i as f64 * dt, &self.state, dt, |_, x| derivative(x, &self.inertia, &inv, &loads));
        }
        self.state.r.x
    }
}

impl Default for CoastStep {
    fn default() -> Self {
        Self::new()
    }
}
