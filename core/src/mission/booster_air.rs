//! Air forces on the booster flying tail first, for the return (C135 part 1;
//! docs/findings/C135_booster_return_method.md, section 5).
//!
//! NOT VALIDATED. The rules are those of tools/c107_booster_*.py; their numbers
//! come cut into legs, one for every stretch of Mach number on which none of
//! them jumps (tools/c135_return_tables.py). Only the angles of the file exist;
//! nothing is extrapolated. Above the last Mach number there is no table: the
//! axial coefficient is then what the caller gives, the normal force 0.

use crate::check::{finite, finite_all, finite_result, non_negative, positive, InputError};
use crate::math::{log10, pow, sin};

/// Crossflow Mach numbers up to which figure 2 and from which figure 1 of
/// NASA TR R-474 holds; between them the two are blended.
const FIGURE_2_UP_TO: f64 = 0.4;
const FIGURE_1_FROM: f64 = 0.5;
/// Fineness ratios of the two curves of figure 6 below its joint.
const FIGURE_6: [f64; 2] = [10.0, 12.0];
/// Below this Mach number the force on a frame is that of slender bodies.
const SUPERSONIC: f64 = 1.2;

/// A curve as (x, y), held at its ends.
pub type Curve = Vec<[f64; 2]>;

fn on(curve: &Curve, x: f64) -> f64 {
    let i = curve.partition_point(|p| p[0] <= x);
    if i == 0 {
        return curve[0][1];
    }
    if i == curve.len() {
        return curve[i - 1][1];
    }
    let (a, b) = (curve[i - 1], curve[i]);
    a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1])
}

/// The crossflow curves of NASA TR R-474 (data/reference/c107/crossflow.json).
#[derive(Clone, Debug)]
pub struct Crossflow {
    /// Figure 2, lower edge against log10 of the Reynolds number.
    pub down: Curve,
    /// Figure 1 against the crossflow Mach number.
    pub symbols: Curve,
    pub flight: Curve,
    /// Figure 6 and figure 4.
    pub eta: Curve,
    pub eta_10: Curve,
    pub eta_12: Curve,
    pub still: Curve,
    pub critical_log_re: f64,
    /// Lower edge of figure 2 at the Reynolds number where it is least.
    pub least: f64,
}

impl Crossflow {
    fn fast(&self, mach_n: f64, log_re: f64) -> (f64, f64) {
        let (symbols, flight) = (on(&self.symbols, mach_n), on(&self.flight, mach_n));
        if log_re < self.critical_log_re && mach_n < self.symbols[self.symbols.len() - 1][0] {
            return (symbols, symbols.max(flight));
        }
        (symbols.min(flight), symbols.max(flight))
    }

    /// Least and most drag of the section.
    fn drag(&self, mach_n: f64, log_re: f64) -> (f64, f64) {
        if mach_n >= FIGURE_1_FROM {
            return self.fast(mach_n, log_re);
        }
        let slow = on(&self.down, log_re);
        let low = if mach_n <= FIGURE_2_UP_TO {
            slow
        } else {
            let w = (mach_n - FIGURE_2_UP_TO) / (FIGURE_1_FROM - FIGURE_2_UP_TO);
            (1.0 - w) * slow + w * self.fast(FIGURE_1_FROM, log_re).0
        };
        let high = on(&self.symbols, mach_n);
        (low.min(high), high)
    }

    /// Part of the drag of an endless cylinder that a body of `fineness` has.
    fn eta(&self, mach_n: f64, fineness: f64) -> f64 {
        let joint = self.eta[0];
        if mach_n >= joint[0] {
            return on(&self.eta, mach_n);
        }
        let at = |curve: &Curve| {
            let last = curve[curve.len() - 1];
            if mach_n <= last[0] { on(curve, mach_n) } else { last[1] + (mach_n - last[0]) / (joint[0] - last[0]) * (joint[1] - last[1]) }
        };
        let (ten, twelve) = (at(&self.eta_10), at(&self.eta_12));
        let [a, b] = FIGURE_6.map(|f| on(&self.still, f));
        ten + (twelve - ten) * (on(&self.still, fineness) - a) / (b - a)
    }
}

/// One size of fin with or without upwash at one angle: what its factor k is
/// made of (`c107_booster_table.fin_k`).
#[derive(Clone, Debug)]
pub struct FinCase {
    pub width: f64,
    pub height: f64,
    pub chord: f64,
    /// C_N when the lattice turns the air fully (k = 1).
    pub whole: f64,
    /// Largest k below the speed of sound, as it stands and on its side.
    pub still: [f64; 2],
    /// Measured Mach numbers on both sides: k least, most, and the same as a
    /// part of the largest k. Empty: nothing measured.
    pub sides: Vec<[f64; 4]>,
    /// Subsonic stations that lower the least k near the speed of sound.
    pub floors: Vec<[f64; 2]>,
    pub dip: f64,
    pub dipped: bool,
    /// Windward and leeward fins: k least, most, parts least, most, upright.
    pub facing: [f64; 5],
}

impl FinCase {
    fn top(&self, mach: f64, across: f64, still: f64) -> f64 {
        if mach < SUPERSONIC { still } else { 1.0 + 2.0 * self.chord / ((mach * mach - 1.0).sqrt() * across) }
    }

    /// Least and most C_N of three fins, one of them in line with the wind.
    fn three(&self, mach: f64) -> [f64; 2] {
        let top = self.top(mach, self.width, self.still[0]);
        let mut side = [0.0, top];
        if !self.sides.is_empty() {
            let least = |k: &[f64; 4]| k[0].min(k[2] * top);
            let mut low = self.sides.iter().map(least).fold(f64::INFINITY, f64::min);
            let high = self.sides.iter().map(|k| k[1].max(k[3] * top)).fold(f64::NEG_INFINITY, f64::max);
            if self.dipped {
                low *= self.dip;
            }
            low = self.floors.iter().map(|k| self.dip * k[0].min(k[1] * top)).fold(low, f64::min);
            side = [low.max(0.0), high.min(top)];
        }
        let [k_low, k_high, part_low, part_high, upright] = self.facing;
        let (low, high) = (k_low.min(part_low * top), k_high.max(part_high * top));
        let facing = [0.0f64.min(low).min(part_high * top).min(upright * self.top(mach, self.height, self.still[1])), top.max(high)];
        core::array::from_fn(|i| (facing[i] + 2.0 * side[i]) * self.whole)
    }
}

/// Everything that is constant between two Mach numbers.
#[derive(Clone, Debug)]
pub struct AirLeg {
    pub mach: [f64; 2],
    /// Least and most C_A of the body at every angle.
    pub body: Vec<[f64; 2]>,
    /// By size: C_A of three fins per c_x, and the most c_x of a solid plate.
    pub plates: Vec<[f64; 2]>,
    /// Measured ends of the C_A of three fins; None where nothing was measured.
    pub inner: Option<[f64; 2]>,
    /// Factors on the least and the most crossflow force; 0: no normal force.
    pub ratios: [f64; 2],
    /// By angle after the first (0 deg).
    pub fins: Vec<Vec<FinCase>>,
}

/// The table of the return.
#[derive(Clone, Debug)]
pub struct ReturnAir {
    pub area: f64,
    pub diameter: f64,
    pub plan_over_area: f64,
    pub fineness: f64,
    /// Angles away from tail first [deg]; the first is 0.
    pub angles: Vec<f64>,
    /// Below this Mach number the crossflow of every Reynolds number is run.
    pub slow_below: f64,
    pub gamma: f64,
    pub plates_up_to: f64,
    pub crossflow: Crossflow,
    pub legs: Vec<AirLeg>,
    /// C8: Mach number, and by angle after the first C_N and station [m].
    pub measured: Vec<(f64, Vec<[f64; 2]>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Least,
    Most,
}

/// What is taken for the force across the body. All but `Rule` are comparisons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// The reviewed rule, no force to the side.
    Rule,
    /// The rule, and below `slow_below` the force of a one-sided wake to the
    /// side `ahead x lift` or against it, as large as the most crossflow force.
    WakeAlong,
    WakeAgainst,
    /// The measurements of C8 between its Mach numbers, elsewhere the rule.
    Measured,
}

/// Which end of every range one flight takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ends {
    pub body_axial: End,
    pub fins_axial: End,
    /// The measured ends of the fins where there are any, else the outer ones.
    pub fins_inner: bool,
    /// Whether the engine end carries its force across the body.
    pub engine_end: bool,
    pub crossflow: End,
    pub fins_normal: End,
    /// C_A above the last Mach number of the table.
    pub above_table: f64,
    pub body: Body,
}

impl End {
    fn of(self, pair: [f64; 2]) -> f64 {
        match self {
            End::Least => pair[0],
            End::Most => pair[1],
        }
    }
}

/// Coefficients on `area`: along the axis towards the nose, across it, and to
/// the side `ahead x lift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients {
    pub axial: f64,
    pub normal: f64,
    pub aside: f64,
}

/// The parts of the forces, for the moments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    pub body_axial: f64,
    /// Crossflow, whose centre is the middle of the body, and the engine end.
    pub crossflow: f64,
    pub engine_end: f64,
    /// Instead of both: C_N and station from the engine end [m] as measured.
    pub measured: Option<[f64; 2]>,
    /// Least and most of all three fins together.
    pub fins_axial: [f64; 2],
    pub fins_normal: [f64; 2],
    pub aside: f64,
}

impl ReturnAir {
    pub fn check(&self) -> Result<(), InputError> {
        for (name, x) in [("area", self.area), ("diameter", self.diameter), ("plan_over_area", self.plan_over_area), ("fineness", self.fineness), ("gamma", self.gamma - 1.0), ("plates_up_to", self.plates_up_to)] {
            positive(name, x)?;
        }
        non_negative("slow_below", self.slow_below)?;
        finite_all("angles", &self.angles)?;
        finite_all("crossflow", [&self.crossflow.critical_log_re, &self.crossflow.least])?;
        let c = &self.crossflow;
        for curve in [&c.down, &c.symbols, &c.flight, &c.eta, &c.eta_10, &c.eta_12, &c.still] {
            finite_all("crossflow curve", curve.iter().flatten())?;
            if curve.is_empty() || curve.windows(2).any(|w| w[1][0] < w[0][0]) {
                return Err(InputError::OutOfDomain("crossflow curve"));
            }
        }
        for (mach, by_angle) in &self.measured {
            finite_all("measured", by_angle.iter().flatten().chain([mach]))?;
            if by_angle.len() + 1 != self.angles.len() {
                return Err(InputError::OutOfDomain("measured"));
            }
        }
        if self.measured.windows(2).any(|w| w[1].0 <= w[0].0) {
            return Err(InputError::OutOfDomain("measured"));
        }
        let joined = self.legs.windows(2).all(|w| w[0].mach[1] == w[1].mach[0]) && self.legs.iter().all(|l| l.mach[1] > l.mach[0]);
        let whole = |l: &AirLeg| l.body.len() == self.angles.len() && l.fins.len() + 1 == self.angles.len() && !l.plates.is_empty() && l.fins.iter().all(|f| !f.is_empty());
        for l in &self.legs {
            finite_all("legs", l.mach.iter().chain(l.body.iter().flatten()).chain(l.plates.iter().flatten()).chain(l.inner.iter().flatten()).chain(&l.ratios))?;
            for f in l.fins.iter().flatten() {
                let single = [&f.width, &f.height, &f.chord, &f.whole, &f.dip];
                finite_all("fins", single.into_iter().chain(&f.still).chain(f.sides.iter().flatten()).chain(f.floors.iter().flatten()).chain(&f.facing))?;
                positive("fin width", f.width)?;
                positive("fin height", f.height)?;
            }
        }
        if self.legs.is_empty() || self.legs[0].mach[0] != 0.0 || !joined || !self.legs.iter().all(whole) || self.angles[0] != 0.0 {
            return Err(InputError::OutOfDomain("legs"));
        }
        Ok(())
    }

    /// Number of the leg that holds `mach`; beyond the table the number of legs.
    pub fn try_leg(&self, mach: f64) -> Result<usize, InputError> {
        non_negative("mach", mach)?;
        Ok(self.legs.partition_point(|l| l.mach[1] <= mach))
    }

    /// Mach numbers at which `leg` starts and ends.
    pub fn borders(&self, leg: usize) -> [f64; 2] {
        self.legs.get(leg).map_or([self.legs[self.legs.len() - 1].mach[1], f64::INFINITY], |l| l.mach)
    }

    /// Stagnation pressure behind a normal shock in front, vacuum behind.
    fn pressure_limit(&self, mach: f64) -> f64 {
        let (g, m) = (self.gamma, mach * mach);
        let pitot = pow((g + 1.0) * (g + 1.0) * m / (2.0 * (2.0 * g * m - (g - 1.0))), g / (g - 1.0)) * (1.0 - g + 2.0 * g * m) / (g + 1.0);
        2.0 * pitot / (g * m)
    }

    /// Least and most C_A of the three fins, outer ends.
    fn fins_outer(&self, leg: &AirLeg, mach: f64) -> [f64; 2] {
        let mach = mach.min(self.plates_up_to);
        let limit = if mach > 1.0 { self.pressure_limit(mach) } else { f64::INFINITY };
        [0.0, leg.plates.iter().map(|p| p[0] * p[1].min(limit)).fold(0.0, f64::max)]
    }

    /// C_N of the crossflow of the body [least, most] and of its engine end.
    fn body_normal(&self, leg: &AirLeg, mach: f64, reynolds: f64, angle: f64) -> ([f64; 2], f64) {
        if leg.ratios[1] == 0.0 || angle == 0.0 {
            return ([0.0; 2], 0.0);
        }
        let a = angle.to_radians();
        let mach_n = mach * sin(a);
        let factor = self.crossflow.eta(mach_n, self.fineness) * self.plan_over_area * sin(a) * sin(a);
        let (low, high) = if mach < self.slow_below {
            let high = on(&self.crossflow.symbols, mach_n);
            (self.crossflow.least.min(high), high)
        } else {
            self.crossflow.drag(mach_n, log10((reynolds * sin(a)).max(1.0)))
        };
        ([low * factor * leg.ratios[0], high * factor * leg.ratios[1]], sin(2.0 * a) * crate::math::cos(0.5 * a) * leg.ratios[1])
    }

    /// The measured C_N and station at `mach`, straight between the Mach numbers.
    fn measured_at(&self, mach: f64, angle: usize) -> Option<[f64; 2]> {
        let i = self.measured.partition_point(|m| m.0 <= mach);
        let last = self.measured.last().filter(|m| m.0 == mach);
        if let Some(m) = last {
            return Some(m.1[angle - 1]);
        }
        if i == 0 || i == self.measured.len() {
            return None;
        }
        let ((low, a), (high, b)) = (&self.measured[i - 1], &self.measured[i]);
        let part = (mach - low) / (high - low);
        Some(core::array::from_fn(|k| a[angle - 1][k] + part * (b[angle - 1][k] - a[angle - 1][k])))
    }

    /// The forces part by part at `mach` in `leg` (its border included), the
    /// Reynolds number on the diameter and the angle number `angle`.
    pub fn try_parts(&self, leg: usize, mach: f64, reynolds: f64, angle: usize, ends: &Ends) -> Result<Parts, InputError> {
        non_negative("mach", mach)?;
        positive("reynolds", reynolds)?;
        finite("above_table", ends.above_table)?;
        let alpha = *self.angles.get(angle).ok_or(InputError::OutOfDomain("angle"))?;
        let none = Parts { body_axial: ends.above_table, crossflow: 0.0, engine_end: 0.0, measured: None, fins_axial: [0.0; 2], fins_normal: [0.0; 2], aside: 0.0 };
        let Some(found) = self.legs.get(leg) else { return Ok(none) };
        let mach = mach.clamp(found.mach[0], found.mach[1]);
        let fins_axial = if ends.fins_inner { found.inner } else { None }.unwrap_or_else(|| self.fins_outer(found, mach));
        let straight = Parts { body_axial: ends.body_axial.of(found.body[angle]), fins_axial, ..none };
        if angle == 0 {
            return Ok(straight);
        }
        let (side, face) = self.body_normal(found, mach, reynolds, alpha);
        let all = found.fins[angle - 1].iter().map(|f| f.three(mach));
        let least = all.clone().map(|f| f[0].min(f[1])).fold(f64::INFINITY, f64::min);
        let most = all.map(|f| f[0].max(f[1])).fold(f64::NEG_INFINITY, f64::max);
        let wake = if mach < self.slow_below { side[1] } else { 0.0 };
        Ok(Parts {
            crossflow: ends.crossflow.of(side),
            engine_end: if ends.engine_end { face } else { 0.0 },
            measured: if ends.body == Body::Measured { self.measured_at(mach, angle) } else { None },
            fins_normal: [least, most],
            aside: match ends.body {
                Body::WakeAlong => wake,
                Body::WakeAgainst => -wake,
                Body::Rule | Body::Measured => 0.0,
            },
            ..straight
        })
    }

    /// Coefficients of the whole vehicle: `try_parts` added up.
    pub fn try_at(&self, leg: usize, mach: f64, reynolds: f64, angle: usize, ends: &Ends) -> Result<Coefficients, InputError> {
        let p = self.try_parts(leg, mach, reynolds, angle, ends)?;
        let axial = if leg < self.legs.len() { p.body_axial + ends.fins_axial.of(p.fins_axial) } else { p.body_axial };
        let body = p.measured.map_or(p.crossflow + p.engine_end, |m| m[0]);
        let normal = if angle == 0 { 0.0 } else { body + ends.fins_normal.of(p.fins_normal) };
        finite_result("coefficients", [&axial, &normal, &p.aside])?;
        Ok(Coefficients { axial, normal, aside: p.aside })
    }
}
