//! Test code that builds a one-shard matrix entry from task keys.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::commands::commands_tests::command_cases::entry::build_matrix_entry;
use turboshard_plan::{
    MatrixEntry, MatrixTask, ShardName, TaskConcurrency, TaskKey,
};
use turboshard_turbo::TaskGraph;

/// Builds the entry of the shard `name` that lists `keys` and runs
/// `concurrency` tasks at once.
pub(crate) fn list_shard_entry(
    name: ShardName,
    concurrency: TaskConcurrency,
    keys: &[TaskKey],
) -> MatrixEntry {
    let tasks = keys.iter().map(|key| MatrixTask {
        id: key.clone(),
        seconds: Duration::from_secs(1),
        hash: None,
        env: BTreeMap::new(),
    });
    MatrixEntry {
        name,
        concurrency,
        ..build_matrix_entry(tasks.collect(), BTreeMap::new())
    }
}

/// Builds one task per key, with the hash that the graph gives it and a second
/// planned value.
pub(super) fn hash_planned_tasks(
    keys: Vec<TaskKey>,
    graph: &TaskGraph,
) -> Vec<MatrixTask> {
    keys.into_iter()
        .map(|id| {
            let hash = graph.tasks.find_task(&id).and_then(|t| t.hash.clone());
            MatrixTask {
                id,
                seconds: Duration::from_secs(1),
                hash,
                env: BTreeMap::new(),
            }
        })
        .collect()
}
