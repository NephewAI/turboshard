//! The gate: the run's verdict from every job's result, as pure rules.

mod error;
mod inputs;
mod io;
mod results;
mod verdict;

pub use self::error::GateError;
pub use self::inputs::GateInputs;
pub use self::io::{GateIo, PlannedShard, StoredPlan, Why, WhyFailed};
pub use self::results::{JobCount, JobResult, JobResults};
pub use self::verdict::{NewerRun, Outcome, Verdict};
use crate::environment::ProcessEnvironment;

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl Gate {
    /// Judges the run, asking the cache or GitHub when the verdict needs it.
    pub async fn run_gate(
        inputs: &GateInputs,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let io = GateIo::new(environment);
        let verdict = inputs.decide(|| io.find_newer_run()).await?;
        if matches!(verdict, Verdict::JobsFailed(_)) {
            let explained = io.explain().await;
            explained
                .inspect_err(|error| {
                    tracing::warn!(%error, "couldn't tell why the run failed");
                })
                .ok();
        }
        Ok(verdict.conclude()?)
    }
}

#[cfg(test)]
mod tests;
