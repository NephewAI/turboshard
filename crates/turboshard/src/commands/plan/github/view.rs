//! The concurrent steps that run while turbo hashes the graph: the recent-plan
//! lookup, the fleet probes and the read of the plan to defer to.

use std::collections::BTreeMap;
use turboshard_turbo::TurboError;

use tracing::Instrument as _;
use turboshard_plan::{FreeRunners, OtherPlan, PoolName, RunId};

use super::{EventFile, FoundRecentPlan, WorkflowHub, count_free_runners};
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::{CheckoutWorkspace, StoredPlan};
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::{LoadOptions, LoadedGraph, TaskGraph};

/// The questions the plan asks GitHub and the cache while turbo hashes.
pub(in crate::commands::plan) struct PlanLookups<'a> {
    /// The event that started the run, which names the repository's default
    /// branch.
    event: &'a EventFile,
    /// The fleet probes of the selected profile.
    probes: &'a [FleetProbe<'a>],
    /// The run whose plan to defer to, from the `defer-to` input, or `None`
    /// when the input is unset.
    defer_to: Option<RunId>,
}

impl<'a> PlanLookups<'a> {
    /// Gathers the questions for one plan.
    pub(in crate::commands::plan) const fn new(
        event: &'a EventFile,
        probes: &'a [FleetProbe<'a>],
        defer_to: Option<RunId>,
    ) -> Self {
        Self {
            event,
            probes,
            defer_to,
        }
    }
}

/// The answers GitHub and the cache gave while turbo hashed.
pub(in crate::commands::plan) struct GitHubView {
    /// The plan of a recent run, or `None` when none was found.
    pub(in crate::commands::plan) recent: Option<FoundRecentPlan>,
    /// The number of free runners of each fixed fleet, by pool name.
    pub(in crate::commands::plan) free: BTreeMap<PoolName, FreeRunners>,
    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or its plan could not be read.
    pub(in crate::commands::plan) deferred: Option<OtherPlan>,
}

/// Hashes the graph while the recent plan, the fleets and the plan to defer to
/// are looked up.
pub(in crate::commands::plan) async fn hash_and_look_up(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
    options: &LoadOptions,
    lookups: &PlanLookups<'_>,
) -> Result<(LoadedGraph, GitHubView), TurboError> {
    let hub = connect_hub(environment, lookups.event);
    let lookup = open_lookup(environment, workspace);
    let loading =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let hashing = PhaseTimer::time_future("hashed the task graph", loading);
    let (graph, recent, free, deferred) = tokio::join!(
        hashing.instrument(tracing::debug_span!("hash_graph")),
        find_recent(hub.as_ref(), lookup.as_ref()),
        count_free_runners(environment, lookups.probes, hub.as_ref()),
        find_deferred(hub.as_ref(), lookup.as_ref(), lookups.defer_to),
    );
    let graph = graph?;
    Ok((
        graph,
        GitHubView {
            recent,
            free,
            deferred,
        },
    ))
}

/// Connects to GitHub, or logs a warning and returns `None` when it cannot be
/// asked.
fn connect_hub(
    environment: &ProcessEnvironment,
    event: &EventFile,
) -> Option<WorkflowHub> {
    let hub = WorkflowHub::connect_to_github(environment, event);
    hub.inspect_err(|error| {
        tracing::warn!(
            "GitHub can't be asked, so no recent plan, no fleet counts and \
             nothing deferred: {error}"
        );
    })
    .ok()
}

/// Opens a cache for reading stored plans, or logs a warning and returns
/// `None` when none is available.
fn open_lookup(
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

/// Finds the recent plan when both a GitHub hub and a cache are available.
#[tracing::instrument(level = "debug", skip_all)]
async fn find_recent(
    hub: Option<&WorkflowHub>,
    cache: Option<&RemoteCache>,
) -> Option<FoundRecentPlan> {
    let Some((hub, cache)) = hub.zip(cache) else {
        tracing::warn!("no recent plan: GitHub or the cache is missing");
        return None;
    };
    let looking = hub.recent_plan(cache);
    PhaseTimer::time_future("looked for the recent plan", looking).await
}

/// Reads the tasks and hashes that the run to defer to planned, when
/// `defer-to` is set and both a GitHub hub and a cache are available.
#[tracing::instrument(level = "debug", skip_all)]
async fn find_deferred(
    hub: Option<&WorkflowHub>,
    cache: Option<&RemoteCache>,
    defer_to: Option<RunId>,
) -> Option<OtherPlan> {
    let run = defer_to?;
    let Some((hub, cache)) = hub.zip(cache) else {
        tracing::warn!("defer-to needs GitHub and the cache; nothing deferred");
        return None;
    };
    let reading = hub.plan_of(run, cache);
    let read = PhaseTimer::time_future("read the plan to defer to", reading);
    let StoredPlan { tasks, .. } = read.await?;
    let runs = tasks
        .into_iter()
        .filter_map(|task| Some((task.id, task.hash?)))
        .collect();
    Some(OtherPlan { runs })
}
