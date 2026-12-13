//! The lookups that find the stored plan of a recent run or of the run to defer
//! to.

use std::time::Duration;

use tokio::time::{interval, timeout};

use super::hub::WorkflowHub;
use crate::commands::StoredPlan;
use crate::commands::plan::hooks::DeferTarget;
use crate::github::recent::RunRef;
use turboshard_turbo::{RemoteCache, RunKey};

/// How often the cache is read for the plan of a run that a hook deferred to.
const DEFER_POLL: Duration = Duration::from_millis(500);

/// How long a plan waits for the plan of a run that a hook deferred to, before
/// it plans without it.
const DEFER_WAIT: Duration = Duration::from_secs(120);

/// A stored plan together with the run it belongs to.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct FoundRecentPlan {
    /// The run the plan belongs to.
    pub(in crate::commands::plan) run: RunRef,
    /// The plan as the cache stored it.
    pub(in crate::commands::plan) plan: StoredPlan,
}

impl WorkflowHub {
    /// Finds the newest recent run whose plan the cache holds, and logs a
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

    /// Walks the recent runs on the default branch, newest first, for one with
    /// a stored plan.
    async fn first_plan(&self, cache: &RemoteCache) -> Option<FoundRecentPlan> {
        let runs = self
            .client
            .recent_runs(&self.workflow, &self.default_branch)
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

    /// Reads the plan of the run to defer to: at once for the run of the
    /// `defer-to` input, or waiting for it when a plan hook named the run.
    pub(in crate::commands::plan) async fn read_plan_to_defer_to(
        &self,
        target: DeferTarget,
        cache: &RemoteCache,
    ) -> Option<StoredPlan> {
        match target {
            DeferTarget::Nobody => None,
            DeferTarget::Input(run) => self.plan_of(run, cache).await,
            DeferTarget::Hook(run) => self.wait_for_plan_of(run, cache).await,
        }
    }

    /// Waits for the plan of the given run's current attempt to appear in the
    /// cache: it reads the cache every [`DEFER_POLL`] for up to
    /// [`DEFER_WAIT`], and logs a warning and returns `None` when the plan
    /// does not come.
    async fn wait_for_plan_of(
        &self,
        other: turboshard_plan::RunId,
        cache: &RemoteCache,
    ) -> Option<StoredPlan> {
        let key = self.plan_key_of(other).await?;
        let waiting = async {
            let mut ticks = interval(DEFER_POLL);
            loop {
                ticks.tick().await;
                match cache.read_plan::<StoredPlan>(&key).await {
                    Ok(Some(plan)) => return plan,
                    Ok(None) => {}
                    Err(error) => tracing::warn!(
                        %error,
                        "couldn't read the deferred run's plan"
                    ),
                }
            }
        };
        timeout(DEFER_WAIT, waiting)
            .await
            .inspect_err(|_| {
                tracing::warn!("the run to defer to stored no plan in time");
            })
            .ok()
    }

    /// Finds the cache key of the plan that the given run's current attempt
    /// stores, or logs a warning and returns `None` when GitHub cannot say.
    async fn plan_key_of(
        &self,
        other: turboshard_plan::RunId,
    ) -> Option<RunKey> {
        let run = self.client.workflow_run(other).await;
        let run = run
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't read the run to defer to");
            })
            .ok()?;
        Some(self.plan_key(RunRef::from(&run)))
    }

    /// Reads the plan of the given run's current attempt, or logs a warning and
    /// returns `None` when it cannot.
    pub(in crate::commands::plan) async fn plan_of(
        &self,
        other: turboshard_plan::RunId,
        cache: &RemoteCache,
    ) -> Option<StoredPlan> {
        let key = self.plan_key_of(other).await?;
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
