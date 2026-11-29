use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use turboshard_plan::{
    CpuCount, DurationSeconds, JobGroup, MatrixEntry, MatrixTask, PackageName,
    PoolName, Rendered, RenderedRunsOn, RunnerRam, ScriptPresence, ShardIndex,
    ShardName, TaskConcurrency, TaskHash, TaskKey, TaskWorkers,
};

use crate::graph::TaskGraph;

/// Entries for a graph, each listing a package's tasks with their hashes.
pub(crate) struct MatrixEntries;

impl MatrixEntries {
    /// A shard entry for `tasks`, hashed as `graph` hashes them.
    pub(crate) fn build_entry(
        graph: &TaskGraph,
        tasks: &[TaskKey],
        index: u16,
    ) -> MatrixEntry {
        let tasks: IndexMap<TaskKey, MatrixTask> = tasks
            .iter()
            .map(|key| {
                let hash =
                    graph.tasks.find_task(key).and_then(|t| t.hash.clone());
                let task = MatrixTask {
                    seconds: DurationSeconds(1),
                    hash,
                    env: BTreeMap::new(),
                };
                (key.clone(), task)
            })
            .collect();
        MatrixEntry {
            name: ShardName::from(format!("linux {index}/9 · test")),
            group: JobGroup::from("default"),
            index: ShardIndex(index),
            pool: PoolName::from("test"),
            runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
            cpus: CpuCount::default(),
            ram: RunnerRam(8),
            concurrency: TaskConcurrency::default(),
            workers: TaskWorkers(1),
            seconds: DurationSeconds(1),
            needs: BTreeMap::new(),
            has: BTreeMap::new(),
            env: BTreeMap::new(),
            tasks,
        }
    }

    /// One entry per package: that package's tasks, among `all`.
    pub(crate) fn per_package(
        graph: &TaskGraph,
        all: &BTreeSet<TaskKey>,
    ) -> Vec<MatrixEntry> {
        let by_package = all.iter().fold(
            BTreeMap::<PackageName, Vec<TaskKey>>::new(),
            |mut by_package, task| {
                by_package
                    .entry(task.package.clone())
                    .or_default()
                    .push(task.clone());
                by_package
            },
        );
        by_package
            .values()
            .zip(1u16..)
            .map(|(tasks, index)| Self::build_entry(graph, tasks, index))
            .collect()
    }

    /// An entry that lists each task with its planned seconds and no hash.
    pub(crate) fn build_timed_entry(tasks: &[(TaskKey, u32)]) -> MatrixEntry {
        let mut entry = Self::build_entry(&TaskGraph::default(), &[], 1);
        entry.tasks = tasks
            .iter()
            .map(|(key, seconds)| {
                let task = MatrixTask {
                    seconds: DurationSeconds(*seconds),
                    hash: None,
                    env: BTreeMap::new(),
                };
                (key.clone(), task)
            })
            .collect();
        entry
    }

    /// The hashes of the tasks that have a script, which are the ones run.
    pub(crate) fn collect_scripted_hashes(graph: &TaskGraph) -> Vec<TaskHash> {
        let scripted = graph
            .tasks
            .iter()
            .map(|(_, task)| task)
            .filter(|task| task.script == ScriptPresence::Present);
        scripted.filter_map(|task| task.hash.clone()).collect()
    }
}
