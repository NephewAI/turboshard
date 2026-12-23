//! Scenarios of tasks that share a runner's memory in a real run.

use std::sync::Arc;
use std::time::Duration;

use rstest::rstest;
use turboshard_plan::RunnerRam;

use super::helpers::{
    LOGGED_BUILD, NoSetups, PackageSpec, SCRIPTLESS, WrittenWorkspace,
    build_hashed_entry, run_quietly,
};
use crate::shard::ShardExit;

/// Returns the most builds that ran at once, from the starts and ends in `log`.
fn count_most_at_once(log: &str) -> usize {
    let running = log.lines().scan(0usize, |running, line| {
        *running = if line == "start" {
            running.saturating_add(1)
        } else {
            running.saturating_sub(1)
        };
        Some(*running)
    });
    running.max().unwrap_or_default()
}

#[rstest]
#[case::without_needs_the_slots_are_the_limit(None, 3)]
#[case::small_tasks_fill_every_slot(Some(r#"{"default": 2}"#), 3)]
#[case::two_tasks_fill_the_memory(Some(r#"{"default": 4}"#), 2)]
#[case::a_task_larger_than_the_runner_runs_alone(Some(r#"{"default": 9}"#), 1)]
#[tokio::test(flavor = "multi_thread")]
async fn as_many_tasks_run_at_once_as_the_memory_holds(
    #[case] needs: Option<&str>,
    #[case] most: usize,
) {
    const LOGGED: PackageSpec = LOGGED_BUILD.with_dependencies(&[0]);
    let packages = [SCRIPTLESS, LOGGED, LOGGED, LOGGED, LOGGED];
    let workspace = WrittenWorkspace::write_packages(&packages);
    let loaded = workspace.load_shared_graph().await;
    let builds = [1, 2, 3, 4].map(|at| workspace.key_task(at, "build"));
    let mut entry = build_hashed_entry(&loaded.graph, &builds, 1);
    entry.ram = RunnerRam(8);
    entry.concurrency = serde_json::from_str("3").unwrap();
    let mut options = workspace.shard_options();
    options.task_ram = needs.map(|text| serde_json::from_str(text).unwrap());
    let root = workspace.turbo_root();
    let running = run_quietly(root, &entry, Arc::new(NoSetups), options);
    let ran = tokio::time::timeout(Duration::from_secs(60), running)
        .await
        .expect("the shard finishes")
        .unwrap();
    assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
    let log = workspace.root_dir().join("out/log");
    let log = tokio::fs::read_to_string(log).await.unwrap();
    assert_eq!(log.lines().count(), 8);
    assert_eq!(count_most_at_once(&log), most);
}
