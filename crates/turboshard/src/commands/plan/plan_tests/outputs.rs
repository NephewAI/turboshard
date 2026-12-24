//! The outputs of a plan: action outputs, `plan.json` and the runner files.

use crate::commands::StoredPlan;
use rstest::rstest;
use std::time::Duration;
use turboshard_plan::{RoutedShard, RunAttempt};

use super::helpers::plan_workspaces::{
    CHAIN, FREE, Fleet, PlanCase, PlanSetup, PlanWorkspace, Reply, SINGLE,
    Token::Run,
};

#[rstest]
#[case::single("single", SINGLE)]
#[case::chain("chain", CHAIN)]
fn the_outputs_and_summary_follow_the_planned_tasks_and_groups(
    #[case] name: &str,
    #[case] workspace: PlanWorkspace,
) {
    let outcome = PlanCase::open(&workspace).plan(&PlanSetup::for_run(1));
    assert_eq!(outcome.planned_ids(), outcome.matrix_ids("matrices"));
    assert!(!outcome.outputs.contains_key("left"));
    insta::assert_snapshot!(name, outcome.render());
}

#[test]
fn the_plan_is_stored_first_and_every_routed_shard_finds_its_entry() {
    let outcome = PlanCase::open(&CHAIN).plan(&PlanSetup::for_run(1));
    let at = |start: &str| outcome.phases.find(start).unwrap();
    assert!(at("stored the plan") < at("wrote the outputs"));
    let stored: StoredPlan =
        serde_json::from_value(outcome.file.clone()).unwrap();
    let routed: Vec<RoutedShard> = outcome
        .matrices("matrices")
        .into_values()
        .flatten()
        .collect();
    assert_eq!(routed.len(), stored.shards.len());
    for shard in &routed {
        let entry = stored.find_entry(shard).expect("an entry");
        assert_eq!(entry.name, shard.name);
        assert_eq!(shard.plan.attempt, RunAttempt(1));
    }
    assert!(outcome.output("matrices").len() < 2048);
}

#[test]
fn the_same_inputs_give_the_same_plan() {
    let case = PlanCase::open(&CHAIN);
    let first = case.plan(&PlanSetup::for_run(1));
    let again = case.plan(&PlanSetup::for_run(1));
    assert_eq!(first.file, again.file);
    assert_eq!(first.outputs, again.outputs);
    assert_eq!(first.summary, again.summary);
}

#[test]
fn plan_json_holds_the_plan_and_nothing_of_the_run() {
    let setup = PlanSetup::for_run(7)
        .with_input("vars", "spot=on")
        .with_input("max", "9")
        .with_input("explain", "nothing#here");
    let outcome = PlanCase::open(&SINGLE).plan(&setup);
    let file = outcome.file.as_object().expect("an object");
    let keys: Vec<_> = file.keys().map(String::as_str).collect();
    let expected = [
        "pools",
        "groups",
        "tasks",
        "skipped",
        "traced",
        "hashes",
        "units",
        "shards",
        "left",
        "deferred",
        "notes",
        "explanations",
    ];
    assert_eq!(keys, expected);
    assert!(outcome.log.contains("explain nothing#here"));
}

#[test]
fn the_log_lists_every_planned_task_in_a_group() {
    let outcome = PlanCase::open(&SINGLE).plan(&PlanSetup::for_run(8));
    let group = outcome.log.split_once("::group::").expect("a group").1;
    let list = group.split_once("\n::endgroup::").expect("its end").0;
    insta::assert_snapshot!(list, @r"
    2 planned tasks
       10 s  c0-p0#build
       10 s  c0-p0#test
    ");
}

#[test]
fn each_phase_of_a_plan_logs_how_long_it_took() {
    let case = PlanCase::open(&SINGLE);
    case.plan(&PlanSetup::for_run(4001));
    case.serve_run(4001);
    case.serve_recent(&[4001]);
    let fleets = [Fleet::repository(Run, 0)];
    let setup = case
        .serve_fleets(&Reply::Runners(&[FREE]), &fleets)
        .with_input("defer-to", "4001");
    let phases = case.plan(&setup).phases;
    for start in [
        "hashed ",
        "probed ",
        "read the queued jobs",
        "looked for the recent plan",
        "read the plan to defer to",
        "checked the remote cache",
        "planned the shards",
        "wrote the outputs",
        "stored the plan",
    ] {
        let line = phases.lines().find(|line| line.contains(start));
        let line = line.unwrap_or_else(|| panic!("no `{start}` in {phases}"));
        let timed = line.split(" (").next().unwrap_or(line);
        assert!(timed.trim_end().ends_with(" s"), "{line}");
    }
}

#[test]
fn the_cache_is_asked_while_a_slow_github_lookup_is_still_held() {
    let case = PlanCase::open(&SINGLE);
    case.plan(&PlanSetup::for_run(4001));
    case.serve_recent_after(&[4001], Duration::from_millis(2500));
    let phases = case.plan(&PlanSetup::for_run(4002)).phases;
    let at = |start: &str| phases.find(start).unwrap();
    assert!(at("checked the remote cache") < at("looked for the recent plan"));
}
