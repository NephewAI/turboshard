//! The options of a shard run that are not part of its matrix entry.

use turboshard_plan::{CacheForce, TagRules};

use crate::settings::TurboSettings;

/// # Shard Run Options
///
/// What a shard run needs beyond its matrix entry: the force flag, the turbo
/// settings, the inherited `PATH` and the tag rules.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force` to turbo's run.
    pub force: CacheForce,
    /// The `TURBO_*` values that turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` that the shard started with, which exported directories
    /// precede; `None` means there is none.
    pub inherited_path: Option<String>,
    /// The tag rules from the config, which the planner applied as well.
    pub tag_rules: TagRules,
}
