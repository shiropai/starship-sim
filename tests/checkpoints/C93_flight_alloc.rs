//! C93 (external audit #13; D-15 review 2, item left for C93): the simulation the
//! page runs takes no memory in its steps, and neither does the contact sub-step.
//! Count: a counting global allocator in this test binary, per thread, as in
//! C93_conduction_alloc.
//! Pass, fixed before running: exactly 0 for every one of the 800,000 steps of
//! the whole flight, from T-60 s past engine cutoff, with the throttle of the page and
//! with full thrust, except the single step in which
//! the Ship's own flight is made at hot staging; exactly 0 for the contact steps.
//! Counterexample: gaps in a `Vec`, as they were before, are counted.
//! The guided entry (review 2027-01-02-h, section 2): exactly 0 for every guidance period
//! after the entry is loaded, for the first flight of batch 5 to its arrival and for number
//! 192 of batch 6 to the period that ends in an error, that one included; and every place
//! for a prediction is free again. Counterexample: one list made anew in every period is
//! counted in every one of the first 100 periods.
//! The entry of the simulator (the same review, section 3): exactly 0 for every look of 16 ms
//! with its snapshot, from the entry interface until after the end, the default scenario
//! once; and for number 192 flown to its arrival with the last command kept wherever the
//! guidance finds none. Loading may take memory.
//! NOT covered: the copy of the snapshot from the core to the browser.
//! Same numbers: with gaps in a `Vec` every contact step is the same to the bit.

#[path = "../support/entry_aero.rs"]
#[allow(dead_code)]
mod entry_aero;
#[path = "../support/entry_atm.rs"]
#[allow(dead_code)]
mod entry_atm;
#[path = "../support/entry_c50.rs"]
#[allow(dead_code)]
mod entry_c50;
#[path = "../support/entry_closed_batch.rs"]
#[allow(dead_code)]
mod entry_closed_batch;
#[path = "../support/entry_closed_cases.rs"]
#[allow(dead_code)]
mod entry_closed_cases;
#[path = "../support/entry_closed_judge.rs"]
#[allow(dead_code)]
mod entry_closed_judge;
#[path = "../support/entry_closed_moment.rs"]
#[allow(dead_code)]
mod entry_closed_moment;
#[path = "../support/entry_closed_nav.rs"]
#[allow(dead_code)]
mod entry_closed_nav;
#[path = "../support/entry_closed_past.rs"]
#[allow(dead_code)]
mod entry_closed_past;
#[path = "../support/entry_closed_room.rs"]
#[allow(dead_code)]
mod entry_closed_room;
#[path = "../support/entry_given.rs"]
#[allow(dead_code)]
mod entry_given;
#[path = "../support/entry_given_cases.rs"]
#[allow(dead_code)]
mod entry_given_cases;
#[path = "../support/entry_given_flight.rs"]
#[allow(dead_code)]
mod entry_given_flight;
#[path = "../support/entry_given_moment.rs"]
#[allow(dead_code)]
mod entry_given_moment;

use entry_closed_cases::{Case, ClosedWorld};
use nalgebra::{Matrix3, Vector3};
use starship_core::gnc::closed::flight::{Measured, OnGuidanceError, Watch};
use starship_core::gnc::closed::rules::Draws;
use starship_core::gnc::entry_room::MOST_TRACKS;
use starship_core::physics::{contact_gaps, plane_contact, try_contact_signature, try_derivative, try_rk4_substeps_events, BodyDeriv, BodyState, ContactParams, InputError, Loads, Plane};
use starship_core::{mission::{booster::Phase, ship::ShipPhase}, Sim, ENTRY_ENDED};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;
thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, s: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, s) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

fn allocs() -> u64 {
    ALLOCS.with(Cell::get)
}

/// Steps of 1 ms: T-60 s to past the Ship's engine cutoff.
const WHOLE_FLIGHT: u32 = 800_000;
/// Inside the range the page allows; the Ship's dry mass is not public.
const SHIP_DRY: f64 = 150_000.0;
/// The throttle of the page (`HOLD_ACCELERATION` of sim.worker.ts), then full thrust.
const HOLD_ACCELERATION: [bool; 2] = [true, false];

#[test]
fn c93_no_step_of_the_flight_takes_memory() {
    HOLD_ACCELERATION.into_iter().for_each(whole_flight);
}

fn whole_flight(hold_acceleration: bool) {
    let mut sim = Sim::new();
    sim.try_load_ascent(Some(SHIP_DRY), hold_acceleration).unwrap();
    let mut out = [0.0; starship_core::SNAPSHOT_LEN];
    let mut took = Vec::with_capacity(WHOLE_FLIGHT as usize);
    for k in 0..WHOLE_FLIGHT {
        let (before, had_ship) = (allocs(), sim.ship().is_some());
        sim.try_step(1).unwrap();
        sim.try_snapshot_into(&mut out).unwrap();
        let n = allocs() - before;
        if n > 0 {
            took.push((k, n, !had_ship && sim.ship().is_some()));
        }
    }
    println!("C93, acceleration held {hold_acceleration}: steps that take memory (step, times, the Ship is made): {took:?}");
    assert_eq!(sim.flight().unwrap().phase, Phase::HotStaging);
    assert_eq!(sim.ship().unwrap().phase, ShipPhase::Cutoff, "the whole flight has to be counted");
    assert!(took.len() == 1 && took[0].2, "{took:?}");
}

/// A plate of four points that falls on a plane at an angle, slides and bounces.
fn contact_step<A: AsRef<[(f64, f64)]>>(s: &BodyState, k: u32, gaps: impl Fn(&BodyState, &[Vector3<f64>], &Plane) -> A) -> (BodyState, u32) {
    const DT: f64 = 1.0e-3;
    let points = [Vector3::new(1.0, 1.0, -0.5), Vector3::new(1.0, -1.0, -0.5), Vector3::new(-1.0, 1.0, -0.5), Vector3::new(-1.0, -1.0, -0.5)];
    let plane = Plane { n: Vector3::new(0.0, 0.0, 1.0), d0: 0.0 };
    let p = ContactParams { k: 1.0e6, c: 1.0e3, mu: 0.3, v_slip: 0.01 };
    let inertia = Matrix3::from_diagonal(&Vector3::new(400.0, 400.0, 700.0));
    let inv = inertia.try_inverse().unwrap();
    let rate = |_: f64, x: &BodyState| -> Result<BodyDeriv, InputError> {
        let c = plane_contact(x, &points, &plane, &p)?;
        try_derivative(x, &inertia, &inv, &Loads { force_eci: c.force_eci, accel_eci: Vector3::new(0.0, 0.0, -9.8), torque_body: c.torque_body, mdot: 0.0 })
    };
    try_rk4_substeps_events(f64::from(k) * DT, s, DT, 10, rate, |x| try_contact_signature(x, &points, &plane, &p).unwrap(), |x| gaps(x, &points, &plane)).unwrap()
}

#[test]
fn c93_contact_steps_take_no_memory_and_give_the_same() {
    const STEPS: u32 = 2_000;
    let mut s = BodyState::try_new(Vector3::new(0.0, 0.0, 1.5), Vector3::new(0.5, 0.0, -2.0), 1_000.0).unwrap();
    s.w = Vector3::new(0.3, 0.1, 0.2);
    let (mut events, mut took, mut took_before) = (0, 0, 0);
    for k in 0..STEPS {
        let start = allocs();
        let (next, n) = contact_step(&s, k, contact_gaps);
        took += allocs() - start;
        let start = allocs();
        let (before, m) = contact_step(&s, k, |x, points, plane| contact_gaps(x, points, plane).to_vec());
        took_before += allocs() - start;
        assert!(n == m && next.r == before.r && next.v == before.v && next.w == before.w && next.q == before.q, "step {k}");
        events += n;
        s = next;
    }
    println!("C93: {events} changes of contact; memory taken {took} times, with a Vec {took_before} times");
    assert!(events > 4, "the plate has to touch and leave");
    assert_eq!(took, 0);
    assert!(took_before >= u64::from(STEPS));
}

/// Steps of 1 ms between two snapshots on the page.
const LOOK_EVERY: u32 = 16;
/// The page goes on for a while after the end.
const LOOKS_AFTER_THE_END: u32 = 100;
/// Field of the snapshot with the phase.
const PHASE: usize = 4;

#[test]
fn c93_no_look_at_the_entry_of_the_simulator_takes_memory() {
    let mut sim = Sim::new();
    sim.try_load_entry().unwrap();
    let mut out = [0.0; starship_core::SNAPSHOT_LEN];
    let (mut looks, mut took, mut after) = (0u32, 0u32, 0u32);
    while after < LOOKS_AFTER_THE_END {
        let before = allocs();
        sim.try_step(LOOK_EVERY).unwrap();
        sim.try_snapshot_into(&mut out).unwrap();
        took += u32::from(allocs() > before);
        looks += 1;
        after += u32::from(out[PHASE] == f64::from(ENTRY_ENDED));
        assert!(looks * LOOK_EVERY < 2_000 * 2_000, "the entry does not end");
    }
    println!("C93, the entry of the simulator: {looks} looks, memory taken in {took}");
    assert_eq!(took, 0);
}

/// No entry of batch 5 or 6 takes this long [guidance periods].
const LONGEST_ENTRY: u32 = 2_000;
/// Enough to see that a list is counted.
const A_FEW: u32 = 100;

/// A list made anew in every guidance period, as the guidance did before.
struct Anew;
impl Watch for Anew {
    fn measured(&mut self, m: &Measured) {
        std::hint::black_box(vec![m.t]);
    }
}

/// Guidance periods flown, at most `most`, in how many of them memory was taken, and
/// whether the Ship arrived.
fn entry_periods(w: &ClosedWorld, c: &Case, most: u32, watch: &mut dyn Watch) -> (u32, u32, bool) {
    w.with_mission(c, |m| {
        let mut draws = Draws::new(m.seed, false);
        let mut flight = m.try_load_flight().unwrap();
        let mut took = 0;
        for k in 1..=most {
            let before = allocs();
            let next = m.try_next(&mut flight, watch, &mut draws, &m.sensors);
            took += u32::from(allocs() > before);
            match next {
                Ok((_, None)) => {}
                Ok((_, Some(_))) => return (k, took, true),
                Err(_) => return (k, took, false),
            }
        }
        assert!(most < LONGEST_ENTRY, "the entry does not end");
        (most, took, false)
    })
    .unwrap()
}

#[test]
fn c93_no_guidance_period_of_the_entry_takes_memory() {
    let w = ClosedWorld::load();
    let [fifth, sixth] = entry_closed_batch::after_ruling_127(&w);
    let stuck = sixth.iter().find(|(set, c)| set == "new: no fix from 81.4 to 21.3 km" && c.number == 192).unwrap();
    let keeps = Case { on_guidance_error: OnGuidanceError::KeepLast, ..stuck.1.clone() };
    for (name, c, arrives) in [("the first of batch 5", &fifth[0].1, true), ("number 192 of batch 6", &stuck.1, false), ("number 192 with the last command kept", &keeps, true)] {
        let (periods, took, arrived) = entry_periods(&w, c, LONGEST_ENTRY, &mut ());
        println!("C93, {name}: {periods} guidance periods, memory taken in {took}, arrived {arrived}");
        assert!(took == 0 && arrived == arrives && periods > 100, "{name}: {periods} {took} {arrived}");
        assert_eq!(entry_closed_room::limited().left(), MOST_TRACKS, "{name}");
        let (_, took, _) = entry_periods(&w, c, A_FEW, &mut Anew);
        assert_eq!(took, A_FEW, "{name}: a list made anew has to be counted");
    }
}
