// The room for predictions (starship_core::gnc::entry_room) of the flights of one thread,
// made once and kept: two flights of a thread are never in the air at the same time.
use starship_core::gnc::entry_free::Pose;
use starship_core::gnc::entry_range::Leg;
use starship_core::gnc::entry_room::{Room, MOST_TRACKS};
use std::rc::Rc;

type Kept<P> = &'static Rc<Room<P>>;

thread_local! {
    static LIMITED: Kept<Pose> = Box::leak(Box::new(Room::new(MOST_TRACKS)));
    static INSTANT: Kept<(Leg, f64)> = Box::leak(Box::new(Room::new(MOST_TRACKS)));
}

pub fn limited() -> Kept<Pose> {
    LIMITED.with(|r| *r)
}

pub fn instant() -> Kept<(Leg, f64)> {
    INSTANT.with(|r| *r)
}
