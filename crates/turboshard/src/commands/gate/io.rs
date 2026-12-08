//! The environment methods that read the stored failures and look up newer runs
//! on GitHub for the gate.

mod same_workflow;
mod task_failure;
mod why_failed;

use futures::future::join_all;

use self::same_workflow::SameWorkflow;
pub use self::task_failure::TaskFailure;
pub use self::why_failed::WhyFailed;
use super::NewerRun;
use crate::commands::{CheckoutWorkspace, StoredPlan};
use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;

impl ProcessEnvironment {
    /// # Explain Failed Run
    ///
    /// Reads this attempt's stored plan and each shard's failed-task list from
    /// the cache. It writes an annotation per failed task, the job summary and
    /// the `failed` output.
    pub async fn explain_failed_run(&self) -> eyre::Result<WhyFailed> {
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

    /// # Find Newer Run
    ///
    /// Asks GitHub whether a run of the same workflow, event and branch has a
    /// higher run id than this one.
    pub async fn find_newer_run(&self) -> eyre::Result<NewerRun> {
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
mod io_tests;
