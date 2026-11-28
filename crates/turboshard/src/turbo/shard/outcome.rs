//! What a shard run found.

use turboshard_plan::{MatrixEntry, TaskHash};

use super::error::{Abbreviated, ShardError};
use super::exit::ShardExit;
use super::parity::Parity;
use crate::turbo::cache::{FailedList, FailedRecord, RecordVersion};
use crate::turbo::summary::{FailedTask, Summary};

/// What a shard run found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How it ended.
    pub exit: ShardExit,
    /// The failed tasks, by id.
    pub failed: Vec<FailedTask>,
    /// The hash check.
    pub parity: Parity,
}

impl ShardOutcome {
    /// The outcome from turbo's exit and its summary.
    pub(super) fn new(
        entry: &MatrixEntry,
        exit: ShardExit,
        summary: &Summary,
        root: &std::path::Path,
    ) -> Self {
        let parity = Parity::check(entry, summary);
        let exit = if matches!(parity, Parity::Mismatch(_)) {
            ShardExit::HashMismatch
        } else {
            exit
        };
        Self {
            exit,
            failed: summary.failed(root),
            parity,
        }
    }

    /// The error a mismatch makes, returned after reporting failed tasks.
    #[must_use]
    pub fn mismatch(&self) -> Option<ShardError> {
        let Parity::Mismatch(mismatch) = &self.parity else {
            return None;
        };
        let short = |hash: &TaskHash| {
            Abbreviated::from(format!(
                "{}…",
                hash.to_string().chars().take(6).collect::<String>()
            ))
        };
        Some(ShardError::HashMismatch {
            task: mismatch.task.clone(),
            plan: short(&mismatch.plan),
            turbo: short(&mismatch.turbo),
        })
    }

    /// The failed list `put_failed` stores, one record per failed task.
    #[must_use]
    pub fn records(&self, entry: &MatrixEntry) -> FailedList {
        FailedList(
            self.failed
                .iter()
                .map(|task| FailedRecord {
                    version: RecordVersion(1),
                    task: task.task.clone(),
                    hash: task.hash.clone(),
                    shard: entry.name.clone(),
                    error: task.error.clone(),
                    exit: task.exit,
                })
                .collect(),
        )
    }
}
