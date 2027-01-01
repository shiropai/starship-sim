//! The attitude errors of a flight, reused on another one (ruling 127, section 2).
//!
//! `try_steady_flown` judges what could be reached with the errors a flight really
//! had. It may last twice as long as that flight. By the clock alone it would be
//! given, still at 85 km, the errors of the last minute of the flight, which falls
//! almost straight down there: the bank is then measured from a direction that turns
//! by more than a right angle from one cycle to the next, and says nothing (method of
//! the closed loop, section 14.2).

use starship_core::check::InputError;
use starship_core::gnc::entry_free::AttitudeError;

/// One cycle of the flight that is over: its real speed [m/s] and its error.
#[derive(Clone, Copy, Debug)]
pub struct Past {
    pub speed: f64,
    pub error: AttitudeError,
}

/// The error for the cycle `cycle` of another flight that has `speed` [m/s] there:
/// the one of the same cycle, but never from a part of the flight that was slower
/// than that; then the last one that was not. A flight faster than all of it has
/// the one of its fastest cycle at most.
pub fn try_error(past: &[Past], cycle: usize, speed: f64) -> Result<AttitudeError, InputError> {
    let fastest = || (0..past.len()).max_by(|a, b| past[*a].speed.total_cmp(&past[*b].speed));
    let last = past.iter().rposition(|p| p.speed >= speed).or_else(fastest).ok_or(InputError::OutOfDomain("no errors"))?;
    Ok(past[cycle.min(last)].error)
}
