//! Distances along a great circle that may go more than half way around the Earth
//! (ruling 155, section 5 item 1). `Corridor::along` goes from minus half to plus half
//! of the circle, and a Ship that keeps its lift up comes down up to 23,600 km from
//! where it entered: taken as it is, the farthest end is the nearest one, for the
//! judging and for the guidance (C136_place_method.md, section 14.3).

use nalgebra::Vector3;
use crate::check::InputError;
use crate::env::earth::WGS84_A;
use crate::gnc::entry3d::State3;
use crate::gnc::entry_range::Corridor;
use std::cell::Cell;

/// The circle that `Corridor::along` measures on [m].
pub const AROUND: f64 = core::f64::consts::TAU * WGS84_A;
/// Where the circle is cut for the end of a flight, seen from where it entered [m]
/// 【set by this project】. No flight comes down behind that place.
pub const END: f64 = -2.0e6;
/// The same for an end seen from the Ship in flight, in the search for what has to be
/// left 【set by this project】.
pub const ONWARD: f64 = -15.0e6;
/// The same for the target seen from the Ship in flight. It was up to 10,200 km behind it
/// in a flight (number 4649 at 566 s) and is up to 16,044 km behind it where 0 deg of bank
/// carries the Ship down to Mach 5; it is never 18,000 km ahead (review 2027-01-02-m,
/// section 3) 【set by this project】.
pub const TARGET: f64 = -19.0e6;
/// Nearer to the cut than this it is not known which side is meant [m] (ruling 155).
pub const UNCLEAR: f64 = 1.0e6;

thread_local! {
    static BEYOND: Cell<bool> = const { Cell::new(false) };
}

/// Whether a distance went more than half way around since the last call (this thread).
pub fn beyond() -> bool {
    BEYOND.take()
}

/// Distance along the circle [m] from the cut `behind` < 0 up to once around.
pub fn try_ahead(corridor: &Corridor, r: &Vector3<f64>, behind: f64) -> Result<f64, InputError> {
    let along = corridor.along(r);
    if !((along - behind).abs() >= UNCLEAR) {
        return Err(InputError::OutOfDomain("once around the Earth"));
    }
    if along > behind {
        return Ok(along);
    }
    BEYOND.set(true);
    Ok(along + AROUND)
}

/// Two ends, nearer first.
pub fn nearer_first([a, b]: [f64; 2]) -> [f64; 2] {
    [a.min(b), a.max(b)]
}

/// The great circle from `s` the way it flies over the ground (ruling 130, section
/// 2): distances along it do not depend on where the target is.
pub fn try_onward(s: &State3) -> Result<Corridor, InputError> {
    Corridor::try_new(&s.r, &(s.r + s.v))
}
