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
use super::NewerRun;
use crate::actions::api::GitHub;
use crate::actions::protocol::Protocol;
use crate::commands::Workspace;
use crate::commands::run::RunError;
use crate::environment::Environment;
use crate::turbo::cache::{RemoteCache, RunKey};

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

    /// Reads this attempt's plan and failed lists, and writes what they say.
    pub async fn explain(&self) -> Result<WhyFailed, RunError> {
        let key = RunKey::of_context(&self.environment.run)?;
        let staging = Workspace::of(self.environment)?.temp;
        let cache = RemoteCache::from_environment(self.environment, staging)?;
        let plan: StoredPlan = cache.plan(&key).await?.unwrap_or_default();
        let reading = plan.shards.iter().map(|s| cache.failed(&key, &s.name));
        let lists: Result<Vec<_>, _> =
            join_all(reading).await.into_iter().collect();
        let why = WhyFailed::gather(&plan.shards, &lists?);
        why.publish(&mut Protocol::live(&self.environment.files)?)?;
        Ok(why)
    }

    /// Whether a run of the same workflow, event and branch is newer.
    pub async fn find_newer_run(&self) -> Result<NewerRun, RunError> {
        let github = GitHub::from_environment(self.environment)?;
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
