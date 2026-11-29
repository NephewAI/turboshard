//! What a shard run needs beyond its entry.

use turboshard_plan::CacheForce;

use crate::turbo::order::BasePath;
use crate::turbo::settings::TurboSettings;

/// What a shard run needs beyond its entry.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force`.
    pub force: CacheForce,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` exported directories go in front of.
    pub path: BasePath,
}
