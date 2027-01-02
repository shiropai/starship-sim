//! C111 (ruling 154): the rate limiter with phase compensation in front of the actuators
//! (method, section 4.0.1).
//! Pass, fixed before running:
//!  1. from rest, as long as no change of the command is larger than rate × period, the
//!     output is the command, bit for bit;
//!  2. the output never changes by more than rate × period, to rounding, whatever is
//!     asked for; NaN, infinite and not positive inputs are errors;
//!  3. three periods worked out by hand with 40 digits come out within 1e-15;
//!  4. a sine too fast for the limit comes out with less lag than from a limiter without
//!     the compensation; when the command then rests, what is left of the difference
//!     falls as exp(-t/τ).
//! NOT covered: the flight (C111_command_flight).

use starship_core::determinism::SplitMix64;
use starship_core::gnc::rate_limit::{Compensation, Limited};

const DT: f64 = 0.02;
const SAAB: Compensation = Compensation { gain: 7.5, time: 1.0, rate: 5.0 * std::f64::consts::PI / 180.0 };

fn follow(c: &Compensation, asked: impl IntoIterator<Item = f64>) -> Vec<Limited> {
    asked.into_iter().scan(Limited::default(), |last, u| {
        *last = c.try_next(last, u, DT).unwrap();
        Some(*last)
    }).collect()
}

#[test]
fn below_the_limit_nothing_changes() {
    let mut random = SplitMix64(1_540_001);
    let most = SAAB.rate * DT;
    let asked: Vec<f64> = (0..5_000).scan(0.0, |u, _| {
        *u += 0.999 * most * random.next_signed();
        Some(*u)
    }).collect();
    for (u, y) in asked.iter().zip(follow(&SAAB, asked.iter().copied())) {
        assert_eq!((y.output.to_bits(), y.feedback), (u.to_bits(), 0.0));
    }
}

#[test]
fn the_output_is_never_faster_than_the_limit() {
    let mut random = SplitMix64(1_540_002);
    for c in [SAAB, Compensation { gain: 10.0, ..SAAB }, Compensation { time: 0.5, ..SAAB }, Compensation { time: 2.0, ..SAAB }] {
        let most = c.rate * DT;
        let mut held = 0.0;
        let asked: Vec<f64> = (0..20_000).map(|k| {
            if k % 37 == 0 {
                held = 0.3 * random.next_signed();
            }
            held + 0.01 * random.next_signed()
        }).collect();
        let out = follow(&c, asked);
        assert!(out.windows(2).all(|w| (w[1].output - w[0].output).abs() <= most * (1.0 + 1e-12)));
        assert!(out.windows(2).filter(|w| (w[1].output - w[0].output).abs() > 0.999 * most).count() > 1_000, "the limit is not met");
    }
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(SAAB.try_next(&Limited::default(), bad, DT).is_err() && SAAB.try_next(&Limited { feedback: bad, ..Limited::default() }, 0.0, DT).is_err());
    }
    for bad in [f64::NAN, 0.0, -1.0] {
        for c in [Compensation { gain: bad, ..SAAB }, Compensation { time: bad, ..SAAB }, Compensation { rate: bad, ..SAAB }] {
            assert!(c.try_next(&Limited::default(), 0.0, DT).is_err(), "{c:?}");
        }
        assert!(SAAB.try_next(&Limited::default(), 0.0, bad).is_err());
    }
}

/// x = u + δ; y towards x by at most 0.002; δ' = aδ + 7.5 (1 − a)(y − x), a = exp(−0.02).
#[test]
fn three_periods_are_those_worked_out_by_hand() {
    let out = follow(&Compensation { rate: 0.1, ..SAAB }, [0.01, 0.01, 0.0]);
    let wanted = [(0.002, -0.001_188_079_601_594_681_9), (0.004, -0.001_879_172_107_996_264_7), (0.002, -0.001_265_866_350_599_821_8)];
    for (got, (y, feedback)) in out.iter().zip(wanted) {
        assert!((got.output - y).abs() < 1e-15 && (got.feedback - feedback).abs() < 1e-15, "{got:?}");
    }
}

/// Lag [rad] of the part of `y` with the frequency `omega` behind sin(ωt), over whole periods.
fn lag(y: &[f64], omega: f64) -> f64 {
    let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (k, y)| {
        let at = omega * DT * k as f64;
        (s + y * at.sin(), c + y * at.cos())
    });
    -c.atan2(s)
}

#[test]
fn a_fast_sine_lags_less_and_the_difference_dies_out() {
    let most = SAAB.rate * DT;
    // near the frequency of the control, 1.45 rad/s, 250 steps a period
    let omega = 2.0 * std::f64::consts::PI / (250.0 * DT);
    for size in [0.1, 0.15, 0.2] {
        let asked: Vec<f64> = (0..250 * 12).map(|k| size * (omega * DT * k as f64).sin()).collect();
        assert!(size * omega > SAAB.rate, "the sine is not too fast");
        let plain: Vec<f64> = asked.iter().scan(0.0, |y, u| {
            *y += (u - *y).clamp(-most, most);
            Some(*y)
        }).collect();
        let helped = follow(&SAAB, asked.iter().copied());
        let steady = |y: &[f64]| lag(&y[250 * 4..], omega).to_degrees();
        let [without, with] = [steady(&plain), steady(&helped.iter().map(|x| x.output).collect::<Vec<_>>())];
        println!("{size} rad: lag {without:.1} deg, with the compensation {with:.1} deg");
        assert!(without > 5.0 && with < 0.6 * without);
    }
    // a step, then rest: once the limit is not met any more the rest falls with τ
    let out = follow(&SAAB, std::iter::repeat_n(0.1, 1_000));
    let free = out.windows(2).rposition(|w| (w[1].output - w[0].output).abs() >= most * (1.0 - 1e-9)).unwrap() + 2;
    let left = |k: usize| out[k].output - 0.1;
    assert!(left(free).abs() > 1e-4);
    for after in [50, 100, 200] {
        assert!((left(free + after) / left(free) - (-(after as f64) * DT / SAAB.time).exp()).abs() < 1e-9);
    }
}
