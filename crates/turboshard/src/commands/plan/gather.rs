//! The steps that run while turbo hashes: graph, recent plan, fleet probes.

use std::collections::BTreeMap;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{FreeRunners, PoolName};

use super::github::{EventFile, Fleets, Hub, Recent};
use super::timing::{Timed, Timings};
use crate::config::FleetProbe;
use crate::environment::Environment;
use crate::turbo::cache::Staging;
use crate::turbo::graph::{Graph, GraphError, LoadOptions, Loaded};
use crate::turbo::{RemoteCache, TurboSettings};

/// What the three concurrent steps came back with.
pub(super) struct Gathered {
    /// The graph, hashed, and its cache.
    pub(super) graph: Loaded,
    /// A recent plan, if one was found.
    pub(super) recent: Option<Recent>,
    /// Free runners of each fixed fleet.
    pub(super) free: BTreeMap<PoolName, FreeRunners>,
    /// GitHub, when it can be asked.
    pub(super) hub: Option<Hub>,
    /// The step times so far.
    pub(super) timings: Timings,
}

/// What the concurrent steps are given.
pub(super) struct Gathering<'a> {
    /// The environment.
    pub(super) environment: &'a Environment,
    /// The event that started the run.
    pub(super) event: &'a EventFile,
    /// The checkout.
    pub(super) root: &'a AbsoluteSystemPathBuf,
    /// What turbo builds.
    pub(super) options: LoadOptions,
    /// The profile's fixed fleets.
    pub(super) probes: &'a [FleetProbe],
    /// Where a recent plan is read through.
    pub(super) staging: Staging,
}

impl Gathering<'_> {
    /// Hashes the graph while the recent plan and the fleets are looked up.
    pub(super) async fn run(self) -> Result<Gathered, GraphError> {
        let hub = self.hub();
        let lookup = self.lookup_cache();
        let fleets = Fleets {
            environment: self.environment,
            probes: self.probes,
        };
        let (graph, recent, free) = tokio::join!(
            Timed::of(Graph::load(self.root.clone(), self.options)),
            Timed::of(Self::recent(hub.as_ref(), lookup.as_ref())),
            Timed::of(fleets.free(hub.as_ref())),
        );
        let timings = Timings {
            hash: graph.took,
            recent_plan: recent.took,
            probes: free.took,
            ..Timings::default()
        };
        Ok(Gathered {
            graph: graph.value?,
            recent: recent.value,
            free: free.value,
            hub,
            timings,
        })
    }

    /// GitHub, or a warning that it can't be asked.
    fn hub(&self) -> Option<Hub> {
        let hub = Hub::connect(self.environment, self.event);
        hub.inspect_err(|error| {
            tracing::warn!(
                "GitHub can't be asked, so no recent plan and no fleet counts: \
                 {error}"
            );
        })
        .ok()
    }

    /// A cache to read a recent plan through, or a warning that there is none.
    fn lookup_cache(&self) -> Option<RemoteCache> {
        let settings = TurboSettings::from_environment(self.environment);
        let cache = RemoteCache::connect(&settings, self.staging.clone());
        cache
            .inspect_err(|error| {
                tracing::warn!(%error, "no cache to read a recent plan from");
            })
            .ok()
    }

    /// The recent plan, when there is a GitHub and a cache to look in.
    async fn recent(
        hub: Option<&Hub>,
        cache: Option<&RemoteCache>,
    ) -> Option<Recent> {
        let Some((hub, cache)) = hub.zip(cache) else {
            tracing::warn!("no recent plan: GitHub or the cache is missing");
            return None;
        };
        hub.recent_plan(cache).await
    }
}
