//! C111 (ruling 154): a rate limiter in the flight computer that gives the phase back
//! which an actuator at its rate limit loses. The basic form, without a bypass, of
//! Rundqwist et al. (Saab), US patent 5,528,119, FIG. 1: what the limiter could not
//! follow goes through a low-pass filter K/(τs + 1) back to its input,
//! x = u + δ, y = limited(x), ε = y − x, δ = K/(τs + 1) ε.
//! Here the filter is exact for an ε that is held over a period, and δ acts one period
//! later than in the patent, so that there is no loop without delay. The patent is for
//! unstable aircraft; its use on a rocket is an analogy.
//! Left out: the bypass for fast inputs of a pilot; the angle limit (the actuator's).

use crate::check::{finite, finite_all, finite_result, positive, InputError};

/// Limiter with phase compensation: the gain K [1], the time constant τ [s] and the rate
/// [rad/s], which is what the flight computer believes the actuators can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compensation {
    pub gain: f64,
    pub time: f64,
    pub rate: f64,
}

/// What went out last [rad] and what is fed back to the next command [rad].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limited {
    pub output: f64,
    pub feedback: f64,
}

impl Compensation {
    pub(crate) fn check(&self) -> Result<(), InputError> {
        positive("compensation gain", self.gain)?;
        positive("compensation time", self.time)?;
        positive("compensation rate", self.rate)
    }

    /// One control period of `dt` [s] with the command `asked` [rad]. As long as the
    /// limit is not met the output is the command, bit for bit.
    pub fn try_next(&self, last: &Limited, asked: f64, dt: f64) -> Result<Limited, InputError> {
        self.check()?;
        finite("command", asked)?;
        finite_all("limiter", [&last.output, &last.feedback])?;
        positive("dt", dt)?;
        let (input, most) = (asked + last.feedback, self.rate * dt);
        let change = input - last.output;
        let output = if change.abs() <= most { input } else { last.output + most.copysign(change) };
        let kept = crate::math::exp(-dt / self.time);
        let feedback = kept * last.feedback + self.gain * (1.0 - kept) * (output - input);
        finite_result("limiter", [&output, &feedback])?;
        Ok(Limited { output, feedback })
    }
}
