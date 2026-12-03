//! A cache connected to one case's prefix of the shared server.

use std::sync::LazyLock;

use httpmock::MockServer;

use crate::cache::RemoteCache;
use crate::settings::TurboSettings;
use crate::tests::support::TestFailure;

/// The server every case shares, each under its own path prefix.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// A cache connected to a case's prefix of the shared server.
pub(super) struct ConnectedCache {
    /// The cache.
    pub(super) cache: RemoteCache,
    /// Its staging directory, which lives as long as the cache.
    _dir: tempfile::TempDir,
}

impl ConnectedCache {
    /// Connects to `prefix` on the shared server as a linked team.
    pub(super) fn connect_to(prefix: &str) -> Result<Self, TestFailure> {
        let dir = tempfile::tempdir()?;
        let vars = [
            ("TURBO_API", format!("{}{prefix}", SERVER.base_url())),
            ("TURBO_TEAMID", "team_cache_case".to_owned()),
            ("TURBO_TOKEN", "run-token".to_owned()),
        ];
        let settings: TurboSettings = vars
            .into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect();
        let staging = dir.path().to_path_buf();
        let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
        Ok(Self { cache, _dir: dir })
    }
}
