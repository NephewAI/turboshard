//! The newest finished runs of this workflow, whose plans may still be cached.

use std::cmp::Reverse;

use tokio::time::timeout;

use super::{
    Branch, Deadline, EventName, GitHub, GitHubError, NewestRuns, RunAttempt,
    RunId, RunQuery, RunStatus, WorkflowPath, WorkflowRun,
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
const OFFERED: u8 = 3;

impl GitHub {
    /// The three newest completed runs on the default branch or in the queue.
    pub async fn recent_runs(
        &self,
        workflow: &WorkflowPath,
        default_branch: &Branch,
        budget: Deadline,
    ) -> Result<Vec<RunRef>, GitHubError> {
        let both = self.recent_listings(workflow, default_branch);
        let (pushed, queued) = timeout(budget.0, both)
            .await
            .map_err(|_| GitHubError::TimedOut(budget))?;
        let mut runs = pushed?;
        runs.extend(queued?);
        runs.sort_by_key(|run| Reverse((run.updated_at, run.id)));
        Ok(runs
            .iter()
            .take(usize::from(OFFERED))
            .map(RunRef::from)
            .collect())
    }

    /// The two listings, in parallel.
    async fn recent_listings(
        &self,
        workflow: &WorkflowPath,
        default_branch: &Branch,
    ) -> (
        Result<Vec<WorkflowRun>, GitHubError>,
        Result<Vec<WorkflowRun>, GitHubError>,
    ) {
        let finished = RunQuery::new(workflow.clone())
            .in_status(RunStatus::Completed)
            .at_least(NewestRuns(OFFERED));
        let pushed = finished.clone().on_branch(default_branch.clone());
        let queued = finished.from_event(EventName("merge_group".to_owned()));
        tokio::join!(self.workflow_runs(&pushed), self.workflow_runs(&queued))
    }
}

#[cfg(test)]
mod tests;
