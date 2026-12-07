//! The concurrent steps that run while turbo hashes the graph: the recent-plan
//! lookup and the fleet probes.

use std::collections::BTreeMap;
use turboshard_turbo::TurboError;

use tracing::Instrument as _;
use turboshard_plan::{FreeRunners, PoolName};

use super::{EventFile, FoundRecentPlan, WorkflowHub, count_free_runners};
use crate::commands::CheckoutWorkspace;
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::{LoadOptions, LoadedGraph, TaskGraph};

/// The answers GitHub gave while turbo hashed, plus the client for further
/// questions.
pub(in crate::commands::plan) struct GitHubView {
    /// The GitHub hub, or `None` when GitHub could not be reached or
    /// configured.
    pub(in crate::commands::plan) hub: Option<WorkflowHub>,
    /// The plan of a recent run, or `None` when none was found.
    pub(in crate::commands::plan) recent: Option<FoundRecentPlan>,
    /// The number of free runners of each fixed fleet, by pool name.
    pub(in crate::commands::plan) free: BTreeMap<PoolName, FreeRunners>,
}

/// Hashes the graph while the recent plan and the fleets are looked up.
pub(in crate::commands::plan) async fn hash_and_look_up(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
    options: &LoadOptions,
    event: &EventFile,
    probes: &[FleetProbe<'_>],
) -> Result<(LoadedGraph, GitHubView), TurboError> {
    let hub = connect_hub(environment, event);
    let lookup = open_lookup(environment, workspace);
    let hashing =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let (graph, recent, free) = tokio::join!(
        hashing.instrument(tracing::debug_span!("hash_graph")),
        find_recent(hub.as_ref(), lookup.as_ref()),
        count_free_runners(environment, probes, hub.as_ref()),
    );
    let graph = graph?;
    Ok((graph, GitHubView { hub, recent, free }))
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
            "GitHub can't be asked, so no recent plan and no fleet counts: \
             {error}"
        );
    })
    .ok()
}

/// Opens a cache for reading a recent plan, or logs a warning and returns
/// `None` when none is available.
fn open_lookup(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
) -> Option<RemoteCache> {
    let cache = environment.connect_cache(workspace.temp.clone());
    cache
        .inspect_err(|error| {
            tracing::warn!(%error, "no cache to read a recent plan from");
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
    hub.recent_plan(cache).await
}
