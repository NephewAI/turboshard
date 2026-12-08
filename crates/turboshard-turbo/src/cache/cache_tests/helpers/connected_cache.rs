//! Test support that connects a remote cache to one case's path prefix on the
//! shared mock server.

use std::sync::LazyLock;

use bolero_generator::TypeGenerator;
use httpmock::MockServer;

use crate::cache::RemoteCache;
use crate::lib_tests::helpers::workspace_runs::TestFailure;
use crate::settings::TurboSettings;

/// The one mock server that every case shares, with each case under its own
/// path prefix.
pub(crate) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// How long turbo may wait on the cache's server.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum WaitLimit {
    /// Turbo's own default timeouts apply.
    Default,
    /// The timeouts are zero seconds, which turbo reads as no limit.
    Unlimited,
}

impl WaitLimit {
    /// Returns the `TURBO_*` timeout settings that this limit sets.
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

/// A remote cache connected to a case's path prefix on the shared mock server.
pub(crate) struct ConnectedCache {
    /// The connected remote cache.
    pub(crate) cache: RemoteCache,
    /// The cache's staging directory, which lives as long as the cache does.
    _dir: tempfile::TempDir,
}

impl ConnectedCache {
    /// Connects to `prefix` on the shared server as a team that is linked to
    /// the cache.
    pub(crate) fn connect_to(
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
