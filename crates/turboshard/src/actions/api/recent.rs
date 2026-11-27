//! The newest finished runs of this workflow, whose plans may still be cached.

use std::cmp::Reverse;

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

/// The two listings a lookup reads, each as it ended.
struct Listings {
    /// The default branch's pushes.
    pushed: Result<Vec<WorkflowRun>, GitHubError>,
    /// The merge queue's runs.
    queued: Result<Vec<WorkflowRun>, GitHubError>,
}

impl Listings {
    /// The runs of both, or of the one that worked; the pushes' error if neither.
    fn combine(self) -> Result<Vec<WorkflowRun>, GitHubError> {
        match (self.pushed, self.queued) {
            (Ok(mut pushed), Ok(queued)) => {
                pushed.extend(queued);
                Ok(pushed)
            }
            (Ok(runs), Err(error)) | (Err(error), Ok(runs)) => {
                tracing::warn!(%error, "one recent-run listing failed");
                Ok(runs)
            }
            (Err(error), Err(_)) => Err(error),
        }
    }
}

impl GitHub {
    /// The three newest of this repository's completed pushes to the default branch and merge-queue runs.
    pub async fn recent_runs(
        &self,
        workflow: &WorkflowPath,
        default_branch: &Branch,
        budget: Deadline,
    ) -> Result<Vec<RunRef>, GitHubError> {
        // One listing failing or timing out leaves the other's runs.
        let finished = RunQuery::new(workflow.clone())
            .in_status(RunStatus::Completed)
            .at_least(NewestRuns(OFFERED));
        let pushed = finished
            .clone()
            .on_branch(default_branch.clone())
            .from_event(EventName("push".to_owned()));
        let queued = finished.from_event(EventName("merge_group".to_owned()));
        let (pushed, queued) = tokio::join!(
            budget.run(self.workflow_runs(&pushed)),
            budget.run(self.workflow_runs(&queued))
        );
        let mut runs = Listings { pushed, queued }.combine()?;
        runs.sort_by_key(|run| Reverse((run.updated_at, run.id)));
        Ok(runs
            .iter()
            .take(usize::from(OFFERED))
            .map(RunRef::from)
            .collect())
    }
}

#[cfg(test)]
mod tests;
