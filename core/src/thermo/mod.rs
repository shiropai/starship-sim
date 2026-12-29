//! Thermodynamics engine: re-entry heating, conduction, tanks (spec §3.9 B, workstream T5).

pub mod attachment_line;
pub mod nose_stagnation;
pub mod catalytic;
pub mod conduction;
pub mod radiation;
pub mod stagnation;
pub mod tank;
pub mod tps;
pub mod transition;
#[cfg(test)]
mod tests_c113;
pub mod saturation;
