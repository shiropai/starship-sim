//! Environment models: gravity, atmosphere, wind (spec §3.3–3.4, workstream T2).

pub mod constants;
pub mod dispersion;
pub mod earth;
pub mod flight;
pub mod gravity;
pub mod nrlmsise00;
pub mod us1976;
pub mod wind;
pub mod sounding;
#[cfg(test)] mod tests_c113;
