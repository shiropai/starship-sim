//! What a flight of the closed loop can be asked to do: the rules of the guidance, those
//! of before included, and the errors it is flown with.

use super::reserve::Parts;
use crate::determinism::SplitMix64;
use crate::gnc::entry_estimate::{Correction, Learned, Reader};
use crate::math::{cos, sin};
use nalgebra::Vector3;

/// A plan is searched for until no time moves by more than `SETTLED` [s],
/// at most so many rounds.
pub const MOST_ROUNDS: u32 = 20;

/// How range and crossrange are planned (method, section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planning {
    /// Range without the reversals to come (part 1).
    Apart,
    /// Both in one prediction with the reversals; most rounds in every cycle.
    Together(u32),
}

/// 1 σ of every error (data/sensors.yaml, all analog); gyro in deg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sensors {
    pub position: f64,
    pub speed: f64,
    pub load_bias: f64,
    pub load_noise: f64,
    pub reader: Reader,
    /// [deg/s] and [deg/√s]
    pub gyro_bias: f64,
    pub gyro_walk: f64,
}

impl Sensors {
    pub const PERFECT: Self = Self { position: 0.0, speed: 0.0, load_bias: 0.0, load_noise: 0.0, reader: Reader { quantum: 0.0, full_scale: f64::INFINITY }, gyro_bias: 0.0, gyro_walk: 0.0 };
}

/// How the guidance uses what it measures; the last is broken on purpose (check 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Learning {
    On,
    Off,
    Backwards,
}

impl Learning {
    pub(super) fn used(self, x: Learned) -> Learned {
        Learned { above: self.used_of(x.above), below: self.used_of(x.below) }
    }

    fn used_of(self, c: Correction) -> Correction {
        match self {
            Self::On => c,
            Self::Off => Correction::NONE,
            Self::Backwards => Correction { normal: 1.0 / c.normal, axial: -c.axial, place: c.place.map(|p| p.map(|x| 1.0 - x)) },
        }
    }
}

/// Numbers drawn before the flight and once per cycle, in a fixed order, so that
/// they do not depend on the step.
#[derive(Clone, Debug)]
pub struct Draws {
    source: SplitMix64,
    /// Axes: normal and axial; roll, pitch and yaw.
    pub(super) load_bias: [f64; 2],
    pub(super) gyro_bias: [f64; 3],
    /// Everything drawn so far, when it is asked for (check 10).
    pub kept: Option<Vec<f64>>,
}

pub(super) struct Cycle {
    pub position: Vector3<f64>,
    pub speed: Vector3<f64>,
    pub load: [f64; 2],
    pub walk: [f64; 3],
}

impl Draws {
    pub fn new(seed: u64, keep: bool) -> Self {
        let mut d = Self { source: SplitMix64(seed), load_bias: [0.0; 2], gyro_bias: [0.0; 3], kept: keep.then(Vec::new) };
        d.load_bias = d.some();
        d.gyro_bias = d.some();
        d
    }

    fn some<const N: usize>(&mut self) -> [f64; N] {
        let out = std::array::from_fn(|_| self.source.gaussian());
        if let Some(k) = &mut self.kept {
            k.extend(out);
        }
        out
    }

    pub(super) fn cycle(&mut self) -> Cycle {
        Cycle { position: Vector3::from(self.some::<3>()), speed: Vector3::from(self.some::<3>()), load: self.some(), walk: self.some() }
    }
}

/// Attitude error about the axes of the body [deg]: roll, pitch, yaw. The three
/// add up on their own; that the body turns meanwhile is left out, which keeps the
/// error of a constant bias at its largest 【本專案自訂】.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drift(pub [f64; 3]);

impl Drift {
    /// Parts: angle of attack, bank (about the velocity), sideslip [deg]. The
    /// velocity lies at (cos α, 0, sin α) in the body.
    pub fn parts(&self, alpha: f64) -> [f64; 3] {
        let [roll, pitch, yaw] = self.0;
        let (s, c) = (sin(alpha.to_radians()), cos(alpha.to_radians()));
        [pitch, roll * c + yaw * s, yaw * c - roll * s]
    }
}

/// Which rules of the guidance fly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// Those of batch 1 (`5fcb2e00`): one correction for both tables, and of the
    /// last plan only the bank may stay (ruling 121). For comparing only.
    Batch1,
    /// Ruling 127, section 4: one correction for each table, and the whole last
    /// plan, bank and reversal times, stays unless the new one ends nearer.
    Ruling127,
    /// Those and, above Mach 5, a reserve for the coefficients under it (rulings 129
    /// and 130, section 4). As flown on 2026-12-30, for comparing only.
    Ruling130,
    /// The reserve counts the time that learning takes (ruling 134, section 2).
    Ruling134,
    /// Those and parts (2) and (3) of ruling 135, section 2; part (1), a reserve
    /// under Mach 5, was taken out after its check failed (ruling 136).
    Ruling135,
    /// Ruling 134 with only one of the two: for the checks.
    Partly(Parts),
    /// The same, but in every cycle above Mach 5 the plan that leaves the most, also when
    /// the own one leaves enough. For comparing only, not approved.
    ReserveMost,
    /// The reserve with its sign the wrong way round: broken on purpose.
    ReserveBackwards,
    /// Ruling 135 and, under Mach 5, a trim of the angle of attack (ruling 129).
    Trimmed,
    /// The trim the wrong way round: broken on purpose.
    TrimBackwards,
    /// The last round (rulings 138 and 146): as `Trimmed`, and the trim stays on its side.
    Last(Last),
}

/// What of the last round flies; both for what is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    /// The place between the ends of the table is learned, not κ and δ.
    pub place: bool,
    pub trim: bool,
    /// The reserve for the change counts the turn both ways (ruling 147).
    pub late: bool,
}

/// What is judged since ruling 146.
pub const LAST: Rules = Rules::Last(Last { place: true, trim: true, late: true });

impl Rules {
    pub fn reserves(self) -> bool {
        !matches!(self, Self::Batch1 | Self::Ruling127)
    }

    /// With the wait and the second reserve of ruling 134.
    pub fn waits(self) -> bool {
        matches!(self, Self::Ruling134 | Self::Ruling135 | Self::Partly(_) | Self::Trimmed | Self::TrimBackwards | Self::Last(_))
    }

    pub fn parts(self) -> Parts {
        match self {
            Self::Ruling135 | Self::Trimmed | Self::TrimBackwards | Self::Last(_) => Parts { reversals: true, learning: true },
            Self::Partly(parts) => parts,
            _ => Parts::default(),
        }
    }

    /// 1, or -1 the wrong way round; None without a trim.
    pub fn trims(self) -> Option<f64> {
        match self {
            Self::Trimmed | Self::Last(Last { trim: true, .. }) => Some(1.0),
            Self::TrimBackwards => Some(-1.0),
            _ => None,
        }
    }

    pub fn learns_the_place(self) -> bool {
        matches!(self, Self::Last(Last { place: true, .. }))
    }
}
