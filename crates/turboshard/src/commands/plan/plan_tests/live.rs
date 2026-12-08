//! Tests that the plan command writes into the runner's files as a workflow
//! step does.

use bolero::check;

use super::helpers::plan_workspaces::{
    Failure, PlanCase, PlanSetup, PlanWorkspace,
};
use turboshard_setups::protocol::{EntryFile, NameComparison};

#[test]
fn the_command_writes_its_outputs_to_the_runners_files_and_exits_zero() {
    check!()
        .with_type::<PlanWorkspace>()
        .with_iterations(3)
        .for_each(|workspace| {
            let case = PlanCase::open_case(workspace)?;
            let written =
                case.through_the_runners_files(&PlanSetup::for_run(1))?;
            let outputs = written
                .parse::<EntryFile>()?
                .latest_values(NameComparison::IgnoreCase);
            let scripted = workspace.scripted_tasks(case.id).len().to_string();
            let tasks = outputs.get("tasks").map(ToString::to_string);
            assert_eq!(tasks, Some(scripted));
            Ok::<(), Failure>(())
        });
}
