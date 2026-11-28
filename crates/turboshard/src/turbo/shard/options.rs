//! What a shard run needs beyond its entry.

use turboshard_plan::CacheForce;

use crate::turbo::order::BasePath;
use crate::turbo::settings::TurboSettings;

/// What a shard run needs beyond its entry.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force`.
    pub force: ForceMode,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` exported directories go in front of.
    pub path: BasePath,
}

/// Whether turbo ignores the cache for reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ForceMode {
    /// Use the cache.
    #[default]
    Off,
    /// `--force`.
    On,
}

impl From<CacheForce> for ForceMode {
    fn from(force: CacheForce) -> Self {
        match force {
            CacheForce::Off => Self::Off,
            CacheForce::On => Self::On,
        }
    }
}
