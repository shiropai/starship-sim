//! 6DOF rigid-body dynamics, integrators and contact (spec §3.2, workstream T2).

pub mod contact;
pub mod rigid_body;
pub mod rk4;

pub use contact::{contact_signature, plane_contact, ContactLoads, ContactParams, Plane};
pub use rigid_body::{try_derivative, BodyDeriv, BodyState, Loads};
pub(crate) use rigid_body::derivative;
pub use rk4::{try_rk4_step, rk4_step, rk4_substeps, rk4_substeps_events};
