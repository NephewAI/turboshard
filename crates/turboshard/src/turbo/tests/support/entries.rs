use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use turboshard_plan::{
    CpuCount, DurationSeconds, JobGroup, MatrixEntry, MatrixTask, PackageName,
    PoolName, Rendered, RenderedRunsOn, RunnerRam, ScriptPresence, ShardIndex,
    ShardName, TaskConcurrency, TaskHash, TaskKey, TaskWorkers,
};

use crate::turbo::graph::Graph;

/// Entries for a graph, each listing a package's tasks with their hashes.
pub(in crate::turbo) struct Entries;

impl Entries {
    /// A shard entry for `tasks`, hashed as `graph` hashes them.
    pub(in crate::turbo) fn entry(
        graph: &Graph,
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
    pub(in crate::turbo) fn per_package(
        graph: &Graph,
        all: &BTreeSet<TaskKey>,
    ) -> Vec<MatrixEntry> {
        let mut by_package: BTreeMap<PackageName, Vec<TaskKey>> =
            BTreeMap::new();
        for task in all {
            by_package
                .entry(task.package.clone())
                .or_default()
                .push(task.clone());
        }
        by_package
            .values()
            .zip(1u16..)
            .map(|(tasks, index)| Self::entry(graph, tasks, index))
            .collect()
    }

    /// An entry that lists each task with its planned seconds and no hash.
    pub(in crate::turbo) fn timed(tasks: &[(TaskKey, u32)]) -> MatrixEntry {
        let mut entry = Self::entry(&Graph::default(), &[], 1);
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
    pub(in crate::turbo) fn scripted(graph: &Graph) -> Vec<TaskHash> {
        let scripted = graph
            .tasks
            .iter()
            .map(|(_, task)| task)
            .filter(|task| task.script == ScriptPresence::Present);
        scripted.filter_map(|task| task.hash.clone()).collect()
    }
}
