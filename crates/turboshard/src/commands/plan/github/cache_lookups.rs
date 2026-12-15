//! The plan's questions to the remote cache: the graph's hashes, and the recent
//! plan with the hashes it names.

use std::collections::BTreeMap;
use std::future::Future;

use turboshard_plan::TaskHash;
use turboshard_turbo::{CacheLookup, LoadedGraph, RemoteCache, TurboError};

use super::{FoundRecentPlan, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::environment::ProcessEnvironment;

/// Opens a cache for reading stored plans, or logs a warning and returns
/// `None` when none is available.
pub(super) fn open_lookup(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
) -> Option<RemoteCache> {
    let cache = environment.connect_cache(workspace.temp.clone());
    cache
        .inspect_err(|error| {
            tracing::warn!(%error, "no cache to read stored plans from");
        })
        .ok()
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
    cache: Option<&RemoteCache>,
) -> Option<FoundRecentPlan> {
    let Some((hub, cache)) = hub.zip(cache) else {
        tracing::warn!("no recent plan: GitHub or the cache is missing");
        return None;
    };
    let looking = Box::pin(hub.recent_plan(cache));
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
    cache: Option<&RemoteCache>,
) -> (Option<FoundRecentPlan>, BTreeMap<TaskHash, CacheLookup>) {
    let recent = find_recent(hub, cache).await;
    let hashes: Vec<TaskHash> = recent
        .iter()
        .flat_map(|found| found.plan.hashes.values().cloned())
        .collect();
    let answers = match cache.filter(|_| !hashes.is_empty()) {
        Some(cache) => cache.lookup_hashes(&hashes).await,
        None => BTreeMap::new(),
    };
    (recent, answers)
}
