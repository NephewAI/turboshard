//! The steps that run while turbo hashes: graph, recent plan, fleet probes.

use std::collections::BTreeMap;

use turboshard_plan::{FreeRunners, PoolName};

use super::github::{EventFile, Fleets, Hub, Recent};
use super::timing::{Timed, Timings};
use crate::commands::Workspace;
use crate::config::FleetProbe;
use crate::environment::Environment;
use crate::turbo::RemoteCache;
use crate::turbo::graph::{Graph, GraphError, LoadOptions, Loaded};

/// What the concurrent steps came back with.
pub(super) struct Found {
    /// The graph, hashed.
    pub(super) graph: Loaded,
    /// The graph's cache, staged for stores.
    pub(super) cache: RemoteCache,
    /// A recent plan, if one was found.
    pub(super) recent: Option<Recent>,
    /// Free runners of each fixed fleet.
    pub(super) free: BTreeMap<PoolName, FreeRunners>,
    /// GitHub, when it can be asked.
    pub(super) hub: Option<Hub>,
    /// The step times so far.
    pub(super) timings: Timings,
}

/// Hashes the graph while the recent plan and the fleets are looked up.
pub(super) async fn find_inputs(
    environment: &Environment,
    workspace: &Workspace,
    options: &LoadOptions,
    event: &EventFile,
    probes: &[FleetProbe<'_>],
) -> Result<Found, GraphError> {
    let hub = connect_hub(environment, event);
    let lookup = open_lookup(environment, workspace);
    let fleets = Fleets {
        environment,
        probes,
    };
    let hashing = Graph::load(workspace.turbo_root.clone(), options.clone());
    let (graph, recent, free) = tokio::join!(
        Timed::of(hashing),
        Timed::of(find_recent(hub.as_ref(), lookup.as_ref())),
        Timed::of(fleets.free(hub.as_ref())),
    );
    let timings = Timings {
        hash: graph.took,
        recent_plan: recent.took,
        probes: free.took,
        ..Timings::default()
    };
    let graph = graph.value?;
    Ok(Found {
        cache: graph.cache.clone().staged_in(workspace.temp.clone()),
        graph,
        recent: recent.value,
        free: free.value,
        hub,
        timings,
    })
}

/// GitHub, or a warning that it can't be asked.
fn connect_hub(environment: &Environment, event: &EventFile) -> Option<Hub> {
    let hub = Hub::connect(environment, event);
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
    environment: &Environment,
    workspace: &Workspace,
) -> Option<RemoteCache> {
    let cache =
        RemoteCache::from_environment(environment, workspace.temp.clone());
    cache
        .inspect_err(|error| {
            tracing::warn!(%error, "no cache to read a recent plan from");
        })
        .ok()
}

/// The recent plan, when there is a GitHub and a cache to look in.
async fn find_recent(
    hub: Option<&Hub>,
    cache: Option<&RemoteCache>,
) -> Option<Recent> {
    let Some((hub, cache)) = hub.zip(cache) else {
        tracing::warn!("no recent plan: GitHub or the cache is missing");
        return None;
    };
    hub.recent_plan(cache).await
}
