//! The tasks that earlier runs set out to do, each at the hash it had.

use std::collections::BTreeSet;

use turboshard_plan::{RunAttempt, TaskHash, TaskKey};

use super::{FoundRecentPlan, WorkflowHub};
use crate::commands::StoredPlan;
use crate::commands::stored::PlanCache;
use crate::github::recent::RunRef;

/// The tasks that earlier runs planned, each at the hash it had.
#[derive(Debug, Clone, Default)]
pub(in crate::commands::plan) struct EarlierPlans(
    pub(in crate::commands::plan) BTreeSet<(TaskKey, TaskHash)>,
);

impl EarlierPlans {
    /// Lists what the `recent` runs and this run's previous attempt planned, or
    /// gives `None` when that attempt's plan could not be read.
    pub(super) async fn read_earlier(
        hub: Option<&WorkflowHub>,
        plans: Option<&PlanCache>,
        recent: &[FoundRecentPlan],
    ) -> Option<Self> {
        let (hub, plans) = hub.zip(plans)?;
        let previous = hub.previous_plan(plans).await;
        let previous = previous
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't read the last attempt's plan");
            })
            .ok()?;
        Some(Self::list_planned(recent, previous.as_ref()))
    }

    /// Lists the tasks that the plans in `recent` and `previous` schedule.
    fn list_planned(
        recent: &[FoundRecentPlan],
        previous: Option<&StoredPlan>,
    ) -> Self {
        let plans = recent.iter().map(|found| &found.plan).chain(previous);
        let tasks = plans.flat_map(|plan| &plan.tasks);
        let hashed = tasks.filter_map(|planned| {
            Some((planned.id.clone(), planned.hash.clone()?))
        });
        Self(hashed.collect())
    }
}

impl WorkflowHub {
    /// Reads the plan of this run's previous attempt, which the listing of the
    /// recent runs leaves out; `None` for a first attempt and after one that
    /// stored no plan, and so ran nothing.
    async fn previous_plan(
        &self,
        plans: &PlanCache,
    ) -> eyre::Result<Option<StoredPlan>> {
        let before = self.current_attempt.0.saturating_sub(1);
        if before == 0 {
            return Ok(None);
        }
        let previous = RunRef {
            run: self.current_run,
            attempt: RunAttempt(before),
        };
        plans.read_plan(&self.plan_key(previous)).await
    }
}
