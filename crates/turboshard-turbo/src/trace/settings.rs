//! What a recording run traces, and why a recorder may not start.

use std::path::PathBuf;

use tokio::sync::mpsc::UnboundedSender;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey, TaskName};

use super::format::TraceIdentity;
use super::hazard::RecordedTrace;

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
    /// The shared library that each traced process preloads, which the action
    /// ships next to the binary; `None` on a platform without one, where no
    /// task is traced.
    pub shim: Option<PathBuf>,
    /// The directory in which each task gets a directory for its shim logs.
    pub scratch: PathBuf,
    /// The runner tool cache, `RUNNER_TOOL_CACHE`, whose files count as the
    /// toolchain and not as inputs; `None` when the runner names none.
    pub tool_cache: Option<PathBuf>,
}

/// # Shard Tracing Request
///
/// What a shard records and where each finished trace goes.
#[derive(Debug, Clone)]
pub struct ShardTracing {
    /// What to trace and who records it.
    pub settings: TraceSettings,
    /// Receives each task's trace as soon as it is finished, while the run
    /// goes on. The run drops its sender once every trace was sent.
    pub finished: UnboundedSender<RecordedTrace>,
}

impl TraceSettings {
    /// Whether the settings trace the task.
    pub(super) fn is_traced(&self, task: &TaskKey) -> bool {
        self.tasks.is_empty() || self.tasks.contains(&task.task)
    }

    /// Builds the identity of a trace of `task`, without its hash and weak
    /// key.
    pub(super) fn build_identity(&self, task: &TaskKey) -> TraceIdentity {
        TraceIdentity {
            task: task.clone(),
            task_hash: None,
            weak_key: None,
            portable_key: None,
            run: self.run,
            attempt: self.attempt,
            shard: self.shard.clone(),
        }
    }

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
