//! Both ends of the force on the Ship's body alone at 30 to 90 deg below Mach 5
//! (C107 part 2b, section 11 of docs/findings/C107_2b_belly_method.md; rulings
//! 94 and 96): the stored table of tools/c107_belly_body_range.py.
//!
//! NOT a validation: the formula stopped in every cell and the range is set by
//! wind-tunnel measurements of other bodies. Flags belong to the point asked for.

use crate::check::{finite_all, non_negative, positive, InputError};

/// C_N least and most, centre lowest and highest [m above the base], axial
/// difference least and most (to add to C_A(0) cos² α).
pub type Row = [f64; 6];

/// Reynolds numbers across the body, on its diameter, at which the kind of
/// crossflow changes; every kind keeps its own table and the jump stays.
const REGIME_BORDERS: [f64; 2] = [2e5, 2e6];
/// Nothing may rest on the values up to this angle [deg] and Mach number
/// together (ruling 94).
const REPORT_ONLY: (f64, f64) = (60.0, 1.2);
/// Below this Mach number no body was measured (ruling 94).
const MEASURED_FROM: f64 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flags {
    pub report_only: bool,
    pub no_measurement: bool,
}

pub fn flags(mach: f64, alpha: f64) -> Flags {
    Flags { report_only: alpha <= REPORT_ONLY.0 && mach <= REPORT_ONLY.1, no_measurement: mach < MEASURED_FROM }
}

/// The table of the three kinds of crossflow; rows by Mach number, then angle.
#[derive(Clone, Debug)]
pub struct BellyRange {
    machs: Vec<f64>,
    alphas: Vec<f64>,
    tables: [Vec<Row>; 3],
}

/// The table at one angle of attack.
#[derive(Clone, Debug)]
pub struct BellySlice {
    pub alpha: f64,
    machs: Vec<f64>,
    rows: [Vec<Row>; 3],
}

fn between(a: &Row, b: &Row, f: f64) -> Row {
    core::array::from_fn(|i| (1.0 - f) * a[i] + f * b[i])
}

/// Interval of `nodes` that holds `x` and the place in it; an error outside.
fn cell(nodes: &[f64], x: f64, name: &'static str) -> Result<(usize, f64), InputError> {
    if !(x >= nodes[0] && x <= nodes[nodes.len() - 1]) {
        return Err(InputError::OutOfDomain(name));
    }
    let i = nodes.partition_point(|n| *n <= x).clamp(1, nodes.len() - 1) - 1;
    Ok((i, (x - nodes[i]) / (nodes[i + 1] - nodes[i])))
}

/// Which of the three tables holds at this Reynolds number across the body.
fn regime(across: f64) -> usize {
    REGIME_BORDERS.iter().filter(|b| across >= **b).count()
}

impl BellyRange {
    pub fn try_new(machs: Vec<f64>, alphas: Vec<f64>, tables: [Vec<Row>; 3]) -> Result<Self, InputError> {
        let rising = |x: &[f64]| x.len() > 1 && x.windows(2).all(|w| w[1] > w[0]);
        finite_all("belly table", machs.iter().chain(&alphas).chain(tables.iter().flatten().flatten()))?;
        if !rising(&machs) || !rising(&alphas) || tables.iter().any(|t| t.len() != machs.len() * alphas.len()) {
            return Err(InputError::OutOfDomain("belly table"));
        }
        Ok(Self { machs, alphas, tables })
    }

    /// Mach numbers, angles [deg] and the rows of the three tables, as given.
    pub fn parts(&self) -> (&[f64], &[f64], &[Vec<Row>; 3]) {
        (&self.machs, &self.alphas, &self.tables)
    }

    /// The smallest angle of attack [deg] it has.
    pub fn first_angle(&self) -> f64 {
        self.alphas[0]
    }

    /// The table at the angle of attack `alpha` [deg].
    pub fn try_slice(&self, alpha: f64) -> Result<BellySlice, InputError> {
        let (j, f) = cell(&self.alphas, alpha, "angle of attack")?;
        let wide = self.alphas.len();
        let cut = |t: &Vec<Row>| (0..self.machs.len()).map(|i| between(&t[i * wide + j], &t[i * wide + j + 1], f)).collect();
        Ok(BellySlice { alpha, machs: self.machs.clone(), rows: self.tables.each_ref().map(cut) })
    }

    /// One point, the same number as from the slice, without making one.
    pub fn try_at(&self, alpha: f64, mach: f64, across: f64) -> Result<Row, InputError> {
        non_negative("mach", mach)?;
        positive("crossflow Reynolds number", across)?;
        let ((j, g), (i, f)) = (cell(&self.alphas, alpha, "angle of attack")?, cell(&self.machs, mach, "mach")?);
        let rows = &self.tables[regime(across)];
        let at = |i: usize| between(&rows[i * self.alphas.len() + j], &rows[i * self.alphas.len() + j + 1], g);
        Ok(between(&at(i), &at(i + 1), f))
    }
}

impl BellySlice {
    /// Values at `mach` and the Reynolds number `across` the body; an error
    /// outside the table.
    pub fn try_at(&self, mach: f64, across: f64) -> Result<Row, InputError> {
        non_negative("mach", mach)?;
        positive("crossflow Reynolds number", across)?;
        let (i, f) = cell(&self.machs, mach, "mach")?;
        let rows = &self.rows[regime(across)];
        Ok(between(&rows[i], &rows[i + 1], f))
    }
}
