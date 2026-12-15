//! The options a graph load takes and the check for the package manager.

use std::path::PathBuf;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_api_client::SharedHttpClient;
use turborepo_run_opts::ExecutionSelector;

use super::GraphWalk;
use crate::cache::CacheConnections;
use crate::settings::{RunSetup, TurboSettings};

/// # Graph Load Options
///
/// What to load when building turbo's run: the tasks, the walk, the affected
/// base and the turbo settings.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The task names the config lists, written as `turbo run` takes them.
    pub tasks: Vec<String>,
    /// The walk that hashes the tasks' input globs.
    pub walk: GraphWalk,
    /// The git ref that the affected scope diffs against; `None` means every
    /// task is affected.
    pub affected_base: Option<String>,
    /// The `TURBO_*` values that turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The directory where the loaded cache stages stored values, such as
    /// `RUNNER_TEMP`.
    pub staging: PathBuf,
    /// The connections that the run is built with and that
    /// [`Self::warm_cache_connections`] opens early; `None` leaves the run to
    /// build its own client.
    pub connections: Option<CacheConnections>,
}

impl LoadOptions {
    /// # Warm Cache Connections
    ///
    /// Opens the cache connections ahead of the lookups, and does nothing when
    /// there are none.
    pub async fn warm_cache_connections(&self) {
        let warming = self
            .connections
            .as_ref()
            .map(CacheConnections::warm_connections);
        futures::future::OptionFuture::from(warming).await;
    }

    /// The HTTP client that the run is built with, if the options hold one.
    pub(super) fn shared_client(&self) -> Option<SharedHttpClient> {
        let open = self.connections.as_ref();
        open.and_then(|connections| connections.shared.clone())
    }

    /// Builds the run setup for the repository at `root`, with the tasks
    /// selected and the affected base as turbo's scm base.
    pub(super) fn build_run_setup(
        &self,
        root: AbsoluteSystemPathBuf,
    ) -> RunSetup {
        let tasks = self.tasks.iter().map(|task| task.as_str().to_owned());
        let selector = ExecutionSelector {
            tasks: tasks.collect(),
            affected: self.affected_base.is_some(),
            ..ExecutionSelector::default()
        };
        let mut setup = RunSetup::new(root, self.settings.clone(), selector);
        let base = self.affected_base.as_ref();
        setup.layer.scm_base = base.cloned();
        setup
    }
}
