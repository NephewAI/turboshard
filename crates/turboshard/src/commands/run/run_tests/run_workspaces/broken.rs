//! Test code that breaks a checkout so that the run cannot finish.

use std::fs;

use bolero_generator::TypeGenerator;

use super::hosted::{GitHubRun, StepVariables};
use super::{CaseError, RunEvent, RunScenarios, TaskNeed, WorkspaceClone};
use crate::commands::commands_tests::command_cases::mock::MockCase;

/// A way in which the run cannot finish.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum BrokenFile {
    /// The config is not valid YAML.
    Config,
    /// The `turbo.json` file is not valid JSON.
    TurboJson,
    /// The runner's output file is in a directory that does not exist.
    Output,
    /// The event file is not valid JSON.
    RunEvent,
}

impl BrokenFile {
    /// Breaks the checkout and gives the variables that the run needs for it.
    fn break_checkout(
        self,
        checkout: &WorkspaceClone,
        case: MockCase,
    ) -> Result<StepVariables, CaseError> {
        let root = checkout.clone_root();
        let mut vars =
            GitHubRun(case).runner_variables(checkout, RunEvent::Unlisted);
        match self {
            Self::Config => {
                fs::write(root.join(".github/turboshard.yml"), "version: [")?;
            }
            Self::TurboJson => fs::write(root.join("turbo.json"), "{")?,
            Self::Output => {
                let nowhere = root.join("nowhere/output");
                let nowhere = nowhere.display().to_string();
                vars.push((String::from("GITHUB_OUTPUT"), nowhere));
            }
            Self::RunEvent => {
                let path = root.join("event.json");
                fs::write(&path, "{")?;
                let path = path.display().to_string();
                vars.push((String::from("GITHUB_EVENT_PATH"), path));
            }
        }
        Ok(vars)
    }
}

impl RunScenarios<'_> {
    /// Runs with `broken` in the way, and the run fails.
    pub(crate) fn run_with_broken_file(
        &self,
        broken: BrokenFile,
    ) -> Result<(), CaseError> {
        let repo = self
            .0
            .with_passing_scripts()
            .with_needs(|_| TaskNeed::Nothing);
        let case = MockCase::open_mock_case();
        let written = repo.write_workspace(case)?;
        let entry = written.shard_entry(&[])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        let more = broken.break_checkout(&checkout, case)?;
        let failure = checkout.run_entry_with(&written, &entry, more)?.err();
        assert!(failure.is_some());
        Ok(())
    }
}
