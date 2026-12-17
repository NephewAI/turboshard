//! Redoes the plan's shared walk for one task, in a clean checkout of the
//! commit.

use std::collections::BTreeMap;
use std::path::Path;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::builder::RunBuilder;
use turborepo_run_opts::{ExecutionSelector, RunSelector};
use turborepo_signals::SignalHandler;
use turborepo_task_id::TaskId;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::DryRunMode;
use turboshard_plan::TaskKey;

use super::InputPath;
use crate::TurboError;
use crate::graph::GraphWalk;
use crate::settings::{RunSetup, TurboSettings};

/// The repository that a shard redoes the plan's walk for.
pub(super) struct SharedWalk<'a> {
    /// The shard's checkout, which may differ from the commit on disk.
    root: &'a AbsoluteSystemPathBuf,
    /// The `TURBO_*` values that turbo's config resolves from.
    settings: &'a TurboSettings,
}

impl<'a> SharedWalk<'a> {
    /// Creates a walk for the checkout at `root`.
    pub(super) const fn new(
        root: &'a AbsoluteSystemPathBuf,
        settings: &'a TurboSettings,
    ) -> Self {
        Self { root, settings }
    }

    /// Hashes the input files of `task` the way the plan job did, which ran
    /// the shared walk in a clean checkout of the commit. This checks out the
    /// shard's `HEAD` commit into a temporary directory, so files that the
    /// shard's disk has or lacks do not count. The map is path to file hash,
    /// and it is empty when the task has no input files.
    pub(super) async fn read_task_inputs(
        &self,
        task: &TaskKey,
    ) -> Result<BTreeMap<InputPath, String>, TurboError> {
        let directory = check_out_head(self.root.as_std_path())
            .await
            .map_err(|error| TurboError::CleanCheckout(error.to_string()))?;
        let checkout = directory.path().join(CHECKOUT_DIRECTORY);
        let selector = ExecutionSelector {
            tasks: vec![task.to_string()],
            ..ExecutionSelector::default()
        };
        let root = AbsoluteSystemPathBuf::try_from(checkout.as_path())?;
        let setup = RunSetup::new(root, self.settings.clone(), selector);
        let dry = RunSelector {
            dry_run: Some(DryRunMode::Json),
            ..RunSelector::default()
        };
        let builder = RunBuilder::new(setup.builder_input_for(&dry)?, None)?;
        let builder = GraphWalk::Shared.apply_to_builder(builder);
        let signals = SignalHandler::new(futures::stream::pending());
        let building = builder.build(&signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        let inputs = run.task_input_hashes(&TaskId::from(task)).await?;
        let inputs = inputs.into_iter().flatten();
        Ok(inputs.map(|(path, hash)| (InputPath(path), hash)).collect())
    }
}

/// The directory inside the temporary one that holds the checkout.
const CHECKOUT_DIRECTORY: &str = "checkout";

/// Checks the `HEAD` commit of the repository at `from` out into a new
/// temporary directory, sharing the repository's objects and leaving the
/// repository untouched. The checkout is in [`CHECKOUT_DIRECTORY`].
async fn check_out_head(from: &Path) -> std::io::Result<tempfile::TempDir> {
    let directory = tempfile::tempdir()?;
    let status = tokio::process::Command::new("git")
        .args(["clone", "--quiet", "--shared", "--no-tags"])
        .arg(from)
        .arg(directory.path().join(CHECKOUT_DIRECTORY))
        .status()
        .await?;
    status.success().then_some(directory).ok_or_else(|| {
        std::io::Error::other(format!(
            "git clone of {} exited with {status}",
            from.display()
        ))
    })
}
