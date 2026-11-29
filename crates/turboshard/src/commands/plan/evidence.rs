//! What one cache round and the other run's plan add to the graph.

use std::collections::BTreeSet;
use std::path::PathBuf;

use turboshard_plan::{OtherPlan, RunId, TaskHash};

use super::gather::Gathered;
use super::github::RunsPlan;
use super::timing::Timed;
use crate::actions::api::RunId as ApiRunId;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::cache::Answers;

/// The cache's answers and the plan to defer to.
pub(super) struct Evidence {
    /// Hit or miss, and durations.
    pub(super) answers: Answers,
    /// The other run's plan.
    pub(super) other: Option<OtherPlan>,
}

impl Evidence {
    /// One cache query for the graph and recent plan, then the other run.
    pub(super) async fn ask(
        gathered: &Gathered,
        defer_to: Option<RunId>,
        staging: PathBuf,
    ) -> Timed<Self> {
        let hashes = Self::hashes(gathered);
        let cache = gathered.graph.cache.clone().staged_in(staging);
        Timed::of(async {
            let answers = cache.query(&hashes).await;
            let other = Self::other(gathered, defer_to, &cache).await;
            Self { answers, other }
        })
        .await
    }

    /// The graph's hashes, and the recent plan's for tasks the graph has.
    fn hashes(gathered: &Gathered) -> Vec<TaskHash> {
        let graph = &gathered.graph.graph;
        let mut hashes: BTreeSet<TaskHash> =
            graph.task_hashes().cloned().collect();
        let recent = gathered.recent.iter().flat_map(|r| &r.plan.hashes);
        let known =
            recent.filter(|(task, _)| graph.tasks.find_task(task).is_some());
        hashes.extend(known.map(|(_, hash)| hash.clone()));
        hashes.into_iter().collect()
    }

    /// The tasks the run to defer to plans, when `defer-to` is set and found.
    async fn other(
        gathered: &Gathered,
        defer_to: Option<RunId>,
        cache: &RemoteCache,
    ) -> Option<OtherPlan> {
        let run = defer_to?;
        let hub = gathered.hub.as_ref().or_else(|| {
            tracing::warn!("defer-to needs GitHub, so nothing is left out");
            None
        })?;
        let plan = hub.plan_of(ApiRunId(run.0), cache).await;
        let RunsPlan { tasks } = plan.or_else(|| {
            tracing::warn!(
                "no plan found for run {}, so nothing is left out",
                run.0
            );
            None
        })?;
        let runs = tasks
            .into_iter()
            .filter_map(|task| Some((task.id, task.hash?)))
            .collect();
        Some(OtherPlan { runs })
    }
}
