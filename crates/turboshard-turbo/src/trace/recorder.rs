//! The recorder of one shard run: it starts each traced task's process tree
//! with the preload shim and finishes the task's trace when its command exits.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use turborepo_process::Command;
use turborepo_run::Run;
use turboshard_plan::TaskKey;

mod fingerprints;
mod outbox;

use self::fingerprints::TaskFingerprints;
use self::outbox::TraceOutbox;
use super::finish::TraceFinisher;
use super::paths::PathClassifier;
use super::settings::{ShardTracing, TraceSettings, TraceUnavailable};
use super::watched::WatchedTask;
use crate::TurboError;

/// What a recorder tracks while the run goes on.
#[derive(Default)]
struct RecorderState {
    /// The tasks whose commands run now.
    watching: BTreeMap<TaskKey, WatchedTask>,
    /// How many times each task's command was spawned.
    spawns: BTreeMap<TaskKey, usize>,
    /// The traces on their way out.
    outbox: TraceOutbox,
}

/// # Trace Recorder
///
/// Records the files that each traced task's process tree reads, through a
/// shared library that the task's processes preload (Linux). The scheduler
/// calls it as each task spawns and exits, and each trace is sent on as soon
/// as it is finished.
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
    /// The hash and definition of each task, set once turbo's run is built.
    hashes: TaskFingerprints,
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
        tracing: ShardTracing,
    ) -> Result<Arc<Self>, TraceUnavailable> {
        let ShardTracing { settings, finished } = tracing;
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
                    .with_tool_cache(tool_cache.as_deref()),
            ),
            finisher: TraceFinisher::new(resolved),
            shim,
            settings,
            hashes: TaskFingerprints::default(),
            state: Mutex::new(RecorderState {
                outbox: TraceOutbox::open_outbox(finished),
                ..RecorderState::default()
            }),
        }))
    }

    /// Locks the state, which a panicking thread cannot leave half-written.
    fn lock_state(&self) -> MutexGuard<'_, RecorderState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes `command` run with the shim when the task is traced.
    pub(crate) fn watch_task(&self, task: &TaskKey, command: &mut Command) {
        if !self.settings.is_traced(task) {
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

    /// Hashes the tasks of `run`, as the plan does, so that each trace is
    /// keyed when its task ends. Only the first call takes effect.
    pub(crate) async fn key_tasks(&self, run: &Run) -> Result<(), TurboError> {
        self.hashes.record_hashes(run).await
    }

    /// Finishes the trace of a task whose command exited, off the thread that
    /// the scheduler calls from, and sends it on.
    pub(crate) fn finish_task(&self, task: &TaskKey, succeeded: bool) {
        let mut state = self.lock_state();
        let Some(watched) = state.watching.remove(task) else {
            return;
        };
        let spawns = state.spawns.get(task).copied().unwrap_or_default();
        let finisher = self.finisher.clone();
        let classifier = self.classifier.clone();
        let identity = self.settings.build_identity(task);
        let fingerprint = self.hashes.find_fingerprint(task);
        state.outbox.send_finished(move || {
            let log = watched.replay_logs(&classifier);
            let recorded = finisher.finish_trace(&log, succeeded, identity);
            fingerprint.complete_trace(recorded).mark_retries(spawns)
        });
    }

    /// # Close Trace Stream
    ///
    /// Waits for the traces still being finished, so that each is sent, then
    /// drops the sender. Tasks that end later go untraced.
    pub async fn close_traces(&self) {
        let closing = self.lock_state().outbox.take_outbox();
        closing.close_outbox().await;
    }
}

#[cfg(test)]
mod recorder_tests;
