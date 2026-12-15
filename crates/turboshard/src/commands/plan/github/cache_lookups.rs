//! The plan's questions to the remote cache: the graph's hashes, and the recent
//! plan with the hashes it names.

use std::collections::BTreeMap;
use std::future::Future;

use turboshard_plan::TaskHash;
use turboshard_turbo::{CacheLookup, LoadedGraph, RemoteCache, TurboError};

use super::{FoundRecentPlan, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::stored::PlanCache;
use crate::environment::ProcessEnvironment;

/// The caches that the lookups ask.
pub(super) struct OpenCaches {
    /// Answers the questions about task hashes, or `None` when it cannot be
    /// opened.
    pub(super) hashes: Option<RemoteCache>,
    /// Holds the stored plans, or `None` when the run has no cache for them.
    pub(super) plans: Option<PlanCache>,
}

/// Opens the caches that the lookups ask, logging a warning for each that is
/// not available.
pub(super) fn open_lookup(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
) -> OpenCaches {
    let hashes = environment
        .connect_cache(workspace.temp.clone())
        .inspect_err(|error| {
            tracing::warn!(%error, "no cache to look hashes up in");
        })
        .ok();
    let plans = hashes.as_ref().and_then(|turbo| {
        let picked = environment.pick_plan_cache(turbo);
        picked
            .inspect_err(|error| {
                tracing::warn!(%error, "no cache to read stored plans from");
            })
            .ok()
    });
    OpenCaches {
        hashes,
        plans: plans.map(|(_, cache)| cache),
    }
}

/// Asks the remote cache about the graph's hashes as soon as `hashing`
/// finishes, whatever GitHub is still answering.
pub(super) async fn ask_cache_once_hashed(
    hashing: impl Future<Output = Result<LoadedGraph, TurboError>>,
) -> Result<(LoadedGraph, BTreeMap<TaskHash, CacheLookup>), TurboError> {
    let graph = hashing.await?;
    let hashes: Vec<TaskHash> = graph.graph.task_hashes().cloned().collect();
    let asking = graph.cache.lookup_hashes(&hashes);
    let answers =
        PhaseTimer::time_future("checked the remote cache", asking).await;
    Ok((graph, answers))
}

/// Finds the recent plan when both a GitHub hub and a cache are available.
async fn find_recent(
    hub: Option<&WorkflowHub>,
    plans: Option<&PlanCache>,
) -> Option<FoundRecentPlan> {
    let Some((hub, plans)) = hub.zip(plans) else {
        tracing::warn!("no recent plan: GitHub or the plan cache is missing");
        return None;
    };
    let looking = Box::pin(hub.recent_plan(plans));
    PhaseTimer::time_future_noting(
        "looked for the recent plan",
        looking,
        |found| {
            found
                .as_ref()
                .map(|found| format!("{} {}", found.tier, found.run.run.0))
        },
    )
    .await
}

/// Finds the recent plan, then asks the cache about its hashes at once, so the
/// answers are in hand when hashing ends.
pub(super) async fn find_recent_and_ask_cache(
    hub: Option<&WorkflowHub>,
    caches: &OpenCaches,
) -> (Option<FoundRecentPlan>, BTreeMap<TaskHash, CacheLookup>) {
    let recent = find_recent(hub, caches.plans.as_ref()).await;
    let hashes: Vec<TaskHash> = recent
        .iter()
        .flat_map(|found| found.plan.hashes.values().cloned())
        .collect();
    let answers = match caches.hashes.as_ref().filter(|_| !hashes.is_empty()) {
        Some(cache) => cache.lookup_hashes(&hashes).await,
        None => BTreeMap::new(),
    };
    (recent, answers)
}
