//! The lookup of the newest finished runs of this workflow, whose plans the
//! remote cache may still hold.

use futures::future::{OptionFuture, join_all};
use std::cmp::Reverse;

use turboshard_plan::RunId;

use super::{GitHubClient, GitHubError, RunQuery, WorkflowRun};

mod scope;

pub use self::scope::{
    BranchEvent, BranchRuns, RecentRun, RecentScope, RecentTier, RunRef,
};

impl GitHubClient {
    /// # Recent Finished Runs
    ///
    /// Lists the newest completed runs of this branch, then of a pull
    /// request's base branch, then of pushes to the default branch, then of
    /// merge-queue events, each tier newest first and at most three, without
    /// the current run. The listings run concurrently, and a failed one leaves
    /// the others' runs.
    pub async fn recent_runs(
        &self,
        scope: &RecentScope,
    ) -> Result<Vec<RecentRun>, GitHubError> {
        let listings =
            scope.build_queries().into_iter().map(|(tier, query)| {
                let listing = query.map(|query| self.list_finished(query));
                async move { (tier, OptionFuture::from(listing).await) }
            });
        join_all(listings)
            .await
            .into_iter()
            .filter_map(|(tier, listed)| {
                listed.map(|l| {
                    l.map(|runs| sort_newest_first(tier, runs, scope.current))
                })
            })
            .map(TierRuns)
            .reduce(TierRuns::merge_with)
            .map_or_else(|| Ok(Vec::new()), |merged| merged.0)
    }

    /// Lists the runs that a query selects, and logs a warning when the
    /// listing fails.
    async fn list_finished(
        &self,
        query: RunQuery,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let runs = self.workflow_runs(&query).await;
        runs.inspect_err(|error| {
            tracing::warn!(%error, "a recent-run listing failed");
        })
    }
}

/// The runs that one or more tiers listed, or the error of a failed listing.
struct TierRuns(Result<Vec<RecentRun>, GitHubError>);

impl TierRuns {
    /// Joins the runs of two listings. One listing failing leaves the other's
    /// runs, and only two failures fail the lookup.
    fn merge_with(self, next: Self) -> Self {
        Self(match (self.0, next.0) {
            (Ok(so_far), Ok(next)) => Ok([so_far, next].concat()),
            (Ok(runs), Err(_)) | (Err(_), Ok(runs)) => Ok(runs),
            (Err(error), Err(_)) => Err(error),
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
