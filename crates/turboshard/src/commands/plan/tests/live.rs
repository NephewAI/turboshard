//! The command plans into the runner's files, as a step does.

use bolero::check;

use super::support::{Case, CaseBudget, Failure, Setup, Workspace};
use turboshard_setups::protocol::{EntryFile, NameComparison};

/// How many workspaces the property runs.
static LIVE: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn the_command_writes_its_outputs_to_the_runners_files_and_exits_zero() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !LIVE.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let written = case.through_the_runners_files(&Setup::run(1))?;
        let outputs = written
            .parse::<EntryFile>()?
            .latest_values(NameComparison::IgnoreCase);
        let scripted = workspace.scripted(case.id).len().to_string();
        let tasks = outputs.get("tasks").map(ToString::to_string);
        assert_eq!(tasks, Some(scripted));
        Ok::<(), Failure>(())
    });
}
