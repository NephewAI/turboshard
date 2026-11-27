//! Turbo's run summary file, read back into failed tasks.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use crate::turbo::cache::{Cause, ErrorLine, ExitStatus};

/// The longest error line kept.
const LINE_LIMIT: usize = 200;

/// What marks a log line as the error.
const MARKERS: [&str; 4] = ["timed out", "FAIL", "Error", "error"];

/// The run summaries under `.turbo/runs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summaries(BTreeSet<PathBuf>);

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

/// How a task ran.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Execution {
    /// Its exit code, when it ran to one.
    pub exit_code: Option<ExitStatus>,
    /// Why it never ran, or was killed.
    pub error: Option<Cause>,
}

/// A summary file.
#[derive(Debug, Clone, Deserialize)]
pub struct Summary {
    /// Every task of the run.
    pub tasks: Vec<SummaryTask>,
}

/// One failed task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedTask {
    /// The task.
    pub task: TaskKey,
    /// Turbo's hash for it.
    pub hash: Option<TaskHash>,
    /// Its exit code, when it ran to one.
    pub exit: Option<ExitStatus>,
    /// The first error line of its log, else why it never ran.
    pub error: ErrorLine,
}

/// Why the summary could not be read.
#[derive(Debug, thiserror::Error)]
pub enum SummaryError {
    /// Turbo wrote no summary.
    #[error("turbo wrote no run summary under .turbo/runs")]
    Missing,
    /// The directory or file could not be read.
    #[error("couldn't read the run summary: {0}")]
    Io(Cause),
    /// The file is not a summary.
    #[error("the run summary doesn't parse: {0}")]
    Parse(Cause),
}

impl Summaries {
    /// The summaries now under `root`.
    pub fn list(root: &Path) -> Result<Self, SummaryError> {
        let directory = root.join(".turbo").join("runs");
        let Ok(entries) = std::fs::read_dir(&directory) else {
            return Ok(Self(BTreeSet::new()));
        };
        let mut found = BTreeSet::new();
        for entry in entries {
            let entry = entry.map_err(|error| {
                SummaryError::Io(Cause::from(error.to_string()))
            })?;
            found.insert(entry.path());
        }
        Ok(Self(found))
    }

    /// The newest summary that is not in `before`.
    pub fn newest_since(&self, before: &Self) -> Result<Summary, SummaryError> {
        let path = self
            .0
            .difference(&before.0)
            .last()
            .ok_or(SummaryError::Missing)?;
        let text = std::fs::read_to_string(path).map_err(|error| {
            SummaryError::Io(Cause::from(error.to_string()))
        })?;
        serde_json::from_str(&text).map_err(|error| {
            SummaryError::Parse(Cause::from(error.to_string()))
        })
    }
}

impl SummaryTask {
    /// Whether the task failed, including one that never started.
    fn failed(&self) -> bool {
        self.execution
            .as_ref()
            .is_some_and(|run| run.exit_code != Some(ExitStatus(0)))
    }

    /// The first line of the log that looks like an error, cut to 200 characters.
    fn error_line(&self, root: &Path) -> ErrorLine {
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

impl Summary {
    /// The failed tasks, by id.
    #[must_use]
    pub fn failed(&self, root: &Path) -> Vec<FailedTask> {
        let mut failed: Vec<FailedTask> = self
            .tasks
            .iter()
            .filter(|task| task.failed())
            .map(|task| FailedTask {
                task: task.task_id.clone(),
                hash: task.hash.clone(),
                exit: task.execution.as_ref().and_then(|run| run.exit_code),
                error: task.error_line(root),
            })
            .collect();
        failed.sort_by(|a, b| a.task.cmp(&b.task));
        failed
    }
}
