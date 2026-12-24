//! The plan's questions to the remote cache: the graph's hashes, and the recent
//! plans with the hashes they name.

use std::collections::BTreeMap;
use std::future::Future;

use itertools::Itertools as _;
use tokio::sync::oneshot;
use turboshard_plan::TaskHash;
use turboshard_turbo::{
    CacheLookup, GitHead, LoadedGraph, RemoteCache, TraceFindings,
    TraceJudging, TurboError,
};

use super::earlier_plans::EarlierPlans;
use super::recent_traces::read_recent_traces;
use super::{FoundRecentPlan, PlanLookups, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::observations::collect_cache_states;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::plan::traces::missed::MissedTasks;
use crate::commands::stored::{PlanCache, TraceStore};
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
        let picked = environment.pick_plan_cache(turbo, workspace.temp.clone());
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
/// finishes, whatever GitHub is still answering, and tells the trace reader
/// how to judge the traces once the answers are in.
pub(super) async fn ask_cache_once_hashed(
    hashing: impl Future<Output = Result<LoadedGraph, TurboError>>,
    judging: oneshot::Sender<TraceJudging<GitHead>>,
    lookups: &PlanLookups<'_>,
    workspace: &CheckoutWorkspace,
) -> Result<(LoadedGraph, BTreeMap<TaskHash, CacheLookup>), TurboError> {
    let graph = hashing.await?;
    let hashes: Vec<TaskHash> = graph.graph.task_hashes().cloned().collect();
    let asking = graph.cache.lookup_hashes(&hashes);
    let answers =
        PhaseTimer::time_future("checked the remote cache", asking).await;
    let states = collect_cache_states(&graph.graph, &answers);
    let reading = lookups.traces.is_reading().then_some(&*workspace.root);
    judging
        .send(MissedTasks::open_judging(&graph, &states, reading))
        .ok();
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

/// Lists what the `recent` runs and this run's previous attempt planned, or
/// gives `None` when that attempt's plan could not be read.
async fn list_earlier(
    hub: Option<&WorkflowHub>,
    plans: Option<&PlanCache>,
    recent: &[FoundRecentPlan],
) -> Option<EarlierPlans> {
    let (hub, plans) = hub.zip(plans)?;
    let previous = hub.previous_plan(plans).await;
    let previous = previous
        .inspect_err(|error| {
            tracing::warn!(%error, "couldn't read the last attempt's plan");
        })
        .ok()?;
    Some(EarlierPlans::list_planned(recent, previous.as_ref()))
}

/// Finds the recent plans, then asks the cache about their hashes at once, so
/// the answers are in hand when hashing ends.
pub(super) async fn find_recent_and_ask_cache(
    hub: Option<&WorkflowHub>,
    caches: &OpenCaches,
    traces: Option<TraceStore>,
    judging: oneshot::Receiver<TraceJudging<GitHead>>,
) -> RecentLookup {
    let recent = find_recent(hub, caches.plans.as_ref()).await;
    let named = recent.iter().flat_map(|found| found.plan.hashes.values());
    let hashes: Vec<TaskHash> = named.unique().cloned().collect();
    let reading = read_recent_traces(traces.as_ref(), &recent, async {
        judging.await.unwrap_or_default()
    });
    let asking = async {
        match caches.hashes.as_ref().filter(|_| !hashes.is_empty()) {
            Some(cache) => cache.lookup_hashes(&hashes).await,
            None => BTreeMap::new(),
        }
    };
    let listing = list_earlier(hub, caches.plans.as_ref(), &recent);
    let (answers, findings, earlier) = tokio::join!(asking, reading, listing);
    RecentLookup {
        recent,
        answers,
        findings,
        earlier,
    }
}

/// What the lookup of the recent runs found.
pub(super) struct RecentLookup {
    /// The recent runs' plans, best first.
    pub(super) recent: Vec<FoundRecentPlan>,
    /// What the remote cache answered for the recent plans' hashes.
    pub(super) answers: BTreeMap<TaskHash, CacheLookup>,
    /// What the traces of the newest recent runs say about the missed tasks.
    pub(super) findings: TraceFindings,
    /// What earlier runs planned, or `None` when that is not known.
    pub(super) earlier: Option<EarlierPlans>,
}
