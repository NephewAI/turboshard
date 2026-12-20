//! What a recording run traces, and why a recorder may not start.

use turboshard_plan::{RunAttempt, RunId, ShardName, TaskName};

/// # Trace Unavailable Error
///
/// Why a recorder could not start.
#[derive(Debug, thiserror::Error)]
#[error("tracing is off: {0}")]
pub struct TraceUnavailable(#[from] pub(super) std::io::Error);

/// # Trace Settings
///
/// What a recording run traces and who it says recorded the traces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceSettings {
    /// The names of the tasks to trace; empty means every task.
    pub tasks: Vec<TaskName>,
    /// The workflow run.
    pub run: RunId,
    /// The attempt of the run.
    pub attempt: RunAttempt,
    /// The shard that records.
    pub shard: ShardName,
    /// The home directory of the recording environment, whose tool state under
    /// `.local/share/vitest` is not an input; `None` when there is none.
    pub home: Option<String>,
}
