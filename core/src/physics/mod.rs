//! 6DOF rigid-body dynamics, integrators and contact (spec §3.2, workstream T2).

pub mod contact;
pub mod rigid_body;
pub mod rk4;

pub(crate) use contact::contact_signature;
pub use contact::{contact_gaps, plane_contact, try_contact_signature, ContactLoads, ContactParams, Plane};
pub use rigid_body::{try_derivative, BodyDeriv, BodyState, InputError, Loads};
pub use rk4::{hermite_dip, try_rk4_step, try_rk4_substeps, try_rk4_substeps_events};
pub mod structure;
pub mod slosh_coupling;
pub mod contact_geometry;
