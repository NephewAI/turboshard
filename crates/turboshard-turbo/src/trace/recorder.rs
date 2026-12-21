//! The recorder of one shard run: it starts each traced task's process tree
//! with the preload shim and finishes the task's trace when its command exits.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use turborepo_process::Command;
use turboshard_plan::TaskKey;

use super::finish::TraceFinisher;
use super::format::TraceIdentity;
use super::hazard::RecordedTrace;
use super::paths::PathClassifier;
use super::settings::{TraceSettings, TraceUnavailable};
use super::watched::WatchedTask;

/// What a recorder tracks while the run goes on.
#[derive(Default)]
struct RecorderState {
    /// The tasks whose commands run now.
    watching: BTreeMap<TaskKey, WatchedTask>,
    /// How many times each task's command was spawned.
    spawns: BTreeMap<TaskKey, usize>,
    /// The traces that are being finished off the scheduler's thread.
    finishing: Vec<JoinHandle<RecordedTrace>>,
}

/// # Trace Recorder
///
/// Records the files that each traced task's process tree reads, through a
/// shared library that the task's processes preload (Linux). The scheduler
/// calls it as each task spawns and exits, and the run collects the traces
/// at the end.
#[derive(derive_more::Debug)]
pub struct TraceRecorder {
    /// What to trace and who records it.
    settings: TraceSettings,
    /// The preload shim, as an existing file.
    shim: PathBuf,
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
    /// Starts a recorder for the repository at `root`. It fails when the
    /// settings name no preload shim or the file is missing, as on a platform
    /// that has none; the run then goes on without traces.
    pub fn open_recorder(
        root: &std::path::Path,
        settings: TraceSettings,
    ) -> Result<Arc<Self>, TraceUnavailable> {
        let shim = settings.find_shim()?;
        let resolved =
            std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let tool_cache = settings
            .tool_cache
            .as_ref()
            .map(|path| path.to_string_lossy());
        Ok(Arc::new(Self {
            classifier: Arc::new(
                PathClassifier::new(&resolved.to_string_lossy())
                    .with_environment(
                        settings.home.as_deref(),
                        tool_cache.as_deref(),
                    ),
            ),
            finisher: TraceFinisher::new(resolved),
            shim,
            settings,
            state: Mutex::default(),
        }))
    }

    /// Locks the state, which a panicking thread cannot leave half-written.
    fn lock_state(&self) -> MutexGuard<'_, RecorderState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the settings trace the task.
    fn is_traced(&self, task: &TaskKey) -> bool {
        self.settings.tasks.is_empty()
            || self.settings.tasks.contains(&task.task)
    }

    /// Makes `command` run with the shim when the task is traced.
    pub(crate) fn watch_task(&self, task: &TaskKey, command: &mut Command) {
        if !self.is_traced(task) {
            return;
        }
        let watched = WatchedTask::start_watching(
            &self.settings.scratch,
            &self.shim,
            command,
        );
        let mut state = self.lock_state();
        let spawns = state.spawns.entry(task.clone()).or_default();
        *spawns = spawns.saturating_add(1);
        match watched {
            Ok(watched) => {
                state.watching.insert(task.clone(), watched);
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
        let Some(watched) = state.watching.remove(task) else {
            return;
        };
        let finisher = self.finisher.clone();
        let classifier = self.classifier.clone();
        let identity = self.build_identity(task);
        state.finishing.push(std::thread::spawn(move || {
            let log = watched.replay_logs(&classifier);
            finisher.finish_trace(&log, succeeded, identity)
        }));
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
