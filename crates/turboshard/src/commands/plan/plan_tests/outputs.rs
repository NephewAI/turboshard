//! The outputs of a plan: action outputs, `plan.json` and the runner files.

use rstest::rstest;
use turboshard_setups::protocol::{EntryFile, NameComparison};

use super::helpers::plan_workspaces::{
    CHAIN, PlanCase, PlanSetup, PlanWorkspace, SINGLE,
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

#[rstest]
#[case::single(SINGLE, "2")]
#[case::chain(CHAIN, "5")]
fn the_command_writes_its_outputs_to_the_runners_files_and_exits_zero(
    #[case] workspace: PlanWorkspace,
    #[case] tasks: &str,
) {
    let case = PlanCase::open(&workspace);
    let written = case.plan_through_runner_files(&PlanSetup::for_run(1));
    let outputs = written
        .parse::<EntryFile>()
        .expect("parse the outputs")
        .latest_values(NameComparison::IgnoreCase);
    assert_eq!(outputs.get("tasks").map(String::as_str), Some(tasks));
}
