//! The lookups that find the stored plan of a recent run or of the run to defer
//! to.

use super::hub::WorkflowHub;
use crate::commands::StoredPlan;
use crate::commands::stored::PlanCache;
use crate::github::recent::{RecentRun, RecentTier, RunRef};
use futures::future::join_all;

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

/// How many recent runs the plan learns from: their recorded durations and
/// their traces.
const LEARNED_RUNS: usize = 3;

impl WorkflowHub {
    /// Finds the recent runs whose plans the cache holds, best first and at
    /// most [`LEARNED_RUNS`], and logs a warning when there are none.
    pub(in crate::commands::plan) async fn recent_plans(
        &self,
        plans: &PlanCache,
    ) -> Vec<FoundRecentPlan> {
        let found = self.stored_plans(plans).await;
        if found.is_empty() {
            tracing::warn!(
                "no recent plan found; tasks weigh by fallbacks until stored"
            );
        }
        found
    }

    /// Reads the plans of the recent runs at the same time and returns the
    /// stored ones in tier order, newest first within a tier.
    async fn stored_plans(&self, plans: &PlanCache) -> Vec<FoundRecentPlan> {
        let scope = self.read_recent_scope().await;
        let runs = self.client.recent_runs(&scope).await;
        let runs = runs
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't list recent runs");
            })
            .unwrap_or_default();
        let reads =
            runs.into_iter().map(|RecentRun { tier, run }| async move {
                let read =
                    plans.read_plan::<StoredPlan>(&self.plan_key(run)).await;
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
        let stored = join_all(reads).await.into_iter().flatten();
        stored.take(LEARNED_RUNS).collect()
    }

    /// Reads the plan of the given run's current attempt, or logs a warning and
    /// returns `None` when it cannot.
    pub(in crate::commands::plan) async fn plan_of(
        &self,
        other: turboshard_plan::RunId,
        plans: &PlanCache,
    ) -> Option<StoredPlan> {
        let run = self.client.workflow_run(other).await;
        let run = run
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't read the run to defer to");
            })
            .ok()?;
        let key = self.plan_key(RunRef::from(&run));
        let plan = plans.read_plan::<StoredPlan>(&key).await;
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
