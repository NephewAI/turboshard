//! Scenarios of members that become ready at different times, which wait in a
//! pool instead of starting alone, and of when their batch starts.

use std::sync::Arc;
use std::time::Duration;

use rstest::rstest;
use turboshard_plan::{CapName, TaskConcurrency};

use super::helpers::{BatchCase, CaseSpec, ScriptedSetups, Tail, Tool};
use crate::scheduler::{
    CapabilitySetupError, FailureFuture, TaskFailureListener,
};
use crate::shard::ShardExit;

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

/// The base of every case: a passing tool and a cap of eight.
const BASE: CaseSpec = CaseSpec {
    members: 2,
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

/// Two members that wait on prerequisites of different lengths while other
/// work keeps both slots busy, so the first member has to wait.
const STAGGERED: CaseSpec = CaseSpec {
    others: &["sleep 1", "sleep 3", "sleep 4"],
    needs: &[(0, 2), (1, 3)],
    ..BASE
};

/// Two members on one quick prerequisite and a third on a slow one, with a
/// slot free meanwhile.
const SLOW_THIRD: CaseSpec = CaseSpec {
    members: 3,
    others: &["echo fast", "sleep 4"],
    needs: &[(0, 3), (1, 3), (2, 4)],
    ..BASE
};

/// The last member arrives while other tasks are queued for the slots.
const BUSY_AT_THE_END: CaseSpec = CaseSpec {
    others: &["sleep 1", "sleep 2", "sleep 3", "sleep 2"],
    needs: &[(0, 2), (1, 3)],
    ..BASE
};

/// A third member waits on a prerequisite that fails after the first two
/// pooled, while other work holds the slots.
const THIRD_BLOCKED: CaseSpec = CaseSpec {
    members: 3,
    others: &["echo fast", "sleep 2; echo FAIL; exit 1", "sleep 4"],
    needs: &[(0, 3), (1, 3), (2, 4)],
    ..BASE
};

/// Four members in two waves, with at most two to a batch.
const TWO_WAVES_OF_TWO: CaseSpec = CaseSpec {
    members: 4,
    others: &["echo fast", "sleep 2"],
    needs: &[(0, 4), (1, 4), (2, 5), (3, 5)],
    max_members: 2,
    ..BASE
};

/// Five members that are all ready at once, with at most two to a batch.
const FIVE_AT_ONCE: CaseSpec = CaseSpec {
    members: 5,
    max_members: 2,
    ..BASE
};

/// Two members that become ready after a second, beside a task that fails when
/// a batch starts while it runs.
const WATCHED: CaseSpec = CaseSpec {
    others: &[
        concat!(
            "a=$(cat ../../tool.log 2>&1); sleep 3; ",
            "[ \"$a\" = \"$(cat ../../tool.log 2>&1)\" ]"
        ),
        "sleep 1",
    ],
    needs: &[(0, 3), (1, 3)],
    ..BASE
};

/// Gives the package indices of `at` whose file `file` exists.
fn list_files_of(case: &BatchCase, count: usize, file: &str) -> Vec<usize> {
    (0..count)
        .filter(|at| case.read_package_file(*at, file).is_some())
        .collect()
}

#[rstest]
#[case::members_ready_at_different_times_still_run_as_one_batch(
    STAGGERED, None, &[vec![0, 1]], &[], &[]
)]
#[case::a_pool_that_would_idle_a_slot_starts_early(
    SLOW_THIRD, None, &[vec![0, 1]], &[2], &[]
)]
#[case::the_last_member_to_arrive_starts_the_batch(
    BUSY_AT_THE_END, None, &[vec![0, 1]], &[], &[]
)]
#[case::a_failed_prerequisite_releases_the_pool(
    THIRD_BLOCKED, None, &[vec![0, 1]], &[], &[4]
)]
#[case::cancel_on_failure_stops_the_pooled_members(
    THIRD_BLOCKED,
    Some(Arc::new(StopsAtFailure) as Arc<dyn TaskFailureListener>),
    &[],
    &[],
    &[4],
)]
#[case::the_cap_splits_a_pool_of_two_waves(
    TWO_WAVES_OF_TWO, None, &[vec![0, 1], vec![2, 3]], &[], &[]
)]
#[case::the_cap_splits_a_pool_that_is_ready_at_once(
    FIVE_AT_ONCE, None, &[vec![0, 1], vec![2, 3]], &[4], &[]
)]
#[tokio::test(flavor = "multi_thread")]
async fn pooled_members_start_when_their_pool_is_released(
    #[case] spec: CaseSpec,
    #[case] listener: Option<Arc<dyn TaskFailureListener>>,
    #[case] batches: &[Vec<usize>],
    #[case] ran_alone: &[usize],
    #[case] failed: &[usize],
) {
    let case = BatchCase::open(spec);
    let options = case.batch_options(listener);
    let count = spec.members.saturating_add(spec.others.len());
    let all: Vec<usize> = (0..count).collect();
    let running = case.run_builds(&all, TaskConcurrency::default(), options);
    let ran = tokio::time::timeout(Duration::from_secs(120), running)
        .await
        .expect("the shard finishes")
        .unwrap();
    let exit = if failed.is_empty() {
        ShardExit::Passed
    } else {
        ShardExit::TaskFailed
    };
    assert_eq!(ran.exit, exit, "{ran:?}");
    let mut failed_ids: Vec<_> =
        ran.failed.iter().map(|task| task.task_id.clone()).collect();
    failed_ids.sort();
    let mut wanted: Vec<_> =
        failed.iter().map(|at| case.key_build(*at)).collect();
    wanted.sort();
    assert_eq!(failed_ids, wanted);
    let wanted_runs: Vec<Vec<String>> = batches
        .iter()
        .map(|members| {
            members.iter().map(|at| format!("packages/p{at}")).collect()
        })
        .collect();
    let mut runs = case.read_tool_runs();
    runs.sort();
    assert_eq!(runs, wanted_runs);
    assert_eq!(
        list_files_of(&case, spec.members, "out/solo.txt"),
        ran_alone
    );
    let in_batches: Vec<usize> = batches.concat();
    assert_eq!(
        list_files_of(&case, spec.members, "out/tail.txt"),
        sorted(in_batches)
    );
}

/// Sorts `list`.
fn sorted(mut list: Vec<usize>) -> Vec<usize> {
    list.sort_unstable();
    list
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prerequisite_whose_setup_fails_leaves_the_pool_to_the_others() {
    let spec = CaseSpec {
        others: &["echo a"],
        needs: &[(1, 2)],
        gated: &[2],
        ..BASE
    };
    let case = BatchCase::open(spec);
    let options = case.batch_options(None);
    let setup = CapabilitySetupError {
        capability: CapName::from("setup"),
        reason: String::from("no network"),
    };
    let readiness = Arc::new(ScriptedSetups(Err(setup)));
    let running = case.run_builds_on(
        &[0, 1, 2],
        TaskConcurrency::default(),
        options,
        readiness,
    );
    let ran = tokio::time::timeout(Duration::from_secs(60), running)
        .await
        .expect("the shard finishes")
        .unwrap();
    assert_eq!(ran.exit, ShardExit::TaskFailed, "{ran:?}");
    assert!(case.read_tool_runs().is_empty());
    assert_eq!(list_files_of(&case, 2, "out/solo.txt"), [0]);
}

#[rstest]
#[case::one_that_fits_joins_the_running_tasks(1, ShardExit::TaskFailed)]
#[case::one_that_does_not_fit_waits(2, ShardExit::Passed)]
#[tokio::test(flavor = "multi_thread")]
async fn a_batch_starts_once_its_memory_fits(
    #[case] member_need: u8,
    #[case] exit: ShardExit,
) {
    let case = BatchCase::open(WATCHED);
    let needs = serde_json::json!({
        case.key_build(2).to_string(): 7,
        case.key_build(3).to_string(): 1,
        "default": member_need,
    });
    let mut options = case.batch_options(None);
    options.task_ram = Some(serde_json::from_value(needs).unwrap());
    let slots = TaskConcurrency::default();
    let running = case.run_builds(&[0, 1, 2, 3], slots, options);
    let ran = tokio::time::timeout(Duration::from_secs(60), running)
        .await
        .expect("the shard finishes")
        .unwrap();
    assert_eq!(ran.exit, exit, "{ran:?}");
    assert_eq!(case.read_tool_runs().len(), 1);
}
