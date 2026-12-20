//! Scenarios of shard runs that record the files their tasks read.

use std::io::Write as _;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskName};

use super::helpers::{
    GitClone, NoSetups, PASSING, WrittenWorkspace, build_timed_entry,
    run_quietly,
};
use crate::shard::ShardOptions;
use crate::trace::{TraceRecorder, TraceSettings};

/// Settings that trace the tasks named `tasks`, or every task when empty.
fn build_settings(tasks: &[&str]) -> TraceSettings {
    TraceSettings {
        tasks: tasks.iter().map(|name| TaskName::from(*name)).collect(),
        run: RunId(9),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        home: None,
    }
}

#[rstest]
#[case::every_task(Some(build_settings(&[])), 2)]
#[case::the_named_task(Some(build_settings(&["test"])), 1)]
#[case::no_task_is_named(Some(build_settings(&["lint"])), 0)]
#[case::tracing_is_off(None, 0)]
#[tokio::test(flavor = "multi_thread")]
async fn a_traced_shard_returns_the_trace_of_each_task_it_ran(
    #[case] tracing: Option<TraceSettings>,
    #[case] traced: usize,
) {
    let written = WrittenWorkspace::write_packages(&[PASSING]);
    let clone = GitClone::clone_repository(&written.root_dir());
    if let Some(settings) = tracing.clone() {
        let probe = TraceRecorder::open_recorder(&clone.root_path(), settings);
        if let Err(reason) = probe {
            writeln!(std::io::stderr(), "SKIP: {reason}").ok();
            return;
        }
    }
    let tasks = [10, 20]
        .into_iter()
        .zip(["build", "test"])
        .map(|(rank, name)| (written.key_task(0, name), rank))
        .collect::<Vec<_>>();
    let entry = build_timed_entry(&tasks);
    let options = ShardOptions {
        tracing,
        ..written.shard_options()
    };
    let ran =
        run_quietly(clone.turbo_root(), &entry, Arc::new(NoSetups), options)
            .await
            .unwrap();
    assert_eq!(ran.traces.len(), traced, "{ran:?}");
    for recorded in &ran.traces {
        let identity = &recorded.trace.identity;
        assert!(identity.task_hash.is_some() && identity.weak_key.is_some());
        assert_eq!(identity.run, RunId(9));
        assert!(recorded.is_uploadable(), "{:?}", recorded.hazards);
    }
}
