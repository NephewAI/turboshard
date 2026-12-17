//! The run command over workspaces on disk, with turbo and GitHub behind it.

pub(crate) mod helpers;
#[cfg(target_os = "linux")]
mod traces;

use std::collections::BTreeSet;
use std::fs;

use rstest::rstest;
use turboshard_plan::{CapFlag, MatrixEntry, PlanStore, ShardIndex, ShardList};

use self::helpers::{
    CONFIG, CancelAnswer, EditPlace, FAIL, FAIL_BEFORE_LATE, NEEDS_BOOM,
    NEEDS_FINE, NEEDS_PM, PASS, Package, RunCase, RunEvent, SLOW,
    SLOW_BEFORE_LATE,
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

/// The variables of a step of `attempt`, whose plan an earlier attempt may
/// have stored.
fn variables_of_attempt(case: &RunCase, attempt: u32) -> Vec<(String, String)> {
    let mut variables = case.runner_variables(Unlisted);
    variables.retain(|(name, _)| name != "GITHUB_RUN_ATTEMPT");
    variables.push((String::from("GITHUB_RUN_ATTEMPT"), attempt.to_string()));
    variables
}

#[rstest]
#[case::the_attempt_that_planned(1, 1)]
#[case::a_rerun_of_only_the_shard_jobs(1, 2)]
fn a_shard_runs_the_tasks_of_the_plan_that_the_cache_stored(
    #[case] planned_in: u32,
    #[case] runs_in: u32,
) {
    let case = RunCase::open(&[PASS, PASS]);
    let entry = case.entry(&[]);
    case.store_plan(std::slice::from_ref(&entry), planned_in)
        .expect("the plan is stored");
    let variables = variables_of_attempt(&case, runs_in);
    case.run_from_stored_plan(&entry, variables)
        .expect("the shard passes");
    assert!(case.has_task_run(0) && case.has_task_run(1));
}

#[test]
fn a_shard_to_run_if_the_other_run_fails_reads_the_left_list_of_the_plan() {
    let case = RunCase::open(&[PASS]);
    let entry = case.entry(&[]);
    case.store_left_plan(std::slice::from_ref(&entry), 1)
        .unwrap();
    let variables = case.runner_variables(Unlisted);
    case.run_left_from_stored_plan(&entry, variables.clone())
        .expect("the shard passes");
    assert!(case.has_task_run(0));
    let failure = case.run_from_stored_plan(&entry, variables);
    let failure = format!("{:#}", failure.unwrap_err());
    assert!(failure.contains("has no shard"), "{failure}");
}

#[rstest]
#[case::the_set_of_the_stored_entry(
    "/packages/\n/package.json",
    "/packages/\n/package.json"
)]
#[case::a_full_checkout_is_empty("", "")]
fn the_checkout_set_is_the_sparse_set_of_the_stored_entry(
    #[case] stored: &str,
    #[case] written: &str,
) {
    let case = RunCase::open(&[PASS]);
    let mut entry = case.entry(&[]);
    stored.clone_into(&mut entry.sparse);
    case.store_plan(std::slice::from_ref(&entry), 1).unwrap();
    let routed = RunCase::route_entry(&entry);
    let variables = case.runner_variables(Unlisted);
    let set = case.write_checkout_set(routed, variables);
    assert_eq!(set.unwrap(), written);
}

#[rstest]
#[case::no_plan_is_stored(
    |_: &RunCase, _: &MatrixEntry| {},
    "couldn't find the plan of run"
)]
#[case::the_plan_is_of_another_attempt(
    |case: &RunCase, entry: &MatrixEntry| {
        case.store_plan(std::slice::from_ref(entry), 2).unwrap();
    },
    "couldn't find the plan of run"
)]
#[case::the_stored_plan_is_not_a_plan(
    |case: &RunCase, _: &MatrixEntry| {
        case.store_unreadable_plan(1).unwrap();
    },
    "couldn't read the plan of run"
)]
#[case::the_plan_lacks_the_shard(
    |case: &RunCase, entry: &MatrixEntry| {
        let mut other = entry.clone();
        other.index = ShardIndex(entry.index.0.saturating_add(1));
        case.store_plan(&[other], 1).unwrap();
    },
    "has no shard"
)]
fn a_shard_whose_entry_the_cache_cannot_give_fails_and_runs_nothing(
    #[case] arrange: fn(&RunCase, &MatrixEntry),
    #[case] message: &str,
) {
    let case = RunCase::open(&[PASS]);
    let entry = case.entry(&[]);
    arrange(&case, &entry);
    let variables = case.runner_variables(Unlisted);
    let failure = case
        .run_from_stored_plan(&entry, variables.clone())
        .expect_err("no entry, no run");
    assert!(format!("{failure:#}").contains(message), "{failure:#}");
    assert!(!case.has_task_run(0));
    let routed = RunCase::route_entry(&entry);
    let set = case.write_checkout_set(routed, variables);
    assert!(format!("{:#}", set.unwrap_err()).contains(message));
}

#[test]
fn a_shard_whose_plan_the_actions_cache_holds_gets_its_set_and_runs() {
    let case = RunCase::open(&[PASS, PASS]);
    let mut entry = case.entry(&[]);
    "/packages/".clone_into(&mut entry.sparse);
    case.serve_actions_plan(std::slice::from_ref(&entry));
    let variables = case.actions_variables();
    let routed =
        RunCase::route_entry_in(&entry, ShardList::Shards, PlanStore::Actions);
    let set = case.write_checkout_set(routed, variables.clone());
    assert_eq!(set.unwrap(), "/packages/");
    case.run_from_store(&entry, PlanStore::Actions, variables)
        .expect("the shard passes");
    assert!(case.has_task_run(0) && case.has_task_run(1));
}

#[rstest]
#[case::the_first_plan_step("__run", "/a/")]
#[case::the_second_plan_step("__run_2", "/b/")]
fn a_shard_reads_the_plan_of_the_step_that_routed_it_when_a_run_has_two(
    #[case] action: &str,
    #[case] sparse: &str,
) {
    let case = RunCase::open(&[PASS]);
    let mut entry = case.entry(&[]);
    let steps = [("__run", "/a/"), ("__run_2", "/b/")];
    for (other, set) in steps {
        let mut planned = entry.clone();
        set.clone_into(&mut planned.sparse);
        let mut at = RunCase::locate_plan(1, PlanStore::Turbo);
        other.clone_into(&mut at.step.action);
        case.store_plan_at(&[planned], &at).unwrap();
    }
    sparse.clone_into(&mut entry.sparse);
    let mut at = RunCase::locate_plan(1, PlanStore::Turbo);
    action.clone_into(&mut at.step.action);
    let routed = entry.route(entry.group.clone(), ShardList::Shards, &at);
    let variables = case.runner_variables(Unlisted);
    let set = case.write_checkout_set(routed, variables);
    assert_eq!(set.unwrap(), sparse);
}

/// Arranges the Actions cache and gives the variables of the step that reads
/// from it.
type ActionsArrange = fn(&RunCase, &MatrixEntry) -> Vec<(String, String)>;

#[rstest]
#[case::no_entry_is_stored(
    |case: &RunCase, _: &MatrixEntry| {
        case.serve_actions_miss();
        case.actions_variables()
    },
    "couldn't find the plan of run"
)]
#[case::the_service_fails(
    |case: &RunCase, _: &MatrixEntry| {
        case.serve_actions_failure();
        case.actions_variables()
    },
    "couldn't read the plan of run"
)]
#[case::the_entry_is_not_a_plan(
    |case: &RunCase, _: &MatrixEntry| {
        case.serve_actions_text("not a plan");
        case.actions_variables()
    },
    "couldn't read the plan of run"
)]
#[case::the_plan_lacks_the_shard(
    |case: &RunCase, entry: &MatrixEntry| {
        let mut other = entry.clone();
        other.index = ShardIndex(entry.index.0.saturating_add(1));
        case.serve_actions_plan(&[other]);
        case.actions_variables()
    },
    "has no shard"
)]
#[case::the_step_has_no_cache_service(
    |case: &RunCase, _: &MatrixEntry| case.runner_variables(Unlisted),
    "no Actions cache credentials"
)]
fn a_shard_whose_entry_the_actions_cache_cannot_give_fails_naming_the_store(
    #[case] arrange: ActionsArrange,
    #[case] message: &str,
) {
    let case = RunCase::open(&[PASS]);
    let entry = case.entry(&[]);
    let variables = arrange(&case, &entry);
    let failure = case
        .run_from_store(&entry, PlanStore::Actions, variables)
        .expect_err("no entry, no run");
    let said = format!("{failure:#}");
    assert!(said.contains(message), "{said}");
    assert!(said.contains("the GitHub Actions cache"), "{said}");
    assert!(!case.has_task_run(0));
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

/// The config's `batch` section for the `check` task, whose tool writes a
/// Checkstyle report with one clean file per package directory.
const BATCH_CHECK: &str = r#"batch:
  check:
    script: "mkdir -p out && echo ok > out/ok.txt"
    format: checkstyle
    run: |
      echo ran >> batch-ran.txt
      echo '<checkstyle>'
      for dir in {dirs}; do echo "<file name='$dir/src/index.txt'/>"; done
      echo '</checkstyle>'
"#;

#[rstest]
#[case::the_config_batches_the_tasks(BATCH_CHECK, true)]
#[case::the_config_has_no_batch("", false)]
fn the_configs_batch_runs_ready_tasks_as_one_tool_invocation(
    #[case] batch: &str,
    #[case] batched: bool,
) {
    let config = format!("{CONFIG}{batch}");
    let case = RunCase::open_with_config(&[PASS, PASS], &config);
    let entry = case.entry(&[]);
    case.run_pushed(&entry).expect("the shard passes");
    let ran = fs::read_to_string(case.checkout_root().join("batch-ran.txt"));
    assert_eq!(ran.ok().as_deref(), batched.then_some("ran\n"));
    assert_eq!(case.has_task_run(0), !batched);
    assert_eq!(case.has_task_run(1), !batched);
}

#[rstest]
#[case::a_tagged_task_delays_it(&[SLOW_BEFORE_LATE], &[0], "after")]
#[case::another_shards_task_does_not(&[SLOW_BEFORE_LATE], &[], "before")]
fn a_setup_starts_after_the_tasks_tagged_before_it_in_its_shard(
    #[case] packages: &[Package],
    #[case] held: &[usize],
    #[case] found: &str,
) {
    let case = RunCase::open(packages);
    let entry = case.entry_holding_late(held);
    case.run_pushed(&entry).expect("the shard passes");
    let marker = case.read_late_marker();
    assert_eq!(marker.as_deref(), Some(format!("{found}\n").as_str()));
}

#[test]
fn a_cache_hit_lets_the_held_setup_start_at_once() {
    let case = RunCase::open(&[SLOW_BEFORE_LATE]);
    let entry = case.entry_holding_late(&[0]);
    case.run_pushed(&entry).expect("the first run passes");
    case.clear_outputs(0);
    let began = std::time::Instant::now();
    case.run_pushed(&entry).expect("the second run passes");
    assert!(began.elapsed() < std::time::Duration::from_secs(3));
    assert_eq!(case.read_late_marker().as_deref(), Some("after\n"));
}

#[test]
fn a_failed_tagged_task_leaves_the_held_setup_unstarted() {
    let case = RunCase::open(&[FAIL_BEFORE_LATE]);
    let entry = case.entry_holding_late(&[0]);
    assert_shard_ended(case.run_pushed(&entry), false);
    assert_eq!(case.read_late_marker(), None);
}
