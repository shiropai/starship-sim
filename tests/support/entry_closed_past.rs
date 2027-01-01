//! The attitude errors of a flight, reused on another one (ruling 127, section 2).
//!
//! `try_steady_flown` judges what could be reached with the errors a flight really
//! had, and may last twice as long as that flight. Held from then on, the last error
//! is one of a fall almost straight down: the bank is measured there from a direction
//! that turns by more than a right angle from one cycle to the next, and says nothing
//! (method of the closed loop, section 14.2). It was given to a Ship at 80 km.

use starship_core::check::InputError;
use starship_core::gnc::entry_free::AttitudeError;

/// One cycle of the flight that is over: its real speed [m/s] and its error.
#[derive(Clone, Copy, Debug)]
pub struct Past {
    pub speed: f64,
    pub error: AttitudeError,
}

/// The error for the cycle `cycle` of another flight that has `speed` [m/s] there: that
/// of the same cycle; when there is none left, that of the last cycle which was not
/// slower than this flight is now (ruling 155, section 5 item 2). A flight faster than
/// all of it then has the error of its fastest cycle.
pub fn try_error(past: &[Past], cycle: usize, speed: f64) -> Result<AttitudeError, InputError> {
    let fastest = || (0..past.len()).max_by(|a, b| past[*a].speed.total_cmp(&past[*b].speed));
    let as_fast = || past.iter().rposition(|p| p.speed >= speed).or_else(fastest);
    let k = Some(cycle).filter(|k| *k < past.len()).or_else(as_fast).ok_or(InputError::OutOfDomain("no errors"))?;
    Ok(past[k].error)
}
