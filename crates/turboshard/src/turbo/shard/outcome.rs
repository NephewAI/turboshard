//! What a shard run found.

use turboshard_plan::{MatrixEntry, TaskHash};

use super::error::{Abbreviated, ShardError};
use super::exit::ShardExit;
use super::parity::Parity;
use crate::turbo::cache::{FailedList, FailedRecord, RecordVersion};
use crate::turbo::summary::{Summary, SummaryTask};

/// What a shard run found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardOutcome {
    /// How it ended.
    pub exit: ShardExit,
    /// The failed tasks, by id.
    pub failed: Vec<SummaryTask>,
    /// The hash check.
    pub parity: Parity,
}

impl ShardOutcome {
    /// The outcome from turbo's exit and its summary.
    pub(super) fn new(
        entry: &MatrixEntry,
        exit: ShardExit,
        summary: &Summary,
    ) -> Self {
        let parity = Parity::check(entry, summary);
        let exit = if matches!(parity, Parity::Mismatch { .. }) {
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
    pub fn mismatch(&self) -> Option<ShardError> {
        let Parity::Mismatch { task, plan, turbo } = &self.parity else {
            return None;
        };
        let short = |hash: &TaskHash| {
            Abbreviated::from(format!(
                "{}…",
                hash.to_string().chars().take(6).collect::<String>()
            ))
        };
        Some(ShardError::HashMismatch {
            task: task.clone(),
            plan: short(plan),
            turbo: short(turbo),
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
