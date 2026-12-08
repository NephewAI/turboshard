//! The run command over workspaces on disk, with turbo and GitHub behind it.

pub(crate) mod helpers;

use std::fs;

use rstest::rstest;
use turboshard_plan::CapFlag;

use self::helpers::{
    CancelAnswer, EditPlace, FAIL, NEEDS_BOOM, NEEDS_FINE, PASS, Package,
    RunCase, RunEvent,
};
use crate::commands::run::shard::ShardVerdict;
use crate::lib_tests::helpers::CaptureBuffer;
use CancelAnswer::{Accepted, Done, Refused};
use RunEvent::{Listed, Unlisted};

#[rstest]
#[case::all_pass(&[PASS, PASS], &[], Unlisted, Accepted)]
#[case::a_pull_request_that_passes(&[PASS], &[], Listed, Accepted)]
#[case::one_fails(&[PASS, FAIL, PASS], &[1], Unlisted, Accepted)]
#[case::two_of_three_fail(&[FAIL, PASS, FAIL], &[0, 2], Unlisted, Accepted)]
#[case::all_fail(&[FAIL, FAIL, FAIL], &[0, 1, 2], Unlisted, Accepted)]
#[case::a_pull_request_is_cancelled(&[FAIL], &[0], Listed, Accepted)]
#[case::github_refuses_the_cancel(&[FAIL], &[0], Listed, Refused)]
#[case::the_run_is_already_done(&[FAIL], &[0], Listed, Done)]
#[case::many_fail_on_a_pull_request(
    &[PASS, FAIL, FAIL], &[1, 2], Listed, Accepted
)]
fn a_failing_shard_exits_1_cancels_a_listed_event_and_stores_its_failures(
    #[case] packages: &[Package],
    #[case] failing: &[usize],
    #[case] event: RunEvent,
    #[case] answer: CancelAnswer,
) {
    let case = RunCase::open(packages);
    let entry = case.entry(&[]);
    let cancel = case.serve_cancel(answer);
    let ran = case.run_event(&entry, event);
    let verdict = if failing.is_empty() {
        ShardVerdict::Passed
    } else {
        ShardVerdict::Failed
    };
    assert_eq!(ran.expect("the shard ends"), verdict);
    let listed = event == Listed && !failing.is_empty();
    assert_eq!(cancel.calls(), usize::from(listed));
    let stored = (!failing.is_empty()).then(|| case.tasks(failing));
    assert_eq!(case.stored_failures(&entry), stored);
}

#[rstest]
#[case::a_pull_request(Listed)]
#[case::a_push(Unlisted)]
fn a_failed_list_the_cache_refuses_is_warned_about_and_the_shard_still_fails(
    #[case] event: RunEvent,
) {
    let case = RunCase::open(&[FAIL]);
    let entry = case.entry(&[]);
    let temp = case.checkout_root().with_file_name("runner-temp");
    fs::create_dir_all(temp.join(".turbo")).unwrap();
    fs::write(temp.join(".turbo/turboshard"), "a file").unwrap();
    let cancel = case.serve_cancel(Accepted);
    let capture = CaptureBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(capture.clone())
        .with_ansi(false)
        .finish();
    let ran = tracing::subscriber::with_default(subscriber, || {
        case.run_event(&entry, event)
    });
    assert_eq!(ran.expect("the shard ends"), ShardVerdict::Failed);
    let log = capture.written_text();
    assert!(log.contains("couldn't store the failed list"), "{log}");
    assert_eq!(cancel.calls(), usize::from(event == Listed));
}

#[rstest]
#[case::an_input_of_the_only_package(&[PASS], 0, EditPlace::Input, false)]
#[case::an_input_of_the_last_package(
    &[PASS, PASS, PASS], 2, EditPlace::Input, false
)]
#[case::a_file_no_task_lists(&[PASS], 0, EditPlace::Outside, true)]
#[case::a_file_no_task_lists_in_the_middle(
    &[PASS, PASS, PASS], 1, EditPlace::Outside, true
)]
fn an_edit_to_a_planned_input_fails_the_shard_and_other_files_do_not(
    #[case] packages: &[Package],
    #[case] edited: usize,
    #[case] place: EditPlace,
    #[case] passes: bool,
) {
    let case = RunCase::open(packages);
    let entry = case.entry(&[]);
    case.edit(edited, place);
    let ran = case.run_pushed(&entry);
    if passes {
        assert_eq!(ran.expect("the shard ends"), ShardVerdict::Passed);
    } else {
        let failure = ran.expect_err("the hash no longer matches");
        let task = case.tasks(&[edited]).pop_first().unwrap();
        let wanted = format!("hash mismatch for {task}");
        assert!(format!("{failure:#}").starts_with(&wanted), "{failure:#}");
    }
}

#[rstest]
#[case::nothing_needs_it_and_the_pool_lacks_it(&[PASS], false, &[])]
#[case::a_task_needs_it_and_the_pool_lacks_it(&[NEEDS_BOOM], false, &[0])]
#[case::a_task_needs_it_and_the_pool_has_it(&[NEEDS_BOOM], true, &[])]
#[case::only_the_tasks_that_need_it_fail(
    &[NEEDS_FINE, NEEDS_BOOM, PASS], false, &[1]
)]
#[case::every_task_that_needs_it_fails(
    &[NEEDS_BOOM, NEEDS_BOOM, NEEDS_FINE], false, &[0, 1]
)]
#[case::no_task_fails_when_the_pool_has_it(&[NEEDS_FINE, PASS], true, &[])]
fn a_failed_setup_fails_only_the_tasks_that_need_it_unless_the_pool_has_it(
    #[case] packages: &[Package],
    #[case] pool_has_boom: bool,
    #[case] failing: &[usize],
) {
    let case = RunCase::open(packages);
    let mut entry = case.entry(&[("boom", CapFlag::On), ("fine", CapFlag::On)]);
    if pool_has_boom {
        entry.has.insert("boom".into(), CapFlag::On);
    }
    let ran = case.run_pushed(&entry);
    let verdict = if pool_has_boom {
        ShardVerdict::Passed
    } else {
        ShardVerdict::Failed
    };
    assert_eq!(ran.expect("the shard ends"), verdict);
    let stored = case.stored_failures(&entry).unwrap_or_default();
    assert_eq!(stored, case.tasks(failing));
}

/// Breaks the checkout, or the variables of the step that runs in it.
type Break = fn(&RunCase, &mut Vec<(String, String)>);

#[rstest]
#[case::the_config_is_not_yaml(
    |case: &RunCase, _: &mut Vec<(String, String)>| {
        let config = case.checkout_root().join(".github/turboshard.yml");
        fs::write(config, "version: [").unwrap();
    }
)]
#[case::turbo_json_is_not_json(
    |case: &RunCase, _: &mut Vec<(String, String)>| {
        fs::write(case.checkout_root().join("turbo.json"), "{").unwrap();
    }
)]
#[case::the_output_file_has_no_directory(
    |case: &RunCase, variables: &mut Vec<(String, String)>| {
        let nowhere = case.checkout_root().join("nowhere/output");
        let nowhere = nowhere.display().to_string();
        variables.push((String::from("GITHUB_OUTPUT"), nowhere));
    }
)]
#[case::the_event_file_is_not_json(
    |case: &RunCase, variables: &mut Vec<(String, String)>| {
        let path = case.checkout_root().join("event.json");
        fs::write(&path, "{").unwrap();
        let path = path.display().to_string();
        variables.push((String::from("GITHUB_EVENT_PATH"), path));
    }
)]
fn a_run_that_cant_finish_fails_with_the_exit_of_what_broke(
    #[case] break_it: Break,
) {
    let case = RunCase::open(&[PASS]);
    let entry = case.entry(&[]);
    let mut variables = case.runner_variables(Unlisted);
    break_it(&case, &mut variables);
    assert!(case.run_with(&entry, variables).is_err());
}
