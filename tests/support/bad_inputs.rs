// Replaces every number of a legal case in turn by bad ones (C113).
#![allow(dead_code)]

use starship_core::check::InputError;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, PartialEq)]
pub enum Dom {
    Any,
    NonNeg,
    Pos,
}
use Dom::{Any, Pos};

pub const HUGE: f64 = 1e300;

/// Bad values and whether each must be an error.
pub fn classes(dom: Dom) -> [(f64, bool); 7] {
    [(f64::NAN, true), (f64::INFINITY, true), (f64::NEG_INFINITY, true), (0.0, dom == Pos), (-1.0, dom != Any), (-HUGE, dom != Any), (HUGE, false)]
}

/// A number of `T`: name, what is legal, and the place where it is kept.
pub type Number<T> = (&'static str, Dom, fn(&mut T) -> &mut f64);

pub fn scan<T: Clone>(legal: &T, numbers: &[Number<T>], run: impl Fn(&T) -> Result<Vec<f64>, InputError>) -> Vec<String> {
    let good = run(legal).expect("the legal case");
    assert!(!good.is_empty() && good.iter().all(|x| x.is_finite()), "the legal case: {good:?}");
    let mut failures = Vec::new();
    for (name, dom, place) in numbers {
        for (bad, must_err) in classes(*dom) {
            let mut x = legal.clone();
            *place(&mut x) = bad;
            match catch_unwind(AssertUnwindSafe(|| run(&x))) {
                Err(_) => failures.push(format!("{name} = {bad:e}: panicked")),
                Ok(Ok(out)) if must_err => failures.push(format!("{name} = {bad:e}: accepted, {} numbers", out.len())),
                Ok(Ok(out)) if !out.iter().all(|v| v.is_finite()) => failures.push(format!("{name} = {bad:e}: not finite")),
                Ok(_) => {}
            }
        }
    }
    failures
}
