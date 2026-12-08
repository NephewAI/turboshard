//! The plan command writes into the runner's files as a workflow step does.

use rstest::rstest;
use turboshard_setups::protocol::{EntryFile, NameComparison};

use super::helpers::plan_workspaces::{
    CHAIN, PlanCase, PlanSetup, PlanWorkspace, SINGLE,
};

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
