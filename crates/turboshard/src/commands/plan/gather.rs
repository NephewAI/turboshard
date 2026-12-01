//! The steps that run while turbo hashes: graph, recent plan, fleet probes.

use std::collections::BTreeMap;
use std::io::Write;

use turboshard_plan::{FreeRunners, PoolName};

use super::github::{EventFile, Fleets, Hub, Recent};
use super::timing::{PlanTimings, TimedStep};
use crate::commands::CheckoutWorkspace;
use crate::environment::ProcessEnvironment;
use turboshard_config::FleetProbe;
use turboshard_turbo::graph::{
    GraphError, LoadOptions, LoadedGraph, TaskGraph,
};
use turboshard_turbo::{AbsoluteSystemPathBuf, RemoteCache};

/// What the concurrent steps came back with.
pub(super) struct ConcurrentResults {
    /// The graph, hashed.
    pub(super) graph: LoadedGraph,
    /// The graph's cache, staged for stores.
    pub(super) cache: RemoteCache,
    /// A recent plan, if one was found.
    pub(super) recent: Option<Recent>,
    /// Free runners of each fixed fleet.
    pub(super) free: BTreeMap<PoolName, FreeRunners>,
    /// GitHub, when it can be asked.
    pub(super) hub: Option<Hub>,
    /// The step times so far.
    pub(super) timings: PlanTimings,
}

/// Hashes the graph while the recent plan and the fleets are looked up.
pub(super) async fn find_inputs(
    environment: &ProcessEnvironment,
    workspace: &CheckoutWorkspace,
    options: &LoadOptions,
    event: &EventFile,
    probes: &[FleetProbe<'_>],
) -> Result<ConcurrentResults, GraphError> {
    let hub = connect_hub(environment, event);
    let lookup = open_lookup(environment, workspace);
    let fleets = Fleets {
        environment,
        probes,
    };
    let hashing =
        TaskGraph::load_graph(workspace.turbo_root.clone(), options.clone());
    let (graph, recent, free) = tokio::join!(
        TimedStep::run_and_time(hashing),
        TimedStep::run_and_time(find_recent(hub.as_ref(), lookup.as_ref())),
        TimedStep::run_and_time(fleets.free(hub.as_ref())),
    );
    let timings = PlanTimings {
        hash: graph.took,
        recent_plan: recent.took,
        probes: free.took,
        ..PlanTimings::default()
    };
    let graph = graph.value?;
    Ok(ConcurrentResults {
        cache: graph.cache.clone().with_staging(workspace.temp.clone()),
        graph,
        recent: recent.value,
        free: free.value,
        hub,
        timings,
    })
}

/// GitHub, or a warning that it can't be asked.
fn connect_hub(
    environment: &ProcessEnvironment,
    event: &EventFile,
) -> Option<Hub> {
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

impl ConcurrentResults {
    /// Hashes with the other walk, fails on a difference, and logs a pass.
    pub(super) async fn verify_and_log_walks(
        &self,
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
        log: &mut impl Write,
    ) -> Result<(), GraphError> {
        self.graph.graph.verify_walks(root, options).await?;
        let agreed = "verify: turbo's stock walk agrees on every task hash";
        writeln!(log, "{agreed}").ok();
        Ok(())
    }
}
