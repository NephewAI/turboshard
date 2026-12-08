//! Properties of the header, the times and the capability lists of the shard
//! run log.

use bolero::check;
use turboshard_plan::{ShardName, TaskConcurrency, TaskKey};

use super::super::RunLog;
use crate::commands::run::run_tests::helpers::run_workspaces::list_shard_entry;
use crate::lib_tests::helpers::shared_mocks::StoppedBlocks;

#[test]
fn the_header_names_the_shard_its_tasks_and_its_concurrency() {
    check!()
        .with_type::<(ShardName, TaskConcurrency, Vec<TaskKey>)>()
        .for_each(|(name, concurrency, tasks)| {
            let entry = list_shard_entry(name.clone(), *concurrency, tasks);
            let mut out = Vec::new();
            RunLog::new(&mut out).write_header(&entry);
            let (tasks, concurrency) =
                (entry.tasks.len(), u8::from(*concurrency));
            let wanted = format!(
                "turboshard run · {name} · {tasks} tasks, \
                 shortest first · concurrency {concurrency}"
            );
            let text = String::from_utf8_lossy(&out);
            assert_eq!(
                StoppedBlocks::split_stop_blocks(&text).inside,
                [wanted.as_str()]
            );
        });
}
