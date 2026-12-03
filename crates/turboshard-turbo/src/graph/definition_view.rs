//! A task's definition, as the planner takes it.

use turborepo_types::TaskDefinition;
use turboshard_plan::{CachePolicy, EnvVar, TaskTag};

/// A task's definition, as the planner takes it.
pub(super) struct TaskDefinitionView<'a>(pub(super) &'a TaskDefinition);

impl TaskDefinitionView<'_> {
    /// Its own tags, after `$TURBO_EXTENDS$`.
    pub(super) fn own_tags(&self) -> Vec<TaskTag> {
        self.0.tags.iter().cloned().map(TaskTag::from).collect()
    }

    /// Whether outputs are cached.
    pub(super) fn cache_policy(&self) -> CachePolicy {
        if self.0.cache {
            CachePolicy::Cached
        } else {
            CachePolicy::Uncached
        }
    }

    /// The variables it passes through.
    pub(super) fn pass_through_names(&self) -> Vec<EnvVar> {
        let names = self.0.pass_through_env.iter().flatten();
        names.cloned().map(EnvVar::from).collect()
    }
}
