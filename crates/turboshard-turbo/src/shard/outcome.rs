//! What a shard run found.

use turboshard_plan::{MatrixEntry, TaskHash};

use super::hash_mismatch::HashMismatch;
use crate::TurboError;
use crate::cache::FailedRecord;
use crate::shard::{RunSummary, SummaryTask};

/// What a shard run found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How it ended.
    pub exit: ShardExit,
    /// The failed tasks, by id.
    pub failed: Vec<SummaryTask>,
    /// The first hash that is not the plan's.
    pub mismatch: Option<HashMismatch>,
}

impl ShardOutcome {
    /// The outcome from turbo's exit and its summary.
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

    /// The error a mismatch makes, returned after reporting failed tasks.
    #[must_use]
    pub fn mismatch_error(&self) -> Option<TurboError> {
        let HashMismatch { task, plan, turbo } = self.mismatch.as_ref()?;
        let short = |hash: &TaskHash| {
            let head: String = hash.to_string().chars().take(6).collect();
            format!("{head}…")
        };
        Some(TurboError::HashMismatch {
            task: task.clone(),
            plan: short(plan),
            turbo: short(turbo),
        })
    }

    /// The failed list `put_failed` stores, one record per failed task.
    #[must_use]
    pub fn failed_records(&self) -> Vec<FailedRecord> {
        self.failed
            .iter()
            .map(|task| FailedRecord {
                task: task.task_id.clone(),
                error: task.error_line(),
            })
            .collect()
    }
}

/// How the shard ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShardExit {
    /// Every task passed, or was a cache hit.
    Passed,
    /// A task or a setup failed.
    TaskFailed,
    /// A signal stopped the run.
    Interrupted,
    /// The plan's hashes are not turbo's.
    HashMismatch,
}
