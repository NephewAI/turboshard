//! The gate: the run's verdict from every job's result, as pure rules.

mod decision;
mod error;
mod inputs;
mod io;
mod reason;
mod results;
mod verdict;

use std::process::ExitCode;

pub use self::decision::{Cancelled, Decision, Failed, NewerRun};
pub use self::error::GateError;
pub use self::inputs::GateInputs;
pub use self::io::{GateIo, PlannedShard, StoredPlan, Why, WhyFailed};
pub use self::reason::Reason;
pub use self::results::{JobCount, JobResult, JobResults};
pub use self::verdict::{Outcome, Verdict};
use crate::environment::Environment;
use crate::exit::{Context, Failure};

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl Gate {
    /// Judges the run, asking the cache or GitHub when the decision needs it.
    pub fn run(
        inputs: &GateInputs,
        environment: &Environment,
    ) -> Result<ExitCode, Failure> {
        let decision = inputs.decide()?;
        let verdict = GateIo::new(environment)
            .verdict(decision)
            .context("couldn't gather what the gate needs")?;
        verdict.announce();
        Ok(verdict.outcome.exit().code())
    }
}

#[cfg(test)]
mod tests;
