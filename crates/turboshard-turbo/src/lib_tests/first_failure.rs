//! Scenarios of a shard whose first failed task stops the run when a listener
//! is set, and does not when none is.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rstest::rstest;
use turboshard_plan::TaskKey;

use super::helpers::{
    FAILING_BUILD, GitClone, NoSetups, PASSING, SLOW_BUILD, WrittenWorkspace,
    build_timed_entry, run_quietly,
};
use crate::scheduler::{FailureFuture, TaskFailureListener};
use crate::shard::ShardOptions;

/// One failure that a listener heard.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Heard {
    /// The task that failed.
    task: TaskKey,
    /// Whether the slow task had ended when the failure was heard.
    slow_ended: bool,
}

/// A listener that records each failed task with whether the slow task's
/// output existed at that moment.
struct RecordingListener {
    /// The file that the slow task writes when it ends.
    slow_output: PathBuf,
    /// The failures heard so far.
    heard: Mutex<Vec<Heard>>,
}

impl TaskFailureListener for RecordingListener {
    fn handle_task_failure(&self, task: &TaskKey) -> FailureFuture {
        let slow_ended = self.slow_output.exists();
        self.heard.lock().unwrap().push(Heard {
            task: task.clone(),
            slow_ended,
        });
        Box::pin(std::future::ready(()))
    }
}

#[rstest]
#[case::a_listener_stops_the_run_at_the_failure(true)]
#[case::no_listener_lets_every_task_run(false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_listener_hears_the_first_failure_while_a_slow_task_still_runs(
    #[case] listening: bool,
) {
    let written =
        WrittenWorkspace::write_packages(&[FAILING_BUILD, SLOW_BUILD, PASSING]);
    let clone = GitClone::clone_repository(&written.root_dir());
    let output = |at: usize| {
        clone
            .root_path()
            .join(format!("packages/p{at}/out/build.txt"))
    };
    let tasks = [30, 20, 10]
        .into_iter()
        .enumerate()
        .map(|(at, rank)| (written.key_task(at, "build"), rank))
        .collect::<Vec<_>>();
    let entry = build_timed_entry(&tasks);
    let listener = Arc::new(RecordingListener {
        slow_output: output(1),
        heard: Mutex::new(Vec::new()),
    });
    let shared: Arc<dyn TaskFailureListener> = listener.clone();
    let options = ShardOptions {
        failure_listener: listening.then_some(shared),
        ..written.shard_options()
    };
    let ran =
        run_quietly(clone.turbo_root(), &entry, Arc::new(NoSetups), options)
            .await
            .unwrap();
    let heard = listener.heard.lock().unwrap().clone();
    let failing = written.key_task(0, "build");
    let expected = listening
        .then_some(Heard {
            task: failing,
            slow_ended: false,
        })
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(heard, expected);
    assert_eq!(output(1).exists(), !listening, "{ran:?}");
    assert_eq!(output(2).exists(), !listening, "{ran:?}");
}
