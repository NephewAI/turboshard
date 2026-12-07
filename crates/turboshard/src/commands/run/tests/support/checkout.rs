//! A clone of a workspace, where a shard runs.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use turboshard_plan::{CacheForce, MatrixEntry};

use super::hosted::GitHubRun;
use super::{CaseError, EditPlace, FileEdit, RunEvent, WrittenWorkspace};
use crate::commands::run::SHARD_FAILED;
use crate::commands::tests::support::git::clone_repository;
use crate::commands::tests::support::mock::run_case_on_runtime;
use crate::commands::{ChosenCommand, PlanInputs, RunInputs};
use crate::environment::{JsonInput, ProcessEnvironment};

/// What the command returns.
pub(super) type RunOutcome = eyre::Result<()>;

/// A clone of a workspace in a temp dir.
pub(crate) struct WorkspaceClone {
    /// The temp directory.
    dir: TempDir,
}

impl WorkspaceClone {
    /// A clone of the committed workspace.
    pub(crate) fn from_written(
        written: &WrittenWorkspace,
    ) -> Result<Self, CaseError> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        clone_repository(written.dir.path(), &target)?;
        Ok(Self { dir })
    }

    /// The checkout.
    pub(crate) fn clone_root(&self) -> PathBuf {
        self.dir.path().join("clone")
    }

    /// Applies an edit under the checkout, without committing it.
    pub(crate) fn apply_edit(
        &self,
        edit: FileEdit,
        count: usize,
    ) -> Result<(), CaseError> {
        let at = edit.pick_package(count);
        let package = self.clone_root().join("packages").join(format!("p{at}"));
        let file = match edit.place {
            EditPlace::Input => package.join("src/index.txt"),
            EditPlace::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file)?;
        text.push_str("edited\n");
        Ok(fs::write(file, text)?)
    }

    /// Runs `entry` here as a GitHub step of the case's run, unlisted.
    pub(crate) fn run_entry(
        &self,
        written: &WrittenWorkspace,
        entry: &MatrixEntry,
    ) -> Result<RunOutcome, CaseError> {
        let more =
            GitHubRun(written.case).runner_variables(self, RunEvent::Unlisted);
        self.run_entry_with(written, entry, more)
    }

    /// Runs `entry` here, with `more` variables over the cache's.
    pub(crate) fn run_entry_with(
        &self,
        written: &WrittenWorkspace,
        entry: &MatrixEntry,
        more: Vec<(String, String)>,
    ) -> Result<RunOutcome, CaseError> {
        let workspace = (
            String::from("GITHUB_WORKSPACE"),
            self.clone_root().display().to_string(),
        );
        let path = (String::from("PATH"), String::from(env!("PATH")));
        let node = (String::from("TURBOSHARD_NODE"), String::from("node"));
        let action = (
            String::from("TURBOSHARD_ACTION_DIR"),
            String::from(env!("TURBOSHARD_ACTION_DIR")),
        );
        let pairs = written
            .case
            .turbo_team_values()
            .into_iter()
            .chain([workspace, path, node, action]);
        let environment = ProcessEnvironment::from_pairs(pairs.chain(more))?;
        let inputs = RunInputs {
            config: Some(PlanInputs::default_config()),
            force: Some(CacheForce::Off),
            shard: JsonInput(entry.clone()),
        };
        Ok(run_case_on_runtime(
            ChosenCommand::Run(Box::new(inputs)).run_command(&environment),
        )?)
    }
}

/// Whether the shard passed; any error but a failed shard is the case's.
pub(crate) fn has_shard_passed(ran: RunOutcome) -> Result<bool, CaseError> {
    let failed = SHARD_FAILED;
    ran.map(|()| true).or_else(|report| {
        (report.to_string() == failed)
            .then_some(false)
            .ok_or_else(|| CaseError::msg(format!("{report:?}")))
    })
}
