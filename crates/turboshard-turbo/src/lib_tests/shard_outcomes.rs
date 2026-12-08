//! Scenarios of shards that fail, drift from the plan, are interrupted or name
//! a task that no package defines.

use std::collections::BTreeSet;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::TaskKey;

use super::helpers::{
    EditPlace, FAILING_BUILD, FAILING_TEST, GitClone, NoSetups, PASSING,
    PackageSpec, SCRIPTLESS, WrittenWorkspace, build_hashed_entry, run_quietly,
};
use crate::TurboError;
use crate::shard::{ShardExit, ShardSignals};

#[rstest]
#[case::all_pass(vec![PASSING, PASSING.with_dependencies(&[0])], &[])]
#[case::build_fails(vec![FAILING_BUILD], &[(0, "build")])]
#[case::test_fails(vec![FAILING_TEST], &[(0, "test")])]
#[case::dependents_of_a_failure_do_not_run(
    vec![FAILING_BUILD, PASSING.with_dependencies(&[0])],
    &[(0, "build")]
)]
#[case::a_dependent_fails_after_a_passing_dependency(
    vec![PASSING, FAILING_BUILD.with_dependencies(&[0])],
    &[(1, "build")]
)]
#[case::independent_builds_all_fail(
    vec![FAILING_BUILD, FAILING_BUILD, FAILING_BUILD],
    &[(0, "build"), (1, "build"), (2, "build")]
)]
#[case::independent_tests_all_fail(
    vec![FAILING_TEST, FAILING_TEST],
    &[(0, "test"), (1, "test")]
)]
#[case::one_of_two_independent_packages_fails(
    vec![PASSING, FAILING_TEST],
    &[(1, "test")]
)]
#[case::no_scripts(vec![SCRIPTLESS], &[])]
#[tokio::test(flavor = "multi_thread")]
async fn a_shard_reports_exactly_the_tasks_that_fail(
    #[case] packages: Vec<PackageSpec>,
    #[case] failing: &[(usize, &str)],
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let (_, entry) = written.plan_all_tasks().await;
    let signals = ShardSignals::with_in_process_signals();
    let ran = written.run_in_clone(&entry, &signals).await.unwrap();
    let expected: BTreeSet<TaskKey> = failing
        .iter()
        .map(|(at, task)| written.key_task(*at, task))
        .collect();
    let failed: BTreeSet<_> =
        ran.failed.iter().map(|task| task.task_id.clone()).collect();
    assert_eq!(failed, expected);
    assert_eq!(ran.exit == ShardExit::Passed, expected.is_empty());
    let records = ran.failed_records();
    let recorded: BTreeSet<_> =
        records.iter().map(|record| record.task.clone()).collect();
    assert_eq!(recorded, expected);
    let errors = ran.failed.iter().map(|task| {
        let run = task.execution.as_ref();
        run.and_then(|run| run.error.clone()).unwrap_or_default()
    });
    assert!(errors.eq(records.iter().map(|record| record.error.clone())));
}

#[rstest]
#[case::input_of_a_lone_package(
    vec![PASSING], 0, EditPlace::Input, ShardExit::HashMismatch
)]
#[case::file_no_task_lists(
    vec![PASSING], 0, EditPlace::Outside, ShardExit::Passed
)]
#[case::input_of_a_dependency(
    vec![PASSING, PASSING.with_dependencies(&[0])],
    0,
    EditPlace::Input,
    ShardExit::HashMismatch
)]
#[case::input_of_a_dependent(
    vec![PASSING, PASSING.with_dependencies(&[0])],
    1,
    EditPlace::Input,
    ShardExit::HashMismatch
)]
#[case::file_no_task_lists_in_a_dependency(
    vec![PASSING, PASSING.with_dependencies(&[0])],
    0,
    EditPlace::Outside,
    ShardExit::Passed
)]
#[case::package_without_tasks_and_dependents(
    vec![PASSING, SCRIPTLESS], 1, EditPlace::Input, ShardExit::Passed
)]
#[case::package_without_tasks_that_others_depend_on(
    vec![SCRIPTLESS, PASSING.with_dependencies(&[0])],
    0,
    EditPlace::Input,
    ShardExit::HashMismatch
)]
#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_a_planned_input_fails_the_shard_with_a_hash_mismatch(
    #[case] packages: Vec<PackageSpec>,
    #[case] at: usize,
    #[case] place: EditPlace,
    #[case] exit: ShardExit,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let (_, entry) = written.plan_all_tasks().await;
    let clone = GitClone::clone_repository(&written.root_dir());
    place.edit_package(&clone.root_path(), at);
    let options = written.shard_options();
    let setups = Arc::new(NoSetups);
    let ran = run_quietly(clone.turbo_root(), &entry, setups, options)
        .await
        .unwrap();
    let drifts = exit == ShardExit::HashMismatch;
    assert_eq!(ran.exit, exit, "{ran:?}");
    assert_eq!(ran.mismatch.is_some(), drifts, "{ran:?}");
    assert_eq!(ran.mismatch_error().is_some(), drifts);
}

#[rstest]
#[case::single(vec![PASSING])]
#[case::chain(vec![PASSING, PASSING.with_dependencies(&[0])])]
#[tokio::test(flavor = "multi_thread")]
async fn a_shard_signalled_before_its_end_exits_interrupted(
    #[case] packages: Vec<PackageSpec>,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let (_, entry) = written.plan_all_tasks().await;
    let signals = ShardSignals::with_in_process_signals();
    signals.0.notify_signal();
    signals.0.signal_started().await;
    let ran = written.run_in_clone(&entry, &signals).await.unwrap();
    assert_eq!(ran.exit, ShardExit::Interrupted, "{ran:?}");
}

#[rstest]
#[case::single(vec![PASSING])]
#[case::fan_in(vec![PASSING, PASSING, PASSING.with_dependencies(&[0, 1])])]
#[tokio::test(flavor = "multi_thread")]
async fn a_shard_that_names_an_undefined_task_fails_to_run(
    #[case] packages: Vec<PackageSpec>,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let loaded = written.load_shared_graph().await;
    let undefined = written.key_task(0, "undefined");
    let entry = build_hashed_entry(&loaded.graph, &[undefined], 1);
    let signals = ShardSignals::with_in_process_signals();
    let ran = written.run_in_clone(&entry, &signals).await;
    assert!(matches!(ran, Err(TurboError::TurboRun(_))), "{ran:?}");
}
