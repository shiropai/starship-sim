//! C93 (Duet D-94, supervisor test-review-2026-12-18-a, external audit #13):
//! `CoeffTable::eval` allocates nothing per query, and its results are
//! bit-identical to the previous implementation.
//! Allocation count: a counting global allocator in this test binary, counted
//! per thread (tests run on parallel threads), as in C93_conduction_alloc.
//! Threshold fixed before running: exactly 0 allocations over all queries
//! after one warm-up query. The previous `eval` built 2 + 2^n_d Vecs per call
//! (`lo`, `t`, and one `idx` clone per corner), so the same counter catches it.
//! Bit-identity: the previous algorithm is copied below verbatim as the
//! reference; every result must match to the bit (or both be None).
//! Pass: 0 allocations after warm-up; bit-identical on 1-, 2-, 3- and 5-axis
//! tables over interior points, nodes, cell faces, table edges and points
//! outside; more than MAX_DIMS axes returns an error, not a panic.

use starship_core::aero::table::{CoeffTable, MAX_DIMS};
use starship_core::check::InputError;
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

/// The `CoeffTable::eval` that was in core before D-94 (verbatim logic, with
/// `index` inlined), used as the bit-identity reference and as the
/// allocating "bad implementation".
fn old_eval(tab: &CoeffTable, x: &[f64]) -> Option<f64> {
    let index = |idx: &[usize]| {
        let mut k = 0;
        for (d, &i) in idx.iter().enumerate() {
            k = k * tab.axes[d].len() + i;
        }
        k
    };
    let nd = tab.axes.len();
    assert_eq!(x.len(), nd);
    let mut lo = vec![0usize; nd];
    let mut t = vec![0.0f64; nd];
    for d in 0..nd {
        let a = &tab.axes[d];
        if x[d] < a[0] || x[d] > a[a.len() - 1] {
            return None;
        }
        let mut i = 0;
        while i + 2 < a.len() && x[d] >= a[i + 1] {
            i += 1;
        }
        lo[d] = i;
        t[d] = (x[d] - a[i]) / (a[i + 1] - a[i]);
    }
    let mut sum = 0.0;
    for corner in 0..(1usize << nd) {
        let mut w = 1.0;
        let mut idx = lo.clone();
        for d in 0..nd {
            if corner >> d & 1 == 1 {
                idx[d] += 1;
                w *= t[d];
            } else {
                w *= 1.0 - t[d];
            }
        }
        if w != 0.0 {
            sum += w * tab.values[index(&idx)];
        }
    }
    Some(sum)
}

/// Test tables: uneven breakpoints and values that are not multilinear, so
/// every corner weight matters. Numbers are test inputs, not vehicle data.
fn table(axes: Vec<Vec<f64>>) -> CoeffTable {
    let n: usize = axes.iter().map(|a| a.len()).product();
    let values = (0..n).map(|k| ((k * 7919) % 1009) as f64 / 97.0 - 3.0 + (k as f64).sqrt()).collect();
    CoeffTable::new(axes, values)
}

fn tables() -> Vec<CoeffTable> {
    vec![
        table(vec![vec![0.3, 0.8, 1.2, 2.0, 5.0]]),
        table(vec![vec![0.3, 0.8, 1.2, 2.0, 5.0], vec![-10.0, -2.0, 0.0, 4.0, 12.0, 30.0]]),
        // Same shape as the C16 table (Mach, alpha, beta).
        table(vec![vec![0.5, 0.9, 1.1, 2.0, 4.0, 8.0], vec![-5.0, 0.0, 5.0, 10.0, 20.0, 40.0, 60.0], vec![-4.0, 0.0, 4.0]]),
        table(vec![vec![0.0, 1.0, 3.0], vec![0.0, 0.5, 2.0], vec![-1.0, 1.0], vec![0.0, 0.25, 0.5, 1.0], vec![10.0, 20.0, 35.0]]),
    ]
}

/// Queries per table: interior points on a deterministic irrational lattice,
/// every node, cell faces (one coordinate on a node), the two table corners,
/// points just outside on each axis, and NaN on each axis (NaN passes the
/// range check in both implementations and gives Some(NaN); kept as it was).
fn queries(t: &CoeffTable) -> Vec<Vec<f64>> {
    let nd = t.axes.len();
    let mut q = Vec::new();
    for k in 0..400u32 {
        q.push(
            (0..nd)
                .map(|d| {
                    let a = &t.axes[d];
                    let f = ((k as f64 + 1.0) * (0.618_033_988_75 + 0.1 * d as f64)).fract();
                    a[0] + f * (a[a.len() - 1] - a[0])
                })
                .collect(),
        );
    }
    let n: usize = t.axes.iter().map(|a| a.len()).product();
    for mut k in 0..n {
        let mut p = vec![0.0; nd];
        for d in (0..nd).rev() {
            p[d] = t.axes[d][k % t.axes[d].len()];
            k /= t.axes[d].len();
        }
        q.push(p);
    }
    let mid: Vec<f64> = t.axes.iter().map(|a| 0.5 * (a[0] + a[a.len() - 1])).collect();
    for d in 0..nd {
        for &b in &t.axes[d] {
            let mut p = mid.clone();
            p[d] = b;
            q.push(p);
        }
        let a = &t.axes[d];
        for x in [a[0] - 1e-12, a[a.len() - 1] + 1e-12, f64::NAN] {
            let mut p = mid.clone();
            p[d] = x;
            q.push(p);
        }
    }
    q.push(t.axes.iter().map(|a| a[0]).collect());
    q.push(t.axes.iter().map(|a| a[a.len() - 1]).collect());
    q
}

#[test]
fn eval_is_bit_identical_to_the_previous_implementation() {
    let mut n = 0;
    let mut outside = 0;
    for t in tables() {
        for x in queries(&t) {
            let (a, b) = (t.eval(&x), old_eval(&t, &x));
            assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits), "{} axes at {x:?}: {a:?} vs {b:?}", t.axes.len());
            n += 1;
            outside += usize::from(a.is_none());
        }
    }
    println!("{n} queries bit-identical ({outside} outside the table)");
    assert!(outside > 0 && outside < n, "queries cover both inside and outside");
}

#[test]
fn eval_allocates_nothing_after_warm_up() {
    for t in tables() {
        let qs = queries(&t);
        std::hint::black_box(t.eval(&qs[0])); // warm-up
        let before = allocs();
        for _ in 0..10 {
            for x in &qs {
                std::hint::black_box(t.eval(std::hint::black_box(x)));
            }
        }
        let used = allocs() - before;
        assert_eq!(used, 0, "{} axes: {used} allocations over {} queries", t.axes.len(), 10 * qs.len());
        // try_eval inside the limit allocates nothing either, also on the
        // Err path that the NaN queries now take (D-94 review 1 R1).
        let before = allocs();
        for x in &qs {
            let _ = std::hint::black_box(t.try_eval(std::hint::black_box(x)));
        }
        assert_eq!(allocs() - before, 0);
    }
}

#[test]
fn the_counter_catches_the_previous_implementation() {
    for t in tables() {
        let nd = t.axes.len() as u64;
        let x: Vec<f64> = t.axes.iter().map(|a| 0.37 * a[0] + 0.63 * a[a.len() - 1]).collect();
        std::hint::black_box(old_eval(&t, &x));
        let before = allocs();
        std::hint::black_box(old_eval(&t, std::hint::black_box(&x)));
        let used = allocs() - before;
        // lo and t, plus one idx clone per corner.
        assert_eq!(used, 2 + (1 << nd), "{nd} axes: previous eval made {used} allocations");
    }
}

#[test]
fn more_axes_than_the_limit_is_an_error_not_a_panic() {
    assert_eq!(MAX_DIMS, 8);
    let big = table(vec![vec![0.0, 1.0]; MAX_DIMS + 1]);
    let x = vec![0.5; MAX_DIMS + 1];
    assert!(big.try_eval(&x).is_err());
    assert_eq!(big.eval(&x), None);
    // At the limit it still works and agrees with the previous implementation.
    let at = table(vec![vec![0.0, 1.0]; MAX_DIMS]);
    let y = vec![0.25; MAX_DIMS];
    assert_eq!(at.try_eval(&y).unwrap().map(f64::to_bits), old_eval(&at, &y).map(f64::to_bits));
    // A coordinate count that differs from the axis count is an error in try_eval.
    let t3 = &tables()[2];
    assert!(t3.try_eval(&[1.0, 2.0]).is_err());
    assert_eq!(t3.try_eval(&[100.0, 0.0, 0.0]).unwrap(), None);
}

// D-94 review 1 R1: try_eval is the checked public API, so a NaN or infinite
// coordinate is an Err, not Ok(Some(NaN)) or Ok(None). eval keeps its old
// behaviour (Some(NaN) for NaN) so that it stays bit-identical.
fn try_eval_without_finite_check(t: &CoeffTable, x: &[f64]) -> Result<Option<f64>, InputError> {
    // The version under review 1: only the axis-count checks.
    if t.axes.len() > MAX_DIMS || x.len() != t.axes.len() {
        return Err(InputError::OutOfDomain("x"));
    }
    Ok(t.eval(x))
}

#[test]
fn non_finite_coordinates_are_an_error_in_try_eval() {
    for t in tables() {
        let nd = t.axes.len();
        let inside: Vec<f64> = t.axes.iter().map(|a| 0.5 * (a[0] + a[a.len() - 1])).collect();
        for d in 0..nd {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut x = inside.clone();
                x[d] = bad;
                assert!(
                    matches!(t.try_eval(&x), Err(InputError::OutOfDomain("x"))),
                    "{nd} axes, axis {d}, {bad}: try_eval must return Err"
                );
                // Counterexample: the unchecked version lets each of these through.
                assert!(
                    try_eval_without_finite_check(&t, &x).is_ok(),
                    "{nd} axes, axis {d}, {bad}: the unchecked version should have passed it"
                );
            }
            // eval itself is unchanged: NaN gives Some(NaN), as before.
            let mut x = inside.clone();
            x[d] = f64::NAN;
            assert!(t.eval(&x).is_some_and(f64::is_nan));
            assert_eq!(t.eval(&x).map(f64::is_nan), old_eval(&t, &x).map(f64::is_nan));
        }
        // A finite coordinate inside still works.
        assert!(t.try_eval(&inside).unwrap().is_some());
    }
}
