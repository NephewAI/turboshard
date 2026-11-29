//! A clone of a workspace, where a shard runs.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;
use turboshard_plan::{MatrixEntry, TaskKey};

use super::{CaseError, Edit, Place, Written};
use crate::commands::run::Run;
use crate::commands::tests::support::mock::Block;
use crate::commands::{PlanInputs, RunInputs, Switch};
use crate::environment::{Environment, JsonInput};
use turboshard_turbo::cache::FailedRecord;

/// What the command returns.
pub(super) type Ran = eyre::Result<()>;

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
        more: Vec<(String, String)>,
    ) -> Result<Ran, CaseError> {
        let workspace = (
            String::from("GITHUB_WORKSPACE"),
            self.root().display().to_string(),
        );
        let path = (String::from("PATH"), String::from(env!("PATH")));
        let node = (String::from("TURBOSHARD_NODE"), String::from("node"));
        let action = (
            String::from("TURBOSHARD_ACTION_DIR"),
            String::from(env!("TURBOSHARD_ACTION_DIR")),
        );
        let pairs = written
            .case
            .turbo()
            .into_iter()
            .chain([workspace, path, node, action]);
        let environment = Environment::from_pairs(pairs.chain(more))?;
        let inputs = RunInputs {
            config: Some(PlanInputs::default_config()),
            force: Some(Switch::Off),
            shard: JsonInput(entry.clone()),
        };
        Ok(Block::on(Run::run_shard(&inputs, &environment))?)
    }
}
