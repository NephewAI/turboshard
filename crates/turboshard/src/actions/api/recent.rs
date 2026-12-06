//! The newest finished runs of this workflow, whose plans may still be cached.

use camino::Utf8PathBuf;
use std::cmp::Reverse;
use std::time::Duration;

use turboshard_plan::{RunAttempt, RunId};

use super::deadline::run_with_deadline;
use super::{
    GitHubClient, GitHubError, NewestRuns, RunQuery, RunStatus,
    WorkflowRun,
};

/// A run and attempt whose `plan.json` the remote cache may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunRef {
    /// The run's number.
    pub run: RunId,
    /// The attempt that finished.
    pub attempt: RunAttempt,
}

impl From<&WorkflowRun> for RunRef {
    fn from(run: &WorkflowRun) -> Self {
        Self {
            run: run.id,
            attempt: run.attempt,
        }
    }
}

/// How many recent runs are offered, since the newest may have failed early.
const OFFERED: NewestRuns = NewestRuns(3);

impl GitHubClient {
    /// The three newest completed default-branch pushes and merge-queue runs.
    pub async fn recent_runs(
        &self,
        workflow: &Utf8PathBuf,
        default_branch: &str,
        budget: Duration,
    ) -> Result<Vec<RunRef>, GitHubError> {
        let branch = Some(default_branch.to_owned());
        let (pushed, queued) = tokio::join!(
            self.list_finished(workflow, branch, "push", budget),
            self.list_finished(workflow, None, "merge_group", budget)
        );
        // One listing failing or timing out leaves the other's runs.
        let mut runs = match (pushed, queued) {
            (Ok(pushed), Ok(queued)) => Ok([pushed, queued].concat()),
            (Ok(runs), Err(_)) | (Err(_), Ok(runs)) => Ok(runs),
            (Err(error), Err(_)) => Err(error),
        }?;
        runs.sort_by_key(|run| Reverse((run.updated_at, run.id)));
        Ok(runs
            .iter()
            .take(usize::from(OFFERED.0))
            .map(RunRef::from)
            .collect())
    }

    /// The newest finished runs an `event` started, warning when it fails.
    async fn list_finished(
        &self,
        workflow: &Utf8PathBuf,
        branch: Option<String>,
        event: &str,
        budget: Duration,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let query = RunQuery {
            workflow: workflow.clone(),
            branch,
            event: Some(event.to_owned()),
            status: Some(RunStatus::Completed),
            newest: Some(OFFERED),
        };
        let runs = run_with_deadline(budget, self.workflow_runs(&query)).await;
        runs.inspect_err(|error| {
            tracing::warn!(%error, "a recent-run listing failed");
        })
    }
}

#[cfg(test)]
mod tests;
