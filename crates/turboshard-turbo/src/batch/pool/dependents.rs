//! The tasks that wait on each task of a shard's turbo graph.

use std::collections::{BTreeMap, BTreeSet};

use turborepo_query_api::QueryRun as _;
use turborepo_run::Run;
use turboshard_plan::TaskKey;

use crate::graph::to_task_key;

/// The direct dependents of each task of a shard's run.
#[derive(Debug, Default, Clone)]
pub(crate) struct TaskDependents(BTreeMap<TaskKey, Vec<TaskKey>>);

impl TaskDependents {
    /// Reads the dependents of every task of `run`.
    pub(crate) fn read_from(run: &Run) -> Self {
        let edges = run.task_ids().into_iter().flat_map(|id| {
            let task = to_task_key(&id);
            run.task_dependencies(&id)
                .into_iter()
                .map(move |dep| (to_task_key(&dep), task.clone()))
        });
        Self::from_edges(edges)
    }

    /// Collects the tasks that wait on any of `blockers`, directly or not,
    /// leaving out the blockers themselves unless one waits on another.
    pub(super) fn collect_downstream<'a>(
        &self,
        blockers: impl Iterator<Item = &'a TaskKey>,
    ) -> BTreeSet<TaskKey> {
        let mut seen = BTreeSet::new();
        let mut todo: Vec<&TaskKey> = blockers.collect();
        while let Some(next) = todo.pop() {
            let waiting = self.0.get(next).into_iter().flatten();
            todo.extend(waiting.filter(|task| seen.insert((*task).clone())));
        }
        seen
    }

    /// Builds the dependents from `(task, dependent)` pairs.
    pub(super) fn from_edges(
        edges: impl Iterator<Item = (TaskKey, TaskKey)>,
    ) -> Self {
        Self(edges.fold(BTreeMap::new(), |mut found, (dep, dependent)| {
            found.entry(dep).or_default().push(dependent);
            found
        }))
    }
}
