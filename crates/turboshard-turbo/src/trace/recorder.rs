//! The recorder of one shard run: it starts each traced task's process tree
//! with the preload shim and finishes the task's trace when its command exits.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::JoinHandle;

use tokio::sync::mpsc::UnboundedSender;
use turborepo_process::Command;
use turborepo_query_api::QueryRun as _;
use turborepo_run::Run;
use turboshard_plan::{TaskHash, TaskKey};

use super::finish::TraceFinisher;
use super::format::TraceIdentity;
use super::hazard::RecordedTrace;
use super::key::TaskBasis;
use super::paths::PathClassifier;
use super::settings::{ShardTracing, TraceSettings, TraceUnavailable};
use super::watched::WatchedTask;
use crate::TurboError;
use crate::graph::{TurboParts, to_task_key};

/// What turbo's hashing says of one task.
#[derive(Debug, Clone, Default)]
struct TaskFingerprint {
    /// The task's hash.
    hash: Option<TaskHash>,
    /// What the task runs, which its weak key comes from.
    basis: Option<TaskBasis>,
}

/// What a recorder tracks while the run goes on.
#[derive(Default)]
struct RecorderState {
    /// The tasks whose commands run now.
    watching: BTreeMap<TaskKey, WatchedTask>,
    /// How many times each task's command was spawned.
    spawns: BTreeMap<TaskKey, usize>,
    /// The traces that are being finished off the scheduler's thread.
    finishing: Vec<JoinHandle<()>>,
    /// Where finished traces go; `None` once the recorder is closed.
    finished: Option<UnboundedSender<RecordedTrace>>,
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
    hashes: OnceLock<BTreeMap<TaskKey, TaskFingerprint>>,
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
            hashes: OnceLock::new(),
            state: Mutex::new(RecorderState {
                finished: Some(finished),
                ..RecorderState::default()
            }),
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

    /// Hashes the tasks of `run`, as the plan does, so that each trace is
    /// keyed when its task ends. Only the first call takes effect.
    pub(crate) async fn key_tasks(&self, run: &Run) -> Result<(), TurboError> {
        let hashed = run.task_hashes().await?;
        let keyed = hashed.iter().map(|(id, task)| {
            let basis = task.parts.as_ref().map(|parts| TaskBasis {
                definition: TurboParts(parts).to_plan_parts().definition,
            });
            let hash = task.hash.clone().map(TaskHash::from);
            (to_task_key(id), TaskFingerprint { hash, basis })
        });
        self.hashes.set(keyed.collect()).ok();
        Ok(())
    }

    /// Finishes the trace of a task whose command exited, off the thread that
    /// the scheduler calls from, and sends it on.
    pub(crate) fn finish_task(&self, task: &TaskKey, succeeded: bool) {
        let mut state = self.lock_state();
        let Some(watched) = state.watching.remove(task) else {
            return;
        };
        let Some(finished) = state.finished.clone() else {
            return;
        };
        let spawns = state.spawns.get(task).copied().unwrap_or_default();
        let finisher = self.finisher.clone();
        let classifier = self.classifier.clone();
        let identity = self.build_identity(task);
        let fingerprint = self
            .hashes
            .get()
            .and_then(|hashes| hashes.get(task))
            .cloned()
            .unwrap_or_default();
        state.finishing.push(std::thread::spawn(move || {
            let log = watched.replay_logs(&classifier);
            let recorded = finisher
                .finish_trace(&log, succeeded, identity)
                .complete_identity(
                    fingerprint.hash,
                    fingerprint.basis.as_ref(),
                )
                .mark_retries(spawns);
            finished.send(recorded).ok();
        }));
    }

    /// Builds the identity of a trace of `task`, without its hash and weak
    /// key.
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

    /// # Close Trace Stream
    ///
    /// Waits for the traces still being finished, so that each is sent, then
    /// drops the sender. Tasks that end later go untraced.
    pub async fn close_traces(&self) {
        let (handles, finished) = {
            let mut state = self.lock_state();
            (std::mem::take(&mut state.finishing), state.finished.take())
        };
        tokio::task::spawn_blocking(move || {
            handles.into_iter().for_each(|handle| {
                handle.join().ok();
            });
            drop(finished);
        })
        .await
        .ok();
    }
}

#[cfg(test)]
mod recorder_tests;
