//! The run command over workspaces on disk, with turbo and GitHub behind it.

pub(crate) mod helpers;

use std::collections::BTreeSet;
use std::fs;

use rstest::rstest;
use turboshard_plan::CapFlag;

use self::helpers::{
    CONFIG, CancelAnswer, EditPlace, FAIL, NEEDS_BOOM, NEEDS_FINE, NEEDS_PM,
    PASS, Package, RunCase, RunEvent, SLOW,
};
use CancelAnswer::{Accepted, Done, Refused};
use RunEvent::{Listed, Unlisted};

/// Asserts that the shard ended passing, or failing with "the shard failed".
fn assert_shard_ended(ran: eyre::Result<()>, passes: bool) {
    match ran {
        Ok(()) => assert!(passes),
        Err(error) => {
            assert!(!passes, "{error:#}");
            assert_eq!(error.to_string(), "the shard failed");
        }
    }
}

#[rstest]
#[case::all_pass(&[PASS, PASS], &[], Unlisted, Accepted)]
#[case::a_pull_request_that_passes(&[PASS], &[], Listed, Accepted)]
#[case::one_fails(&[PASS, FAIL, PASS], &[1], Unlisted, Accepted)]
#[case::two_of_three_fail(&[FAIL, PASS, FAIL], &[0, 2], Unlisted, Accepted)]
#[case::a_pull_request_is_cancelled(&[FAIL], &[0], Listed, Accepted)]
#[case::github_refuses_the_cancel(&[FAIL], &[0], Listed, Refused)]
#[case::the_run_is_already_done(&[FAIL], &[0], Listed, Done)]
fn a_failing_shard_exits_1_and_cancels_a_listed_event(
    #[case] packages: &[Package],
    #[case] failing: &[usize],
    #[case] event: RunEvent,
    #[case] answer: CancelAnswer,
) {
    let case = RunCase::open(packages);
    let entry = case.entry(&[]);
    let cancel = case.serve_cancel(answer);
    let ran = case.run_event(&entry, event);
    assert_shard_ended(ran, failing.is_empty());
    let listed = event == Listed && !failing.is_empty();
    assert_eq!(cancel.calls(), usize::from(listed));
}

#[rstest]
#[case::a_listed_event_stops_at_the_first_failure(Listed, false)]
#[case::an_unlisted_event_runs_every_task(Unlisted, true)]
fn the_first_failed_task_cancels_a_listed_run_and_starts_no_more_tasks(
    #[case] event: RunEvent,
    #[case] siblings_run: bool,
) {
    let case = RunCase::open(&[FAIL, SLOW, PASS]);
    let entry = case.entry(&[]);
    let cancel = case.serve_cancel(Accepted);
    let ran = case.run_event(&entry, event);
    assert_shard_ended(ran, false);
    assert_eq!(cancel.calls(), usize::from(event == Listed));
    assert_eq!(case.has_task_run(1), siblings_run);
    assert_eq!(case.has_task_run(2), siblings_run);
}

#[test]
fn a_failed_setup_cancels_a_listed_run_at_the_end_of_the_shard() {
    let case = RunCase::open(&[NEEDS_BOOM]);
    let entry = case.entry(&[("boom", CapFlag::On)]);
    let cancel = case.serve_cancel(Accepted);
    assert_shard_ended(case.run_event(&entry, Listed), false);
    assert_eq!(cancel.calls(), 1);
}

#[rstest]
#[case::an_input_of_the_only_package(&[PASS], 0, EditPlace::Input, false)]
#[case::a_file_no_task_lists(&[PASS], 0, EditPlace::Outside, true)]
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
        ran.expect("the shard passes");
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
    assert_shard_ended(ran, pool_has_boom);
    let stored = case.reported_failures();
    assert_eq!(stored, case.tasks(failing));
}

#[rstest]
#[case::before_tasks_lists_it("before-tasks: [pm]\n", Some("run check"), None)]
#[case::only_the_task_waits_for_it(
    "",
    None,
    Some("Unable to find package manager binary")
)]
fn turbo_finds_the_package_manager_only_when_a_before_tasks_setup_provides_it(
    #[case] before_tasks: &str,
    #[case] calls: Option<&str>,
    #[case] error: Option<&str>,
) {
    let config = format!("{CONFIG}{before_tasks}");
    let case = RunCase::open_with_config(&[NEEDS_PM], &config);
    let entry = case.entry(&[("pm", CapFlag::On)]);
    let ran = case.run_without_package_manager(&entry);
    let failed = ran.err().map(|error| format!("{error:#}"));
    let said = |text: &str| failed.as_deref().is_some_and(|f| f.contains(text));
    assert_eq!(failed.is_some(), error.is_some(), "{failed:?}");
    assert!(error.is_none_or(said), "{failed:?}");
    let called = case.read_package_manager_calls();
    assert_eq!(called.as_deref().map(str::trim), calls);
}

#[test]
fn a_failed_before_tasks_setup_stops_turbo_before_any_task_and_fails_the_shard()
{
    let config = format!("{CONFIG}before-tasks: [boom]\n");
    let case = RunCase::open_with_config(&[PASS], &config);
    let entry = case.entry(&[("boom", CapFlag::On)]);
    let ran = case.run_pushed(&entry);
    assert_shard_ended(ran, false);
    assert!(!case.has_task_run(0));
    assert_eq!(case.reported_failures(), BTreeSet::new());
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
