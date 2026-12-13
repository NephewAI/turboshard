//! The concurrent steps that run while turbo hashes the graph: the recent-plan
//! lookup, the fleet probes and the read of the plan to defer to.

use std::collections::BTreeMap;
use std::time::Duration;
use turboshard_turbo::TurboError;

use tracing::Instrument as _;
use turboshard_plan::{FreeRunners, OtherPlan, PoolName};

use super::deferred_plan::find_deferred;
use super::{EventFile, FoundRecentPlan, WorkflowHub, count_free_runners};
use crate::commands::CheckoutWorkspace;
use crate::commands::plan::hooks::PlanHooks;
use crate::commands::plan::phase_timer::PhaseTimer;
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
    /// The plan hooks, which name the run to defer to and may provide a
    /// fleet's token.
    hooks: &'a PlanHooks,
    /// How long to poll for the plan of the run a hook deferred to.
    defer_wait: Duration,
}

impl<'a> PlanLookups<'a> {
    /// Gathers the questions for one plan.
    pub(in crate::commands::plan) const fn new(
        event: &'a EventFile,
        probes: &'a [FleetProbe<'a>],
        hooks: &'a PlanHooks,
        defer_wait: Duration,
    ) -> Self {
        Self {
            event,
            probes,
            hooks,
            defer_wait,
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
    let hub = connect_hub(environment, lookups);
    let lookup = open_lookup(environment, workspace);
    let loading =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let hashing = PhaseTimer::time_future("hashed the task graph", loading);
    let (graph, recent, free, deferred) = tokio::join!(
        hashing.instrument(tracing::debug_span!("hash_graph")),
        find_recent(hub.as_ref(), lookup.as_ref()),
        count_free_runners(
            environment,
            lookups.probes,
            hub.as_ref(),
            lookups.hooks
        ),
        find_deferred(hub.as_ref(), lookup.as_ref(), lookups.hooks),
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
    lookups: &PlanLookups<'_>,
) -> Option<WorkflowHub> {
    let hub = WorkflowHub::connect_to_github(
        environment,
        lookups.event,
        lookups.defer_wait,
    );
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
