//! A clone of a workspace, where a shard runs.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use tempfile::TempDir;
use turboshard_plan::{MatrixEntry, TaskKey};

use super::{CaseError, Edit, Place, Written};
use crate::commands::run::Run;
use crate::commands::{ConfigPath, RunInputs, Switch};
use crate::environment::{Environment, JsonInput, VarName, VarValue};
use crate::exit::Failure;
use crate::turbo::cache::FailedRecord;

/// What the command returns.
pub(super) type Ran = Result<ExitCode, Failure>;

/// A clone of a workspace in a temp dir.
pub(crate) struct Checkout {
    /// The temp directory.
    dir: TempDir,
}

impl Checkout {
    /// A clone of the committed workspace.
    pub(crate) fn of(written: &Written) -> Result<Self, CaseError> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(written.dir.path())
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(CaseError::Command("git clone".to_owned()));
        }
        Ok(Self { dir })
    }

    /// The checkout.
    pub(crate) fn root(&self) -> PathBuf {
        self.dir.path().join("clone")
    }

    /// The tasks `failed.ndjson` lists, one per record.
    pub(crate) fn failed(&self) -> Result<Vec<TaskKey>, CaseError> {
        let path = self.root().join(".turboshard/failed.ndjson");
        let text = fs::read_to_string(path)?;
        let records: Result<Vec<FailedRecord>, _> =
            text.lines().map(serde_json::from_str).collect();
        Ok(records?.into_iter().map(|record| record.task).collect())
    }

    /// Applies an edit under the checkout, without committing it.
    pub(crate) fn edit(
        &self,
        edit: Edit,
        count: usize,
    ) -> Result<(), CaseError> {
        let at = edit.package(count);
        let package = self.root().join("packages").join(format!("p{at}"));
        let file = match edit.place {
            Place::Input => package.join("src/index.txt"),
            Place::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file)?;
        text.push_str("edited\n");
        Ok(fs::write(file, text)?)
    }

    /// Runs `entry` here through the command, with the workspace's cache.
    pub(crate) fn run(
        &self,
        written: &Written,
        entry: &MatrixEntry,
    ) -> Result<Ran, CaseError> {
        self.run_with(written, entry, Vec::new())
    }

    /// Runs `entry` here, with `more` variables over the cache's.
    pub(crate) fn run_with(
        &self,
        written: &Written,
        entry: &MatrixEntry,
        more: Vec<(VarName, VarValue)>,
    ) -> Result<Ran, CaseError> {
        let workspace = (
            VarName::from("GITHUB_WORKSPACE"),
            VarValue::from(self.root().display().to_string()),
        );
        let path = (VarName::from("PATH"), VarValue::from(env!("PATH")));
        let node = (VarName::from("TURBOSHARD_NODE"), VarValue::from("node"));
        let action = (
            VarName::from("TURBOSHARD_ACTION_DIR"),
            VarValue::from(env!("TURBOSHARD_ACTION_DIR")),
        );
        let pairs = written
            .case
            .turbo()
            .into_iter()
            .chain([workspace, path, node, action]);
        let environment = Environment::from_pairs(pairs.chain(more))?;
        let inputs = RunInputs {
            config: Some(ConfigPath::standard()),
            force: Some(Switch::Off),
            shard: JsonInput(entry.clone()),
        };
        Ok(Run::run(&inputs, &environment))
    }
}
