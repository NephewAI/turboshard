//! The result of a shard run: how it ended, which tasks failed and whether a
//! hash mismatched.

use futures::future::OptionFuture;
use turborepo_run::Run;
use turborepo_signals::{ShutdownReason, SignalHandler};
use turboshard_plan::{MatrixEntry, TaskHash};

use super::hash_mismatch::{CauseReport, HashMismatch};
use super::shared_walk::SharedWalk;
use crate::TurboError;
use crate::shard::{RunSummary, SummaryTask};

/// # Shard Run Outcome
///
/// What a shard run found: how it ended, which tasks failed and the first plan
/// hash mismatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How the shard ended.
    pub exit: ShardExit,
    /// The failed tasks, ordered by task id.
    pub failed: Vec<SummaryTask>,
    /// The first hash that differs from the plan's, or `None` when all match.
    pub mismatch: Option<HashMismatch>,
}

impl ShardOutcome {
    /// Builds the outcome from turbo's exit and its summary; a hash mismatch
    /// overrides the exit.
    pub(super) fn new(
        entry: &MatrixEntry,
        exit: ShardExit,
        summary: &RunSummary,
    ) -> Self {
        let mismatch = HashMismatch::find_in_summary(entry, summary);
        let exit = if mismatch.is_some() {
            ShardExit::HashMismatch
        } else {
            exit
        };
        Self {
            exit,
            failed: summary.failed_tasks(),
            mismatch,
        }
    }

    /// Builds the outcome of a shard whose turbo run never started, because a
    /// setup that turbo waits for failed.
    pub(super) const fn from_unstarted_run() -> Self {
        Self {
            exit: ShardExit::TaskFailed,
            failed: Vec::new(),
            mismatch: None,
        }
    }

    /// # Mismatch Error
    ///
    /// Returns the error that a hash mismatch makes, or `None` when there was
    /// none. The caller returns it after reporting the failed tasks.
    #[must_use]
    pub fn mismatch_error(&self) -> Option<TurboError> {
        let HashMismatch {
            task,
            plan,
            turbo,
            causes,
        } = self.mismatch.as_ref()?;
        let short = |hash: &TaskHash| {
            let head: String = hash.to_string().chars().take(6).collect();
            format!("{head}…")
        };
        Some(TurboError::HashMismatch {
            task: task.clone(),
            plan: short(plan),
            turbo: short(turbo),
            causes: CauseReport(causes).to_string(),
        })
    }

    /// Adds the input files that differ from the plan's shared walk to the
    /// mismatch, when there is one.
    pub(super) async fn with_input_changes(
        self,
        walk: &SharedWalk<'_>,
        summary: &RunSummary,
    ) -> Self {
        let explained = self
            .mismatch
            .map(|mismatch| mismatch.with_input_changes(walk, summary));
        Self {
            mismatch: OptionFuture::from(explained).await,
            ..self
        }
    }
}

/// # Shard Exit Status
///
/// How the shard ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShardExit {
    /// Every task passed or was a cache hit.
    Passed,
    /// A task or a setup failed.
    TaskFailed,
    /// A signal stopped the run.
    Interrupted,
    /// The plan's hashes differ from the ones turbo computed.
    HashMismatch,
}

impl ShardExit {
    /// Runs turbo to completion, then reads whether a signal stopped it.
    pub(super) async fn run_to_exit(
        run: &Run,
        signals: &SignalHandler,
    ) -> Result<Self, TurboError> {
        let code = run.run(None, false).await?;
        signals.close().await;
        let signalled =
            signals.shutdown_reason() == Some(ShutdownReason::Signal);
        Ok(match (code, signalled) {
            (_, true) => Self::Interrupted,
            (0, false) => Self::Passed,
            _ => Self::TaskFailed,
        })
    }
}
