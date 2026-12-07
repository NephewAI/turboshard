//! Runs a shard in a fresh clone of a written workspace.

use std::sync::Arc;

use turboshard_plan::MatrixEntry;

use super::git_clone::GitClone;
use super::no_setups::NoSetups;
use super::test_failure::TestFailure;
use super::written_workspace::WrittenWorkspace;
use crate::shard::{ShardOutcome, ShardSignals, ShardTurboRun};

impl WrittenWorkspace {
    /// Runs `entry` as a shard in a fresh clone of the workspace, with no
    /// setups.
    pub(crate) async fn run_in_clone(
        &self,
        entry: &MatrixEntry,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TestFailure> {
        let clone = GitClone::clone_repository(&self.root_dir())?;
        let run = ShardTurboRun::new(
            clone.turbo_root()?,
            entry,
            Arc::new(NoSetups),
            self.shard_options(),
        );
        Ok(Box::pin(run.execute_tasks(signals)).await?)
    }
}
