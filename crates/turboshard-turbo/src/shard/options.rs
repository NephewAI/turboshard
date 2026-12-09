//! The options of a shard run that are not part of its matrix entry.

use turboshard_plan::CacheForce;

use crate::settings::TurboSettings;

/// # Shard Run Options
///
/// What a shard run needs beyond its matrix entry: the force flag, the turbo
/// settings, and the inherited `PATH`.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force` to turbo's run.
    pub force: CacheForce,
    /// The `TURBO_*` values that turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` that the shard started with, which exported directories
    /// precede; `None` means there is none.
    pub inherited_path: Option<String>,
}
