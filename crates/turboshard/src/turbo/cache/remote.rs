//! The remote cache turbo's run builder set up.

use std::path::PathBuf;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_cache::{AsyncCache, LazyScmState};
use turborepo_run_opts::ExecutionSelector;

use super::CacheError;
use super::endpoint::Endpoint;
use crate::environment::Environment;
use crate::turbo::graph::GraphError;
use crate::turbo::settings::{RunSetup, TurboSettings};

/// The remote cache built from the `TURBO_*` values and `remoteCache`.
#[derive(Clone)]
pub struct RemoteCache {
    /// Turbo's cache: local first, then the remote.
    pub(super) cache: AsyncCache,
    /// Where turbo restores what it fetches.
    pub(super) root: AbsoluteSystemPathBuf,
    /// Where values are staged, when the command stores any.
    pub(super) staging: Option<PathBuf>,
}

impl std::fmt::Debug for RemoteCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteCache")
            .field("staging", &self.staging)
            .finish_non_exhaustive()
    }
}

impl RemoteCache {
    /// Wraps the cache a built run holds.
    pub(crate) const fn from_run(
        cache: AsyncCache,
        root: AbsoluteSystemPathBuf,
    ) -> Self {
        Self {
            cache,
            root,
            staging: None,
        }
    }

    /// Stages stored values under `staging`, such as `RUNNER_TEMP`.
    #[must_use]
    pub fn staged_in(mut self, staging: PathBuf) -> Self {
        self.staging = Some(staging);
        self
    }

    /// Builds the cache from the `TURBO_*` values alone, in a tokio runtime.
    pub fn connect(
        settings: &TurboSettings,
        staging: PathBuf,
    ) -> Result<Self, CacheError> {
        let root = AbsoluteSystemPathBuf::try_from(staging.as_path())
            .map_err(|error| CacheError::setup(&error))?;
        let selector = ExecutionSelector::default();
        let setup = RunSetup::new(root.clone(), settings.clone(), selector);
        let input = setup
            .input()
            .map_err(|error: GraphError| CacheError::setup(&error))?;
        let client = Endpoint(&input.opts.api_client_opts).client()?;
        let cache = AsyncCache::new(
            &input.opts.cache_opts,
            &root,
            input.api_auth.is_some().then_some(client),
            input.api_auth,
            None,
            LazyScmState::resolved(None),
        )
        .map_err(|error| CacheError::setup(&error))?;
        Ok(Self::from_run(cache, root).staged_in(staging))
    }

    /// The cache the environment's `TURBO_*` values name, staged in `staging`.
    pub fn from_environment(
        environment: &Environment,
        staging: PathBuf,
    ) -> Result<Self, CacheError> {
        let settings = TurboSettings::from_environment(environment);
        Self::connect(&settings, staging)
    }

    /// Waits for every upload turbo started, before the process exits.
    pub async fn finish(&self) -> Result<(), CacheError> {
        self.cache
            .shutdown()
            .await
            .map_err(|error| CacheError::cache(&error))
    }
}
