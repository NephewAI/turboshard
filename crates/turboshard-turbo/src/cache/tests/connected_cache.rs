//! A cache connected to one case's prefix of the shared server.

use std::sync::LazyLock;

use bolero_generator::TypeGenerator;
use httpmock::MockServer;

use crate::cache::RemoteCache;
use crate::settings::TurboSettings;
use crate::tests::support::TestFailure;

/// The server every case shares, each under its own path prefix.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// How long turbo may wait on the cache's server.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum WaitLimit {
    /// Turbo's own limits.
    Default,
    /// Zero seconds, which turbo reads as no limit.
    Unlimited,
}

impl WaitLimit {
    /// The `TURBO_*` timeouts this limit sets.
    fn as_settings(self) -> Vec<(&'static str, String)> {
        match self {
            Self::Default => Vec::new(),
            Self::Unlimited => vec![
                ("TURBO_REMOTE_CACHE_TIMEOUT", "0".to_owned()),
                ("TURBO_REMOTE_CACHE_UPLOAD_TIMEOUT", "0".to_owned()),
            ],
        }
    }
}

/// A cache connected to a case's prefix of the shared server.
pub(super) struct ConnectedCache {
    /// The cache.
    pub(super) cache: RemoteCache,
    /// Its staging directory, which lives as long as the cache.
    _dir: tempfile::TempDir,
}

impl ConnectedCache {
    /// Connects to `prefix` on the shared server as a linked team.
    pub(super) fn connect_to(
        prefix: &str,
        limit: WaitLimit,
    ) -> Result<Self, TestFailure> {
        let dir = tempfile::tempdir()?;
        let vars = [
            ("TURBO_API", format!("{}{prefix}", SERVER.base_url())),
            ("TURBO_TEAMID", "team_cache_case".to_owned()),
            ("TURBO_TOKEN", "run-token".to_owned()),
        ];
        let settings: TurboSettings = vars
            .into_iter()
            .chain(limit.as_settings())
            .map(|(name, value)| (String::from(name), value))
            .collect();
        let staging = dir.path().to_path_buf();
        let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
        Ok(Self { cache, _dir: dir })
    }
}
