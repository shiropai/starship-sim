// One plane of C111 frozen at one moment and driven by commands at 50 Hz: the exact
// growth of its motions over one command, against which the margins with a plain
// delay are checked (ruling 128, section 5).
#![allow(dead_code)]

use nalgebra::{Complex, DMatrix, DVector};
use starship_core::gnc::ascent_linear::{AscentPlane, RollAxis};
use starship_core::gnc::ascent_margins::FASTEST_DRIFT;
use starship_core::gnc::attitude::{Actuator, ActuatorState, Gains};

/// Between two commands [s].
pub const PERIOD: f64 = 0.02;

pub fn times(g: &Gains, f: f64) -> Gains {
    Gains { proportional: g.proportional * f, derivative: g.derivative * f }
}

/// How the commands reach the engines: computed every PERIOD / `parts`, each
/// acting `waiting` of these later. (1, 1) is the program; (9, 13) has the same
/// delay with the holding, 13.5 / 9 = 1.5 periods, but samples nine times as often.
#[derive(Clone, Copy, PartialEq)]
pub struct Sampling {
    pub parts: usize,
    pub waiting: usize,
}

pub const PROGRAM: Sampling = Sampling { parts: 1, waiting: 1 };
pub const DENSE: Sampling = Sampling { parts: 9, waiting: 13 };
/// Steps per PERIOD.
pub const STEPS: usize = 36;

/// One command of the frozen plane: attitude, its rate, speed across the path,
/// engine angle and rate, and the commands waiting, the next one first.
pub fn one_command(n: Sampling, p: &AscentPlane, a: &Actuator, g: &Gains, x: &DVector<f64>) -> DVector<f64> {
    let (dt, steps) = (PERIOD / STEPS as f64, STEPS / n.parts);
    let next = g.command(x[0], x[1]);
    let (mut y, mut engine) = ([x[0], x[1], x[2]], ActuatorState { angle: x[3], rate: x[4] });
    for _ in 0..steps {
        let after = a.try_step(&engine, x[5], dt).unwrap();
        let swing = engine.mean_acceleration(&after, dt);
        let rate = |y: [f64; 3], share: f64| {
            let (d, alpha) = (engine.angle + share * (after.angle - engine.angle), y[0] - y[2] / p.airspeed);
            let turning = (p.aero_moment * alpha + p.rate_moment * y[1] + p.control_moment * d + p.swing_moment * swing) / p.inertia;
            [y[1], turning, (p.axial * y[0] + p.normal_force * alpha + p.rate_force * y[1] - p.control_force * d - p.swing_force * swing) / p.mass]
        };
        let moved = |k: [f64; 3], h: f64| std::array::from_fn(|i| y[i] + h * k[i]);
        let k1 = rate(y, 0.0);
        let k2 = rate(moved(k1, 0.5 * dt), 0.5);
        let k3 = rate(moved(k2, 0.5 * dt), 0.5);
        let k4 = rate(moved(k3, dt), 1.0);
        y = std::array::from_fn(|i| y[i] + dt / 6.0 * (k1[i] + 2.0 * (k2[i] + k3[i]) + k4[i]));
        engine = after;
    }
    DVector::from_iterator(x.len(), y.into_iter().chain([engine.angle, engine.rate]).chain(x.iter().copied().skip(6)).chain([next]))
}

/// Growth per command of every motion of the plane.
pub fn motions(n: Sampling, p: &AscentPlane, a: &Actuator, g: &Gains) -> Vec<Complex<f64>> {
    let size = 5 + n.waiting;
    let columns: Vec<DVector<f64>> = (0..size).map(|i| one_command(n, p, a, g, &DVector::from_fn(size, |j, _| if i == j { 1.0 } else { 0.0 }))).collect();
    DMatrix::from_columns(&columns).complex_eigenvalues().iter().copied().collect()
}

/// The same for turning about the long axis (ruling 156), where only the rate is fed back:
/// a plane without air, of which the angle turned and the speed across the path are left
/// out, for nothing there depends on them.
pub fn roll_motions(r: &RollAxis, a: &Actuator, derivative: f64) -> Vec<Complex<f64>> {
    let free = Actuator { rate_limit: 1e9, angle_limit: 1e9, ..*a };
    let p = AscentPlane { mass: 1.0, inertia: r.inertia, airspeed: 1.0, axial: 0.0, normal_force: 0.0, aero_moment: 0.0, rate_moment: r.rate_moment, rate_force: 0.0, control_force: 0.0, control_moment: r.control_moment, swing_force: 0.0, swing_moment: r.swing_moment };
    let g = Gains { proportional: 0.0, derivative };
    let size = 5 + PROGRAM.waiting;
    let columns: Vec<DVector<f64>> = (0..size).map(|i| one_command(PROGRAM, &p, &free, &g, &DVector::from_fn(size, |j, _| if i == j { 1.0 } else { 0.0 }))).collect();
    DMatrix::from_columns(&columns).remove_row(2).remove_column(2).remove_row(0).remove_column(0).complex_eigenvalues().iter().copied().collect()
}

/// Whether every motion of the roll dies out with the gain times each of `factors`.
pub fn roll_holds(r: &RollAxis, a: &Actuator, derivative: f64, factors: &[f64]) -> bool {
    factors.iter().all(|f| roll_motions(r, a, derivative * f).iter().all(|z| z.norm() < 1.0))
}

/// Growth per command of the slowest dying or fastest growing motion.
pub fn growth(n: Sampling, p: &AscentPlane, a: &Actuator, g: &Gains) -> f64 {
    motions(n, p, a, g).iter().map(|z| z.norm()).fold(0.0, f64::max)
}

/// Ruling 128, section 5: with the gains times each of `factors` every motion of the
/// sampled plane dies out; where the air turns the vehicle back one real motion may
/// grow as fast as the fastest slow drift. The limits of the actuator do not count.
pub fn holds(p: &AscentPlane, a: &Actuator, g: &Gains, factors: &[f64]) -> bool {
    let free = Actuator { rate_limit: 1e9, angle_limit: 1e9, ..*a };
    factors.iter().all(|f| {
        let growing: Vec<Complex<f64>> = motions(PROGRAM, p, &free, &times(g, *f)).into_iter().filter(|z| !(z.norm() < 1.0)).collect();
        match growing[..] {
            [] => true,
            [z] => p.aero_moment < 0.0 && z.im == 0.0 && z.re > 0.0 && z.re <= (FASTEST_DRIFT * PERIOD).exp(),
            _ => false,
        }
    })
}
