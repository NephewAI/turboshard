//! Reads a built run's tasks.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use turborepo_engine::task_has_command;
use turborepo_query_api::{QueryRun, QueryTaskHash, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turborepo_task_id::TaskId;
use turboshard_plan::{
    CachePolicy, EnvVar, HashReason, PackageName, ScriptPresence, TaskHash,
    TaskIndex, TaskKey, TaskList, TaskTag, TurboTask,
};

use super::run_scope::RunScope;
use super::to_task_key;
use super::{LoadOptions, TaskGraph};
use crate::TurboError;

/// Reads a built run's tasks.
pub(super) struct RunReader<'a> {
    /// The run.
    run: &'a Run,
    /// Every task's hash.
    hashes: Arc<HashMap<QueryTaskId, QueryTaskHash>>,
    /// Which tasks the config lists and the diff affects.
    scope: RunScope,
}

impl<'a> RunReader<'a> {
    /// Hashes the run and resolves its affected scope.
    pub(super) async fn new(
        run: &'a Run,
        options: &LoadOptions,
    ) -> Result<Self, TurboError> {
        Ok(Self {
            run,
            hashes: run.task_hashes().await?,
            scope: RunScope::from_selection(run, options)?,
        })
    }

    /// The graph of every task in the run.
    pub(super) fn read_graph(&self) -> Result<TaskGraph, TurboError> {
        let mut ids: Vec<(TaskKey, QueryTaskId)> = self
            .run
            .task_ids()
            .into_iter()
            .map(|id| (to_task_key(&id), id))
            .collect();
        ids.sort_by(|(first, _), (second, _)| first.cmp(second));
        let keys: Vec<&TaskKey> = ids.iter().map(|(key, _)| key).collect();
        let tasks = ids
            .iter()
            .map(|(key, id)| Ok((key.clone(), self.read_task(key, id, &keys)?)))
            .collect::<Result<_, TurboError>>()?;
        Ok(TaskGraph {
            tasks: TaskList::new(tasks)?,
        })
    }

    /// The planner's view of one task; `keys` are the run's, sorted.
    fn read_task(
        &self,
        key: &TaskKey,
        id: &QueryTaskId,
        keys: &[&TaskKey],
    ) -> Result<TurboTask, TurboError> {
        let definition = self
            .run
            .task_definition(id)
            .ok_or_else(|| TurboError::MissingDefinition(key.clone()))?;
        let cacheable = if definition.cache {
            CachePolicy::Cached
        } else {
            CachePolicy::Uncached
        };
        let passed = definition.pass_through_env.iter().flatten();
        let hash = self.hashes.get(id);
        let package = TurboPackage::from(id.package.as_str());
        let package_tags = self.run.package_tags(&package);
        Ok(TurboTask {
            hash: hash.and_then(|hash| hash.hash.clone()).map(TaskHash::from),
            hash_reason: hash
                .and_then(|hash| hash.hash_reason.clone())
                .map(HashReason::from),
            deps: self.find_dependency_positions(id, keys),
            tags: definition.tags.iter().cloned().map(TaskTag::from).collect(),
            package_tags: package_tags.into_iter().map(TaskTag::from).collect(),
            cacheable,
            script: self.find_script_presence(id),
            listing: self.scope.listing_status(id),
            scope: self.scope.affected_scope(&id.package),
            pass_through_env: passed.cloned().map(EnvVar::from).collect(),
        })
    }

    /// The directory of each package that has tasks, `""` for the root.
    pub(super) fn read_package_dirs(&self) -> BTreeMap<PackageName, String> {
        let graph = self.run.pkg_dep_graph();
        let dir = |id: QueryTaskId| {
            let dir = graph.package_dir(&id.package.as_str().into())?;
            Some((
                PackageName::from(id.package.as_str()),
                String::from(dir.as_str()),
            ))
        };
        self.run.task_ids().into_iter().filter_map(dir).collect()
    }

    /// The positions of the tasks it waits for.
    fn find_dependency_positions(
        &self,
        id: &QueryTaskId,
        keys: &[&TaskKey],
    ) -> Vec<TaskIndex> {
        let deps = self.run.task_dependencies(id);
        let placed = deps
            .iter()
            .map(to_task_key)
            .filter_map(|key| keys.binary_search(&&key).ok());
        placed.map(TaskIndex).collect()
    }

    /// Whether turbo would run a command for the task.
    fn find_script_presence(&self, id: &QueryTaskId) -> ScriptPresence {
        let task = TaskId::from_static(id.package.clone(), id.task.clone());
        let graph = self.run.pkg_dep_graph();
        if task_has_command(self.run.engine(), graph, &task) {
            ScriptPresence::Present
        } else {
            ScriptPresence::Absent
        }
    }
}
