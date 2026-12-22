//! Rocket launch noise (C127 part 2, Duet D-49), for sound effects only.
//!
//! NASA SP-8072 (Eldred 1971) method 1, the discrete-source allocation of
//! the acoustic power of a rocket exhaust flow (printed pp. 28–29). Inputs
//! (thrust, exit velocity, nozzle geometry, observer position) come from the
//! caller; nothing here feeds back into the flight physics, and the module
//! is not wired into `Sim::step`.

pub mod eldred;
