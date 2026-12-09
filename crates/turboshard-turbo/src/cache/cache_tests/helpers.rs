//! The helpers that the tests of this module share.

use httpmock::MockServer;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

use crate::cache::RemoteCache;
use crate::settings::TurboSettings;

/// The one mock server that every case shares, with each case under its own
/// path prefix.
pub(crate) static MOCK_SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// How long turbo may wait on the cache's server.
#[derive(Debug, Clone, Copy)]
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
    pub(crate) fn connect_to(prefix: &str, limit: WaitLimit) -> Self {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let vars = [
            ("TURBO_API", format!("{}{prefix}", MOCK_SERVER.base_url())),
            ("TURBO_TEAMID", "team_cache_case".to_owned()),
            ("TURBO_TOKEN", "run-token".to_owned()),
        ];
        let settings: TurboSettings = vars
            .into_iter()
            .chain(limit.as_settings())
            .map(|(name, value)| (String::from(name), value))
            .collect();
        let staging = dir.path().to_path_buf();
        let cache = RemoteCache::connect_remote_cache(&settings, staging)
            .expect("a connected cache");
        Self { cache, _dir: dir }
    }
}

/// A subscriber whose clones all count into one total of this crate's
/// warnings.
#[derive(Debug, Clone, Default)]
pub(crate) struct WarningCounter(pub(crate) Arc<AtomicUsize>);

impl Subscriber for WarningCounter {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let meta = event.metadata();
        let ours = meta.target().starts_with("turboshard_turbo");
        if ours && *meta.level() == Level::WARN {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}
