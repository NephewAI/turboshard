//! The gate: the run's verdict from every job's result, as pure rules.

mod decision;
mod error;
mod inputs;
mod io;
mod reason;
mod results;
mod verdict;

use eyre::WrapErr as _;

pub use self::decision::{Cancelled, Decision, Failed, NewerRun};
pub use self::error::GateError;
pub use self::inputs::GateInputs;
pub use self::io::{GateIo, PlannedShard, StoredPlan, Why, WhyFailed};
pub use self::reason::Reason;
pub use self::results::{JobCount, JobResult, JobResults};
pub use self::verdict::{Outcome, Verdict};
use crate::environment::Environment;

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl Gate {
    /// Judges the run, asking the cache or GitHub when the decision needs it.
    pub fn run(
        inputs: &GateInputs,
        environment: &Environment,
    ) -> eyre::Result<()> {
        let decision = inputs.decide()?;
        let verdict = GateIo::new(environment)
            .verdict(decision)
            .wrap_err("couldn't gather what the gate needs")?;
        Ok(verdict.conclude()?)
    }
}

#[cfg(test)]
mod tests;
