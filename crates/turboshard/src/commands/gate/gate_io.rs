//! The gate's I/O: the failure summary and the newer-run lookup.

mod same_workflow;
mod task_failure;
mod why_failed;

use futures::future::join_all;

use self::same_workflow::SameWorkflow;
pub use self::task_failure::TaskFailure;
pub use self::why_failed::WhyFailed;
use super::NewerRun;
use crate::actions::api::GitHubClient;
use crate::commands::run::RunError;
use crate::commands::{CheckoutWorkspace, StoredPlan};
use crate::environment::ProcessEnvironment;

impl ProcessEnvironment {
    /// Reads this attempt's plan and failed lists, and writes what they say.
    pub async fn explain_failed_run(&self) -> Result<WhyFailed, RunError> {
        let key = self.run_key()?;
        let staging = CheckoutWorkspace::try_from(self)?.temp;
        let cache = self.connect_cache(staging)?;
        let plan: StoredPlan = cache.read_plan(&key).await?.unwrap_or_default();
        let reading =
            plan.shards.iter().map(|s| cache.read_failed(&key, &s.name));
        let lists: Result<Vec<_>, _> = join_all(reading)
            .await
            .into_iter()
            .map(|read| read.map(Option::unwrap_or_default))
            .collect();
        let why = WhyFailed::gather_failed_tasks(&plan.shards, &lists?);
        why.publish_summary(&mut self.files.open_protocol()?)?;
        Ok(why)
    }

    /// Whether a run of the same workflow, event and branch is newer.
    pub async fn find_newer_run(&self) -> Result<NewerRun, RunError> {
        let github = GitHubClient::try_from(self)?;
        let same = SameWorkflow::try_from(&self.run)?;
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
