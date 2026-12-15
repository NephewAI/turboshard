//! The lookups that find the stored plan of a recent run or of the run to defer
//! to.

use super::hub::WorkflowHub;
use crate::commands::StoredPlan;
use crate::github::recent::{RecentRun, RecentTier, RunRef};
use futures::future::join_all;
use turboshard_turbo::RemoteCache;

/// A stored plan together with the run it belongs to.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct FoundRecentPlan {
    /// The listing that offered the run.
    pub(in crate::commands::plan) tier: RecentTier,
    /// The run the plan belongs to.
    pub(in crate::commands::plan) run: RunRef,
    /// The plan as the cache stored it.
    pub(in crate::commands::plan) plan: StoredPlan,
}

impl WorkflowHub {
    /// Finds the best recent run whose plan the cache holds, and logs a
    /// warning when none is found.
    pub(in crate::commands::plan) async fn recent_plan(
        &self,
        cache: &RemoteCache,
    ) -> Option<FoundRecentPlan> {
        let found = self.first_plan(cache).await;
        if found.is_none() {
            tracing::warn!(
                "no recent plan found; tasks weigh by fallbacks until stored"
            );
        }
        found
    }

    /// Reads the plans of the recent runs at the same time and returns the
    /// first stored one in tier order, newest first within a tier.
    async fn first_plan(&self, cache: &RemoteCache) -> Option<FoundRecentPlan> {
        let runs = self.client.recent_runs(&self.recent_scope()).await;
        let runs = runs
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't list recent runs");
            })
            .ok()?;
        let reads =
            runs.into_iter().map(|RecentRun { tier, run }| async move {
                let read =
                    cache.read_plan::<StoredPlan>(&self.plan_key(run)).await;
                read.inspect_err(|error| {
                    tracing::warn!(%error, "couldn't read a recent run's plan");
                })
                .ok()
                .flatten()
                .map(|plan| FoundRecentPlan {
                    tier,
                    run,
                    plan,
                })
            });
        join_all(reads).await.into_iter().flatten().next()
    }

    /// Reads the plan of the given run's current attempt, or logs a warning and
    /// returns `None` when it cannot.
    pub(in crate::commands::plan) async fn plan_of(
        &self,
        other: turboshard_plan::RunId,
        cache: &RemoteCache,
    ) -> Option<StoredPlan> {
        let run = self.client.workflow_run(other).await;
        let run = run
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't read the run to defer to");
            })
            .ok()?;
        let key = self.plan_key(RunRef::from(&run));
        let plan = cache.read_plan::<StoredPlan>(&key).await;
        plan.map_err(|error| {
            tracing::warn!(%error, "couldn't read the deferred run's plan");
        })
        .ok()?
        .or_else(|| {
            tracing::warn!("no plan stored for the run to defer to");
            None
        })
    }
}
