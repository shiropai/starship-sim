//! C93 S-4 — `Wall::step` allocates nothing per step, and its results are
//! bit-identical to the previous implementation.
//! Allocation count: a counting global allocator in this test binary, counted
//! per thread (tests run on parallel threads). Threshold fixed before running:
//! exactly 0 allocations over 1000 steps after one warm-up step. The previous
//! `step` built six Vecs per call, so it is caught by the same counter.
//! Bit-identity: the previous algorithm is copied below verbatim as the
//! reference; every temperature must match to the bit after every step.
//! Pass: 0 allocations over 1000 steps after warm-up, and every temperature
//! bit-identical to the previous implementation after every step.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::conduction::{Conduction, Wall};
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
    ALLOCS.with(|n| n.get())
}

/// The `Wall::step` that was in core before C93 (verbatim logic), used as the
/// bit-identity reference and as the allocating "bad implementation".
fn old_step(w: &mut Wall, dt: f64, q_in: f64) {
    let g = |w: &Wall, i: usize| 1.0 / (0.5 * w.dx[i] / w.k[i] + 0.5 * w.dx[i + 1] / w.k[i + 1]);
    let n = w.t.len();
    let cap: Vec<f64> = (0..n).map(|i| w.rho[i] * w.cp[i] * w.dx[i] / dt).collect();
    let gs: Vec<f64> = (0..n - 1).map(|i| g(w, i)).collect();
    let (mut a, mut b, mut c, mut d) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let gl = if i > 0 { gs[i - 1] } else { 0.0 };
        let gr = if i + 1 < n { gs[i] } else { 0.0 };
        a[i] = -0.5 * gl;
        c[i] = -0.5 * gr;
        b[i] = cap[i] + 0.5 * (gl + gr);
        let tl = if i > 0 { w.t[i - 1] } else { 0.0 };
        let tr = if i + 1 < n { w.t[i + 1] } else { 0.0 };
        d[i] = cap[i] * w.t[i] + 0.5 * (gl * (tl - w.t[i]) + gr * (tr - w.t[i]));
    }
    d[0] += q_in;
    for i in 1..n {
        let m = a[i] / b[i - 1];
        b[i] -= m * c[i - 1];
        d[i] -= m * d[i - 1];
    }
    w.t[n - 1] = d[n - 1] / b[n - 1];
    for i in (0..n - 1).rev() {
        w.t[i] = (d[i] - c[i] * w.t[i + 1]) / b[i];
    }
}

/// Test wall: graded cells and two materials, so neighbouring cells differ.
/// Numbers are test inputs, not vehicle data.
fn wall() -> Wall {
    let mut w = Wall::graded(1e-4, 1.15, 40, 16.0, 7900.0, 500.0, 300.0);
    for i in 20..40 {
        w.k[i] = 0.05;
        w.rho[i] = 200.0;
        w.cp[i] = 1000.0;
    }
    w
}

#[test]
fn c93_wall_step_allocates_nothing_after_warm_up() {
    let mut w = wall();
    w.step(1e-3, 5e5); // warm-up: scratch buffers grow once
    let before = allocs();
    for _ in 0..1000 {
        w.step(1e-3, 5e5);
    }
    let n = allocs() - before;
    println!("C93: Wall::step allocations over 1000 steps after warm-up = {n}");
    assert_eq!(n, 0);

    // The previous implementation allocates on every step and must be caught.
    let mut o = wall();
    old_step(&mut o, 1e-3, 5e5);
    let before = allocs();
    for _ in 0..1000 {
        old_step(&mut o, 1e-3, 5e5);
    }
    let n_old = allocs() - before;
    println!("C93: previous step allocations over 1000 steps = {n_old}");
    assert!(n_old >= 1000, "the allocating implementation was not caught: {n_old}");
}

#[test]
fn c93_wall_step_is_bit_identical_to_previous() {
    let (mut w, mut o) = (wall(), wall());
    for k in 0..5000 {
        let q = if k < 2500 { 5e5 } else { -1e4 };
        w.step(1e-3, q);
        old_step(&mut o, 1e-3, q);
        for i in 0..w.t.len() {
            assert_eq!(w.t[i].to_bits(), o.t[i].to_bits(), "step {k}, cell {i}");
        }
    }
    // A wall of a different size after this one reuses the same scratch.
    let (mut w2, mut o2) = (Wall::uniform(0.01, 7, 1.2, 2000.0, 900.0, 300.0), Wall::uniform(0.01, 7, 1.2, 2000.0, 900.0, 300.0));
    for _ in 0..100 {
        w2.step(1e-2, 1e4);
        old_step(&mut o2, 1e-2, 1e4);
    }
    assert!(w2.t.iter().zip(&o2.t).all(|(a, b)| a.to_bits() == b.to_bits()));
}
