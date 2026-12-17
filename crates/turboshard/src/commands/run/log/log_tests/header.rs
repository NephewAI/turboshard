//! Properties of the header, the times and the capability lists of the shard
//! run log.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use bolero::check;
use turboshard_plan::{
    MatrixEntry, MatrixTask, ShardName, TaskConcurrency, TaskKey, TaskPromotion,
};

use super::super::RunLog;
use crate::commands::commands_tests::helpers::build_matrix_entry;
use crate::lib_tests::helpers::StoppedBlocks;

/// Builds the entry of the shard `name` that lists `keys` and runs
/// `concurrency` tasks at once.
fn list_shard_entry(
    name: ShardName,
    concurrency: TaskConcurrency,
    keys: &[TaskKey],
) -> MatrixEntry {
    let tasks = keys.iter().map(|key| MatrixTask {
        id: key.clone(),
        rank: Duration::from_secs(1),
        promotion: TaskPromotion::default(),
        hash: None,
        parts: None,
        env: BTreeMap::new(),
    });
    MatrixEntry {
        name,
        concurrency,
        ..build_matrix_entry(tasks.collect(), BTreeMap::new())
    }
}

#[test]
fn the_header_names_the_shard_its_tasks_and_its_concurrency() {
    check!()
        .with_type::<(ShardName, TaskConcurrency, Vec<TaskKey>)>()
        .for_each(|(name, concurrency, tasks)| {
            let entry = list_shard_entry(name.clone(), *concurrency, tasks);
            let mut out = Vec::new();
            RunLog::new(&mut out, Instant::now()).write_header(&entry);
            let (tasks, concurrency) =
                (entry.tasks.len(), u8::from(*concurrency));
            let wanted = format!(
                "turboshard run · {name} · {tasks} tasks, \
                 highest rank first · concurrency {concurrency}"
            );
            let text = String::from_utf8_lossy(&out);
            assert_eq!(
                StoppedBlocks::split_stop_blocks(&text).lines,
                [wanted.as_str()]
            );
        });
}
