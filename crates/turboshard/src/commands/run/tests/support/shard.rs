//! A one-shard matrix entry.

use std::collections::BTreeMap;

use crate::turbo::graph::Graph;
use indexmap::IndexMap;
use turboshard_plan::{
    CapName, Concurrency, Cpus, Flag, JobGroup, MatrixEntry, MatrixTask,
    PoolName, Ram, Rendered, RenderedRunsOn, Seconds, ShardIndex, ShardName,
    TaskKey, Workers,
};

/// A one-shard matrix entry.
pub(in crate::commands::run) struct OneShard;

impl OneShard {
    /// The entry of shard `name` listing `keys`, `concurrency` tasks at once.
    pub(in crate::commands::run) fn listing(
        name: ShardName,
        concurrency: Concurrency,
        keys: &[TaskKey],
    ) -> MatrixEntry {
        let task = MatrixTask {
            seconds: Seconds(1),
            hash: None,
            env: BTreeMap::new(),
        };
        let tasks = keys.iter().map(|key| (key.clone(), task.clone()));
        MatrixEntry {
            name,
            concurrency,
            ..Self::entry(tasks.collect(), BTreeMap::new())
        }
    }

    /// One task per key, with the hash the graph gives it and a second planned.
    pub(super) fn tasks(
        keys: Vec<TaskKey>,
        graph: &Graph,
    ) -> IndexMap<TaskKey, MatrixTask> {
        keys.into_iter()
            .map(|key| {
                let hash = graph.tasks.get(&key).and_then(|t| t.hash.clone());
                let seconds = Seconds(1);
                let env = BTreeMap::new();
                (key, MatrixTask { seconds, hash, env })
            })
            .collect()
    }

    /// The entry listing `tasks`, with the setups it needs.
    pub(in crate::commands::run) fn entry(
        tasks: IndexMap<TaskKey, MatrixTask>,
        needs: BTreeMap<CapName, Flag>,
    ) -> MatrixEntry {
        MatrixEntry {
            name: ShardName::from("linux 1/1 · test"),
            group: JobGroup::from("default"),
            index: ShardIndex(1),
            pool: PoolName::from("linux"),
            runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
            cpus: Cpus::default(),
            ram: Ram(8),
            concurrency: Concurrency::default(),
            workers: Workers(1),
            seconds: Seconds(1),
            needs,
            has: BTreeMap::new(),
            env: BTreeMap::new(),
            tasks,
        }
    }
}
