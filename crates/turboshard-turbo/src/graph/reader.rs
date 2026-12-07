//! Reads the tasks, hashes and package directories out of a built turbo run.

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

use super::scope::RunScope;
use super::to_task_key;
use super::{LoadOptions, TaskGraph};
use crate::TurboError;

/// The reader that turns a built turbo run into the planner's task graph.
pub(super) struct RunReader<'a> {
    /// The built turbo run to read from.
    run: &'a Run,
    /// The hash and hash reason of every task, keyed by turbo's task id.
    hashes: Arc<HashMap<QueryTaskId, QueryTaskHash>>,
    /// The scope that says which tasks the config lists and which packages the
    /// diff affects.
    scope: RunScope,
}

impl<'a> RunReader<'a> {
    /// Hashes the run's tasks and resolves the affected scope from the load
    /// options.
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

    /// Builds the graph of every task in the run, ordered by task id.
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

    /// Builds the planner's view of one task, where `keys` are the run's task
    /// keys in sorted order.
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

    /// Reads the directory of each package that has tasks, with an empty string
    /// for the root.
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

    /// Finds the positions in `keys` of the tasks that this task waits for.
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

    /// Reports whether turbo would run a package script for the task.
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
