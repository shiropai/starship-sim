//! 6DOF rigid-body dynamics, integrators and contact (spec §3.2, workstream T2).

pub mod rigid_body;
pub mod rk4;

pub use rigid_body::{derivative, BodyDeriv, BodyState, Loads};
pub use rk4::rk4_step;
