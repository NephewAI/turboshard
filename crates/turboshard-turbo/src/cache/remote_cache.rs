//! The remote cache turbo's run builder set up.

use std::num::NonZeroU64;
use std::path::PathBuf;
use std::time::Duration;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_api_client::APIClient;
use turborepo_cache::{AsyncCache, LazyScmState};
use turborepo_run_opts::ExecutionSelector;

use super::CacheError;
use crate::graph::GraphError;
use crate::settings::{RunSetup, TurboSettings};
use crate::version::LINKED_VERSION;

/// The remote cache built from the `TURBO_*` values and `remoteCache`.
#[derive(Clone, derive_more::Debug)]
pub struct RemoteCache {
    /// Turbo's cache: local first, then the remote.
    #[debug(skip)]
    pub(super) cache: AsyncCache,
    /// Where turbo restores what it fetches.
    pub(super) root: AbsoluteSystemPathBuf,
    /// Where values are staged, when the command stores any.
    pub(super) staging: Option<PathBuf>,
}

impl RemoteCache {
    /// Wraps the cache a built run holds, with no staging directory.
    pub(crate) const fn from_async_cache(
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
    pub fn with_staging(mut self, staging: PathBuf) -> Self {
        self.staging = Some(staging);
        self
    }

    /// Builds the cache from the `TURBO_*` values alone, in a tokio runtime.
    ///
    /// ```
    /// use turboshard_turbo::cache::{CacheError, RemoteCache};
    /// use turboshard_turbo::settings::TurboSettings;
    ///
    /// let staging = "relative".into();
    /// let made = RemoteCache::connect_remote_cache(&TurboSettings::default(), staging);
    /// assert!(matches!(made, Err(CacheError::Setup(_))));
    /// ```
    pub fn connect_remote_cache(
        settings: &TurboSettings,
        staging: PathBuf,
    ) -> Result<Self, CacheError> {
        let root = AbsoluteSystemPathBuf::try_from(staging.as_path())
            .map_err(|error| CacheError::from_setup(&error))?;
        let selector = ExecutionSelector::default();
        let setup = RunSetup::new(root.clone(), settings.clone(), selector);
        let input = setup
            .builder_input()
            .map_err(|error: GraphError| CacheError::from_setup(&error))?;
        let client = build_api_client(&input.opts.api_client_opts)?;
        let cache = AsyncCache::new(
            &input.opts.cache_opts,
            &root,
            input.api_auth.is_some().then_some(client),
            input.api_auth,
            None,
            LazyScmState::resolved(None),
        )
        .map_err(|error| CacheError::from_setup(&error))?;
        Ok(Self::from_async_cache(cache, root).with_staging(staging))
    }

    /// Waits for every upload turbo started, before the process exits.
    pub async fn finish_uploads(&self) -> Result<(), CacheError> {
        Ok(self.cache.shutdown().await?)
    }
}

/// The API client turbo's options describe, with zero timeouts as none.
fn build_api_client(
    opts: &turborepo_types::APIClientOpts,
) -> Result<APIClient, CacheError> {
    let seconds = |seconds: u64| {
        NonZeroU64::new(seconds)
            .map(|seconds| Duration::from_secs(seconds.get()))
    };
    APIClient::new(
        &opts.api_url,
        seconds(opts.timeout),
        seconds(opts.upload_timeout),
        LINKED_VERSION,
        opts.preflight,
    )
    .map_err(|error| CacheError::from_setup(&error))
}
