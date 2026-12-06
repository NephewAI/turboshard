//! The command plans into the runner's files, as a step does.

use bolero::check;

use super::support::{CaseBudget, Failure, PlanCase, PlanSetup, PlanWorkspace};
use turboshard_setups::protocol::{EntryFile, NameComparison};

/// How many workspaces the property runs.
static LIVE: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn the_command_writes_its_outputs_to_the_runners_files_and_exits_zero() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !LIVE.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let written = case.through_the_runners_files(&PlanSetup::for_run(1))?;
        let outputs = written
            .parse::<EntryFile>()?
            .latest_values(NameComparison::IgnoreCase);
        let scripted = workspace.scripted_tasks(case.id).len().to_string();
        let tasks = outputs.get("tasks").map(ToString::to_string);
        assert_eq!(tasks, Some(scripted));
        Ok::<(), Failure>(())
    });
}
