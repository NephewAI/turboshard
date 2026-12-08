//! Builds the matrix entries that tests run, from a loaded graph or from
//! planned seconds.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use turboshard_plan::{
    CpuCount, JobGroup, MatrixEntry, MatrixTask, PackageName, PoolName,
    Rendered, RenderedRunsOn, RunnerRam, ScriptPresence, ShardIndex, ShardName,
    TaskConcurrency, TaskHash, TaskKey, TaskWorkers,
};

use crate::graph::TaskGraph;

/// Builds a shard entry for `tasks`, with the hashes that `graph` holds for
/// them.
pub(crate) fn build_hashed_entry(
    graph: &TaskGraph,
    tasks: &[TaskKey],
    index: u16,
) -> MatrixEntry {
    let tasks: Vec<MatrixTask> = tasks
        .iter()
        .map(|key| {
            let hash = graph.tasks.find_task(key).and_then(|t| t.hash.clone());
            MatrixTask {
                id: key.clone(),
                seconds: Duration::from_secs(1),
                hash,
                env: BTreeMap::new(),
            }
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
        seconds: Duration::from_secs(1),
        needs: BTreeMap::new(),
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        tasks,
    }
}

/// Builds one entry per package, each holding that package's tasks among `all`.
pub(super) fn build_package_entries(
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
        .map(|(tasks, index)| build_hashed_entry(graph, tasks, index))
        .collect()
}

/// Builds an entry that lists each task with its planned seconds and no hash.
pub(crate) fn build_timed_entry(tasks: &[(TaskKey, u32)]) -> MatrixEntry {
    let mut entry = build_hashed_entry(&TaskGraph::default(), &[], 1);
    entry.tasks = tasks
        .iter()
        .map(|(key, seconds)| MatrixTask {
            id: key.clone(),
            seconds: Duration::from_secs(u64::from(*seconds)),
            hash: None,
            env: BTreeMap::new(),
        })
        .collect();
    entry
}

impl TaskGraph {
    /// Collects the hashes of the tasks that have a script, which are the ones
    /// that run.
    pub(crate) fn collect_scripted_hashes(&self) -> Vec<TaskHash> {
        let scripted = self
            .tasks
            .iter()
            .map(|(_, task)| task)
            .filter(|task| task.script == ScriptPresence::Present);
        scripted.filter_map(|task| task.hash.clone()).collect()
    }
}
