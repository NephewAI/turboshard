//! The command plans into the runner's files, as a step does.

use bolero::check;

use super::support::{Budget, Case, Failure, Setup, Workspace};
use crate::actions::protocol::{EntryFile, EntryName, Keys};

/// How many workspaces the property runs.
static LIVE: Budget = Budget::of(2);

#[test]
fn the_command_writes_its_outputs_to_the_runners_files_and_exits_zero() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !LIVE.spend() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let written = case.through_the_runners_files(&Setup::run(1))?;
        let outputs = written.parse::<EntryFile>()?.latest(Keys::IgnoreCase);
        let scripted = workspace.scripted(case.id).len().to_string();
        let tasks = outputs
            .get(&EntryName::from("tasks"))
            .map(ToString::to_string);
        assert_eq!(tasks, Some(scripted));
        Ok::<(), Failure>(())
    });
}
