//! A cache connected to one case's prefix of the shared server.

use std::sync::LazyLock;

use httpmock::MockServer;

use crate::environment::{VarName, VarValue};
use crate::turbo::cache::{RemoteCache, Staging};
use crate::turbo::settings::TurboSettings;
use crate::turbo::tests::support::Failure;

/// The server every case shares, each under its own path prefix.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// A cache connected to a case's prefix of the shared server.
pub(super) struct Connected {
    /// The cache.
    pub(super) cache: RemoteCache,
    /// Its staging directory, which lives as long as the cache.
    _dir: tempfile::TempDir,
}

impl Connected {
    /// Connects to `prefix` on the shared server as a linked team.
    pub(super) fn to(prefix: &str) -> Result<Self, Failure> {
        let dir = tempfile::tempdir()?;
        let vars = [
            ("TURBO_API", format!("{}{prefix}", SERVER.base_url())),
            ("TURBO_TEAMID", "team_cache_case".to_owned()),
            ("TURBO_TOKEN", "run-token".to_owned()),
        ];
        let settings = TurboSettings::from_pairs(
            vars.into_iter()
                .map(|(n, v)| (VarName::from(n), VarValue::from(v))),
        );
        let staging = Staging(dir.path().to_path_buf());
        let cache = RemoteCache::connect(&settings, staging)?;
        Ok(Self { cache, _dir: dir })
    }
}
