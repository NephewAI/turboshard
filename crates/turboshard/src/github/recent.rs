//! The lookup of the newest finished runs of this workflow, whose plans the
//! remote cache may still hold.

use camino::Utf8PathBuf;
use futures::future::OptionFuture;
use std::cmp::Reverse;

use turboshard_plan::RunId;

use super::{GitHubClient, GitHubError, NewestRuns, RunQuery, WorkflowRun};

mod scope;

pub use self::scope::{
    BranchEvent, BranchRuns, RecentRun, RecentScope, RecentTier, RunRef,
};

/// How many recent runs each listing offers, because the newest may have
/// failed early.
const OFFERED: NewestRuns = NewestRuns(3);

impl GitHubClient {
    /// # Recent Finished Runs
    ///
    /// Lists the newest completed runs of this branch, then of pushes to the
    /// default branch, then of merge-queue events, each tier newest first and
    /// at most three, without the current run. The listings run concurrently,
    /// and a failed one leaves the others' runs.
    pub async fn recent_runs(
        &self,
        scope: &RecentScope,
    ) -> Result<Vec<RecentRun>, GitHubError> {
        let workflow = &scope.workflow;
        let own = scope.own.as_ref().map(|own| {
            let branch = Some(own.branch.clone());
            self.list_finished(workflow, branch, own.event.to_event_name())
        });
        let default = Some(scope.default_branch.clone());
        let (own, pushed, queued) = tokio::join!(
            OptionFuture::from(own),
            self.list_finished(workflow, default, "push"),
            self.list_finished(workflow, None, "merge_group")
        );
        [
            (RecentTier::ThisBranch, own),
            (RecentTier::DefaultBranch, Some(pushed)),
            (RecentTier::MergeQueue, Some(queued)),
        ]
        .into_iter()
        .filter_map(|(tier, listed)| {
            let listed = listed?;
            Some(
                listed.map(|runs| sort_newest_first(tier, runs, scope.current)),
            )
        })
        // One listing failing leaves the others' runs.
        .reduce(|so_far, next| match (so_far, next) {
            (Ok(so_far), Ok(next)) => Ok([so_far, next].concat()),
            (Ok(runs), Err(_)) | (Err(_), Ok(runs)) => Ok(runs),
            (Err(error), Err(_)) => Err(error),
        })
        .unwrap_or_else(|| Ok(Vec::new()))
    }

    /// Lists the newest finished runs that an `event` started, and logs a
    /// warning when the listing fails.
    async fn list_finished(
        &self,
        workflow: &Utf8PathBuf,
        branch: Option<String>,
        event: &str,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let query = RunQuery {
            workflow: workflow.clone(),
            branch,
            event: Some(event.to_owned()),
            status: Some("completed".to_owned()),
            newest: Some(OFFERED),
        };
        let runs = self.workflow_runs(&query).await;
        runs.inspect_err(|error| {
            tracing::warn!(%error, "a recent-run listing failed");
        })
    }
}

/// Orders one tier's runs newest first and drops the current run.
fn sort_newest_first(
    tier: RecentTier,
    mut runs: Vec<WorkflowRun>,
    current: RunId,
) -> Vec<RecentRun> {
    runs.sort_by_key(|run| Reverse((run.updated_at, run.id)));
    runs.iter()
        .filter(|run| run.id != current)
        .map(|run| RecentRun {
            tier,
            run: RunRef::from(run),
        })
        .collect()
}

#[cfg(test)]
mod recent_tests;
