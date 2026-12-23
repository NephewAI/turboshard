//! The remote cache handle that wraps turbo's async cache, and how it is built
//! from settings.

use std::path::PathBuf;
use std::time::Duration;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_api_client::APIClient;
use turborepo_cache::{
    AsyncCache, CacheActions, CacheConfig, CacheOpts, LazyScmState,
};
use turborepo_run_opts::ExecutionSelector;

use crate::LINKED_VERSION;
use crate::TurboError;
use crate::settings::{RunSetup, TurboSettings, has_remote_store};

/// # Remote Cache Handle
///
/// Turbo's cache as configured by the `TURBO_*` values and the `remoteCache`
/// key of `turbo.json`. The handle of a run checks the local cache first and
/// then the remote one; the one that
/// [`connect_remote_cache`](Self::connect_remote_cache) opens leaves the local
/// cache out when there is a remote one.
#[derive(Clone, derive_more::Debug)]
pub struct RemoteCache {
    /// Turbo's async cache, which reads and writes the artifacts.
    #[debug(skip)]
    pub(super) cache: AsyncCache,
    /// The repository root, where turbo restores what it fetches.
    pub(super) root: AbsoluteSystemPathBuf,
    /// The directory where values are staged before upload, such as
    /// `RUNNER_TEMP`.
    pub(super) staging: PathBuf,
    /// Whether turbo was given a remote store; without one, `put_plan` and
    /// `read_plan` reach only this machine's cache.
    pub(super) has_remote: bool,
}

impl RemoteCache {
    /// Wraps the cache that a built run holds, staging values under `staging`.
    pub(crate) const fn from_async_cache(
        cache: AsyncCache,
        root: AbsoluteSystemPathBuf,
        staging: PathBuf,
        has_remote: bool,
    ) -> Self {
        Self {
            cache,
            root,
            staging,
            has_remote,
        }
    }

    /// # Connect Remote Cache
    ///
    /// Builds the cache from the `TURBO_*` settings alone, without loading a
    /// graph. When they name a remote store, the cache reads and writes only
    /// that one, so what it holds is what other machines can read. It must run
    /// inside a tokio runtime and fails when the settings hold no usable remote
    /// cache configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::{RemoteCache, TurboError};
    /// use turboshard_turbo::TurboSettings;
    ///
    /// let staging = "relative".into();
    /// let settings = TurboSettings::default();
    /// let made = RemoteCache::connect_remote_cache(&settings, staging);
    /// assert!(matches!(made, Err(TurboError::CacheSetup(_))));
    /// ```
    pub fn connect_remote_cache(
        settings: &TurboSettings,
        staging: PathBuf,
    ) -> Result<Self, TurboError> {
        let root = AbsoluteSystemPathBuf::try_from(staging.as_path())
            .map_err(|error| TurboError::from_setup(&error))?;
        let selector = ExecutionSelector::default();
        let setup = RunSetup::new(root.clone(), settings.clone(), selector);
        let input = setup
            .builder_input()
            .map_err(|error: TurboError| TurboError::from_setup(&error))?;
        let has_remote = has_remote_store(&input);
        let client = build_api_client(&input.opts.api_client_opts)?;
        let cache = AsyncCache::new(
            &share_cache_options(input.opts.cache_opts, has_remote),
            &root,
            input.api_auth.is_some().then_some(client),
            input.api_auth,
            None,
            LazyScmState::resolved(None),
        )
        .map_err(|error| TurboError::from_setup(&error))?;
        Ok(Self::from_async_cache(cache, root, staging, has_remote))
    }

    /// # Has Remote Store
    ///
    /// Tells whether the cache has a remote store, so that a stored plan
    /// reaches other machines.
    #[must_use]
    pub const fn has_remote_store(&self) -> bool {
        self.has_remote
    }

    /// # Finish Uploads
    ///
    /// Waits for every upload that turbo started, which must happen before the
    /// process exits.
    pub async fn finish_uploads(&self) -> Result<(), TurboError> {
        Ok(self.cache.shutdown().await?)
    }
}

/// Leaves the local cache out of `opts` when there is a remote store, because
/// turbo counts a failed upload as stored once the local cache has the
/// artifact.
fn share_cache_options(opts: CacheOpts, has_remote: bool) -> CacheOpts {
    let local = if has_remote {
        CacheActions::disabled()
    } else {
        opts.cache.local
    };
    CacheOpts {
        cache: CacheConfig {
            local,
            ..opts.cache
        },
        ..opts
    }
}

/// Builds the API client that turbo's options describe, treating a zero timeout
/// as no limit.
fn build_api_client(
    opts: &turborepo_types::APIClientOpts,
) -> Result<APIClient, TurboError> {
    let seconds = |seconds: u64| {
        Some(Duration::from_secs(seconds)).filter(|limit| !limit.is_zero())
    };
    APIClient::new(
        &opts.api_url,
        seconds(opts.timeout),
        seconds(opts.upload_timeout),
        LINKED_VERSION,
        opts.preflight,
    )
    .map_err(|error| TurboError::from_setup(&error))
}
