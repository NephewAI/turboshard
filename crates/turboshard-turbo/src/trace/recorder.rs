//! The recorder of one shard run: it watches each traced task's process tree
//! and finishes the task's trace when its command exits.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use turborepo_process::Command;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey, TaskName};

use super::access::AccessLog;
use super::finish::{RecordedTrace, TraceFinisher};
use super::format::TraceIdentity;
use super::paths::PathClassifier;

use super::watching;

/// The access log of one task, shared with the thread that fills it.
pub(super) type SharedLog = Arc<Mutex<AccessLog>>;

/// # Trace Unavailable Error
///
/// Why a recorder could not start.
#[derive(Debug, thiserror::Error)]
#[error("tracing is off: {0}")]
pub struct TraceUnavailable(#[from] std::io::Error);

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
}

/// What a recorder tracks while the run goes on.
#[derive(Default)]
struct RecorderState {
    /// The access logs of the tasks whose commands run now.
    watching: BTreeMap<TaskKey, SharedLog>,
    /// How many times each task's command was spawned.
    spawns: BTreeMap<TaskKey, usize>,
    /// The traces that are being finished off the scheduler's thread.
    finishing: Vec<JoinHandle<RecordedTrace>>,
}

/// # Trace Recorder
///
/// Records the files that each traced task's process tree reads, through
/// seccomp user notification (Linux on `x86_64` and `aarch64`). The scheduler
/// calls it as each task spawns and exits, and the run collects the traces
/// at the end.
#[derive(derive_more::Debug)]
pub struct TraceRecorder {
    /// What to trace and who records it.
    settings: TraceSettings,
    /// Sorts the paths the tasks touch.
    classifier: Arc<PathClassifier>,
    /// Builds each trace when its task exits.
    finisher: TraceFinisher,
    /// The tasks being watched and the traces being finished.
    #[debug(skip)]
    state: Mutex<RecorderState>,
}

impl TraceRecorder {
    /// # Open Trace Recorder
    ///
    /// Starts a recorder for the repository at `root`. It first runs a trivial
    /// command under a watch, so a platform, kernel or sandbox that cannot
    /// watch fails here and no task is spawned under a filter that fails. It
    /// also makes this process the parent of orphaned descendants.
    pub fn open_recorder(
        root: &Path,
        settings: TraceSettings,
    ) -> Result<Arc<Self>, TraceUnavailable> {
        watching::check_support()?;
        watching::adopt_orphans()?;
        let resolved = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        Ok(Arc::new(Self {
            settings,
            classifier: Arc::new(PathClassifier::new(&resolved.to_string_lossy())),
            finisher: TraceFinisher::new(resolved),
            state: Mutex::default(),
        }))
    }

    /// Locks the state, which a panicking thread cannot leave half-written.
    fn lock_state(&self) -> MutexGuard<'_, RecorderState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the settings trace the task.
    fn is_traced(&self, task: &TaskKey) -> bool {
        self.settings.tasks.is_empty() || self.settings.tasks.contains(&task.task)
    }

    /// Makes `command` run under a watch when the task is traced, and starts
    /// the thread that answers its paused calls.
    pub(crate) fn watch_task(&self, task: &TaskKey, command: &mut Command) {
        if !self.is_traced(task) {
            return;
        }
        let log = SharedLog::default();
        let started = watching::start_watching(command, log.clone(), self.classifier.clone());
        let mut state = self.lock_state();
        let spawns = state.spawns.entry(task.clone()).or_default();
        *spawns = spawns.saturating_add(1);
        match started {
            Ok(()) => {
                state.watching.insert(task.clone(), log);
            }
            Err(error) => {
                tracing::warn!(%task, %error, "the task runs without a trace");
            }
        }
    }

    /// Finishes the trace of a task whose command exited, off the thread that
    /// the scheduler calls from.
    pub(crate) fn finish_task(&self, task: &TaskKey, succeeded: bool) {
        let mut state = self.lock_state();
        let Some(log) = state.watching.remove(task) else {
            return;
        };
        let snapshot = log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let finisher = self.finisher.clone();
        let identity = self.build_identity(task);
        state
            .finishing
            .push(std::thread::spawn(move || finisher.finish_trace(&snapshot, succeeded, identity)));
    }

    /// Builds the identity of a trace of `task`, which the run summary
    /// completes later.
    fn build_identity(&self, task: &TaskKey) -> TraceIdentity {
        TraceIdentity {
            task: task.clone(),
            task_hash: None,
            weak_key: None,
            run: self.settings.run,
            attempt: self.settings.attempt,
            shard: self.settings.shard.clone(),
        }
    }

    /// # Collect Traces
    ///
    /// Waits for the traces still being finished and returns them all, with
    /// the retried tasks marked as hazardous. Traces finished since an earlier
    /// call are returned once.
    #[must_use]
    pub fn collect_traces(&self) -> Vec<RecordedTrace> {
        let (handles, spawns) = {
            let mut state = self.lock_state();
            (std::mem::take(&mut state.finishing), state.spawns.clone())
        };
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .map(|recorded| RecordedTrace::mark_retries(recorded, &spawns))
            .collect()
    }
}

#[cfg(test)]
mod recorder_tests;
