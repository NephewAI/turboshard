//! A one-shard matrix entry.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use turboshard_plan::{
    CapFlag, CapName, CpuCount, DurationSeconds, JobGroup, MatrixEntry,
    MatrixTask, PoolName, Rendered, RenderedRunsOn, RunnerRam, ShardIndex,
    ShardName, TaskConcurrency, TaskKey, TaskWorkers,
};
use turboshard_turbo::graph::TaskGraph;

/// A one-shard matrix entry.
pub(in crate::commands::run) struct OneShardEntry;

impl OneShardEntry {
    /// The entry of shard `name` listing `keys`, `concurrency` tasks at once.
    pub(in crate::commands::run) fn list_shard(
        name: ShardName,
        concurrency: TaskConcurrency,
        keys: &[TaskKey],
    ) -> MatrixEntry {
        let task = MatrixTask {
            seconds: DurationSeconds(1),
            hash: None,
            env: BTreeMap::new(),
        };
        let tasks = keys.iter().map(|key| (key.clone(), task.clone()));
        MatrixEntry {
            name,
            concurrency,
            ..Self::build_entry(tasks.collect(), BTreeMap::new())
        }
    }

    /// One task per key, with the hash the graph gives it and a second planned.
    pub(super) fn hashed_tasks(
        keys: Vec<TaskKey>,
        graph: &TaskGraph,
    ) -> IndexMap<TaskKey, MatrixTask> {
        keys.into_iter()
            .map(|key| {
                let hash =
                    graph.tasks.find_task(&key).and_then(|t| t.hash.clone());
                let seconds = DurationSeconds(1);
                let env = BTreeMap::new();
                (key, MatrixTask { seconds, hash, env })
            })
            .collect()
    }

    /// The entry listing `tasks`, with the setups it needs.
    pub(in crate::commands::run) fn build_entry(
        tasks: IndexMap<TaskKey, MatrixTask>,
        needs: BTreeMap<CapName, CapFlag>,
    ) -> MatrixEntry {
        MatrixEntry {
            name: ShardName::from("linux 1/1 · test"),
            group: JobGroup::from("default"),
            index: ShardIndex(1),
            pool: PoolName::from("linux"),
            runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
            cpus: CpuCount::default(),
            ram: RunnerRam(8),
            concurrency: TaskConcurrency::default(),
            workers: TaskWorkers(1),
            seconds: DurationSeconds(1),
            needs,
            has: BTreeMap::new(),
            env: BTreeMap::new(),
            tasks,
        }
    }
}
