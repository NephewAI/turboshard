//! What a recording run traces, and why a recorder may not start.

use std::path::PathBuf;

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
    /// The shared library that each traced process preloads, which the action
    /// ships next to the binary; `None` on a platform without one, where no
    /// task is traced.
    pub shim: Option<PathBuf>,
    /// The directory in which each task gets a directory for its shim logs.
    pub scratch: PathBuf,
    /// The runner tool cache, `RUNNER_TOOL_CACHE`, whose files are recorded
    /// under `/opt/hostedtoolcache` so that traces from any runner look
    /// alike; `None` records them where they are.
    pub tool_cache: Option<PathBuf>,
}

impl TraceSettings {
    /// Returns the preload library, which fails when no library is named or
    /// the file is missing.
    pub(super) fn find_shim(&self) -> Result<PathBuf, TraceUnavailable> {
        self.shim
            .clone()
            .filter(|path| path.is_file())
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "this platform has no preload shim",
                )
            })
            .map_err(TraceUnavailable)
    }
}
