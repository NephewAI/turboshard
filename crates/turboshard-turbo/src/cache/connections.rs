//! The HTTP connections to the remote cache, opened before the lookups need
//! them.

use std::path::Path;

use futures::future::join_all;
use turbopath::AbsoluteSystemPathBuf;
use turborepo_api_client::{APIClient, HttpClient, SharedHttpClient};
use turborepo_run_opts::ExecutionSelector;

use crate::TurboError;
use crate::settings::{RunSetup, TurboSettings};

/// The number of connections that a warm-up opens: one per batch request that
/// a run of about 3,000 hashes sends at once.
const WARM_CONNECTIONS: usize = 32;

/// A client and the address that a warm-up sends its requests to.
#[derive(Clone)]
struct WarmTarget {
    /// The client that the run shares, which holds the connection pool.
    http: HttpClient,
    /// The cache server's status address.
    url: String,
}

/// # Cache Connections
///
/// The HTTP client that turbo's run and the warm-up share, so the connections
/// that [`CacheConnections::warm_connections`] opens, with their DNS, TCP and
/// TLS setup done, serve the run's cache lookups later.
#[derive(Clone, derive_more::Debug)]
pub struct CacheConnections {
    /// The client that the run is built with, or `None` when the client could
    /// not be built, which leaves the run to build its own.
    #[debug(skip)]
    pub(crate) shared: Option<SharedHttpClient>,
    /// What to warm, or `None` when the settings give no remote cache
    /// credentials or the client could not be built.
    #[debug(skip)]
    target: Option<WarmTarget>,
}

impl CacheConnections {
    /// # Open Cache Connections
    ///
    /// Builds the shared client for the remote cache that the `TURBO_*`
    /// settings name, resolving them as [`crate::RemoteCache`] does. Fails when
    /// `staging` is not an absolute path or the settings do not resolve.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::{CacheConnections, TurboSettings};
    ///
    /// let settings = TurboSettings::default();
    /// let staging = "/tmp".as_ref();
    /// let opened = CacheConnections::open_connections(&settings, staging);
    /// assert!(opened.is_ok());
    /// ```
    pub fn open_connections(
        settings: &TurboSettings,
        staging: &Path,
    ) -> Result<Self, TurboError> {
        let root = AbsoluteSystemPathBuf::try_from(staging)?;
        let setup =
            RunSetup::new(root, settings.clone(), ExecutionSelector::default());
        let input = setup.builder_input()?;
        let api_url = &input.opts.api_client_opts.api_url;
        let status_url = input
            .api_auth
            .map(|_| format!("{api_url}/v8/artifacts/status"));
        let http = APIClient::build_http_client(None).ok();
        Ok(Self {
            shared: http.clone().map(SharedHttpClient::from_client),
            target: http
                .zip(status_url)
                .map(|(http, url)| WarmTarget { http, url }),
        })
    }

    /// # Warm Connections
    ///
    /// Opens 32 connections to the cache server at once and leaves them idle in
    /// the pool, so the batches of a later lookup skip the DNS, TCP and TLS
    /// setup. It does nothing when the settings give no remote cache, and
    /// ignores a server that answers with an error or not at all.
    pub async fn warm_connections(&self) {
        let targets = self.target.iter();
        let warming = targets.flat_map(|target| {
            (0..WARM_CONNECTIONS)
                .map(move |_| target.http.warm_connection(&target.url))
        });
        join_all(warming).await;
    }
}
