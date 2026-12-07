//! The lookups that find the stored plan of a recent run or of the run to defer
//! to.

use std::time::Duration;

use tokio::time::timeout;

use super::hub::WorkflowHub;
use crate::commands::StoredPlan;
use crate::github::recent::RunRef;
use turboshard_turbo::RemoteCache;

/// A stored plan together with the run it belongs to.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct FoundRecentPlan {
    /// The run the plan belongs to.
    pub(in crate::commands::plan) run: RunRef,
    /// The plan as the cache stored it.
    pub(in crate::commands::plan) plan: StoredPlan,
}

/// The longest time the recent-plan lookup may take, counting the run list and
/// the plan read together.
const RECENT: Duration = Duration::from_secs(2);

impl WorkflowHub {
    /// Finds the newest recent run whose plan the cache holds, and logs a
    /// warning when none is found or time runs out.
    pub(in crate::commands::plan) async fn recent_plan(
        &self,
        cache: &RemoteCache,
    ) -> Option<FoundRecentPlan> {
        let found = timeout(RECENT, self.first_plan(cache)).await;
        let found = found.unwrap_or_else(|_| {
            tracing::warn!("the recent-plan lookup ran out of time");
            None
        });
        if found.is_none() {
            tracing::warn!(
                "no recent plan found; tasks weigh by fallbacks until stored"
            );
        }
        found
    }

    /// Walks the recent runs on the default branch, newest first, for one with
    /// a stored plan.
    async fn first_plan(&self, cache: &RemoteCache) -> Option<FoundRecentPlan> {
        let runs = self
            .client
            .recent_runs(&self.workflow, &self.default_branch, RECENT)
            .await;
        let runs = runs
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't list recent runs");
            })
            .ok()?;
        for run in runs {
            match cache.read_plan::<StoredPlan>(&self.plan_key(run)).await {
                Ok(Some(plan)) => return Some(FoundRecentPlan { run, plan }),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(%error, "couldn't read a recent run's plan");
                }
            }
        }
        None
    }

    /// Reads the plan of the given run's current attempt, or logs a warning and
    /// returns `None` when it cannot.
    pub(in crate::commands::plan) async fn plan_of(
        &self,
        other: turboshard_plan::RunId,
        cache: &RemoteCache,
    ) -> Option<StoredPlan> {
        let run = self.client.workflow_run(other, RECENT).await;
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
