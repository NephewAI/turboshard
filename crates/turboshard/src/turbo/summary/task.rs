//! One task of the summary file.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use super::execution::Execution;
use crate::turbo::cache::{ErrorLine, ExitStatus};

/// The longest error line kept.
const LINE_LIMIT: usize = 200;

/// What marks a log line as the error.
const MARKERS: [&str; 4] = ["timed out", "FAIL", "Error", "error"];

/// One task of the summary file.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryTask {
    /// The task id.
    pub task_id: TaskKey,
    /// Turbo's hash for it.
    pub hash: Option<TaskHash>,
    /// Its log, relative to the repository.
    pub log_file: Option<PathBuf>,
    /// How it ran.
    pub execution: Option<Execution>,
}

impl SummaryTask {
    /// Whether the task failed, including one that never started.
    pub(super) fn failed(&self) -> bool {
        self.execution
            .as_ref()
            .is_some_and(|run| run.exit_code != Some(ExitStatus(0)))
    }

    /// The first log line that looks like an error, cut to 200 characters.
    pub(super) fn error_line(&self, root: &Path) -> ErrorLine {
        let from_log = self.log_file.as_ref().and_then(|log| {
            let text = std::fs::read_to_string(root.join(log)).ok()?;
            let line = text.lines().find(|line| {
                MARKERS.iter().any(|marker| line.contains(marker))
            })?;
            Some(line.trim().chars().take(LINE_LIMIT).collect::<String>())
        });
        let reason = || {
            let why = self.execution.as_ref()?.error.as_ref()?;
            Some(why.as_ref().chars().take(LINE_LIMIT).collect::<String>())
        };
        ErrorLine::from(from_log.or_else(reason).unwrap_or_default())
    }
}
