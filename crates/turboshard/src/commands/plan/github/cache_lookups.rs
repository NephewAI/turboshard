//! The plan's questions to the remote cache: the graph's hashes, and the recent
//! plan with the hashes it names.

use std::collections::BTreeMap;
use std::future::Future;

use turboshard_plan::{TaskHash, TraceSkip};
use turboshard_turbo::{CacheLookup, LoadedGraph, RemoteCache, Trace, TurboError};

use super::{FoundRecentPlan, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::stored::{PlanCache, RecentShards, TraceStore};
use crate::environment::ProcessEnvironment;

/// The caches that the lookups ask.
pub(super) struct OpenCaches {
    /// Answers the questions about task hashes, or `None` when it cannot be
    /// opened.
    pub(super) hashes: Option<RemoteCache>,
    /// Holds the stored plans, or `None` when the run has no cache for them.
    pub(super) plans: Option<PlanCache>,
}

impl OpenCaches {
    /// Opens the store the plan reads recent traces from, or `None` when it
    /// reads none or the run has no plan cache.
    pub(super) fn open_trace_store(
        &self,
        mode: TraceSkip,
        environment: &ProcessEnvironment,
    ) -> Option<TraceStore> {
        let cache = self.plans.clone().filter(|_| mode.is_reading())?;
        Some(TraceStore::new(
            cache,
            environment.guaranteed.repository.clone(),
        ))
    }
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

/// Finds the recent plans when both a GitHub hub and a cache are available.
async fn find_recent(
    hub: Option<&WorkflowHub>,
    plans: Option<&PlanCache>,
) -> Vec<FoundRecentPlan> {
    let Some((hub, plans)) = hub.zip(plans) else {
        tracing::warn!("no recent plan: GitHub or the plan cache is missing");
        return Vec::new();
    };
    let looking = Box::pin(hub.recent_plans(plans));
    PhaseTimer::time_future_noting(
        "looked for the recent plans",
        looking,
        |found| {
            found
                .first()
                .map(|found| format!("{} {}", found.tier, found.run.run.0))
        },
    )
    .await
}

/// How many of the newest recent runs the plan reads trace bundles from.
const TRACE_RUNS: usize = 3;

/// Reads the traces of the newest recent runs, or none when the plan is not
/// asked to read traces.
async fn read_recent_traces(
    store: Option<&TraceStore>,
    recent: &[FoundRecentPlan],
) -> Vec<Trace> {
    let Some(store) = store else {
        return Vec::new();
    };
    let runs: Vec<RecentShards> = recent
        .iter()
        .take(TRACE_RUNS)
        .map(|found| RecentShards {
            run: found.run.run,
            attempt: found.run.attempt,
            shards: found
                .plan
                .shards
                .iter()
                .map(|entry| entry.name.clone())
                .collect(),
        })
        .collect();
    PhaseTimer::time_future(
        "read the recent traces",
        store.read_recent_traces(&runs),
    )
    .await
}

/// Finds the recent plan, then asks the cache about its hashes at once, so the
/// answers are in hand when hashing ends.
pub(super) async fn find_recent_and_ask_cache(
    hub: Option<&WorkflowHub>,
    caches: &OpenCaches,
    traces: Option<TraceStore>,
) -> RecentLookup {
    let all = find_recent(hub, caches.plans.as_ref()).await;
    let recent = all.first().cloned();
    let hashes: Vec<TaskHash> = recent
        .iter()
        .flat_map(|found| found.plan.hashes.values().cloned())
        .collect();
    let reading = read_recent_traces(traces.as_ref(), &all);
    let asking = async {
        match caches.hashes.as_ref().filter(|_| !hashes.is_empty()) {
            Some(cache) => cache.lookup_hashes(&hashes).await,
            None => BTreeMap::new(),
        }
    };
    let (answers, candidates) = tokio::join!(asking, reading);
    RecentLookup {
        recent,
        answers,
        candidates,
    }
}

/// What the lookup of the recent runs found.
pub(super) struct RecentLookup {
    /// The best recent run's plan.
    pub(super) recent: Option<FoundRecentPlan>,
    /// What the remote cache answered for the recent plan's hashes.
    pub(super) answers: BTreeMap<TaskHash, CacheLookup>,
    /// The traces of the newest recent runs, newest first.
    pub(super) candidates: Vec<Trace>,
}
