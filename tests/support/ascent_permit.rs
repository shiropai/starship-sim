// Which plan may fly stage 2 of C111 and the checks after the main calculation. The
// made-up one always; the formal one only with the results of stage 1 of the same commit
// and, for stage 2, when all of it passed and the supervisor released it (ruling 157,
// sections 2 and 4).
#![allow(dead_code)]

use super::ascent_checks::{try_results, File, Results};
use super::ascent_formal_plan::{base_cases, Formal};
use super::ascent_made_up_plan::MadeUp;
use super::ascent_rows::Plan;
use super::ascent_turns::DAY;
use super::ascent_wind::Wind;

pub const FORMAL: &str = "formal";
/// Starts the line with which the supervisor releases stage 2 of one commit, in a review
/// file; `tools/c111_release.mjs` looks for it.
const RELEASE: &str = "第二階段放行：";

/// A plan that may fly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permit {
    MadeUp,
    Formal(Seal),
}

/// Only this file can make one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seal(());

pub fn stage_one() -> (u64, Vec<Wind>) {
    (1, vec![Wind::Day(DAY)])
}

/// Number of base cases of a plan.
pub fn count_of(name: &str) -> usize {
    match name {
        "made-up" => MadeUp::load().count(),
        FORMAL => base_cases().len(),
        other => panic!("unknown plan {other}"),
    }
}

impl Permit {
    /// For stage 2: `stage_one` is the joined file of stage 1, `release` what
    /// `tools/c111_release.mjs` found.
    pub fn try_stage_two(name: &str, count: usize, commit: &str, first: Option<File>, release: &str) -> Result<Self, String> {
        if name != FORMAL {
            return Ok(Self::MadeUp);
        }
        let file = first.ok_or("stage 2 needs the file of stage 1")?;
        let results = try_results(vec![file], name, commit, count, &[stage_one()])?;
        if let Some(base) = results.not_passed.first() {
            return Err(format!("{} flights of stage 1 did not pass, the first of base case {base}", results.not_passed.len()));
        }
        if !release.lines().any(|l| l.strip_prefix(RELEASE) == Some(commit)) {
            return Err(format!("stage 2 of {commit} is not released"));
        }
        Ok(Self::Formal(Seal(())))
    }

    /// For the checks: `results` exist only when they are whole and of this commit.
    pub fn of_checks(name: &str, _: &Results) -> Self {
        if name == FORMAL { Self::Formal(Seal(())) } else { Self::MadeUp }
    }

    pub fn load(self) -> Box<dyn Plan> {
        match self {
            Self::MadeUp => Box::new(MadeUp::load()),
            Self::Formal(_) => Box::new(Formal::try_load().unwrap()),
        }
    }
}
