//! A clone of a workspace, where a shard runs.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;
use turboshard_plan::MatrixEntry;

use super::hosted::Hosting;
use super::{CaseError, Edit, Event, Place, Written};
use crate::commands::run::Run;
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::commands::{PlanInputs, RunInputs, Switch};
use crate::environment::{JsonInput, ProcessEnvironment};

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

    /// Runs `entry` here as a GitHub step of the case's run, unlisted.
    pub(crate) fn run(
        &self,
        written: &Written,
        entry: &MatrixEntry,
    ) -> Result<Ran, CaseError> {
        let more = Hosting(written.case).variables(self, Event::Unlisted);
        self.run_with(written, entry, more)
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
            .turbo_team_values()
            .into_iter()
            .chain([workspace, path, node, action]);
        let environment = ProcessEnvironment::from_pairs(pairs.chain(more))?;
        let inputs = RunInputs {
            config: Some(PlanInputs::default_config()),
            force: Some(Switch::Off),
            shard: JsonInput(entry.clone()),
        };
        Ok(RuntimeBlock::run_case(Run::run_shard(
            &inputs,
            &environment,
        ))?)
    }
}
