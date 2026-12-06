//! Finding plans of other runs: the recent ones, and the one to defer to.

use std::time::Duration;

use tokio::time::timeout;

use super::hub::WorkflowHub;
use crate::actions::api::recent::RunRef;
use crate::commands::StoredPlan;
use turboshard_turbo::RemoteCache;

/// A plan found for a recent run.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct FoundRecentPlan {
    /// The run it belongs to.
    pub(in crate::commands::plan) run: RunRef,
    /// What it holds.
    pub(in crate::commands::plan) plan: StoredPlan,
}

/// The most time the recent-plan lookup gets, runs and plan together.
const RECENT: Duration = Duration::from_secs(2);

impl WorkflowHub {
    /// The newest recent run whose plan the cache holds; warns when none.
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

    /// Walks the recent runs, newest first, for one with a stored plan.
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

    /// The tasks another run plans, from its current attempt's plan.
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
