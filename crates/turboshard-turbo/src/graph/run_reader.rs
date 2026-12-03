//! Reads a built run's tasks.

use std::collections::HashMap;
use std::sync::Arc;

use turborepo_engine::task_has_command;
use turborepo_query_api::{QueryRun, QueryTaskHash, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turborepo_task_id::TaskId;
use turboshard_plan::{
    HashReason, ScriptPresence, TaskHash, TaskIndex, TaskKey, TaskList,
    TaskTag, TurboTask,
};

use super::definition_view::TaskDefinitionView;
use super::run_scope::RunScope;
use super::task_key::to_task_key;
use super::{GraphError, LoadOptions, TaskGraph};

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
    ) -> Result<Self, GraphError> {
        Ok(Self {
            run,
            hashes: run.task_hashes().await?,
            scope: RunScope::from_selection(run, options)?,
        })
    }

    /// The graph of every task in the run.
    pub(super) fn read_graph(&self) -> Result<TaskGraph, GraphError> {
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
            .collect::<Result<_, GraphError>>()?;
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
    ) -> Result<TurboTask, GraphError> {
        let definition = TaskDefinitionView(
            self.run
                .task_definition(id)
                .ok_or_else(|| GraphError::MissingDefinition(key.clone()))?,
        );
        let hash = self.hashes.get(id);
        let package = TurboPackage::from(id.package.as_str());
        let package_tags = self.run.package_tags(&package);
        Ok(TurboTask {
            hash: hash.and_then(|hash| hash.hash.clone()).map(TaskHash::from),
            hash_reason: hash
                .and_then(|hash| hash.hash_reason.clone())
                .map(HashReason::from),
            deps: self.find_dependency_positions(id, keys),
            tags: definition.own_tags(),
            package_tags: package_tags.into_iter().map(TaskTag::from).collect(),
            cacheable: definition.cache_policy(),
            script: self.find_script_presence(id),
            listing: self.scope.listing_status(id),
            scope: self.scope.affected_scope(&id.package),
            pass_through_env: definition.pass_through_names(),
        })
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
