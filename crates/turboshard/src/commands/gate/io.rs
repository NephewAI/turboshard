//! The gate's I/O: the failure summary and the newer-run lookup.

mod planned_shard;
mod runner;
mod same_workflow;
mod stored_plan;
mod why;
mod why_failed;

use futures::future::join_all;

pub use self::planned_shard::PlannedShard;
use self::same_workflow::SameWorkflow;
pub use self::stored_plan::StoredPlan;
pub use self::why::Why;
pub use self::why_failed::WhyFailed;
use super::{Decision, NewerRun, Verdict};
use crate::actions::protocol::{Message, Protocol};
use crate::commands::run::{Connection, RunError};
use crate::environment::Environment;
use crate::turbo::cache::{RemoteCache, Staging};
use crate::turbo::settings::TurboSettings;

/// The gate's I/O: the remote cache and GitHub.
#[derive(Debug, Clone, Copy)]
pub struct GateIo<'a> {
    /// The run's environment.
    environment: &'a Environment,
}

impl<'a> GateIo<'a> {
    /// The gate's I/O for this run.
    #[must_use]
    pub const fn new(environment: &'a Environment) -> Self {
        Self { environment }
    }

    /// The verdict, after the I/O it needs, under a runtime of its own.
    pub fn verdict(&self, decision: Decision) -> Result<Verdict, RunError> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(RunError::Runtime)?;
        runtime.block_on(self.judge(decision))
    }

    /// A failure is explained, best effort; a cancel asks about a newer run.
    pub async fn judge(&self, decision: Decision) -> Result<Verdict, RunError> {
        match decision {
            Decision::Settled(verdict) => Ok(verdict),
            Decision::Failure(failed) => {
                if let Err(error) = self.explain().await {
                    tracing::warn!(%error, "couldn't tell why the run failed");
                }
                Ok(failed.verdict())
            }
            Decision::Cancelled(cancelled) => {
                Ok(cancelled.judge(self.newer_run().await?))
            }
        }
    }

    /// Reads this attempt's plan and failed lists, and writes what they say.
    pub async fn explain(&self) -> Result<WhyFailed, RunError> {
        let key = Connection(self.environment).key()?;
        let settings = TurboSettings::from_environment(self.environment);
        let temp = self.environment.runner.temp.clone();
        let staging = Staging(temp.ok_or_else(|| RunError::Missing {
            name: Message::from("RUNNER_TEMP"),
        })?);
        let cache = RemoteCache::connect(&settings, staging)?;
        let plan: StoredPlan = cache.plan(&key).await?.unwrap_or_default();
        let reading = plan.shards.iter().map(|s| cache.failed(&key, &s.name));
        let lists: Result<Vec<_>, _> =
            join_all(reading).await.into_iter().collect();
        let why = WhyFailed::gather(&plan.shards, &lists?);
        self.publish(&why)?;
        Ok(why)
    }

    /// Writes to the runner's files, or nowhere without them.
    fn publish(self, why: &WhyFailed) -> Result<(), RunError> {
        if let Ok(mut live) = Protocol::live(&self.environment.files) {
            return Ok(why.publish(&mut live)?);
        }
        let sink = std::io::sink;
        let mut quiet = Protocol::new(sink(), sink(), sink(), sink());
        Ok(why.publish(&mut quiet)?)
    }

    /// Whether a run of the same workflow, event and branch is newer.
    pub async fn newer_run(&self) -> Result<NewerRun, RunError> {
        let github = Connection(self.environment).client()?;
        let github = github.ok_or_else(|| RunError::Missing {
            name: Message::from("github-token"),
        })?;
        let same = SameWorkflow::of(&self.environment.run)?;
        let runs = github.workflow_runs(&same.query).await?;
        let newer = runs.iter().any(|found| found.id.0 > same.this.0);
        Ok(if newer {
            NewerRun::Exists
        } else {
            NewerRun::Absent
        })
    }
}

#[cfg(test)]
mod tests;
