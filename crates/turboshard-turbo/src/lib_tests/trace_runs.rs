//! Scenarios of shard runs that record the files their tasks read.

use std::path::Path;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskName};

use super::helpers::{
    GitClone, NoSetups, PASSING, WrittenWorkspace, build_timed_entry,
    run_quietly,
};
use crate::shard::ShardOptions;
use crate::trace::{
    ShardTracing, TaskBasis, TestShim, TraceSettings, WeakKey,
};

/// Settings that trace the tasks named `tasks`, or every task when empty, with
/// shim logs under `scratch`.
fn build_settings(
    tasks: &[&str],
    scratch: &Path,
    shimmed: bool,
) -> TraceSettings {
    TraceSettings {
        tasks: tasks.iter().map(|name| TaskName::from(*name)).collect(),
        run: RunId(9),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        shim: shimmed.then(|| {
            TestShim::build_test_shim()
                .expect("the shim builds")
                .to_path_buf()
        }),
        scratch: scratch.to_path_buf(),
        tool_cache: None,
    }
}

#[rstest]
#[case::every_task(Some(&[][..]), true, 2)]
#[case::the_named_task(Some(&["test"][..]), true, 1)]
#[case::no_task_is_named(Some(&["lint"][..]), true, 0)]
#[case::no_shim_on_this_platform(Some(&[][..]), false, 0)]
#[case::tracing_is_off(None, true, 0)]
#[tokio::test(flavor = "multi_thread")]
async fn a_traced_shard_sends_the_trace_of_each_task_it_ran(
    #[case] traced_names: Option<&[&str]>,
    #[case] shimmed: bool,
    #[case] traced: usize,
) {
    let written = WrittenWorkspace::write_packages(&[PASSING]);
    let clone = GitClone::clone_repository(&written.root_dir());
    let scratch = tempfile::tempdir().unwrap();
    let (finished, mut arriving) = tokio::sync::mpsc::unbounded_channel();
    let tracing = traced_names.map(|names| ShardTracing {
        settings: build_settings(names, scratch.path(), shimmed),
        finished,
    });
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
    let planned = written.load_shared_graph().await.graph;
    run_quietly(clone.turbo_root(), &entry, Arc::new(NoSetups), options)
        .await
        .unwrap();
    let mut traces = Vec::new();
    while let Some(recorded) = arriving.recv().await {
        traces.push(recorded);
    }
    assert_eq!(traces.len(), traced, "{traces:?}");
    for recorded in &traces {
        let identity = &recorded.trace.identity;
        let task = planned.tasks.find_task(&identity.task).unwrap();
        let parts = task.parts.as_ref().unwrap();
        let wanted = WeakKey::derive_weak_key(&TaskBasis {
            definition: parts.definition.clone(),
        });
        assert_eq!(identity.weak_key, Some(wanted));
        assert_eq!(identity.task_hash, task.hash);
        assert_eq!(identity.run, RunId(9));
        assert!(recorded.is_uploadable(), "{:?}", recorded.hazards);
    }
}
