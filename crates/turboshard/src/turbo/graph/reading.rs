//! One task of the run, with what turbo holds for it.

use std::collections::BTreeMap;
use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_types::TaskDefinition;

use turboshard_plan::{
    CachePolicy, EnvVar, HashReason, TaskHash, TaskIndex, TaskKey, TaskTag,
    TurboTask,
};

use super::reader::Reader;
use super::script_check::ScriptCheck;

/// One task of the run, with what turbo holds for it.
pub(super) struct Reading<'a, 'r> {
    /// The reader.
    pub(super) reader: &'r Reader<'a>,
    /// The task's id in turbo's query layer.
    pub(super) id: &'r QueryTaskId,
    /// Its definition.
    pub(super) definition: &'r TaskDefinition,
    /// Its package.
    pub(super) package: TurboPackage,
    /// Each task's position among the run's tasks, sorted by id.
    pub(super) ranks: &'r BTreeMap<TaskKey, TaskIndex>,
}

impl Reading<'_, '_> {
    /// The planner's view of the task.
    pub(super) fn task(&self) -> TurboTask {
        let hash = self.reader.hashes.get(self.id);
        TurboTask {
            hash: hash.and_then(|hash| hash.hash.clone()).map(TaskHash::from),
            hash_reason: hash
                .and_then(|hash| hash.hash_reason.clone())
                .map(HashReason::from),
            deps: self.deps(),
            tags: self.tags(),
            package_tags: self.package_tags(),
            cacheable: self.cacheable(),
            script: ScriptCheck::new(self).script(),
            listing: self.reader.listed.listing(self.id),
            scope: self.reader.affected.scope(&self.id.package),
            pass_through_env: self.pass_through_env(),
        }
    }

    /// The positions of the tasks it waits for.
    fn deps(&self) -> Vec<TaskIndex> {
        let deps = self.reader.run.task_dependencies(self.id);
        let keys = deps.iter().map(Reader::key);
        keys.filter_map(|key| self.ranks.get(&key).copied())
            .collect()
    }

    /// Its own tags, after `$TURBO_EXTENDS$`.
    fn tags(&self) -> Vec<TaskTag> {
        self.definition
            .tags
            .iter()
            .cloned()
            .map(TaskTag::from)
            .collect()
    }

    /// Its package's tags.
    fn package_tags(&self) -> Vec<TaskTag> {
        let tags = self.reader.run.package_tags(&self.package);
        tags.into_iter().map(TaskTag::from).collect()
    }

    /// Whether outputs are cached.
    fn cacheable(&self) -> CachePolicy {
        if self.definition.cache {
            CachePolicy::Cached
        } else {
            CachePolicy::Uncached
        }
    }

    /// The variables it passes through.
    fn pass_through_env(&self) -> Vec<EnvVar> {
        let names = self.definition.pass_through_env.iter().flatten();
        names.cloned().map(EnvVar::from).collect()
    }
}
