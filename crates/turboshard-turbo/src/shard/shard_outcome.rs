//! What a shard run found.

use turboshard_plan::{MatrixEntry, TaskHash};

use super::hash_parity::HashParity;
use super::shard_error::ShardError;
use super::shard_exit::ShardExit;
use crate::cache::{FailedList, FailedRecord, RecordVersion};
use crate::summary::{RunSummary, SummaryTask};

/// What a shard run found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How it ended.
    pub exit: ShardExit,
    /// The failed tasks, by id.
    pub failed: Vec<SummaryTask>,
    /// The hash check.
    pub parity: HashParity,
}

impl ShardOutcome {
    /// The outcome from turbo's exit and its summary.
    pub(super) fn new(
        entry: &MatrixEntry,
        exit: ShardExit,
        summary: &RunSummary,
    ) -> Self {
        let parity = HashParity::check_summary_hashes(entry, summary);
        let exit = if matches!(parity, HashParity::Mismatch { .. }) {
            ShardExit::HashMismatch
        } else {
            exit
        };
        Self {
            exit,
            failed: summary.failed_tasks(),
            parity,
        }
    }

    /// The error a mismatch makes, returned after reporting failed tasks.
    #[must_use]
    pub fn mismatch_error(&self) -> Option<ShardError> {
        let HashParity::Mismatch { task, plan, turbo } = &self.parity else {
            return None;
        };
        let short = |hash: &TaskHash| {
            let head: String = hash.to_string().chars().take(6).collect();
            format!("{head}…")
        };
        Some(ShardError::HashMismatch {
            task: task.clone(),
            plan: short(plan),
            turbo: short(turbo),
        })
    }

    /// The failed list `put_failed` stores, one record per failed task.
    #[must_use]
    pub fn failed_records(&self, entry: &MatrixEntry) -> FailedList {
        FailedList(
            self.failed
                .iter()
                .map(|task| FailedRecord {
                    version: RecordVersion(1),
                    task: task.task_id.clone(),
                    hash: task.hash.clone(),
                    shard: entry.name.clone(),
                    error: task.error_line(),
                    exit: task.exit_status(),
                })
                .collect(),
        )
    }
}
