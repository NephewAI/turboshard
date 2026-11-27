//! The gate: the run's verdict from every job's result, as pure rules.

mod decision;
mod error;
mod inputs;
mod reason;
mod results;
mod verdict;

use std::process::ExitCode;

pub use self::decision::{Cancelled, Decision, Failed, NewerRun};
pub use self::error::GateError;
pub use self::inputs::GateInputs;
pub use self::reason::Reason;
pub use self::results::{JobCount, JobResult, JobResults};
pub use self::verdict::{Outcome, Verdict};
use crate::exit::Failure;

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl Gate {
    /// Judges the run and says how the process exits.
    pub fn run(inputs: &GateInputs) -> Result<ExitCode, Failure> {
        let verdict = inputs.decide()?.settle()?;
        verdict.announce();
        Ok(verdict.outcome.exit().code())
    }
}

#[cfg(test)]
mod tests;
