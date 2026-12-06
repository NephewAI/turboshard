//! The steps that run while turbo hashes: graph, recent plan, fleet probes.

use std::collections::BTreeMap;

use tracing::Instrument as _;
use turboshard_plan::{FreeRunners, PoolName};

use super::github::{EventFile, FixedFleets, FoundRecentPlan, WorkflowHub};
use crate::commands::CheckoutWorkspace;
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::graph::{
    GraphError, LoadOptions, LoadedGraph, TaskGraph,
};

/// What GitHub said while turbo hashed, and the client to ask it more.
pub(super) struct GitHubView {
    /// GitHub, when it can be asked.
    pub(super) hub: Option<WorkflowHub>,
    /// A recent plan, if one was found.
    pub(super) recent: Option<FoundRecentPlan>,
    /// Free runners of each fixed fleet.
    pub(super) free: BTreeMap<PoolName, FreeRunners>,
}

/// Hashes the graph while the recent plan and the fleets are looked up.
pub(super) async fn hash_and_look_up(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
    options: &LoadOptions,
    event: &EventFile,
    probes: &[FleetProbe<'_>],
) -> Result<(LoadedGraph, GitHubView), GraphError> {
    let hub = connect_hub(environment, event);
    let lookup = open_lookup(environment, workspace);
    let fleets = FixedFleets {
        environment,
        probes,
    };
    let hashing =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let (graph, recent, free) = tokio::join!(
        hashing.instrument(tracing::debug_span!("hash_graph")),
        find_recent(hub.as_ref(), lookup.as_ref()),
        fleets.count_free_runners(hub.as_ref()),
    );
    let graph = graph?;
    let cache = graph.cache.clone().with_staging(workspace.temp.clone());
    Ok((
        LoadedGraph { cache, ..graph },
        GitHubView { hub, recent, free },
    ))
}

/// GitHub, or a warning that it can't be asked.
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

/// A cache to read a recent plan through, or a warning that there is none.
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

/// The recent plan, when there is a GitHub and a cache to look in.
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
