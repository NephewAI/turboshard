//! Scenarios of members that run as one batch of a fake tool, which writes a
//! Checkstyle report, and of what happens when the batch goes wrong.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use nix::sys::signal::kill;
use nix::unistd::Pid;
use rstest::rstest;
use turboshard_plan::TaskConcurrency;

use super::helpers::{
    BatchCase, CaseSpec, Tail, Tool, capture_logs, read_log_lines,
};
use crate::scheduler::{FailureFuture, TaskFailureListener};
use crate::shard::{ShardExit, ShardOptions};

/// A listener that hears failures and does nothing else, which still makes the
/// run stop at the first one.
struct StopsAtFailure;

impl TaskFailureListener for StopsAtFailure {
    fn handle_task_failure(
        &self,
        _task: &turboshard_plan::TaskKey,
    ) -> FailureFuture {
        Box::pin(std::future::ready(()))
    }
}

/// A case of three members whose tool passes, to change a part of.
const THREE: CaseSpec = CaseSpec {
    members: 3,
    others: &[],
    failing: &[],
    warning: &[],
    fail_on: "error",
    mode: "pass",
    max_members: 8,
    needs: &[],
    gated: &[],
    tool: Tool::Script,
    tail: Tail::Inline,
    padding: 0,
};

/// The three members with the second one failing.
const SECOND_FAILS: CaseSpec = CaseSpec {
    failing: &[1],
    ..THREE
};

/// A warning in the second member, with a tool that ignores warnings.
const WARNS_IGNORED: CaseSpec = CaseSpec {
    warning: &[1],
    ..THREE
};

/// A warning in the second member, with a tool that denies warnings and a
/// batch that fails members on warnings.
const WARNS_DENIED_FAIL_ON_WARNING: CaseSpec = CaseSpec {
    warning: &[1],
    fail_on: "warning",
    mode: "deny",
    ..THREE
};

/// A warning in the second member, with a tool that denies warnings but a
/// batch that fails members on errors only.
const WARNS_DENIED_FAIL_ON_ERROR: CaseSpec = CaseSpec {
    warning: &[1],
    mode: "deny",
    ..THREE
};

/// The three members with a tool that crashes.
const MODE_CRASH: CaseSpec = CaseSpec {
    mode: "crash",
    ..THREE
};

/// The three members with a tool that prints no report.
const MODE_GARBAGE: CaseSpec = CaseSpec {
    mode: "garbage",
    ..THREE
};

/// The three members with a report that names a file no member owns.
const MODE_STRAY: CaseSpec = CaseSpec {
    mode: "stray",
    ..THREE
};

/// The three members with an exit that contradicts the report.
const MODE_LIAR: CaseSpec = CaseSpec {
    mode: "liar",
    ..THREE
};

/// The three members with at most two to a batch.
const CAP_TWO: CaseSpec = CaseSpec {
    max_members: 2,
    ..THREE
};

/// Lists the members among `at` whose file `file` exists.
fn list_members_with(
    case: &BatchCase,
    members: usize,
    file: &str,
) -> Vec<usize> {
    (0..members)
        .filter(|at| case.read_package_file(*at, file).is_some())
        .collect()
}

#[rstest]
#[case::all_pass(THREE, 1, &[], 0, 3)]
#[case::one_fails(SECOND_FAILS, 1, &[1], 0, 2)]
#[case::a_warning_passes_when_errors_fail(WARNS_IGNORED, 1, &[], 0, 3)]
#[case::a_warning_fails_when_warnings_fail(
    WARNS_DENIED_FAIL_ON_WARNING, 1, &[1], 0, 2
)]
#[case::a_denied_warning_contradicts_errors_only(
    WARNS_DENIED_FAIL_ON_ERROR, 1, &[], 3, 0
)]
#[case::the_tool_crashes(MODE_CRASH, 1, &[], 3, 0)]
#[case::the_output_is_no_report(MODE_GARBAGE, 1, &[], 3, 0)]
#[case::a_file_is_no_member_s(MODE_STRAY, 1, &[], 3, 0)]
#[case::the_exit_contradicts_the_report(MODE_LIAR, 1, &[], 3, 0)]
#[case::the_cap_leaves_one_alone(CAP_TWO, 1, &[], 1, 2)]
#[case::the_root_bin_holds_the_tool(TOOL_IN_ROOT_BIN, 1, &[], 0, 3)]
#[case::the_tool_is_not_on_the_path(TOOL_MISSING, 0, &[], 3, 0)]
#[case::the_member_bin_holds_the_tail(TAIL_IN_MEMBER_BIN, 1, &[], 0, 3)]
#[case::the_root_bin_holds_the_tail(TAIL_IN_ROOT_BIN, 1, &[], 0, 3)]
#[tokio::test(flavor = "multi_thread")]
async fn a_batch_runs_its_tool_once_and_each_member_gets_its_own_result(
    #[case] spec: CaseSpec,
    #[case] tool_runs: usize,
    #[case] failed: &[usize],
    #[case] ran_alone: usize,
    #[case] ran_tail: usize,
) {
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    let all: Vec<usize> = (0..spec.members).collect();
    let ran = case
        .run_builds(&all, TaskConcurrency::default(), options)
        .await
        .unwrap();
    let failed_ids: BTreeSet<_> =
        ran.failed.iter().map(|task| task.task_id.clone()).collect();
    let wanted: BTreeSet<_> =
        failed.iter().map(|at| case.key_build(*at)).collect();
    assert_eq!(failed_ids, wanted, "{ran:?}");
    assert_eq!(case.read_tool_runs().len(), tool_runs);
    assert_eq!(
        list_members_with(&case, spec.members, "out/solo.txt").len(),
        ran_alone
    );
    assert_eq!(
        list_members_with(&case, spec.members, "out/tail.txt").len(),
        ran_tail
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failing_member_logs_only_its_own_diagnostics() {
    let spec = CaseSpec {
        failing: &[1],
        ..THREE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    case.run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    let log = |at| {
        case.read_package_file(at, ".turbo/turbo-build.log")
            .unwrap()
    };
    let mine = log(1);
    let at = |text: &str| mine.contains(text);
    assert!(
        at("packages/p1/src/index.txt:3:4 error bad 'it' (fake(rule))"),
        "{mine}"
    );
    assert!(
        at("packages/p1/src/index.txt:5:1 warning meh (fake(soft))"),
        "{mine}"
    );
    for other in [0, 2] {
        let text = log(other);
        assert!(!text.contains("bad") && !text.contains("meh"), "{text}");
    }
    let all = ["packages/p0", "packages/p1", "packages/p2"];
    assert_eq!(case.read_tool_runs(), [all]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_batch_larger_than_the_slots_takes_one_slot_and_finishes() {
    let spec = CaseSpec {
        members: 5,
        ..THREE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    let all = [0, 1, 2, 3, 4];
    let running = case.run_builds(&all, TaskConcurrency::ONE, options);
    let ran = tokio::time::timeout(Duration::from_secs(60), running)
        .await
        .expect("the shard finishes")
        .unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert_eq!(case.read_tool_runs().len(), 1);
    assert_eq!(list_members_with(&case, 5, "out/tail.txt"), all);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_is_no_member_runs_its_own_command_beside_the_batch() {
    let spec = CaseSpec {
        members: 2,
        others: &["mkdir -p out && echo other > out/other.txt"],
        ..THREE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    let ran = case
        .run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert_eq!(case.read_tool_runs().len(), 1);
    assert_eq!(case.read_tool_runs(), [["packages/p0", "packages/p1"]]);
    assert_eq!(
        case.read_package_file(2, "out/other.txt").as_deref(),
        Some("other\n")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_member_the_cache_has_leaves_the_batch_to_the_others() {
    let mut case = BatchCase::open(THREE);
    let slots = TaskConcurrency::default();
    let first = case.batch_options(None);
    case.run_builds(&[0], slots, first).await.unwrap();
    assert_eq!(list_members_with(&case, 3, "out/solo.txt"), [0]);
    case.switch_to_fresh_clone();
    let again = case.batch_options(None);
    let ran = case.run_builds(&[0, 1, 2], slots, again).await.unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert_eq!(case.read_tool_runs(), [["packages/p1", "packages/p2"]]);
}

#[tokio::test(flavor = "multi_thread")]
async fn without_a_scratch_directory_every_member_runs_its_own_command() {
    let case = BatchCase::open(THREE);
    let options = lose_scratch(case.batch_options(None));
    let ran = case
        .run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert!(case.read_tool_runs().is_empty());
    assert_eq!(list_members_with(&case, 3, "out/solo.txt"), [0, 1, 2]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_batch_whose_members_the_cache_all_has_runs_no_tool() {
    let mut case = BatchCase::open(THREE);
    let slots = TaskConcurrency::default();
    let first = case.batch_options(None);
    case.run_builds(&[0, 1, 2], slots, first).await.unwrap();
    case.switch_to_fresh_clone();
    let again = case.batch_options(None);
    let ran = case.run_builds(&[0, 1, 2], slots, again).await.unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert!(case.read_tool_runs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failure_elsewhere_stops_a_batch_in_flight_and_its_tool() {
    let spec = CaseSpec {
        members: 2,
        others: &["echo FAIL; exit 1"],
        mode: "hang",
        ..THREE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(Some(Arc::new(StopsAtFailure)));
    let ran = case
        .run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    assert_eq!(ran.exit, ShardExit::TaskFailed);
    assert!(
        ran.failed
            .iter()
            .any(|task| task.task_id == case.key_build(2))
    );
    let pid = tokio::fs::read_to_string(case.locate_tool_pid())
        .await
        .unwrap();
    let pid = Pid::from_raw(pid.trim().parse().unwrap());
    let gone = tokio::time::timeout(Duration::from_secs(20), async {
        while kill(pid, None).is_ok() {
            tokio::task::yield_now().await;
        }
    });
    gone.await.expect("the tool is stopped");
}

#[tokio::test(flavor = "multi_thread")]
async fn tasks_whose_script_is_not_the_definitions_run_their_own_command() {
    let spec = CaseSpec {
        members: 0,
        others: &["mkdir -p out && echo other > out/other.txt"; 2],
        ..THREE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    let ran = case
        .run_builds(&[0, 1], TaskConcurrency::default(), options)
        .await
        .unwrap();
    assert_eq!(ran.exit, ShardExit::Passed);
    assert!(case.read_tool_runs().is_empty());
    assert_eq!(list_members_with(&case, 2, "out/other.txt"), [0, 1]);
}

/// The three members with a tool that only the root's `node_modules/.bin` has.
const TOOL_IN_ROOT_BIN: CaseSpec = CaseSpec {
    tool: Tool::RootBin,
    ..THREE
};

/// The three members with a tool that is installed nowhere.
const TOOL_MISSING: CaseSpec = CaseSpec {
    tool: Tool::Missing,
    ..THREE
};

/// The three members with a tail that only each member's `node_modules/.bin`
/// has.
const TAIL_IN_MEMBER_BIN: CaseSpec = CaseSpec {
    tail: Tail::MemberBin,
    ..THREE
};

/// The three members with a tail that only the root's `node_modules/.bin` has.
const TAIL_IN_ROOT_BIN: CaseSpec = CaseSpec {
    tail: Tail::RootBin,
    ..THREE
};

/// The three members with a tail that is installed nowhere.
const TAIL_MISSING: CaseSpec = CaseSpec {
    tail: Tail::Missing,
    ..THREE
};

/// The three members with a tool that a signal ends.
const MODE_SIGNAL: CaseSpec = CaseSpec {
    mode: "signal",
    ..THREE
};

/// The three members with a batch command too long to start.
const COMMAND_TOO_LONG: CaseSpec = CaseSpec {
    padding: 300_000,
    ..THREE
};

/// Gives `options` as they are.
fn keep_scratch(options: ShardOptions) -> ShardOptions {
    options
}

/// Points `options` at a scratch directory that does not exist.
fn lose_scratch(options: ShardOptions) -> ShardOptions {
    ShardOptions {
        scratch_dir: "/nonexistent/scratch".into(),
        ..options
    }
}

#[rstest]
#[case::the_tool_fails_to_start(
    COMMAND_TOO_LONG,
    keep_scratch,
    "batch `build`: 3 members run alone: the tool could not start: "
)]
#[case::a_signal_ends_the_tool(
    MODE_SIGNAL,
    keep_scratch,
    "batch `build`: 3 members run alone: the tool exited by a signal"
)]
#[case::the_tool_is_not_on_the_path(
    TOOL_MISSING,
    keep_scratch,
    "batch `build`: 3 members run alone: the output is not a checkstyle \
     report: "
)]
#[case::the_output_is_no_report(
    MODE_GARBAGE,
    keep_scratch,
    "batch `build`: 3 members run alone: the output is not a checkstyle \
     report: "
)]
#[case::a_file_is_no_member_s(
    MODE_STRAY,
    keep_scratch,
    "batch `build`: 3 members run alone: a reported file belongs to no \
     member: elsewhere/x.ts"
)]
#[case::the_exit_contradicts_the_report(
    MODE_LIAR,
    keep_scratch,
    "batch `build`: 3 members run alone: the exit contradicts the report: \
     exit code 1, 0 failing of 0 entries"
)]
#[case::the_scratch_directory_fails(
    THREE,
    lose_scratch,
    "batch `build`: 3 members run alone: the scratch directory failed: \
     /nonexistent/scratch"
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_batch_that_falls_back_logs_why_its_members_run_alone(
    #[case] spec: CaseSpec,
    #[case] change_options: fn(ShardOptions) -> ShardOptions,
    #[case] line: &str,
) {
    capture_logs();
    let case = BatchCase::open(spec);
    let options = change_options(case.batch_options(None));
    case.run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    let lines = read_log_lines();
    let phase = lines
        .iter()
        .filter(|text| text.contains("turboshard::phase"));
    let found = phase.filter(|text| text.contains(line));
    assert_ne!(found.count(), 0, "{lines:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_tail_logs_its_member_and_its_exit() {
    capture_logs();
    let case = BatchCase::open(TAIL_MISSING);
    let options = case.batch_options(None);
    case.run_builds(&[0, 1, 2], TaskConcurrency::default(), options)
        .await
        .unwrap();
    let lines = read_log_lines();
    for at in 0..3 {
        let key = case.key_build(at);
        let wanted =
            format!("batch `build`: the tail of `{key}` failed with exit 127");
        let found = lines.iter().filter(|text| text.contains(&wanted));
        assert_eq!(found.count(), 1, "{lines:#?}");
    }
}
