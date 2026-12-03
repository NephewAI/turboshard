//! What a shard run needs beyond its entry.

use turboshard_plan::{CacheForce, TagRules};

use crate::scheduler::InheritedPath;
use crate::settings::TurboSettings;

/// What a shard run needs beyond its entry.
#[derive(Debug, Clone, Default)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force`.
    pub force: CacheForce,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The `PATH` the shard started with, which exported directories precede.
    pub inherited_path: InheritedPath,
    /// The config's tag rules, which the planner applied too.
    pub tag_rules: TagRules,
}
